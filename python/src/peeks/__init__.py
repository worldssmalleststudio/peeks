"""A little pixel face for every person, made from their email or user id."""

from __future__ import annotations

import re
import struct
import zlib
from bisect import bisect_left, bisect_right
from collections.abc import Callable, Iterator, Sequence
from dataclasses import dataclass
from functools import cache
from itertools import groupby
from typing import Literal, NamedTuple
from urllib.parse import quote

from . import _tables as _t
from ._draw import GRID, cells_at, draw, move, rectangles
from ._numbers import SPACES, roller, shuffle, whole

__all__ = [
    "COUNT", "EYES", "HEADS", "PAIRS", "POSES", "RANKS", "SCHEME", "WEAR",
    "Pair", "Part", "Parts", "Peek", "Rank",
]  # fmt: skip

SCHEME = "v1"
"""The drawing scheme of this package. Later ones will get new names."""


class Part(NamedTuple):
    """One choice for a part of a Peek."""

    name: str
    """For people to read. It may be renamed, so compare positions in the lists, not names."""
    chance: int
    """Chances out of 1,000 that a text rolls it. A few combinations do not exist, and then one part gives way."""
    stars: int
    """What it adds to the stars of a Peek."""


class Parts(NamedTuple):
    """The four parts a Peek is made of."""

    pose: Part
    """One of `POSES`."""
    wear: Part
    """One of `WEAR`."""
    head: Part
    """One of `HEADS`."""
    eyes: Part
    """One of `EYES`."""


class Rank(NamedTuple):
    """How rare a Peek is."""

    name: str
    """For people to read. It may be renamed, so compare positions in `RANKS`, not names."""
    chance: float
    """Chances out of 1,000 that a text gets this rank."""
    room: int
    """How many Peeks of this rank can be given out: every face in every light colour pair."""


class Pair(NamedTuple):
    """Two colours a person can choose."""

    hair: str
    """CSS colour of the hair, which is also the background."""
    face: str
    """CSS colour of the face."""
    dark: bool
    """Dark faces are never given by name, only chosen."""


POSES = tuple(Part(*row) for row in _t.POSES)
"""Which way a Peek looks in."""
WEAR = tuple(Part(*row) for row in _t.WEAR)
"""How special the thing is that a Peek wears."""
HEADS = tuple(Part(*row) for row in _t.HEADS)
"""The kinds of head."""
EYES = tuple(Part(*row) for row in _t.EYES)
"""The kinds of eyes."""
RANKS = tuple(Rank(*row) for row in _t.RANKS)
"""The ranks, from the most common to the rarest."""
PAIRS = tuple(
    Pair(f"#{hair:06x}", f"#{face:06x}", i >= _t.LIGHT_PAIRS) for i, (hair, face, *_) in enumerate(_t.COLOURS)
)
"""Every colour pair a person can choose from. The position in this list is the pair's index."""

_KIND_STARTS = [kind[5] for kind in _t.KINDS]
_KINDS_BY_PARTS = {parts: tuple(kinds) for parts, kinds in groupby(_t.KINDS, lambda kind: kind[:4])}
_KIND_STARS = [
    POSES[pose].stars + WEAR[wear].stars + HEADS[head].stars + EYES[eyes].stars
    for pose, wear, head, eyes, *_ in _t.KINDS
]


def _rank_of(stars: int) -> int:
    return 4 if stars > 4 else 3 if stars > 2 else stars


COUNT = len(PAIRS) * _t.FACES
"""How many different Peeks there are. Valid numbers are 0 to COUNT - 1."""


@cache
def _faces_of(rank: int) -> Sequence[int]:
    """The faces of a rank, lined up from low to high."""
    kinds = (kind for kind, stars in zip(_t.KINDS, _KIND_STARS) if _rank_of(stars) == rank)
    return [face for *_, start, size in kinds for face in range(start, start + size)]


@dataclass(frozen=True, order=True, slots=True)
class Peek:
    """One Peek, held as its number. Raises `ValueError` for a number that is not from 0 to COUNT - 1."""

    number: int
    """The number to store."""

    def __post_init__(self) -> None:
        if type(self.number) is not int or not 0 <= self.number < COUNT:
            raise ValueError(f"A Peek number is a whole number from 0 to {COUNT - 1}, got {self.number!r}")

    @classmethod
    def of(cls, text: str) -> Peek:
        """The Peek for an email, user id or any other text.

        Spaces and line breaks at the ends are ignored, and so is the case of letters. Nothing else is changed.
        """
        if not isinstance(text, str):
            raise TypeError("Peek.of needs a str")
        roll = roller(_t.SALT + whole(text).strip(SPACES).lower())

        def choose(parts: Sequence[Part]) -> int:
            left = roll(1000)
            i = 0
            while left >= parts[i].chance:
                left -= parts[i].chance
                i += 1
            return i

        pose, wear, head, eyes = choose(POSES), choose(WEAR), choose(HEADS), choose(EYES)
        if wear == 1:
            head = 0  # small things need flat hair
        if wear == 0 and pose in (1, 2):
            head = 1  # something has to show which way is up
        if eyes == 2 and (head == 1 or pose == 3):
            eyes = 0  # Boom needs flat hair and room
        if wear == 2 and head == 1:
            eyes = 0  # only glasses go with ears, and they hide the eyes
        kinds = _KINDS_BY_PARTS[pose, wear, head, eyes]
        *_, start, size = kinds[roll(len(kinds))]
        high = roll(1 << 21)
        face, pair = divmod(((high << 32) + roll(0xFFFFFFFF)) % (size * _t.LIGHT_PAIRS), _t.LIGHT_PAIRS)
        return cls(pair * _t.FACES + start + face)

    @classmethod
    def from_id(cls, id: int) -> Peek:
        """The Peek for a user id that counts up: 0, 1, 2 and so on.

        No two ids get the same Peek until a rank is full, and every 10,000 ids in a row, starting from a multiple of
        10,000, get each rank exactly as often as it should be. An id whose rank is full gets a Peek that an earlier id
        already has.

        Only for ids that count up. For any other id use `Peek.of`.
        """
        if type(id) is not int or id < 0:
            raise ValueError(f"An id is a whole number from 0 up, got {id!r}")
        block, slot = divmod(id, 10_000)
        place = shuffle(slot, 10_000, block * 8)
        rank = 0
        while place >= _t.QUOTAS[rank]:
            place -= _t.QUOTAS[rank]
            rank += 1
        room = RANKS[rank].room
        # Every id of this rank has its own count, and so its own place in the shuffled rank.
        i = shuffle((block * _t.QUOTAS[rank] + place) % room, room, -8 * (rank + 1))
        face, pair = divmod(i, _t.LIGHT_PAIRS)
        return cls(pair * _t.FACES + _faces_of(rank)[face])

    @property
    def pair(self) -> int:
        """Which colour pair this Peek has, as a position in `PAIRS`."""
        return self.number // _t.FACES

    @property
    def _kind(self) -> int:
        return bisect_right(_KIND_STARTS, self.number % _t.FACES) - 1

    @property
    def parts(self) -> Parts:
        """The four parts this Peek is made of. Colours do not matter."""
        pose, wear, head, eyes, *_ = _t.KINDS[self._kind]
        return Parts(POSES[pose], WEAR[wear], HEADS[head], EYES[eyes])

    @property
    def wears(self) -> str | None:
        """What this Peek wears, for example `"crown"`. Colours do not matter."""
        accessory = _t.KINDS[self._kind][4]
        return None if accessory is None else _t.ACCESSORIES[accessory][0]

    @property
    def stars(self) -> int:
        """How many stars this Peek has: those of its four parts together. Colours do not matter."""
        return _KIND_STARS[self._kind]

    @property
    def rank(self) -> int:
        """Which rank this Peek has, as a position in `RANKS`. It follows from the stars."""
        return _rank_of(self.stars)

    @property
    def edge(self) -> Literal["bottom", "top", "left", "right"]:
        """Which edge of the picture this Peek comes in from. Colours do not matter."""
        pose, *_, start, size = _t.KINDS[self._kind]
        digits = self.number % _t.FACES - start
        # The side is the lowest digit of a turned face, and the mirror the highest of one stepping in.
        if pose == 1:
            return "right" if digits % 2 else "left"
        if pose == 3:
            return "left" if digits < size // 2 else "right"
        return "top" if pose else "bottom"

    def with_pair(self, pair: int) -> Peek:
        """The same face, and so the same rank, in another colour pair.

        Somebody else can have it already, so check that first if nobody may share.
        """
        if type(pair) is not int or not 0 <= pair < len(PAIRS):
            raise ValueError(f"A pair is a whole number from 0 to {len(PAIRS) - 1}, got {pair!r}")
        return Peek(pair * _t.FACES + self.number % _t.FACES)

    def next_free(self, is_taken: Callable[[Peek], bool]) -> Peek | None:
        """The first free Peek, starting with this one.

        After that it goes through all the light Peeks of the same rank, and each one it tries has another face and
        another hair colour than the one before. Only when the whole rank is taken does it move up to the next rank
        with room, and down when there is nothing left above. Never offers a dark pair, except this Peek itself. `None`
        if all are taken.

        This is a suggestion, not a reservation. Two people signing up together can be offered the same number, so put a
        unique column in your database and call this again if the insert fails. If your check is async, loop over
        `candidates()`.
        """
        return next((peek for peek in self.candidates() if not is_taken(peek)), None)

    def candidates(self) -> Iterator[Peek]:
        """The Peeks that `next_free` tries, in order."""
        rank, pair, light = self.rank, self.pair, _t.LIGHT_PAIRS
        first = bisect_left(_faces_of(rank), self.number % _t.FACES)
        if pair >= light:
            yield self
            # It is no part of the walk, so what follows it is already the next step.
            pair += _t.PAIR_STEP
            first += _t.FACE_STEPS[rank]
        for next_rank in (*range(rank, len(RANKS)), *range(rank - 1, -1, -1)):
            faces, step = _faces_of(next_rank), _t.FACE_STEPS[next_rank]
            # Once around the pairs with every start: each face meets each pair once.
            for start in range(len(faces)):
                for i in range(light):
                    face = faces[(first + (start + i) * step) % len(faces)]
                    yield Peek((pair + i * _t.PAIR_STEP) % light * _t.FACES + face)

    def rgba(self, size: int = GRID) -> bytes:
        """The picture as RGBA bytes, `size` pixels wide and high. Multiples of 12 give equal squares.

        The result is `size * size * 4` bytes, so set a limit if the size comes from a request.
        """
        return self.frame(0, size)

    def frame(self, offset: int, size: int = GRID) -> bytes:
        """One frame of a moving Peek, like `rgba`.

        The offset is how many pixels it is behind its edge: 0 is the finished picture, 12 is only hair, and below 0 it
        leans further in. See `peeks.motion` for the timing.
        """
        _check_size(size)
        if type(offset) is not int:
            raise ValueError(f"An offset is a whole number of pixels, got {offset!r}")
        colours, cells = draw(self.number % _t.FACES, _t.KINDS[self._kind], self.pair)
        if offset:
            cells = move(cells, self.edge, offset)
        pixels = [colour.to_bytes(3) + b"\xff" for colour in colours]
        columns = cells_at(size)
        rows = [b"".join([pixels[cells[y * GRID + x]] for x in columns]) for y in range(GRID)]
        return b"".join([rows[y] for y in columns])

    def png(self, size: int = GRID) -> bytes:
        """The picture as a PNG file, `size` pixels wide and high. Set a limit if the size comes from a request."""
        _check_size(size)
        colours, cells = draw(self.number % _t.FACES, _t.KINDS[self._kind], self.pair)
        columns = cells_at(size)
        rows = []
        for y in range(GRID):
            # At most 16 colours, so two pixels fit in each byte.
            row = [cells[y * GRID + x] for x in columns] + [0]
            rows.append(b"\0" + bytes(row[x] << 4 | row[x + 1] for x in range(0, size, 2)))

        def chunk(name: bytes, data: bytes) -> bytes:
            return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))

        return (
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 4, 3, 0, 0, 0))
            + chunk(b"PLTE", b"".join(colour.to_bytes(3) for colour in colours))
            + chunk(b"IDAT", zlib.compress(b"".join([rows[y] for y in columns])))
            + chunk(b"IEND", b"")
        )

    def svg(self, *, size: int | None = None, title: str | None = None) -> str:
        """The picture as an SVG document.

        `size` is the width and height in pixels. Leave it out to let the page decide. `title` is read out by screen
        readers. Without one the picture is hidden from them, which is right when the name is already next to it.
        """
        colours, cells = draw(self.number % _t.FACES, _t.KINDS[self._kind], self.pair)
        out = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"']
        if size is not None:
            _check_size(size)
            out.append(f' width="{size}" height="{size}"')
        out.append(' shape-rendering="crispEdges"')
        out.append(f' role="img"><title>{_escape(title)}</title>' if title else ' aria-hidden="true">')
        # The shapes never overlap: a colour lying under another would show as a thin rim when an app rounds the corners.
        for colour, path in zip(colours, rectangles(cells, len(colours))):
            if path:
                out.append(f'<path fill="#{colour:06x}" d="{path}"/>')
        out.append("</svg>")
        return "".join(out)

    def data_url(self, *, size: int | None = None, title: str | None = None) -> str:
        """The SVG as a `data:` URL, safe in an `src` attribute and in CSS `url(...)`."""
        return "data:image/svg+xml," + quote(self.svg(size=size, title=title), safe="!*")


def _check_size(size: int) -> None:
    if type(size) is not int or size < 1:
        raise ValueError(f"size must be a whole number of pixels, got {size!r}")


def _escape(text: str) -> str:
    """Escapes for XML, and swaps characters XML cannot hold for U+FFFD."""
    text = re.sub("[^\t\n\r\x20-\ud7ff\ue000-\ufffd\U00010000-\U0010ffff]", "\ufffd", whole(text))
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")

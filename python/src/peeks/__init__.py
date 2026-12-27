"""A little pixel face for every person, made from their email or user id."""

from __future__ import annotations

import re
import struct
import zlib
from collections.abc import Callable, Iterator, Sequence
from dataclasses import dataclass
from typing import Any, Literal, NamedTuple
from urllib.parse import quote

from . import _tables as _t
from ._blocks import BY_PARTS, DYED_HAIR, WALKS, Block, block_of, number_at, numbers_from, position_of, same_drawing
from ._draw import GRID, cells_at, draw, move, rectangles
from ._marks import choose_mark, count_marks
from ._numbers import SPACES, roller, shuffle, whole

__all__ = [
    "COUNT", "EYES", "HEADS", "NEWEST_SET", "PAIRS", "POSES", "RANKS", "WEAR",
    "Pair", "Part", "Parts", "Peek", "Rank", "set_for",
]  # fmt: skip

COUNT = _t.COUNT
"""How many different Peeks there are. Valid numbers are 0 to COUNT - 1."""

NEWEST_SET = _t.NEWEST_SET
"""How many sets of designs there are. Every release of new designs adds one."""

_DEFAULT_SET = _t.DEFAULT_SET  # it stays the same until a new major version


class Part(NamedTuple):
    """One choice for a part of a Peek."""

    name: str
    """For people to read. It may be renamed, so compare positions in the lists, not names."""
    chance: int
    """Chances out of 1,000 that a text rolls it. A few combinations do not exist, and then one part gives way.

    This is in the default set. It is 0 for what only later sets have.
    """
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
    """Chances out of 1,000 that a text gets this rank, in the default set."""
    room: int
    """How many Peeks of this rank the default set can give out: every face in every light colour pair."""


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
PAIRS = tuple(Pair(f"#{hair:06x}", f"#{face:06x}", ink == hair) for hair, face, ink, *_ in _t.COLOURS)
"""Every colour pair a person can choose from. The position in this list is the pair's index."""


def set_for(joined: Any, upgrades: Sequence[Any]) -> int:
    """The set for somebody who joined at a certain time, for apps that do not save the number.

    `upgrades` are the times when your app itself went over to set 2, set 3 and so on, in that order. If it started
    with set 2, put the day it started first. Any times that can be compared will do.
    """
    return 1 + sum(time <= joined for time in upgrades)


@dataclass(frozen=True, order=True, slots=True)
class Peek:
    """One Peek, held as its number. Raises `ValueError` for a number that is not from 0 to COUNT - 1."""

    number: int
    """The number to store."""

    def __post_init__(self) -> None:
        if type(self.number) is not int or not 0 <= self.number < COUNT:
            raise ValueError(f"A Peek number is a whole number from 0 to {COUNT - 1}, got {self.number!r}")

    @classmethod
    def of(cls, text: str, set: int = _DEFAULT_SET) -> Peek:
        """The Peek for an email, user id or any other text.

        Spaces and line breaks at the ends are ignored, and so is the case of letters. Nothing else is changed.

        `set` says which designs it may use: those of that set and the ones before it. A text always gives the same Peek
        for the same set.
        """
        if not isinstance(text, str):
            raise TypeError("Peek.of needs a str")
        _check_set(set)
        roll = roller(_t.SALT + whole(text).strip(SPACES).lower())

        def choose(chances: Sequence[int]) -> int:
            left = roll(sum(chances))
            i = 0
            while left >= chances[i]:
                left -= chances[i]
                i += 1
            return i

        pose, wear, head, eyes = map(choose, _t.CHANCES[set - 1])
        if head > 1 and (pose or wear or eyes == 2):
            head = 0  # dyed hair and tape are for a Peek that wears nothing and just looks in
        if wear == 1:
            head = 0  # small things need flat hair
        if wear == 0 and pose in (1, 2):
            head = 1  # something has to show which way is up
        if eyes == 2 and (head == 1 or pose == 3):
            eyes = 0  # Boom needs flat hair and room
        if eyes == 3 and pose == 3:
            eyes = 0  # and UwU needs room
        if wear == 2 and head == 1:
            eyes = 0  # only glasses go with ears, and they hide the eyes
        if eyes > 3 and pose:
            eyes = 0  # tears, stickers and mufflers are for a Peek that just looks in
        blocks = [block for block in BY_PARTS[pose, wear, head, eyes] if block.set <= set]
        block = blocks[choose([block.weight for block in blocks])]
        high = roll(1 << 21)
        return cls(block.start + ((high << 32) + roll(0xFFFFFFFF)) % (block.faces * block.named))

    @classmethod
    def from_id(cls, id: int, set: int = _DEFAULT_SET) -> Peek:
        """The Peek for a user id that counts up: 0, 1, 2 and so on.

        No two ids get the same Peek until a rank is full, and every 10,000 ids in a row, starting from a multiple of
        10,000, get each rank exactly as often as it should be. An id whose rank is full gets a Peek that an earlier id
        already has.

        `set` says which designs it may use, as for `Peek.of`. Only ids with the same set are kept apart.

        Only for ids that count up. For any other id use `Peek.of`.
        """
        if type(id) is not int or id < 0:
            raise ValueError(f"An id is a whole number from 0 up, got {id!r}")
        _check_set(set)
        quotas = _t.QUOTAS[set - 1]
        block, slot = divmod(id, 10_000)
        place = shuffle(slot, 10_000, block * 8)
        rank = 0
        while place >= quotas[rank]:
            place -= quotas[rank]
            rank += 1
        walks = [walk for walk in WALKS if walk.rank == rank and walk.set <= set]
        room = sum(walk.faces * walk.pairs for walk in walks)
        # Every id of this rank has its own count, and so its own place in the shuffled rank.
        i = shuffle((block * quotas[rank] + place) % room, room, -8 * (rank + 1))
        for walk in walks:
            if i < walk.faces * walk.pairs:
                break
            i -= walk.faces * walk.pairs
        return cls(number_at(walk, *divmod(i, walk.pairs)))

    @property
    def _block(self) -> Block:
        return block_of(self.number)

    @property
    def _place(self) -> tuple[Block, int, int]:
        """The block, the position of the pair in it, and the position of the face in it."""
        block = self._block
        return block, *divmod(self.number - block.start, block.faces)

    @property
    def pair(self) -> int:
        """Which colour pair this Peek has, as a position in `PAIRS`."""
        block, pair, _ = self._place
        return block.first_pair + pair

    @property
    def pairs(self) -> tuple[int, ...]:
        """All the colour pairs this face comes in, as positions in `PAIRS`."""
        blocks = same_drawing(self._block)
        return tuple(pair for b in blocks for pair in range(b.first_pair, b.first_pair + b.pairs))

    @property
    def parts(self) -> Parts:
        """The four parts this Peek is made of. Colours do not matter."""
        pose, wear, head, eyes = self._block.parts
        return Parts(POSES[pose], WEAR[wear], HEADS[head], EYES[eyes])

    @property
    def wears(self) -> str | None:
        """What this Peek wears, for example `"crown"`, or how its hair is dyed. If it is neither, what `on_face` says.

        Colours do not matter.
        """
        accessory = self._block.accessory
        if accessory <= DYED_HAIR:
            return (*_t.DYED, *_t.TAPES)[DYED_HAIR - accessory][0]
        return self.on_face if accessory < 0 else _t.ACCESSORIES[accessory][0]

    @property
    def on_face(self) -> str | None:
        """The tears, the sticker or the muffler on the face, for example `"big tear"`. Colours do not matter."""
        block, _, face = self._place
        choices = count_marks(block)
        # It is the highest digit of the face.
        return choose_mark(block.eyes, face // (block.faces // choices)).mark.name if choices else None

    @property
    def stars(self) -> int:
        """How many stars this Peek has. Colours do not matter."""
        return self._block.stars

    @property
    def rank(self) -> int:
        """Which rank this Peek has, as a position in `RANKS`. It follows from the stars."""
        return self._block.rank

    @property
    def edge(self) -> Literal["bottom", "top", "left", "right"]:
        """Which edge of the picture this Peek comes in from. Colours do not matter."""
        block, _, digits = self._place
        pose = block.pose
        # The side is the lowest digit of a turned face, and the mirror the highest of one stepping in.
        if pose == 1:
            return "right" if digits % 2 else "left"
        if pose == 3:
            return "left" if digits < block.faces // 2 else "right"
        return "top" if pose else "bottom"

    def with_pair(self, pair: int) -> Peek:
        """The same face, and so the same rank, in another colour pair: one of those in `Peek.pairs`.

        Somebody else can have it already, so check that first if nobody may share.
        """
        own, _, face = self._place
        for block in same_drawing(own) if type(pair) is int else ():
            if block.first_pair <= pair < block.first_pair + block.pairs:
                return Peek(block.start + (pair - block.first_pair) * block.faces + face)
        raise ValueError(f"This face does not come in a pair {pair!r}")

    def next_free(self, is_taken: Callable[[Peek], bool], set: int = _DEFAULT_SET) -> Peek | None:
        """The first free Peek, starting with this one.

        After that it goes through all the light Peeks of the same rank, and each one it tries has another face and
        another hair colour than the one before. Only when the whole rank is taken does it move up to the next rank
        with room, and down when there is nothing left above. Never offers a dark pair, except this Peek itself. `None`
        if all are taken.

        `set` says which designs it may offer, as for `Peek.of`. If this Peek itself is from a later set, that one counts.

        This is a suggestion, not a reservation. Two people signing up together can be offered the same number, so put a
        unique column in your database and call this again if the insert fails. If your check is async, loop over
        `candidates()`.
        """
        return next((peek for peek in self.candidates(set) if not is_taken(peek)), None)

    def candidates(self, set: int = _DEFAULT_SET) -> Iterator[Peek]:
        """The Peeks that `next_free` tries, in order."""
        _check_set(set)
        return map(Peek, self._walk(set))

    def _walk(self, set: int) -> Iterator[int]:
        """The numbers of the candidates."""
        own, pair, face = self._place
        home = next(walk for walk in WALKS if walk[:4] == (own.set, own.rank, own.first_pair, own.named))
        first = position_of(home, own, face)
        if pair >= own.named:
            yield self.number
            # It is no part of the walk, so what follows it is already the next step.
            pair += home.pair_step
            first += home.face_step
        newest = max(set, own.set)
        ranks = (*range(own.rank, len(RANKS)), *range(own.rank - 1, -1, -1))
        others = (walk for rank in ranks for walk in WALKS if walk.rank == rank and walk.set <= newest)
        for walk in (home, *(walk for walk in others if walk != home)):
            yield from numbers_from(walk, first, pair)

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
        colours, cells = draw(*self._place)
        if offset:
            cells = move(cells, self.edge, offset)
        pixels = [colour.to_bytes(3) + b"\xff" for colour in colours]
        columns = cells_at(size)
        rows = [b"".join([pixels[cells[y * GRID + x]] for x in columns]) for y in range(GRID)]
        return b"".join([rows[y] for y in columns])

    def png(self, size: int = GRID) -> bytes:
        """The picture as a PNG file, `size` pixels wide and high. Set a limit if the size comes from a request."""
        _check_size(size)
        colours, cells = draw(*self._place)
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
        colours, cells = draw(*self._place)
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


def _check_set(set: int) -> None:
    if type(set) is not int or not 1 <= set <= NEWEST_SET:
        raise ValueError(f"A set is a whole number from 1 to {NEWEST_SET}, got {set!r}")


def _check_size(size: int) -> None:
    if type(size) is not int or size < 1:
        raise ValueError(f"size must be a whole number of pixels, got {size!r}")


def _escape(text: str) -> str:
    """Escapes for XML, and swaps characters XML cannot hold for U+FFFD."""
    text = re.sub("[^\t\n\r\x20-\ud7ff\ue000-\ufffd\U00010000-\U0010ffff]", "\ufffd", whole(text))
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")

"""Where the numbers of each design are."""

from __future__ import annotations

from bisect import bisect_right
from collections.abc import Callable, Iterator, Sequence
from functools import cache
from itertools import accumulate
from typing import NamedTuple

from . import _tables as _t

NOTHING, CAT_MOUTH = -1, -2
DYED_HAIR = -3
"""The first way in `DYED`. The next one is -4, and so on."""
TAPED_HAIR = DYED_HAIR - len(_t.DYED)
"""The first one in `TAPES`."""


class Block(NamedTuple):
    """One drawing in a range of colour pairs. A number in it is `start + (pair - first_pair) * faces + face`."""

    set: int
    """The release of designs that it came with."""
    kind: int
    """Position in the chances of a set. All faces of a kind are equally likely, and have the same rank."""
    pose: int
    wear: int
    head: int
    eyes: int
    accessory: int
    """Position in `ACCESSORIES`, or one of the constants above. `DYED_HAIR` and below are the ways in `DYED`, and then `TAPES`."""
    stars: int
    start: int
    """The first number of this block."""
    faces: int
    first_pair: int
    """For dyed hair, a position in `DYED_PAIRS`, see `pair_at`."""
    pairs: int
    named: int
    """How many of the pairs can be given by name. They come first."""

    @property
    def parts(self) -> tuple[int, int, int, int]:
        return self.pose, self.wear, self.head, self.eyes

    def pair_at(self, i: int) -> int:
        """The colour pair at a position in its range. Dyed hair only comes in some, so its blocks count the places in a list."""
        place = self.first_pair + i
        return _t.DYED_PAIRS[place][0] if TAPED_HAIR < self.accessory <= DYED_HAIR else place

    @property
    def rank(self) -> int:
        return 4 if self.stars > 4 else 3 if self.stars > 2 else self.stars


class Walk(NamedTuple):
    """A way over all Peeks of one set, kind and range of colours. Every step changes the face and the hair."""

    set: int
    kind: int
    first_pair: int
    pairs: int
    pair_step: int
    faces: int
    face_step: int

    @property
    def rank(self) -> int:
        """All Peeks of a kind have the same rank."""
        return BY_KIND[self.kind][0].rank


BLOCKS = tuple(Block(*row) for row in _t.BLOCKS)
WALKS = tuple(Walk(*row) for row in _t.WALKS)
_STARTS = [block.start for block in BLOCKS]

BY_KIND: dict[int, list[Block]] = {}
"""The blocks of each kind, in the order of their sets."""
for _block in BLOCKS:
    BY_KIND.setdefault(_block.kind, []).append(_block)


def number_for(set: int, place: int, choose: Callable[[int, int, int], int]) -> int:
    """A number for a set. `place`, from 0 up to 10,000, says which kind it is, by the chances of the set.

    `choose` gets that kind, what is left of the place, and how many Peeks there are to choose from: every face of the
    kind in every light pair.
    """
    chances = _t.CHANCES[set - 1]
    kind = 0
    while place >= chances[kind]:
        place -= chances[kind]
        kind += 1
    blocks = [block for block in BY_KIND[kind] if block.set <= set]
    i = choose(kind, place, sum(block.faces * block.named for block in blocks))
    for block in blocks:
        if i < block.faces * block.named:
            break
        i -= block.faces * block.named
    return block.start + i


def block_of(number: int) -> Block:
    """The block that a number belongs to."""
    return BLOCKS[bisect_right(_STARTS, number) - 1]


def same_drawing(own: Block) -> list[Block]:
    """The blocks with the same drawing. New colours for an old drawing are a block of their own.

    Dyed hair with one bright colour has fewer dyes, and so fewer faces, than with others, and it stays among its own.
    """
    same = (own.accessory, own.parts, own.faces)
    return [block for block in BLOCKS if (block.accessory, block.parts, block.faces) == same]


@cache
def _lined_up(walk: Walk) -> tuple[Sequence[Block], Sequence[int]]:
    """The blocks a walk goes over, and how many faces come before each of them."""
    blocks = [b for b in BLOCKS if (b.set, b.kind, b.first_pair, b.named) == walk[:4]]
    return blocks, [0, *accumulate(block.faces for block in blocks)]


def position_of(walk: Walk, block: Block, face: int) -> int:
    """Where a face is among all the faces of a walk."""
    blocks, before = _lined_up(walk)
    return before[blocks.index(block)] + face


def number_at(walk: Walk, position: int, pair: int) -> int:
    """The number at a position among the faces of a walk, in one of its pairs."""
    blocks, before = _lined_up(walk)
    i = bisect_right(before, position) - 1
    return blocks[i].start + pair * blocks[i].faces + position - before[i]


def numbers_from(walk: Walk, first: int, pair: int) -> Iterator[int]:
    """The numbers of a walk in order, from the one at this position among its faces and in this pair."""
    blocks, before = _lined_up(walk)
    spans = [(block.start - passed, block.faces) for block, passed in zip(blocks, before)]
    pairs = [(pair + i * walk.pair_step) % walk.pairs for i in range(walk.pairs)]
    faces, step = walk.faces, walk.face_step
    # Once around the pairs with every start: each face meets each pair once. Going back a start, not forward, also
    # changes the face when there are only two pairs.
    for start in range(faces):
        position = (first - start * step) % faces
        for p in pairs:
            origin, size = spans[bisect_right(before, position) - 1]
            yield origin + p * size + position
            position = (position + step) % faces

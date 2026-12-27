"""Tears, stickers and mufflers."""

from __future__ import annotations

from typing import NamedTuple

from . import _tables as _t
from ._blocks import Block


class Mark(NamedTuple):
    """A tear, a sticker or a muffler. SPEC.md says where its picture goes."""

    name: str
    eyes: int
    """The position in `EYES`."""
    hair: bool
    """If it needs a head with only hair."""
    column: int
    follows: int
    """If it moves with the eyes: 0 is no, 1 with their gap, and 2 also with how wide they are."""
    row: int
    """The row it starts in, counted from the first below the eyes."""
    lowest: int
    """The last row it may start in."""
    highest: int
    """The first row it may start in."""
    sides: tuple[int, ...]
    """The choices of sides: 0 both, 1 left, 2 right."""
    picture: tuple[str, ...]
    """The rows, as they are on the left. A dot shows what is below, and A to C are its colours."""
    looks: tuple[tuple[int, int, int, int], ...]
    variants: tuple[tuple[int, ...], ...]
    """For each variant, the tracks that give the letters their colours."""

    @property
    def count(self) -> int:
        return len(self.looks) * len(self.variants) * len(self.sides)


class Chosen(NamedTuple):
    """A tear, a sticker or a muffler on one face."""

    mark: Mark
    look: tuple[int, int, int, int]
    tracks: tuple[int, ...]
    side: int


MARKS = tuple(Mark(*row) for row in _t.MARKS)


def count_marks(block: Block) -> int:
    """How many choices a block has. Some need a head with only hair."""
    if block.eyes < 4:
        return 0
    only_hair = block.accessory < 0 and block.head in (0, 2)
    return sum(mark.count for mark in MARKS if mark.eyes == block.eyes and (only_hair or not mark.hair))


def choose_mark(eyes: int, choice: int) -> Chosen:
    """One of those choices."""
    for mark in MARKS:
        if mark.eyes != eyes:
            continue
        if choice < mark.count:
            rest, look = divmod(choice, len(mark.looks))
            side, variant = divmod(rest, len(mark.variants))
            return Chosen(mark, mark.looks[look], mark.variants[variant], mark.sides[side])
        choice -= mark.count
    raise ValueError("no such mark")

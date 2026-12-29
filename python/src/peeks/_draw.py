"""From a number to 144 cells."""

from __future__ import annotations

from collections.abc import Callable, Iterable, Sequence
from functools import cache

from . import _tables as _t
from ._blocks import CAT_MOUTH, DYED_HAIR, NOTHING, TAPED_HAIR, Block
from ._marks import Chosen, choose_mark, count_marks

GRID = 12


def _joined(halves: Sequence[str]) -> tuple[str, ...]:
    """Every left half with every mirrored one that ends within a row of it in the middle."""
    return tuple(left + right[::-1] for left in halves for right in halves if abs(int(left[5]) - int(right[5])) < 2)


HAIRCUTS = _joined(_t.HALVES)
# Under a hat, around tape and with a dye. All are for Peeks with up to one star, every fifth for up to three, every 21st for more.
CUTS = tuple(_joined(_t.CUT_HALVES)[::step] for step in (1, 5, 21))
# The fringes under the edge of a hood.
_FRINGES = _joined(_t.FRINGE_HALVES)
# The haircuts with room below them for Boom, and for UwU or a cat mouth.
_FOR_BOOM = tuple(shape for shape in HAIRCUTS if max(shape[3:9]) < "7")
_FOR_CATS = tuple(shape for shape in HAIRCUTS if max(shape[1:11]) < "7")
_HAIRCUTS = (HAIRCUTS, HAIRCUTS, _FOR_BOOM, _FOR_CATS)
# The ones that leave room for any eyes above a muffler.
_FOR_MUFFLERS = tuple(shape for shape in HAIRCUTS if max(shape[1:11]) < "6" and max(shape) < "7")
# The heads that can wear glasses, with only hair, and with ears or a tuft. The last also wear nothing.
_HEADS = (tuple(shape for shape in HAIRCUTS if max(shape) < "7"), _t.EARED_HEADS)
# For each kind of tape, the cuts with hair below all of it.
_TAPED = tuple(
    tuple(
        tuple(
            shape
            for shape in cuts
            if all(int(shape[x]) > y + 1 for y, row in enumerate(picture) for x, letter in enumerate(row) if letter != ".")
        )
        for cuts in CUTS
    )
    for _, picture in _t.TAPES
)
# With only hair, ordinary eyes with a cat mouth have blocks of their own.
_CAT_LOOKS = tuple(tuple(look for look in looks if look[3] > 4) for looks in _t.LOOKS)
_FLAT_LOOKS = (*(tuple(look for look in looks if look[3] < 5) for looks in _t.LOOKS[:2]), *_t.LOOKS[2:])
# The looks that fit when stepping in, where two columns are outside the picture.
_NEAR_LOOKS = tuple(tuple(look for look in looks if look[1] > 0) for looks in _t.LOOKS)
# Only the eyes of a ninja show, so one of each wink is enough.
_NINJA_LOOKS = tuple(look for look in _t.LOOKS[1] if look[2:] == (0, 1))
# With a hood or as a ghost, no cheek of a cat mouth may be in the first or the last column.
_INSIDE_LOOKS = tuple(tuple(look for look in looks if look[1] or not look[2] or look[3] < 5) for looks in _t.LOOKS)
# The cells of each accessory, as an index and a colour.
_PICTURES = tuple(
    tuple(tuple((i, ord(letter) - 97 + 5) for i, letter in enumerate(picture) if letter != ".") for picture in pictures)
    for _, _, *pictures, _ in _t.ACCESSORIES
)


def draw(block: Block, pair: int, face: int) -> tuple[list[int], bytearray]:
    """Draws a Peek as 144 cells, row by row. The pair and the face are positions in the block.

    Each is an index into the colours: 0 hair, 1 face, 2 ink, 3 cheek, 4 tongue, and from 5 on the colours of the
    accessory or the dye, and then those of a tear, a sticker or a muffler.
    """
    pose, _, head, sort = block.parts
    accessory = block.accessory
    stepping = pose == 3
    few = (block.stars > 1) + (block.stars > 3)
    cells = bytearray(GRID * GRID)
    n = face

    def digit(count: int) -> int:
        nonlocal n
        n, taken = divmod(n, count)
        return taken

    side = digit(2) if pose == 1 else 0
    own: tuple[int, ...] = ()
    dye: list[int] = []
    # With a tear, a sticker or a muffler, that and its look are one digit.
    choices = count_marks(block)
    chosen: Chosen | None = None
    place, pair = block.first_pair + pair, block.pair_at(pair)
    over = _t.ACCESSORIES[accessory][1] if accessory >= 0 else 0
    if over > 3:
        if over == 4:
            # There is hair below everything on the edge of a hood, or a light tooth would run into the face.
            edge = _t.ACCESSORIES[accessory][2][4 * GRID : 5 * GRID]
            fringes = [shape for shape in _FRINGES if all(row > "5" or letter == "a" for row, letter in zip(shape, edge))]
            _body(cells, fringes[digit(len(fringes))])
        variants = _t.ACCESSORIES[accessory][4]
        own = variants[digit(len(variants))]
        looks = _INSIDE_LOOKS[sort]
        eyes, gap, cheeks, mouth = looks[digit(len(looks))]
        for i, colour in _PICTURES[accessory][0]:
            cells[i] = colour
        _face(cells, 2 + gap, 9 - gap, 7 if over == 4 else 5, eyes, cheeks, mouth)
    elif over:
        shapes: Sequence[str] = (_t.STEP_SHAPES if stepping else _HEADS)[head]
        _body(cells, shapes[digit(len(shapes))].replace("7", "6"))
        variants = _t.ACCESSORIES[accessory][4]
        own = variants[digit(len(variants))]
        for i, colour in _PICTURES[accessory][stepping]:
            cells[i] = colour
        cheeks, mouth = divmod(digit(9) + 1, 5)  # never neither
        if stepping:
            _lower_face(cells, 2, 7, 9, cheeks, mouth, over)
        else:
            _lower_face(cells, 2, 9, 10, cheeks, mouth, over)
        if over == 3 and digit(2):
            _mirror(cells)
    elif accessory >= 0:
        ninja = accessory == _t.NINJA
        _body(cells, CUTS[few][0 if ninja else digit(len(CUTS[few]))])
        variants = _t.ACCESSORIES[accessory][4]
        own = variants[digit(len(variants))]
        if choices:
            chosen = choose_mark(sort, digit(choices))
            look = chosen.look
        else:
            looks = _NINJA_LOOKS if ninja else (_NEAR_LOOKS if stepping else _t.LOOKS)[sort]
            look = looks[digit(len(looks))]
        eyes, gap, cheeks, mouth = look
        for i, colour in _PICTURES[accessory][0]:
            cells[i] = colour
        if ninja:
            _face(cells, 2 + gap, 9 - gap, 6, eyes, 0, 0)
        else:
            _face(cells, 2 + gap, 9 - gap, 7, eyes, cheeks, mouth)
        if chosen:
            _mark(cells, chosen, 7, len(own))
        if stepping:
            # two columns are outside the picture
            for i in range(0, len(cells), GRID):
                cells[i : i + GRID] = cells[i + 2 : i + GRID] + b"\0\0"
            cells[5 * GRID + 9] = 0
    elif stepping and accessory == NOTHING:
        shapes = _t.STEP_SHAPES[head]
        shape = shapes[digit(len(shapes))]
        choices = (4, 5) if sort else (0, 1, 2)
        eyes = choices[digit(len(choices))]
        mouth = (1, 3, 4)[digit(3)]
        cheeks, down = digit(2), digit(2)
        _body(cells, shape, down)
        _face(cells, 2, 7, 5 + down, eyes, cheeks, mouth)
    else:
        cat = accessory == CAT_MOUTH
        if accessory <= TAPED_HAIR:
            _, picture = _t.TAPES[TAPED_HAIR - accessory]
            shapes = _TAPED[TAPED_HAIR - accessory][few]
            mirrored, start = digit(2), digit(4)
            own = tuple(_t.TAPE_TRACKS[(start + i) % 4] for i in range(len({*"".join(picture)} - {"."})))
            top, least = _body(cells, shapes[digit(len(shapes))]), 0
            _letters(cells, picture, 0, 0, 0)
            if mirrored:
                _mirror(cells)
                top.reverse()
        elif accessory <= DYED_HAIR:
            way = DYED_HAIR - accessory
            pattern = digit(_t.DYED[way][1])
            shapes = CUTS[few]
            # A row higher, there is room for any eyes above a muffler.
            top, least = _body(cells, shapes[digit(len(shapes))], -1 if sort > 5 else 0), 0
            dyes = _t.DYED_PAIRS[place][1]
            dye = [_t.DYES[dyes[digit(len(dyes))]]]
            _put(cells, _dyed(way, pattern, top), 5)
        elif head:
            i = digit(len(_t.EARED_HEADS))
            down = digit(2 if choices else 3)
            top = _body(cells, _t.EARED_HEADS[i], down - 1)
            least = 0 if i < _t.FIRST_HIGH_HEAD else down + 4
        else:
            if choices:
                haircuts = _FOR_MUFFLERS if sort > 5 else CUTS[few]
            else:
                haircuts = _FOR_CATS if cat else _HAIRCUTS[sort]
            top, least = _body(cells, haircuts[digit(len(haircuts))]), 0
        if choices:
            chosen = choose_mark(sort, digit(choices))
            look = chosen.look
        else:
            looks = _t.LOOKS[sort] if head else (_CAT_LOOKS if cat else _FLAT_LOOKS)[sort]
            look = looks[digit(len(looks))]
        eyes, gap, cheeks, mouth = look
        a, b = 2 + gap, 9 - gap
        # The first row below the hair where the eyes fit. No lock may hang right next to them, but ears may, except next
        # to smiling ones and UwU, which are wider.
        inside = 2 if head != 1 or eyes in (6, 8) else 1
        y = max(least, *top[a - 1 : a + inside], *top[b + 1 - inside : b + 2]) + 1
        if chosen:  # they need all of the face below the hair
            y = max(max(top[1:11]) + 1, top[0], top[11])
        _face(cells, a, b, y, eyes, cheeks, mouth)
        if chosen:
            _mark(cells, chosen, y, len(own) + len(dye))

    if pose == 1:
        # rolled onto one side or the other
        upright = cells[:]
        for x in range(GRID):
            column = upright[x::GRID]
            row = (11 - x if side else x) * GRID
            cells[row : row + GRID] = column if side else column[::-1]
    elif pose == 2:
        cells.reverse()  # upside down
    elif stepping:
        if digit(2):
            cells[10 * GRID + 10 : 10 * GRID + 12] = b"\1\1"  # a hand
        if n:
            _mirror(cells)

    colours = list(_t.COLOURS[pair])
    tracks = [_t.TRACKS[track] for track in (*own, *(chosen.tracks if chosen else ()))]
    # one colour for everyone, or one per pair
    more = [each[0 if len(each) == 1 else pair] for each in tracks]
    colours += more[: len(own)] + dye + more[len(own) :]
    return colours, cells


def _body(cells: bytearray, shape: str, down: int = 0) -> list[int]:
    """Fills each column with face, from the row in the shape and some more down. Returns those rows."""
    top = [int(row) + down for row in shape]
    for x, row in enumerate(top):
        cells[row * GRID + x :: GRID] = b"\1" * (GRID - row)
    return top


def _dyed(way: int, pattern: int, top: list[int]) -> list[int]:
    """The cells that are dyed in one of the patterns of a way in `DYED`. The face starts at a row in each column."""
    if way == 0:  # a stripe
        if pattern < GRID:
            return list(range(pattern, top[pattern] * GRID, GRID))
        # two columns wide: straight, or slanted to one side or the other
        kind, left = divmod(pattern - GRID, 11)
        slant = (0, 1, -1)[kind]
        cells = ((x, y) for y in range(GRID) for x in (left + slant * (y // 2), left + slant * (y // 2) + 1))
        return [y * GRID + x for x, y in cells if 0 <= x < GRID and y < top[x]]
    if way == 1:  # a patch
        return [y * GRID + x for x in range(pattern, pattern + 3) for y in range(1 if x == pattern + 1 else 2, top[x])]
    if way == 2:  # half
        return [y * GRID + x for x in range(6 * pattern, 6 * pattern + 6) for y in range(top[x])]
    if way == 3:  # the tips
        return [y * GRID + x for x, end in enumerate(top) for y in range(end - (2 if end > 4 else 1), end)]
    hair = ((x, y) for x, end in enumerate(top) for y in range(end))
    return [y * GRID + x for x, y in hair if _DYE_PATTERNS[way - 4](pattern, x, y)]


# The rest of the ways: if a cell is dyed, for a pattern and its column and row.
_DYE_PATTERNS: tuple[Callable[[int, int, int], bool], ...] = (
    lambda p, x, y: ((11 - x if p % 2 else x) + y > 8) != p // 2,  # on a slant
    # roots with an uneven edge: the hair below them is dyed, or they are
    lambda p, x, y: y >= 2 + ((x + p) % 4 == 0),
    lambda p, x, y: y < 2 + ((x + p) % 4 == 0),
    lambda p, x, y: (x < 4 or x > 7) == p,  # the middle or the sides
    lambda p, x, y: (x // 2 + y // 2) % 2 == p,  # checks
    lambda p, x, y: _t.COW_SPOTS[p][y] >> (11 - x) & 1 == 1,
    lambda _, x, y: x < 2 or x > 9,  # front locks
    lambda p, x, y: y < 4 and (y in (0, 3)) <= x - (1, 2, 6, 7)[p] < 4 - (y in (0, 3)),  # a round spot
)


def _mark(cells: bytearray, chosen: Chosen, y: int, first: int) -> None:
    """Puts a tear, a sticker or a muffler on a face with its eyes at row y.

    `first` is how many colours there are before its own, after the five of every Peek.
    """
    mark, (eyes, gap, _, _), _, side = chosen
    left = mark.column + (gap if mark.follows else 0) + (mark.follows > 1 and eyes in (1, 2))
    top = max(min(y + (1 if eyes in (0, 2) else 2) + mark.row, mark.lowest), mark.highest)
    if mark.lowest == 0 and any(cells[row * GRID + x] == 5 for row in range(3) for x in range(7, GRID)):
        side = 1  # there is dye where it would be
    for right in (False, True) if side == 0 else (side == 2,):
        _letters(cells, mark.picture, left, top, first, right)


def _letters(cells: bytearray, rows: Sequence[str], left: int, top: int, first: int, mirrored: bool = False) -> None:
    """Puts rows of letters at a column and a row. `first` is how many colours there are before theirs."""
    for j, row in enumerate(rows):
        for i, letter in enumerate(row):
            if letter != ".":
                x = GRID - 1 - left - i if mirrored else left + i
                _put(cells, ((top + j) * GRID + x,), ord(letter) - ord("A") + 5 + first)


def _face(cells: bytearray, a: int, b: int, y: int, eyes: int, cheeks: int, mouth: int) -> None:
    """Eyes at columns a and b, and below them the cheeks and the mouth."""
    left, right = y * GRID + a, y * GRID + b
    ink: tuple[int, ...]
    if eyes == 0:
        ink = (left - 1, left, right, right + 1)
    elif eyes == 1:
        ink = (left, left + GRID, right, right + GRID)
    elif eyes == 2:
        ink = (left, right)
    elif eyes == 4:
        ink = (left, left + GRID, right + GRID, right + GRID + 1)
    elif eyes == 5:
        ink = (left + GRID - 1, left + GRID, right, right + GRID)
    elif eyes == 6:  # smiling
        ink = (left, left + GRID - 1, left + GRID + 1, right, right + GRID - 1, right + GRID + 1)
    elif eyes == 8:  # UwU
        ink = tuple(i for x in (left, right) for i in (x - 1, x + 1, x + 11, x + 12, x + 13))
    else:  # big, and Boom
        ink = tuple(i + down for i in (left - 1, left, right, right + 1) for down in (0, GRID))
    if eyes == 7:
        middle = (y + 2) * GRID
        below, last = middle + GRID, middle + 2 * GRID
        ink += (middle + 5, middle + 6, below + 4, below + 5, below + 6, below + 7, last + 4, last + 7)
    _put(cells, ink, 2)
    _lower_face(cells, a, b, y + (1 if eyes in (0, 2) else 2), cheeks, mouth)


def _put(cells: bytearray, where: Iterable[int], colour: int) -> None:
    """Colours these cells. What is below the last row is left out."""
    for i in where:
        if i < len(cells):
            cells[i] = colour


def _mirror(cells: bytearray) -> None:
    for i in range(0, len(cells), GRID):
        cells[i : i + GRID] = cells[i : i + GRID][::-1]


def _lower_face(cells: bytearray, a: int, b: int, y: int, cheeks: int, mouth: int, over: int = 0) -> None:
    """Cheeks outside columns a and b, and a mouth in the middle. A smile below something `over` the eyes is flatter."""
    cat = mouth > 4
    row = (y + cat) * GRID
    if cheeks:
        _put(cells, (row + a - 1 - cat, row + b + 1 + cat), 3)
    middle = row + (a + b - 1) // 2
    if cat:
        below = middle + GRID
        if mouth == 5:
            _put(cells, (middle - 1, middle + 1, middle + 3, below, below + 2), 2)
        else:
            _put(cells, (middle - 2, middle, middle + 1, middle + 3, below - 1, below + 2), 2)
            _put(cells, (below, below + 1), 4)
        return
    if mouth == 2:
        if over != 1:
            cells[middle - 1] = 2
        cells[middle + 2 - (GRID if over == 1 else 0)] = 2
        if not over:
            middle += GRID
    if mouth:
        cells[middle] = cells[middle + 1] = 2
    if mouth > 2:  # tongue out, or open
        cells[middle + GRID] = cells[middle + GRID + 1] = 4 if mouth == 3 else 2


def move(cells: bytearray, edge: str, offset: int) -> bytearray:
    """Puts the cells some rows or columns behind their edge."""
    dx, dy = {"bottom": (0, -1), "top": (0, 1), "left": (1, 0), "right": (-1, 0)}[edge]
    out = bytearray(len(cells))
    for i in range(len(cells)):
        y, x = divmod(i, GRID)
        x, y = x + dx * offset, y + dy * offset
        inside_x, inside_y = min(max(x, 0), 11), min(max(y, 0), 11)
        # Hair fills the frame. Further in than its place, the row at the edge goes on.
        if offset < 0 or (x, y) == (inside_x, inside_y):
            out[i] = cells[inside_y * GRID + inside_x]
    return out


def cells_at(size: int) -> list[int]:
    """The cell under each pixel. Samples at pixel centres, as an SVG renderer does, so faces stay symmetrical."""
    return [(2 * pixel + 1) * GRID // (2 * size) for pixel in range(size)]


def rectangles(cells: bytearray, colours: int) -> list[str]:
    """Covers the cells of each colour with rectangles: from each cell that is left go right, then down."""
    left = cells[:]
    out = [""] * colours
    i = 0
    while i < len(left):
        colour = left[i]
        y, x = divmod(i, GRID)
        rest = left[i : i + GRID - x]
        w = len(rest) - len(rest.lstrip(rest[:1]))
        if colour != 255:  # covered already
            run, row = rest[:w], i
            while left[row : row + w] == run:
                left[row : row + w] = b"\xff" * w
                row += GRID
            out[colour] += f"M{x} {y}h{w}v{(row - i) // GRID}h-{w}z"
        i += w
    return out

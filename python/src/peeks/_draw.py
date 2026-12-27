"""From a number to 144 cells."""

from __future__ import annotations

from collections.abc import Iterable, Sequence

from . import _tables as _t
from ._blocks import CAT_MOUTH, DYED_HAIR, MORE_HAIRCUTS, MORE_HAIRCUTS_CAT, NOTHING, TAPED_HAIR, Block
from ._marks import Chosen, choose_mark, count_marks

GRID = 12

# The haircuts with room below them for Boom, and for UwU or a cat mouth.
_FOR_BOOM = tuple(shape for shape in _t.HAIRCUTS if max(shape[3:9]) < "7")
_FOR_CATS = tuple(shape for shape in _t.HAIRCUTS if max(shape[1:11]) < "7")
_MORE_FOR_CATS = tuple(shape for shape in _t.MORE_HAIRCUTS if max(shape[1:11]) < "7")
# The ones that can be dyed, also with enough hair in every column.
_FOR_DYE = tuple(shape for shape in _FOR_CATS if min(shape) > "2")
_HAIRCUTS = (_t.HAIRCUTS, _t.HAIRCUTS, _FOR_BOOM, _FOR_CATS)
# Without an accessory, ordinary eyes with a cat mouth have a block of their own.
_CAT_LOOKS = tuple(look for look in _t.LOOKS[0] if look[3] > 4)
_FLAT_LOOKS = (tuple(look for look in _t.LOOKS[0] if look[3] < 5), *_t.LOOKS[1:])
# The looks that fit when stepping in, where two columns are outside the picture.
_NEAR_LOOKS = tuple(tuple(look for look in looks if look[1] > 0) for looks in _t.LOOKS)
# Only the eyes of a ninja show, so one of each wink is enough.
_NINJA_LOOKS = tuple(look for look in _t.LOOKS[1] if look[2:] == (0, 1))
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
    pair += block.first_pair
    over = _t.ACCESSORIES[accessory][1] if accessory >= 0 else 0
    if over:
        shapes: Sequence[str] = (_t.STEP_SHAPES if stepping else _t.HEAD_SHAPES)[head]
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
        _body(cells, _t.CUTS[0 if ninja else digit(len(_t.CUTS))])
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
        later = accessory in (MORE_HAIRCUTS, MORE_HAIRCUTS_CAT)
        cat = accessory in (CAT_MOUTH, MORE_HAIRCUTS_CAT)
        if accessory <= TAPED_HAIR:
            _, picture, shapes = _t.TAPES[TAPED_HAIR - accessory]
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
            shapes = _t.CUTS if choices else _FOR_DYE
            # A row higher, there is room for any eyes above a muffler.
            top, least = _body(cells, shapes[digit(len(shapes))], -1 if sort > 5 else 0), 0
            which = digit(4)
            dyed = _dyed(way, pattern, top)
            _put(cells, dyed, 5)
            dyes = _t.DYE_OF[pair]
            # White comes first, and would vanish into a white page at the edge.
            if dyes[0] == 0 and any(i % GRID in (0, 11) for i in dyed):
                which += 1
            dye = [_t.DYES[dyes[which]]]
        elif head:
            i = digit(len(_t.HEAD_SHAPES[1]))
            down = digit(2 if choices else 3)
            top = _body(cells, _t.HEAD_SHAPES[1][i], down - 1)
            least = 0 if i < _t.FIRST_HIGH_HEAD else down + 4
        else:
            if sort > 5:
                haircuts = _t.MUFFLER_HAIRCUTS
            elif later:
                haircuts = _MORE_FOR_CATS if cat else _t.MORE_HAIRCUTS
            else:
                haircuts = _FOR_DYE if choices else _FOR_CATS if cat else _HAIRCUTS[sort]
            top, least = _body(cells, haircuts[digit(len(haircuts))]), 0
        if choices:
            chosen = choose_mark(sort, digit(choices))
            look = chosen.look
        else:
            looks = _t.LOOKS[sort] if head else _CAT_LOOKS if cat else _FLAT_LOOKS[sort]
            look = looks[digit(len(looks))]
        eyes, gap, cheeks, mouth = look
        a, b = 2 + gap, 9 - gap
        # The first row below the hair where the eyes fit. Smiling ones and UwU are wider,
        # and some later haircuts have a lock that would hang right next to an eye.
        inside = 2 if later or accessory <= TAPED_HAIR or eyes in (6, 8) else 1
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
    return [y * GRID + x for x, end in enumerate(top) for y in range(end - (2 if end > 4 else 1), end)]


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

import { CAT_MOUTH, DYED_HAIR, MORE_HAIRCUTS, MORE_HAIRCUTS_CAT, blockOf } from './blocks.js';
import { PAIR_COLOURS, RULES, coloursOf, rulesOf } from './colours.js';
import { chooseMark, marksFor, type Marked } from './marks.js';
import { cut, looksOf, pictureOf, valueAt, type Look, type Picture } from './packed.js';
import { pairOf } from './pairs.js';
import {
  CUTS, DYED, DYES, DYE_OF, EARED_HEADS, FIRST_HIGH_HEAD, HAIRCUT_SHAPES, LOOKS, MORE_HAIRCUT_SHAPES, NINJA, OVER, PICTURES,
  PLAIN_HEADS, STEP_SHAPES, TAPES, TAPE_RULES, VARIANTS,
} from './tables.js';

export const GRID = 12;

export interface Drawing {
  /**
   * Six hexadecimal digits each: hair, face, ink, cheek, tongue, and from 5 on those of the accessory or the dye, and
   * then those of a tear, a sticker or a muffler.
   */
  readonly colours: readonly string[];
  /** The 144 cells, row by row. Each is an index into the colours. */
  readonly cells: Uint8Array;
}

/** The row where the face starts, for each column. */
type Shape = readonly number[];
const shape = (digits: string, down = 0): Shape => Array.from(digits, (row) => Number(row) + down);

/** The largest number of rows of hair between two columns. */
const deepest = (rows: Shape, from: number, to: number) => Math.max(...rows.slice(from, to));
/** Each haircut a row higher, as it is, and a row lower. Each only once, and only with room for a mouth. */
const haircutsOf = (packed: string, mirrored: boolean) =>
  Array.from(
    new Set(
      cut(packed, GRID)
        .flatMap((digits) => (mirrored ? [digits, Array.from(digits).reverse().join('')] : [digits]))
        .flatMap((digits) => [-1, 0, 1].map((down) => shape(digits, down).join(''))),
    ),
    (digits) => shape(digits),
  ).filter((rows) => deepest(rows, 1, 11) < 8);
const HAIRCUTS = /* @__PURE__ */ haircutsOf(HAIRCUT_SHAPES, false);
const LATER_HAIRCUTS = /* @__PURE__ */ haircutsOf(MORE_HAIRCUT_SHAPES, true);
const highBetween = (all: readonly Shape[], from: number, to: number) => all.filter((rows) => deepest(rows, from, to) < 7);
/** The heads that can wear glasses, without ears or tufts and with them. The last also wear nothing. */
const HEADS = /* @__PURE__ */ [HAIRCUT_SHAPES.slice(0, PLAIN_HEADS * GRID), EARED_HEADS].map((all) => cut(all, GRID));
const STEPPING_HEADS = /* @__PURE__ */ STEP_SHAPES.map((all) => cut(all, 10));
const HAT_SHAPES = /* @__PURE__ */ cut(CUTS, GRID);
/** The haircuts with room for Boom below them, and with room for a cat mouth. */
const BOOM_HAIRCUTS = /* @__PURE__ */ highBetween(HAIRCUTS, 3, 9);
const CAT_HAIRCUTS = /* @__PURE__ */ highBetween(HAIRCUTS, 1, 11);
const LATER_CAT_HAIRCUTS = /* @__PURE__ */ highBetween(LATER_HAIRCUTS, 1, 11);
/** The haircuts that can be dyed: also with enough hair in every column. */
const DYED_HAIRCUTS = /* @__PURE__ */ CAT_HAIRCUTS.filter((rows) => Math.min(...rows) > 2);
/** The ones of both that leave room for any eyes above a muffler. */
const MUFFLER_HAIRCUTS = /* @__PURE__ */ (() =>
  [...HAIRCUTS, ...LATER_HAIRCUTS].filter((rows) => deepest(rows, 1, 11) < 6 && Math.max(rows[0]!, rows[11]!) < 7))();
/** Tape on the left side of the head, and the haircuts with hair below all of it. */
const TAPED = /* @__PURE__ */ TAPES.split(' ').map((packed) => {
  const tape = pictureOf(packed);
  const haircuts = [...CAT_HAIRCUTS, ...LATER_CAT_HAIRCUTS].filter(
    (rows) => Math.max(rows[0]!, rows[11]!) < 8 && tape.every(([x, y]) => rows[x]! > y + 1),
  );
  return { tape, haircuts, count: Math.max(...tape.map(([, , c]) => c)) - 4 };
});
/** If a cell is dyed, for one of the patterns of each way in DYED. The face starts at the row `end` of the column. */
const DYE_PATTERNS: readonly ((pattern: number, x: number, y: number, end: number) => boolean)[] = [
  (pattern, x, y) => {
    if (pattern < GRID) return x === pattern;
    // two columns wide: straight, or slanted to one side or the other
    const slant = [0, 1, -1][Math.floor((pattern - GRID) / 11)]!;
    const left = ((pattern - GRID) % 11) + slant * (y >> 1);
    return x === left || x === left + 1;
  },
  (left, x, y) => x >= left && x < left + 3 && y > +(x !== left + 1),
  (right, x) => +(x > 5) === right,
  (_, x, y, end) => y >= end - (end > 4 ? 2 : 1),
];

const ALL_LOOKS = /* @__PURE__ */ LOOKS.map(looksOf);
/** The ones that fit when stepping in, where two columns are outside the picture. */
const NEAR_LOOKS = /* @__PURE__ */ ALL_LOOKS.map((list) => list.filter(([, gap]) => gap > 0));
const hasCatMouth = ([, , , mouth]: Look) => mouth > 4;
const CAT_LOOKS = /* @__PURE__ */ ALL_LOOKS[0]!.filter(hasCatMouth);
const PLAIN_LOOKS = /* @__PURE__ */ ALL_LOOKS[0]!.filter((look) => !hasCatMouth(look));
/** Only the eyes of a ninja show, so one of each wink is enough. */
const NINJA_LOOKS = /* @__PURE__ */ ALL_LOOKS[1]!.filter(([, , cheeks, mouth]) => !cheeks && mouth === 1);

/** For each accessory its picture, and the one for stepping in if that is another one. */
const WORN = /* @__PURE__ */ PICTURES.split(' ').map((both) => both.split('|').map(pictureOf));

// Eyes and mouths are written like PICTURES. The colour 2 is ink, and 4 is the tongue.
/** The left and the right eye. The middle column is where the eye is. */
const EYES = /* @__PURE__ */ [
  '22 .22', // flat
  '.2/.2 .2/.2', // tall
  '.2 .2', // dots
  '22/22 .22/.22', // big
  '.2/.2 /.22', // a wink
  '/22 .2/.2', // and on the other side
  '.2/2.2 .2/2.2', // smiling
  '22/22 .22/.22', // Boom
  '2.2/222 2.2/222', // UwU
].map((both) => both.split(' ').map(pictureOf));
/** Six columns, with the middle of the face between the third and the fourth. */
const MOUTHS = /* @__PURE__ */ [
  '',
  '..22', // small
  '.2..2/..22', // a smile
  '..22/..44', // tongue out
  '..22/..22', // open
  '.2.2.2/..2.2', // a cat
  '2.22.2/.2442', // a cat with its tongue out
  '..22/.2222/.2..2', // Boom
  '.2222', // a smile below glasses is flat
  '....2/..22', // and a crooked one starts a row higher
].map(pictureOf);

/** Draws a Peek as cells. */
export function draw(n: number): Drawing {
  const pair = pairOf(n);
  const own = PAIR_COLOURS[pair]!;
  const { pose, head, eyes: sort, accessory, start, faces } = blockOf(n);
  const stepping = pose === 3;
  const marked = sort > 3;
  const cells = new Uint8Array(GRID * GRID);

  n = (n - start) % faces;
  /** Takes the lowest digit off the number. */
  const next = (count: number) => {
    const digit = n % count;
    n = (n - digit) / count;
    return digit;
  };
  const pick = <T>(list: readonly T[]) => list[next(list.length)]!;

  const set = (x: number, y: number, c: number) => {
    cells[y * GRID + x] = c; // below the last row this does nothing
  };
  const body = (rows: Shape) =>
    rows.forEach((top, x) => {
      for (let y = top; y < GRID; y++) set(x, y, 1);
    });
  /** Puts a picture with its top left corner at a cell. */
  const put = (picture: Picture, left = 0, top = 0) => {
    for (const [x, y, c] of picture) set(left + x, top + y, c);
  };
  /** Moves the cells: `from` says which one comes to x and y. If there is none, that is hair. */
  const move = (from: (x: number, y: number) => number) => {
    const old = cells.slice();
    for (let y = 0, i = 0; y < GRID; y++) for (let x = 0; x < GRID; x++) cells[i++] = old[from(x, y)] ?? 0;
  };
  const mirror = () => move((x, y) => y * GRID + 11 - x);
  /** Cheeks outside columns a and b, and a mouth in the middle, below something `over` the eyes or not. */
  const lowerFace = (a: number, b: number, y: number, cheeks: number, mouth: number, over = 0) => {
    const cat = +(mouth === 5 || mouth === 6);
    if (cheeks) {
      set(a - 1 - cat, y + cat, 3);
      set(b + 1 + cat, y + cat, 3);
    }
    const crooked = +(mouth === 2 && over === 1);
    put(MOUTHS[mouth === 2 && over ? 8 + crooked : mouth]!, (a + b - 5) / 2, y + cat - crooked);
  };
  const face = (a: number, y: number, [eyes, , cheeks, mouth]: Look, b = GRID - 1 - a) => {
    const [left, right] = EYES[eyes]!;
    put(left!, a - 1, y);
    put(right!, b - 1, y);
    y += eyes === 0 || eyes === 2 ? 1 : 2;
    lowerFace(a, b, y, cheeks, eyes === 7 ? 7 : mouth);
    if (!mark) return;
    const { column, follows, row, lowest, highest, picture, side } = mark;
    const x = column + (follows ? a - 2 : 0) + +(follows > 1 && (eyes === 1 || eyes === 2));
    const first = (rules?.length ?? 0) + dye.length;
    // A drop on the hair goes to the other side if there is dye where it would be.
    const dyed = !lowest && cells.some((c, i) => c === 5 && i < 3 * GRID && i % GRID > 6);
    for (const right of side ? [side > 1 && !dyed] : [false, true]) {
      for (const [i, j, c] of picture) set(right ? GRID - 1 - x - i : x + i, Math.max(Math.min(y + row, lowest), highest) + j, c + first);
    }
  };
  /** The first row below the hair where the eyes fit. With something on the face, it is below all of the hair. */
  const below = (rows: Shape, a: number, eyes: number, wide = eyes === 6 || eyes === 8) => {
    if (mark) return Math.max(deepest(rows, 1, 11) + 1, rows[0]!, rows[11]!);
    const columns = wide ? [a - 1, a, a + 1] : [a - 1, a];
    return Math.max(...columns.flatMap((x) => [rows[x]!, rows[GRID - 1 - x]!])) + 1;
  };

  const side = pose === 1 ? next(2) : 0;
  const worn = WORN[accessory];
  const over = valueAt(OVER, accessory);
  const rules = RULES[accessory];
  let variant = 0;
  const variants = valueAt(VARIANTS, accessory);
  let dye: string[] = [];
  let mark: Marked | undefined;
  /** One of these looks, or one that goes with a tear, a sticker or a muffler. */
  const pickLook = (looks: readonly Look[]) => {
    if (!marked) return pick(looks);
    mark = chooseMark(sort, next(marksFor(sort, !worn && !(head % 2))));
    return mark.look;
  };
  if (worn && over) {
    body(shape(pick((stepping ? STEPPING_HEADS : HEADS)[head]!)).map((row) => Math.min(row, 6)));
    variant = next(variants);
    put(worn[+stepping]!);
    const mouth = next(9) + 1; // plus 5 with cheeks, and never neither
    lowerFace(2, stepping ? 7 : 9, stepping ? 9 : 10, +(mouth > 4), mouth % 5, over);
    if (over === 3 && next(2)) mirror();
  } else if (worn) {
    const ninja = accessory === NINJA;
    body(shape(ninja ? HAT_SHAPES[0]! : pick(HAT_SHAPES)));
    variant = next(variants);
    const look = pickLook(ninja ? NINJA_LOOKS : (stepping ? NEAR_LOOKS : ALL_LOOKS)[sort]!);
    if (rules![0]![0]![0] === '+') cells.fill(5, 0, 5 * GRID); // lighter hair around it
    put(worn[0]!);
    if (ninja) face(2 + look[1], 6, [look[0], 0, 0, 0]);
    else face(2 + look[1], 7, look);
    if (stepping) {
      move((x, y) => (x < 10 ? y * GRID + x + 2 : -1)); // two columns are outside the picture
      set(9, 5, 0);
    }
  } else if (stepping) {
    const digits = pick(STEPPING_HEADS[head]!);
    const eyes = pick(sort ? [4, 5] : [0, 1, 2]);
    const mouth = pick([1, 3, 4]);
    const cheeks = next(2);
    const down = next(2);
    body(shape(digits, down));
    face(2, 5 + down, [eyes, 0, cheeks, mouth], 7);
  } else if (head === 1) {
    const which = next(HEADS[1]!.length);
    const down = next(marked ? 2 : 3) - 1;
    const look = pickLook(ALL_LOOKS[sort]!);
    const rows = shape(HEADS[1]![which]!, down);
    const a = 2 + look[1];
    body(rows);
    face(a, Math.max(below(rows, a, look[0]), which < FIRST_HIGH_HEAD ? 0 : down + 6), look);
  } else if (head === 3) {
    const { tape, haircuts, count } = TAPED[DYED_HAIR - DYED.length - accessory]!;
    const mirrored = next(2);
    const first = next(4);
    dye = Array.from({ length: count }, (_, i) => coloursOf(rulesOf(TAPE_RULES), (first + i) % 4, own)[0]!);
    let rows = pick(haircuts);
    body(rows);
    put(tape);
    if (mirrored) {
      mirror();
      rows = Array.from(rows).reverse();
    }
    const look = pickLook(ALL_LOOKS[sort]!);
    const a = 2 + look[1];
    face(a, below(rows, a, look[0], true), look);
  } else {
    const later = accessory === MORE_HAIRCUTS || accessory === MORE_HAIRCUTS_CAT;
    const cat = accessory === CAT_MOUTH || accessory === MORE_HAIRCUTS_CAT;
    const way = DYED_HAIR - accessory;
    const patterns = DYED[way];
    const pattern = patterns ? next(patterns) : 0;
    const free = later ? (cat ? LATER_CAT_HAIRCUTS : LATER_HAIRCUTS) : cat || sort === 3 ? CAT_HAIRCUTS : sort === 2 ? BOOM_HAIRCUTS : HAIRCUTS;
    // Below dyed hair a row higher, there is room for any eyes above a muffler.
    const rows = marked && patterns ? shape(pick(HAT_SHAPES), sort > 5 ? -1 : 0) : pick(sort > 5 ? MUFFLER_HAIRCUTS : patterns || marked ? DYED_HAIRCUTS : free);
    const which = patterns ? next(4) : 0;
    const look = pickLook(cat ? CAT_LOOKS : patterns || sort ? ALL_LOOKS[sort]! : PLAIN_LOOKS);
    const a = 2 + look[1];
    body(rows);
    if (patterns) {
      let edge = false;
      rows.forEach((end, x) => {
        for (let y = 0; y < end; y++) {
          if (!DYE_PATTERNS[way]!(pattern, x, y, end)) continue;
          set(x, y, 5);
          edge ||= x % 11 === 0;
        }
      });
      // White comes first, and would vanish into a white page at the edge.
      const dyes = DYE_OF.split(' ')[pair]!;
      dye = [DYES.split(' ')[+dyes[which + +(edge && dyes[0] === '0')]!]!];
    }
    // Some of the later ones have a lock that would hang right next to an eye.
    face(a, below(rows, a, look[0], later || undefined), look);
  }

  if (pose === 1) {
    move((x, y) => x * GRID + 11 - y); // rolled onto one side or the other
    if (!side) cells.reverse();
  } else if (pose === 2) {
    cells.reverse(); // upside down
  } else if (stepping) {
    if (next(2)) put([[10, 10, 1], [11, 10, 1]]); // a hand
    if (n) mirror();
  }
  const others = [...(rules ? coloursOf(rules, variant, own) : []), ...dye];
  return { colours: [...own.colours, ...others, ...(mark ? coloursOf(mark.rules, mark.variant, own) : [])], cells };
}

/**
 * The picture as RGBA bytes, `size` pixels wide and high (12 by default, one per cell).
 * Multiples of 12 give equal squares. The result fits straight into `new ImageData(...)`.
 */
export function peekPixels(n: number, size?: number): Uint8ClampedArray<ArrayBuffer> {
  return pixelsOf(draw(n), size);
}

export function pixelsOf({ colours, cells }: Drawing, size: number = GRID): Uint8ClampedArray<ArrayBuffer> {
  checkSize(size);
  const rgb = colours.map((colour) => parseInt(colour, 16));
  const out = new Uint8ClampedArray(size * size * 4);
  // Sample at pixel centres, as an SVG renderer does, so faces stay symmetrical.
  const cell = new Uint8Array(size);
  for (let pixel = 0; pixel < size; pixel++) cell[pixel] = Math.floor(((2 * pixel + 1) * GRID) / (2 * size));
  let i = 0;
  for (let y = 0; y < size; y++) {
    const row = cell[y]! * GRID;
    for (let x = 0; x < size; x++) {
      const colour = rgb[cells[row + cell[x]!]!]!;
      out[i++] = colour >> 16;
      out[i++] = (colour >> 8) & 255;
      out[i++] = colour & 255;
      out[i++] = 255;
    }
  }
  return out;
}

export function checkSize(size: number): void {
  if (!Number.isInteger(size) || size < 1) throw new RangeError(`size must be a whole number of pixels, got ${size}`);
}

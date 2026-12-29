import { CAT_MOUTH, DYED_HAIR, blockOf } from './blocks.js';
import { DYED_PLACES, PAIR_COLOURS, RULES, coloursOf, rulesOf } from './colours.js';
import { chooseMark, marksFor, type Marked } from './marks.js';
import { cut, looksOf, pictureOf, valueAt, type Look, type Picture } from './packed.js';
import { pairOf } from './pairs.js';
import { starsOf } from './ranks.js';
import {
  COW_SPOTS, CUT_HALVES, DYED, EARED_HEADS, FIRST_HIGH_HEAD, FRINGE_HALVES, HALVES, LOOKS, NINJA, OVER, PICTURES, STEP_SHAPES,
  TAPES, TAPE_RULES, VARIANTS,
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
/** Every left half with every mirrored one that ends within a row of it in the middle. */
const joined = (packed: string) => {
  const halves = cut(packed, GRID / 2).map((digits) => shape(digits));
  return halves.flatMap((left) =>
    halves.filter((right) => Math.abs(left[5]! - right[5]!) < 2).map((right): Shape => [...left, ...Array.from(right).reverse()]),
  );
};
const HAIRCUTS = /* @__PURE__ */ joined(HALVES);
const highBetween = (from: number, to: number, below = 7) => HAIRCUTS.filter((rows) => deepest(rows, from, to) < below);
/** The heads that can wear glasses, with only hair, and with ears or a tuft. The last also wear nothing. */
const HEADS = /* @__PURE__ */ (() => [highBetween(0, GRID), cut(EARED_HEADS, GRID).map((digits) => shape(digits))])();
const STEPPING_HEADS = /* @__PURE__ */ STEP_SHAPES.map((all) => cut(all, 10).map((digits) => shape(digits)));
/** Under a hat, around tape and with a dye. All are for Peeks with up to one star, every fifth for up to three, every 21st for more. */
const CUTS = /* @__PURE__ */ (() => {
  const all = joined(CUT_HALVES);
  return [1, 5, 21].map((step) => all.filter((_, i) => i % step === 0));
})();
/** The fringes under the edge of a hood. */
const FRINGES = /* @__PURE__ */ joined(FRINGE_HALVES);
/** The haircuts with room for Boom below them, and with room for a cat mouth. */
const BOOM_HAIRCUTS = /* @__PURE__ */ highBetween(3, 9);
const CAT_HAIRCUTS = /* @__PURE__ */ highBetween(1, 11);
/** The ones that leave room for any eyes above a muffler. */
const MUFFLER_HAIRCUTS = /* @__PURE__ */ highBetween(1, 11, 6).filter((rows) => rows[0]! < 7 && rows[11]! < 7);
/** Tape on the left side of the head, and the cuts with hair below all of it. */
const TAPED = /* @__PURE__ */ TAPES.split(' ').map((packed) => {
  const tape = pictureOf(packed);
  const cuts = CUTS.map((list) => list.filter((rows) => tape.every(([x, y]) => rows[x]! > y + 1)));
  return { tape, cuts, count: Math.max(...tape.map(([, , c]) => c)) - 4 };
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
  (pattern, x, y) => +((pattern & 1 ? GRID - 1 - x : x) + y > 8) !== pattern >> 1,
  // roots with an uneven edge: the hair below them is dyed, or they are
  (pattern, x, y) => y > 1 + +((x + pattern) % 4 === 0),
  (pattern, x, y) => y < 2 + +((x + pattern) % 4 === 0),
  (sides, x) => +(x < 4 || x > 7) === sides,
  (pattern, x, y) => (((x >> 1) + (y >> 1)) & 1) === pattern,
  (pattern, x, y) => ((parseInt(COW_SPOTS[pattern]!.substr(y * 3, 3), 16) >> (GRID - 1 - x)) & 1) > 0,
  (_, x) => x < 2 || x > 9,
  (pattern, x, y) => {
    const left = [1, 2, 6, 7][pattern]!;
    const [i, side] = [x - left, y === 0 || y === 3];
    return y < 4 && i >= +side && i < 4 - +side;
  },
];

const ALL_LOOKS = /* @__PURE__ */ LOOKS.map(looksOf);
/** The ones that fit when stepping in, where two columns are outside the picture. */
const NEAR_LOOKS = /* @__PURE__ */ ALL_LOOKS.map((list) => list.filter(([, gap]) => gap > 0));
const hasCatMouth = ([, , , mouth]: Look) => mouth > 4;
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
  const own = PAIR_COLOURS[pairOf(n)]!;
  const { pose, head, eyes: sort, accessory, start, faces, firstPair } = blockOf(n);
  const stepping = pose === 3;
  const marked = sort > 3;
  const stars = starsOf(n);
  const few = +(stars > 1) + +(stars > 3);
  const cells = new Uint8Array(GRID * GRID);

  const place = firstPair + Math.floor((n - start) / faces);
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
  /**
   * The first row below the hair where the eyes fit. No lock may hang right next to them, but ears may. With something on
   * the face, it is below all of the hair.
   */
  const below = (rows: Shape, a: number, eyes: number) => {
    if (mark) return Math.max(deepest(rows, 1, 11) + 1, rows[0]!, rows[11]!);
    const columns = head !== 1 || eyes === 6 || eyes === 8 ? [a - 1, a, a + 1] : [a - 1, a];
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
  if (worn && over > 3) {
    const [picture] = worn;
    // There is hair below everything on the edge of a hood, or a light tooth would run into the face.
    const edge = picture!.filter(([, y, c]) => y === 4 && c > 5);
    if (over < 5) body(pick(FRINGES.filter((rows) => edge.every(([x]) => rows[x]! > 5))));
    variant = next(variants);
    // No cheek of a cat mouth may be in the first or the last column.
    const look = pick(ALL_LOOKS[sort]!.filter((look) => look[1] || !look[2] || !hasCatMouth(look)));
    put(picture!);
    face(2 + look[1], over < 5 ? 7 : 5, look);
  } else if (worn && over) {
    body(pick((stepping ? STEPPING_HEADS : HEADS)[head]!).map((row) => Math.min(row, 6)));
    variant = next(variants);
    put(worn[+stepping]!);
    const mouth = next(9) + 1; // plus 5 with cheeks, and never neither
    lowerFace(2, stepping ? 7 : 9, stepping ? 9 : 10, +(mouth > 4), mouth % 5, over);
    if (over === 3 && next(2)) mirror();
  } else if (worn) {
    const ninja = accessory === NINJA;
    body(ninja ? CUTS[0]![0]! : pick(CUTS[few]!));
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
    const rows = pick(STEPPING_HEADS[head]!);
    const eyes = pick(sort ? [4, 5] : [0, 1, 2]);
    const mouth = pick([1, 3, 4]);
    const cheeks = next(2);
    const down = next(2);
    body(rows.map((row) => row + down));
    face(2, 5 + down, [eyes, 0, cheeks, mouth], 7);
  } else if (head === 1) {
    const which = next(HEADS[1]!.length);
    const down = next(marked ? 2 : 3) - 1;
    const look = pickLook(ALL_LOOKS[sort]!);
    const rows = HEADS[1]![which]!.map((row) => row + down);
    const a = 2 + look[1];
    body(rows);
    face(a, Math.max(below(rows, a, look[0]), which < FIRST_HIGH_HEAD ? 0 : down + 6), look);
  } else if (head === 3) {
    const { tape, cuts, count } = TAPED[DYED_HAIR - DYED.length - accessory]!;
    const mirrored = next(2);
    const first = next(4);
    dye = Array.from({ length: count }, (_, i) => coloursOf(rulesOf(TAPE_RULES), (first + i) % 4, own)[0]!);
    let rows = pick(cuts[few]!);
    body(rows);
    put(tape);
    if (mirrored) {
      mirror();
      rows = Array.from(rows).reverse();
    }
    const look = pickLook(ALL_LOOKS[sort]!);
    const a = 2 + look[1];
    face(a, below(rows, a, look[0]), look);
  } else {
    const cat = accessory === CAT_MOUTH;
    const way = DYED_HAIR - accessory;
    const patterns = DYED[way];
    const pattern = patterns ? next(patterns) : 0;
    const free = cat || sort === 3 ? CAT_HAIRCUTS : sort === 2 ? BOOM_HAIRCUTS : HAIRCUTS;
    const muffled = sort > 5;
    let rows = pick(patterns || (marked && !muffled) ? CUTS[few]! : muffled ? MUFFLER_HAIRCUTS : free);
    // Below dyed hair a row higher, there is room for any eyes above a muffler.
    if (patterns && muffled) rows = rows.map((row) => row - 1);
    if (patterns) dye = [pick(DYED_PLACES[place]!.dyes)];
    const look = pickLook(patterns || sort > 1 ? ALL_LOOKS[sort]! : ALL_LOOKS[sort]!.filter((look) => hasCatMouth(look) === cat));
    const a = 2 + look[1];
    body(rows);
    if (patterns) {
      rows.forEach((end, x) => {
        for (let y = 0; y < end; y++) {
          if (DYE_PATTERNS[way]!(pattern, x, y, end)) set(x, y, 5);
        }
      });
    }
    face(a, below(rows, a, look[0]), look);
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

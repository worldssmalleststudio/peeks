import { CAT_MOUTH, DYED_HAIR, blockOf } from './blocks.js';
import { colourOf, pairOf } from './pairs.js';
import {
  ACCESSORIES, COLOURS, CUTS, DYED, DYES, DYE_OF, FIRST_HIGH_HEAD, HAIRCUT_SHAPES, HEAD_SHAPES, LOOKS, NINJA, STEP_SHAPES,
  TRACKS,
} from './tables.js';

export const GRID = 12;

export interface Drawing {
  /** Six hexadecimal digits each: hair, face, ink, cheek, tongue, and from 5 on those of the accessory or the dye. */
  readonly colours: readonly string[];
  /** The 144 cells, row by row. Each is an index into the colours. */
  readonly cells: Uint8Array;
}

/** The row where the face starts, for each column. */
type Shape = readonly number[];
const shape = (digits: string, down = 0): Shape => Array.from(digits, (row) => Number(row) + down);

const HAIRCUTS = /* @__PURE__ */ HAIRCUT_SHAPES.flatMap((packed) =>
  Array.from(packed.slice(GRID + 1), (down) => shape(packed.slice(0, GRID), Number(down))),
);
const highBetween = (from: number, to: number) => HAIRCUTS.filter((rows) => Math.max(...rows.slice(from, to)) < 7);
/** The haircuts with room for Boom below them, and with room for a cat mouth. */
const BOOM_HAIRCUTS = /* @__PURE__ */ highBetween(3, 9);
const CAT_HAIRCUTS = /* @__PURE__ */ highBetween(1, 11);
/** The haircuts that can be dyed: also with enough hair in every column. */
const DYED_HAIRCUTS = /* @__PURE__ */ CAT_HAIRCUTS.filter((rows) => Math.min(...rows) > 2);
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

type Look = readonly [eyes: number, gap: number, cheeks: number, mouth: number];
const ALL_LOOKS = /* @__PURE__ */ LOOKS.map((list) =>
  list.split(' ').map((look) => Array.from(look, Number) as unknown as Look),
);
/** The ones that fit when stepping in, where two columns are outside the picture. */
const NEAR_LOOKS = /* @__PURE__ */ ALL_LOOKS.map((list) => list.filter(([, gap]) => gap > 0));
const hasCatMouth = ([, , , mouth]: Look) => mouth > 4;
const CAT_LOOKS = /* @__PURE__ */ ALL_LOOKS[0]!.filter(hasCatMouth);
const PLAIN_LOOKS = /* @__PURE__ */ ALL_LOOKS[0]!.filter((look) => !hasCatMouth(look));
/** Only the eyes of a ninja show, so one of each wink is enough. */
const NINJA_LOOKS = /* @__PURE__ */ ALL_LOOKS[1]!.filter(([, , cheeks, mouth]) => !cheeks && mouth === 1);

/** Draws a Peek as cells. */
export function draw(n: number): Drawing {
  const pair = pairOf(n);
  const { pose, head, eyes: sort, accessory, start, faces } = blockOf(n);
  const stepping = pose === 3;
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
  /** Two cells side by side, starting at x. */
  const flat = (x: number, y: number, c = 2) => {
    set(x, y, c);
    set(x + 1, y, c);
  };
  const tall = (x: number, y: number) => {
    set(x, y, 2);
    set(x, y + 1, 2);
  };
  const body = (rows: Shape) =>
    rows.forEach((top, x) => {
      for (let y = top; y < GRID; y++) set(x, y, 1);
    });
  const put = (picture: string) => {
    for (let i = 0; i < cells.length; i++) if (picture[i] !== '.') cells[i] = picture.charCodeAt(i) - 97 + 5;
  };
  const mirror = () => {
    for (let row = 0; row < cells.length; row += GRID) cells.subarray(row, row + GRID).reverse();
  };
  /** Cheeks outside columns a and b, and a mouth in the middle. A smile below something `over` the eyes is flatter. */
  const lowerFace = (a: number, b: number, y: number, cheeks: number, mouth: number, over = 0) => {
    const cat = +(mouth > 4);
    y += cat;
    if (cheeks) {
      set(a - 1 - cat, y, 3);
      set(b + 1 + cat, y, 3);
    }
    const x = (a + b - 1) / 2;
    if (cat) {
      // a cat mouth, without and with its tongue out
      for (const i of mouth === 5 ? [-1, 1, 3] : [-2, 0, 1, 3]) set(x + i, y, 2);
      for (const i of mouth === 5 ? [0, 2] : [-1, 2]) set(x + i, y + 1, 2);
      if (mouth === 6) flat(x, y + 1, 4);
      return;
    }
    if (mouth === 2) {
      if (over !== 1) set(x - 1, y, 2);
      set(x + 2, over === 1 ? y - 1 : y, 2);
      if (!over) y++;
    }
    if (mouth) flat(x, y);
    if (mouth > 2) flat(x, y + 1, mouth === 3 ? 4 : 2); // tongue out, or open
  };
  const face = (a: number, y: number, [eyes, , cheeks, mouth]: Look, b = GRID - 1 - a) => {
    if (eyes === 0) {
      flat(a - 1, y);
      flat(b, y);
    } else if (eyes === 2) {
      set(a, y, 2);
      set(b, y, 2);
    } else if (eyes === 4) {
      tall(a, y);
      flat(b, y + 1);
    } else if (eyes === 5) {
      flat(a - 1, y + 1);
      tall(b, y);
    } else if (eyes === 6) {
      // smiling
      for (const x of [a, b]) {
        set(x, y, 2);
        set(x - 1, y + 1, 2);
        set(x + 1, y + 1, 2);
      }
    } else if (eyes === 8) {
      // UwU
      for (const x of [a, b]) {
        set(x - 1, y, 2);
        set(x + 1, y, 2);
        flat(x - 1, y + 1);
        set(x + 1, y + 1, 2);
      }
    } else {
      tall(a, y);
      tall(b, y);
      if (eyes !== 1) {
        // big, and Boom
        tall(a - 1, y);
        tall(b + 1, y);
      }
    }
    if (eyes === 7) {
      flat(5, y + 2);
      flat(4, y + 3);
      flat(6, y + 3);
      set(4, y + 4, 2);
      set(7, y + 4, 2);
    }
    lowerFace(a, b, y + (eyes === 0 || eyes === 2 ? 1 : 2), cheeks, mouth);
  };
  /** The first row below the hair where the eyes fit. */
  const below = (rows: Shape, a: number, eyes: number) => {
    const columns = eyes === 6 || eyes === 8 ? [a - 1, a, a + 1] : [a - 1, a];
    return Math.max(...columns.flatMap((x) => [rows[x]!, rows[GRID - 1 - x]!])) + 1;
  };

  const side = pose === 1 ? next(2) : 0;
  const worn = ACCESSORIES[accessory];
  let variant = 0;
  let dye: string[] = [];
  if (worn?.over) {
    body(shape(pick((stepping ? STEP_SHAPES : HEAD_SHAPES)[head]!)).map((row) => Math.min(row, 6)));
    variant = next(worn.variants.length);
    put(stepping ? worn.stepping! : worn.picture);
    const mouth = next(9) + 1; // plus 5 with cheeks, and never neither
    if (stepping) lowerFace(2, 7, 9, +(mouth > 4), mouth % 5, worn.over);
    else lowerFace(2, 9, 10, +(mouth > 4), mouth % 5, worn.over);
    if (worn.over === 3 && next(2)) mirror();
  } else if (worn) {
    const ninja = accessory === NINJA;
    body(shape(ninja ? CUTS[0]! : pick(CUTS)));
    variant = next(worn.variants.length);
    const look = pick(ninja ? NINJA_LOOKS : (stepping ? NEAR_LOOKS : ALL_LOOKS)[sort]!);
    put(worn.picture);
    if (ninja) face(2 + look[1], 6, [look[0], 0, 0, 0]);
    else face(2 + look[1], 7, look);
    if (stepping) {
      // two columns are outside the picture
      for (let row = 0; row < cells.length; row += GRID) {
        cells.copyWithin(row, row + 2, row + GRID);
        cells.fill(0, row + 10, row + GRID);
      }
      set(9, 5, 0);
    }
  } else if (stepping) {
    const digits = pick(STEP_SHAPES[head]!);
    const eyes = pick(sort ? [4, 5] : [0, 1, 2]);
    const mouth = pick([1, 3, 4]);
    const cheeks = next(2);
    const down = next(2);
    body(shape(digits, down));
    face(2, 5 + down, [eyes, 0, cheeks, mouth], 7);
  } else if (head === 1) {
    const which = next(HEAD_SHAPES[1]!.length);
    const down = next(3) - 1;
    const look = pick(ALL_LOOKS[sort]!);
    const rows = shape(HEAD_SHAPES[1]![which]!, down);
    const a = 2 + look[1];
    body(rows);
    face(a, Math.max(below(rows, a, look[0]), which < FIRST_HIGH_HEAD ? 0 : down + 6), look);
  } else {
    const cat = accessory === CAT_MOUTH;
    const way = DYED_HAIR - accessory;
    const dyed = DYED[way];
    const pattern = dyed ? next(dyed[1]) : 0;
    const rows = pick(dyed ? DYED_HAIRCUTS : cat || sort === 3 ? CAT_HAIRCUTS : sort === 2 ? BOOM_HAIRCUTS : HAIRCUTS);
    const which = dyed ? next(4) : 0;
    const look = pick(cat ? CAT_LOOKS : dyed || sort ? ALL_LOOKS[sort]! : PLAIN_LOOKS);
    const a = 2 + look[1];
    body(rows);
    if (dyed) {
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
    face(a, below(rows, a, look[0]), look);
  }

  if (pose === 1) {
    // rolled onto one side or the other
    cells.slice().forEach((c, i) => {
      const x = i % GRID;
      const y = (i - x) / GRID;
      if (side) set(y, 11 - x, c);
      else set(11 - y, x, c);
    });
  } else if (pose === 2) {
    cells.reverse(); // upside down
  } else if (stepping) {
    if (next(2)) flat(10, 10, 1); // a hand
    if (n) mirror();
  }
  const own = worn ? worn.variants[variant]!.map((track) => TRACKS[track]!) : [];
  return { colours: [...COLOURS, ...own, ...dye].map((packed) => colourOf(packed, pair)), cells };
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

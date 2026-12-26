import {
  ACCESSORIES, EYES, FACES, HEADS, KIND_ACCESSORIES, KIND_PARTS, KIND_SIZES, PAIR_COUNT, POSES, WEAR, type Part,
} from './tables.js';

/** The drawing scheme of these functions. Later ones will get new names. */
export const SCHEME = 'v1';

/** How many different Peeks there are. Valid numbers are 0 to PEEK_COUNT - 1. */
export const PEEK_COUNT: number = PAIR_COUNT * FACES;

/** Every face with the same parts and the same accessory. */
export interface Kind {
  pose: number;
  wear: number;
  head: number;
  eyes: number;
  /** Position in ACCESSORIES, or below 0. */
  accessory: number;
  /** The first face of this kind, and how many it has. */
  start: number;
  size: number;
}

/** What one character of a packed table stands for. */
export const valueAt = (packed: string, i: number) => packed.charCodeAt(i) - 48;

// A bundler drops what is marked PURE when an app does not use it.
export const KINDS: readonly Kind[] = /* @__PURE__ */ (() => {
  let start = 0;
  return KIND_SIZES.map((size, i) => {
    const [pose, wear, head, eyes] = KIND_PARTS.map((parts) => valueAt(parts, i)) as [number, number, number, number];
    start += size;
    return { pose, wear, head, eyes, accessory: valueAt(KIND_ACCESSORIES, i), start: start - size, size };
  });
})();

export function kindOf(n: number): Kind {
  checkNumber(n);
  const face = n % FACES;
  return KINDS.find((kind) => face < kind.start + kind.size)!;
}

export function checkNumber(n: number): void {
  if (!Number.isInteger(n) || n < 0 || n >= PEEK_COUNT) {
    throw new RangeError(`A Peek number is a whole number from 0 to ${PEEK_COUNT - 1}, got ${n}`);
  }
}

export interface Parts {
  /** One of `POSES`. */
  readonly pose: Part;
  /** One of `WEAR`. */
  readonly wear: Part;
  /** One of `HEADS`. */
  readonly head: Part;
  /** One of `EYES`. */
  readonly eyes: Part;
}

/** The four parts a Peek is made of. Colours do not matter. */
export function partsOf(n: number): Parts {
  const { pose, wear, head, eyes } = kindOf(n);
  return { pose: POSES[pose]!, wear: WEAR[wear]!, head: HEADS[head]!, eyes: EYES[eyes]! };
}

/** What a Peek wears, for example `'crown'`, or `null` for nothing. Colours do not matter. */
export function wears(n: number): string | null {
  return ACCESSORIES[kindOf(n).accessory]?.name ?? null;
}

/** The edge of the picture that a Peek comes in from. */
export type Edge = 'bottom' | 'top' | 'left' | 'right';

/** Which edge a Peek comes in from. Colours do not matter. */
export function peekEdge(n: number): Edge {
  const { pose, start, size } = kindOf(n);
  const digits = (n % FACES) - start;
  // The side is the lowest digit of a turned face, and the mirror the highest of one stepping in.
  if (pose === 1) return digits % 2 ? 'right' : 'left';
  if (pose === 3) return digits < size / 2 ? 'left' : 'right';
  return pose ? 'top' : 'bottom';
}

import {
  ACCESSORIES, BLOCK_ACCESSORIES, BLOCK_FACES, BLOCK_PARTS, BLOCK_RUNS, BLOCK_STARS, BLOCK_WEIGHTS, DYED, EYES,
  HEADS, PEEK_COUNT, POSES, WEAR, type Part,
} from './tables.js';

/** One drawing in a range of colour pairs. A number in it is `start + (pair - firstPair) * faces + face`. */
export interface Block {
  /** The release of designs that it came with. */
  set: number;
  pose: number;
  wear: number;
  head: number;
  eyes: number;
  /** Position in ACCESSORIES, NOTHING, CAT_MOUTH, or DYED_HAIR and below. */
  accessory: number;
  weight: number;
  stars: number;
  /** The first number of this block, and how many faces it has. */
  start: number;
  faces: number;
  /** The first colour pair, how many there are, and how many of those can be given by name. */
  firstPair: number;
  pairs: number;
  named: number;
}
// What the characters - . and , are in BLOCK_ACCESSORIES. The first way in DYED is DYED_HAIR, the next is one less.
export const NOTHING = -3;
export const CAT_MOUTH = -2;
export const DYED_HAIR = -4;

/** What one character of a packed table stands for. */
export const valueAt = (packed: string, i: number) => packed.charCodeAt(i) - 48;

// A bundler drops what is marked PURE when an app does not use it.
export const BLOCKS: readonly Block[] = /* @__PURE__ */ (() => {
  const blocks: Block[] = [];
  let start = 0;
  for (const [count, set, firstPair, pairs, named] of BLOCK_RUNS) {
    for (const end = blocks.length + count; blocks.length < end; ) {
      const i = blocks.length;
      const [pose, wear, head, eyes] = BLOCK_PARTS.map((all) => valueAt(all, i)) as [number, number, number, number];
      const [accessory, weight, stars] = [BLOCK_ACCESSORIES, BLOCK_WEIGHTS, BLOCK_STARS].map((all) =>
        valueAt(all, i),
      ) as [number, number, number];
      const faces = BLOCK_FACES[i]!;
      blocks.push({ set, pose, wear, head, eyes, accessory, weight, stars, start, faces, firstPair, pairs, named });
      start += faces * pairs;
    }
  }
  return blocks;
})();

/** If this is the number of a Peek. For what comes from outside, like a request. */
export function isPeekNumber(value: unknown): value is number {
  return Number.isInteger(value) && (value as number) >= 0 && (value as number) < PEEK_COUNT;
}

/** The block that a number belongs to. */
export function blockOf(n: number): Block {
  if (!isPeekNumber(n)) {
    throw new RangeError(`A Peek number is a whole number from 0 to ${PEEK_COUNT - 1}, got ${n}`);
  }
  let [low, high] = [0, BLOCKS.length - 1];
  while (low < high) {
    const middle = (low + high + 1) >> 1;
    if (BLOCKS[middle]!.start <= n) low = middle;
    else high = middle - 1;
  }
  return BLOCKS[low]!;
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
  const { pose, wear, head, eyes } = blockOf(n);
  return { pose: POSES[pose]!, wear: WEAR[wear]!, head: HEADS[head]!, eyes: EYES[eyes]! };
}

/** What a Peek wears, for example `'crown'`, or how its hair is dyed, or `null` for nothing. Colours do not matter. */
export function wears(n: number): string | null {
  const { accessory } = blockOf(n);
  return ACCESSORIES[accessory]?.name ?? DYED[DYED_HAIR - accessory]?.[0] ?? null;
}

/** The edge of the picture that a Peek comes in from. */
export type Edge = 'bottom' | 'top' | 'left' | 'right';

/** Which edge a Peek comes in from. Colours do not matter. */
export function peekEdge(n: number): Edge {
  const { pose, start, faces } = blockOf(n);
  const digits = (n - start) % faces;
  // The side is the lowest digit of a turned face, and the mirror the highest of one stepping in.
  if (pose === 1) return digits % 2 ? 'right' : 'left';
  if (pose === 3) return digits < faces / 2 ? 'left' : 'right';
  return pose ? 'top' : 'bottom';
}

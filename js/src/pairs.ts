import { checkNumber, valueAt } from './kinds.js';
import { COLOURS, FACES, LIGHT_PAIRS, PAIR_COUNT } from './tables.js';

export interface Pair {
  /** CSS colour of the hair, which is also the background. */
  readonly hair: string;
  /** CSS colour of the face. */
  readonly face: string;
  /** Dark faces are never given by name, only chosen. */
  readonly dark: boolean;
}

/** The colour one pair has in a line of COLOURS or TRACKS, as six hexadecimal digits. */
export function colourOf(packed: string, pair: number): string {
  const space = packed.indexOf(' ');
  const at = space < 0 ? 0 : valueAt(packed, space + 1 + pair) * 6;
  return packed.slice(at, at + 6);
}

/** Every colour pair a person can choose from. The position in this list is the pair's index. */
export const PAIRS: readonly Pair[] = /* @__PURE__ */ Array.from({ length: PAIR_COUNT }, (_, i) => ({
  hair: '#' + colourOf(COLOURS[0]!, i),
  face: '#' + colourOf(COLOURS[1]!, i),
  dark: i >= LIGHT_PAIRS,
}));

/** Which colour pair a Peek has, as an index into `PAIRS`. */
export function pairOf(n: number): number {
  checkNumber(n);
  return Math.floor(n / FACES);
}

/**
 * The same face, and so the same rank, in another colour pair. Store the number this returns. Somebody else can have
 * it already, so check that first if nobody may share.
 */
export function withPair(n: number, pair: number): number {
  checkNumber(n);
  if (!Number.isInteger(pair) || pair < 0 || pair >= PAIR_COUNT) {
    throw new RangeError(`A pair is a whole number from 0 to ${PAIR_COUNT - 1}, got ${pair}`);
  }
  return pair * FACES + (n % FACES);
}

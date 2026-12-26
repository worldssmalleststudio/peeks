import { BLOCKS, blockOf, valueAt, type Block } from './blocks.js';
import { COLOURS, PAIR_COUNT } from './tables.js';

/** Two colours a person can choose. */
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
export const PAIRS: readonly Pair[] = /* @__PURE__ */ Array.from({ length: PAIR_COUNT }, (_, i) => {
  const [hair, face, ink] = COLOURS.map((packed) => '#' + colourOf(packed, i)) as [string, string, string];
  return { hair, face, dark: ink === hair };
});

/** Which colour pair a Peek has, as an index into `PAIRS`. */
export function pairOf(n: number): number {
  const { start, faces, firstPair } = blockOf(n);
  return firstPair + Math.floor((n - start) / faces);
}

/** The blocks with the same drawing. New colours for an old drawing are a block of their own. */
const sameDrawing = (own: Block) =>
  BLOCKS.filter(
    (b) =>
      b.accessory === own.accessory &&
      b.pose === own.pose &&
      b.wear === own.wear &&
      b.head === own.head &&
      b.eyes === own.eyes,
  );

/** All the colour pairs this face comes in, as indexes into `PAIRS`. */
export function pairsOf(n: number): number[] {
  return sameDrawing(blockOf(n)).flatMap(({ firstPair, pairs }) => Array.from({ length: pairs }, (_, i) => firstPair + i));
}

/**
 * The same face, and so the same rank, in another colour pair: one of those that `pairsOf` gives. Store the number this
 * returns. Somebody else can have it already, so check that first if nobody may share.
 */
export function withPair(n: number, pair: number): number {
  const own = blockOf(n);
  const block = sameDrawing(own).find((b) => pair >= b.firstPair && pair < b.firstPair + b.pairs);
  if (!Number.isInteger(pair) || !block) throw new RangeError(`This face does not come in a pair ${pair}`);
  return block.start + (pair - block.firstPair) * block.faces + ((n - own.start) % own.faces);
}

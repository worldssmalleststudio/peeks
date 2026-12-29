import { BLOCKS, blockOf, type Block } from './blocks.js';
import { DYED_PLACES, PAIR_COLOURS } from './colours.js';

/** Two colours a person can choose. */
export interface Pair {
  /** CSS colour of the hair, which is also the background. */
  readonly hair: string;
  /** CSS colour of the face. */
  readonly face: string;
  /** Dark faces are never given by name, only chosen. */
  readonly dark: boolean;
}

/** Every colour pair a person can choose from. The position in this list is the pair's index. */
export const PAIRS: readonly Pair[] = /* @__PURE__ */ PAIR_COLOURS.map(({ colours: [hair, face], dark }) => ({
  hair: '#' + hair,
  face: '#' + face,
  dark,
}));

/** Dyed hair only comes in some pairs, so its blocks count the places in a list of those. */
const pairAt = ({ head, firstPair }: Block, i: number) => (head === 2 ? DYED_PLACES[firstPair + i]!.pair : firstPair + i);
const pairsIn = (block: Block) => Array.from({ length: block.pairs }, (_, i) => pairAt(block, i));

/** Which colour pair a Peek has, as an index into `PAIRS`. */
export function pairOf(n: number): number {
  const block = blockOf(n);
  return pairAt(block, Math.floor((n - block.start) / block.faces));
}

/**
 * The blocks with the same drawing. New colours for an old drawing are a block of their own. Dyed hair with one bright colour has
 * fewer dyes, and so fewer faces, than with others, and it stays among its own.
 */
const sameDrawing = (own: Block) =>
  BLOCKS.filter(
    (b) =>
      b.accessory === own.accessory &&
      b.pose === own.pose &&
      b.wear === own.wear &&
      b.head === own.head &&
      b.eyes === own.eyes &&
      b.faces === own.faces,
  );

/** All the colour pairs this face comes in, as indexes into `PAIRS`. */
export function pairsOf(n: number): number[] {
  return sameDrawing(blockOf(n)).flatMap(pairsIn);
}

/**
 * The same face, and so the same rank, in another colour pair: one of those that `pairsOf` gives. Store the number this
 * returns. Somebody else can have it already, so check that first if nobody may share.
 */
export function withPair(n: number, pair: number): number {
  const own = blockOf(n);
  for (const block of sameDrawing(own)) {
    const place = pairsIn(block).indexOf(pair);
    if (place >= 0) return block.start + place * block.faces + ((n - own.start) % own.faces);
  }
  throw new RangeError(`This face does not come in a pair ${pair}`);
}

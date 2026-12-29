import { BLOCKS, blockOf, type Block } from './blocks.js';
import { STARS, WALKS } from './tables.js';

const starsIn = ({ pose, wear, head, eyes }: Block) =>
  STARS[0]![pose]! + STARS[1]![wear]! + STARS[2]![head]! + STARS[3]![eyes]!;
/** 0, 1 and 2 stars are the first three ranks, 3 and 4 the next, and 5 or more the last. */
const rankOfStars = (stars: number) => (stars > 4 ? 4 : stars > 2 ? 3 : stars);

/** How many stars a Peek has. Colours do not matter. */
export function starsOf(n: number): number {
  return starsIn(blockOf(n));
}

/** Which rank a Peek has, as an index into `RANKS`. It follows from the stars. */
export function rankOf(n: number): number {
  return rankOfStars(starsOf(n));
}

/** A way over all Peeks of one set, kind and range of colours, in which every step changes the face and the hair. */
export interface Walk {
  set: number;
  /** All Peeks of a kind have the same rank. */
  rank: number;
  pairs: number;
  pairStep: number;
  faces: number;
  faceStep: number;
  /** The blocks it goes over, with their faces lined up. */
  blocks: readonly Block[];
}
export const ALL_WALKS: readonly Walk[] = /* @__PURE__ */ WALKS.map(
  ([set, kind, firstPair, pairs, pairStep, faceStep]) => {
    const blocks = BLOCKS.filter((b) => b.set === set && b.kind === kind && b.firstPair === firstPair && b.named === pairs);
    const rank = rankOfStars(starsIn(blocks[0]!));
    return { set, rank, pairs, pairStep, faces: blocks.reduce((sum, b) => sum + b.faces, 0), faceStep, blocks };
  },
);

/** The number at a position among the faces of a walk, in one of its pairs. */
export function numberAt({ blocks }: Walk, position: number, pair: number): number {
  for (const { start, faces } of blocks) {
    if (position < faces) return start + pair * faces + position;
    position -= faces;
  }
  throw new RangeError('No such face');
}

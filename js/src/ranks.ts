import { KINDS, kindOf, type Kind } from './kinds.js';
import { EYES, HEADS, POSES, RANKS, WEAR } from './tables.js';

const starsOfKind = ({ pose, wear, head, eyes }: Kind) =>
  POSES[pose]!.stars + WEAR[wear]!.stars + HEADS[head]!.stars + EYES[eyes]!.stars;

/** 0, 1 and 2 stars are the first three ranks, 3 and 4 the next, and 5 or more the last. */
const rankOfStars = (stars: number) => (stars > 4 ? 4 : stars > 2 ? 3 : stars);

/** How many stars a Peek has: those of its four parts together. Colours do not matter. */
export function starsOf(n: number): number {
  return starsOfKind(kindOf(n));
}

/** Which rank a Peek has, as an index into `RANKS`. It follows from the stars. */
export function rankOf(n: number): number {
  return rankOfStars(starsOf(n));
}

/** The kinds of each rank. */
export const RANK_KINDS = /* @__PURE__ */ RANKS.map((_, rank) =>
  KINDS.filter((kind) => rankOfStars(starsOfKind(kind)) === rank),
);

/** The face at a position among the faces of a rank. */
export function faceOfRank(rank: number, position: number): number {
  for (const { start, size } of RANK_KINDS[rank]!) {
    if (position < size) return start + position;
    position -= size;
  }
  throw new RangeError('No such face');
}

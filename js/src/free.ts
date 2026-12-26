import { kindOf } from './kinds.js';
import { pairOf } from './pairs.js';
import { RANK_KINDS, faceOfRank, rankOf } from './ranks.js';
import { FACES, FACE_STEPS, LIGHT_PAIRS, PAIR_STEP, RANKS } from './tables.js';

/**
 * The first free number, starting with `n` itself. After that it goes through all the light Peeks of the same rank, and
 * each one it tries has another face and another hair colour than the one before. Only when the whole rank is taken
 * does it move up to the next rank with room, and down when there is nothing left above. Never offers a dark pair,
 * except `n` itself. Gives `null` if all are taken.
 *
 * This is a suggestion, not a reservation. Two people signing up together can be offered the
 * same number, so put a unique column in your database and call this again if the insert fails.
 */
export async function nextFree(
  n: number,
  isTaken: (n: number) => boolean | Promise<boolean>,
): Promise<number | null> {
  const dark = pairOf(n) >= LIGHT_PAIRS;
  if (dark && !(await isTaken(n))) return n;
  const own = kindOf(n);
  const rank = rankOf(n);
  let first = (n % FACES) - own.start;
  for (const kind of RANK_KINDS[rank]!) if (kind.start < own.start) first += kind.size;
  // A dark one is no part of the walk, so what follows it is already the next step.
  if (dark) first += FACE_STEPS[rank]!;
  const pair = pairOf(n) + (dark ? PAIR_STEP : 0);

  const ranks = [...RANKS.keys()];
  for (const next of [...ranks.slice(rank), ...ranks.slice(0, rank).reverse()]) {
    const size = RANKS[next]!.room / LIGHT_PAIRS;
    // Once around the pairs with every start: each face meets each pair once.
    for (let round = 0; round < size; round++) {
      for (let i = 0; i < LIGHT_PAIRS; i++) {
        const face = faceOfRank(next, (first + (round + i) * FACE_STEPS[next]!) % size);
        const number = ((pair + i * PAIR_STEP) % LIGHT_PAIRS) * FACES + face;
        // Millions of these can be answered at once, so only wait when there is something to wait for.
        const taken = isTaken(number);
        if (!(typeof taken === 'boolean' ? taken : await taken)) return number;
      }
    }
  }
  return null;
}

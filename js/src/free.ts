import { blockOf } from './blocks.js';
import { ALL_WALKS, numberAt, rankOf } from './ranks.js';
import { checkSet } from './sets.js';
import { RANKS, DEFAULT_SET } from './tables.js';

/**
 * The first free number, starting with `n` itself. After that it goes through all the light Peeks of the same kind, for
 * example everything small to wear, and then through the rest of the rank. Each one it tries has another face and another
 * hair colour than the one before. Only when the whole rank is taken does it move up to the next rank with room, and down when there is nothing left above. Never offers a dark pair,
 * except `n` itself. Gives `null` if all are taken.
 *
 * `set` says which designs it may offer, as for `peekNumber`. If `n` itself is from a later set, that one counts.
 *
 * This is a suggestion, not a reservation. Two people signing up together can be offered the
 * same number, so put a unique column in your database and call this again if the insert fails.
 */
export async function nextFree(
  n: number,
  isTaken: (n: number) => boolean | Promise<boolean>,
  set: number = DEFAULT_SET,
): Promise<number | null> {
  for (const number of walk(n, set)) {
    // Millions of these can be answered at once, so only wait when there is something to wait for.
    const taken = isTaken(number);
    if (!(typeof taken === 'boolean' ? taken : await taken)) return number;
  }
  return null;
}

/**
 * The first `count` numbers that `nextFree` tries, in the same order, so that you can ask your database about all of them
 * at once. The first is `n` itself. Gives fewer only if there are no more.
 */
export function candidates(n: number, count: number, set: number = DEFAULT_SET): number[] {
  if (!Number.isInteger(count) || count < 0) throw new RangeError(`A count is a whole number from 0, got ${count}`);
  const found: number[] = [];
  const numbers = walk(n, set);
  while (found.length < count) {
    const { done, value } = numbers.next();
    if (done) break;
    found.push(value);
  }
  return found;
}

function* walk(n: number, set: number): Generator<number, undefined> {
  checkSet(set);
  const own = blockOf(n);
  const rank = rankOf(n);
  let first = (n - own.start) % own.faces;
  let pair = (n - own.start - first) / own.faces;
  const dark = pair >= own.named;
  if (dark) yield n;

  const home = ALL_WALKS.find(({ blocks }) => blocks.includes(own))!;
  for (const block of home.blocks) if (block.start < own.start) first += block.faces;
  if (dark) {
    // It is no part of the walk, so what follows it is already the next step.
    first += home.faceStep;
    pair += home.pairStep;
  }
  const newest = Math.max(set, own.set);
  const ranks = [...RANKS.keys()];
  const others = [...ranks.slice(rank), ...ranks.slice(0, rank).reverse()].flatMap((next) =>
    ALL_WALKS.filter((walk) => walk.rank === next && walk.set <= newest && walk !== home),
  );
  for (const walk of [home, ...others]) {
    const { faces, faceStep, pairs, pairStep } = walk;
    // Once around the pairs with every start: each face meets each pair once. Going back a start, not forward, also
    // changes the face when there are only two pairs.
    for (let round = 0; round < faces; round++) {
      for (let i = 0; i < pairs; i++) {
        yield numberAt(walk, (first + (faces - round + i) * faceStep) % faces, (pair + i * pairStep) % pairs);
      }
    }
  }
}

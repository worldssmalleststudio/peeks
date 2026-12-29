import { numberFor } from './blocks.js';
import { checkSet } from './sets.js';
import { CHANCES, DEFAULT_SET } from './tables.js';

/** Every bit of a 32-bit number changes about half of the others. This is the end of MurmurHash3. */
function mix(h: number): number {
  h = Math.imul(h ^ (h >>> 16), 0x85ebca6b);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  return (h ^ (h >>> 16)) >>> 0;
}

/**
 * Shuffles the numbers from 0 up to `size`, not including it, and says where `x` ends up. No two end up in the same
 * place. This is a small cipher (a Feistel network), run again until the result is in range.
 */
function shuffle(x: number, size: number, key: number): number {
  const bits = 32 - Math.clz32(size - 1);
  const low = bits >> 1;
  const lowMask = 2 ** low - 1;
  const highMask = 2 ** (bits - low) - 1;
  do {
    let a = x >>> low;
    let b = x & lowMask;
    for (let round = 1; round <= 4; round += 2) {
      a ^= mix(mix((key + round) | 0) ^ b) & highMask;
      b ^= mix(mix((key + round + 1) | 0) ^ a) & lowMask;
    }
    x = ((a << low) | b) >>> 0;
  } while (x >= size);
  return x;
}

/**
 * The Peek number for a user id that counts up: 0, 1, 2 and so on. Every 10,000 ids in a row, starting from a multiple of
 * 10,000, get each kind of Peek exactly as often as it should be. No two ids get the same Peek until all of one kind are
 * given out. After that, ids of that kind get one that an earlier id already has.
 *
 * `set` says which designs it may use, as for `peekNumber`. Only ids with the same set are kept apart.
 *
 * Only for ids that count up. For any other id use `peekNumber`.
 */
export function peekNumberFromId(id: number, set: number = DEFAULT_SET): number {
  if (!Number.isSafeInteger(id) || id < 0) throw new RangeError(`An id is a whole number from 0 up, got ${id}`);
  checkSet(set);
  const slot = id % 10_000;
  const block = (id - slot) / 10_000;
  // Every id of a kind has its own count, and so its own place in the shuffled kind.
  return numberFor(set, shuffle(slot, 10_000, Math.imul(block % 0x100000000, 8)), (room, kind, place) =>
    shuffle((block * CHANCES[set - 1]![kind]! + place) % room, room, -8 * (kind + 1)),
  );
}

import { numberFor } from './blocks.js';
import { checkSet } from './sets.js';
import { SALT, DEFAULT_SET } from './tables.js';

/**
 * Rolls numbers from a text. Each call gives one of 32 bits.
 * All arithmetic is on 32 bits: a byte-wise hash into four words, then the sfc32 generator.
 */
function roller(text: string): () => number {
  let a = 0xdeadbeef;
  let b = 0x41c6ce57;
  let c = 0x9e3779b9;
  let d = 0x85ebca6b;
  for (const byte of new TextEncoder().encode(text)) {
    a = Math.imul(a ^ byte, 0x9e3779b1);
    b = Math.imul(b ^ byte, 0x5f356495);
    c = Math.imul(c ^ byte, 0x38b34ae5);
    d = Math.imul(d ^ byte, 0xa1e38b93);
    a ^= b >>> 13;
    b ^= c >>> 11;
    c ^= d >>> 15;
    d ^= a >>> 12;
  }
  const next = () => {
    const t = (((a + b) | 0) + d) | 0;
    d = (d + 1) | 0;
    a = b ^ (b >>> 9);
    b = (c + (c << 3)) | 0;
    c = (c << 21) | (c >>> 11);
    c = (c + t) | 0;
    return t >>> 0;
  };
  for (let i = 0; i < 16; i++) next();
  return next;
}

/**
 * The Peek number for an email, user id or any other text.
 *
 * Spaces and line breaks at the ends are ignored, and so is the case of letters. Nothing else is changed.
 *
 * `set` says which designs it may use: those of that set and the ones before it. A text always gives the same number for
 * the same set.
 */
export function peekNumber(text: string, set: number = DEFAULT_SET): number {
  if (typeof text !== 'string') throw new TypeError('peekNumber needs a string');
  checkSet(set);
  const roll = roller(SALT + text.trim().toLowerCase());
  // 53 bits: exact in a double, and far more than there are Peeks.
  return numberFor(set, roll() % 10_000, (room) => ((roll() % 0x200000) * 0x100000000 + roll()) % room);
}

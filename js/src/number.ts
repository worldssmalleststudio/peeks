import { KINDS } from './kinds.js';
import { EYES, FACES, HEADS, LIGHT_PAIRS, POSES, SALT, WEAR, type Part } from './tables.js';

/**
 * Rolls numbers from a text. Each call gives one from 0 up to `count`, not including it.
 * All arithmetic is on 32 bits: a byte-wise hash into four words, then the sfc32 generator.
 */
function roller(text: string): (count: number) => number {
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
  return (count) => next() % count;
}

/**
 * The Peek number for an email, user id or any other text.
 *
 * Spaces and line breaks at the ends are ignored, and so is the case of letters. Nothing else is changed.
 */
export function peekNumber(text: string): number {
  if (typeof text !== 'string') throw new TypeError('peekNumber needs a string');
  const roll = roller(SALT + text.trim().toLowerCase());
  const choose = (list: readonly Part[]) => {
    let left = roll(1000);
    return list.findIndex(({ chance }) => (left -= chance) < 0);
  };
  const pose = choose(POSES);
  const wear = choose(WEAR);
  let head = choose(HEADS);
  let eyes = choose(EYES);
  if (wear === 1) head = 0; // small things need flat hair
  if (wear === 0 && (pose === 1 || pose === 2)) head = 1; // something has to show which way is up
  if (eyes === 2 && (head === 1 || pose === 3)) eyes = 0; // Boom needs flat hair and room
  if (wear === 2 && head === 1) eyes = 0; // only glasses go with ears, and they hide the eyes
  const kinds = KINDS.filter((k) => k.pose === pose && k.wear === wear && k.head === head && k.eyes === eyes);
  const { start, size } = kinds[roll(kinds.length)]!;
  // 53 bits: exact in a double, and far more than there are Peeks.
  const high = roll(0x200000);
  const i = (high * 0x100000000 + roll(0xffffffff)) % (size * LIGHT_PAIRS);
  return (i % LIGHT_PAIRS) * FACES + start + Math.floor(i / LIGHT_PAIRS);
}

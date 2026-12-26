import { PAIRS, PEEK_COUNT, RANKS, partsOf, peekPixels, rankOf, starsOf, wears } from '../dist/index.js';
import { peekFrame } from '../dist/motion.js';

export const EDGES = ['bottom', 'top', 'left', 'right'];

/** FNV-1a, 64-bit, over any list of whole numbers below 2^32. */
export function fnv(values) {
  let hi = 0xcbf29ce4;
  let lo = 0x84222325;
  for (let i = 0; i < values.length; i++) {
    lo = (lo ^ values[i]) >>> 0;
    const low = lo * 0x1b3;
    hi = (hi * 0x1b3 + Math.floor(low / 2 ** 32) + lo * 256) % 2 ** 32;
    lo = low >>> 0;
  }
  return hi.toString(16).padStart(8, '0') + lo.toString(16).padStart(8, '0');
}

/** The 144 colours of a Peek as 0xRRGGBB, or of one of its frames. */
export function colours(n, offset) {
  const rgba = offset === undefined ? peekPixels(n) : peekFrame(n, offset);
  const out = new Uint32Array(144);
  for (let i = 0; i < 144; i++) out[i] = (rgba[i * 4] << 16) | (rgba[i * 4 + 1] << 8) | rgba[i * 4 + 2];
  return out;
}

/** A picture people can read: 12 rows of letters, and what each letter means. */
export function picture(n, offset) {
  const key = {};
  const letters = new Map();
  const cells = [...colours(n, offset)].map((c) => {
    if (!letters.has(c)) {
      const letter = '.#abcdefghijklmn'[letters.size];
      letters.set(c, letter);
      key[letter] = c.toString(16).padStart(6, '0');
    }
    return letters.get(c);
  });
  return { key, rows: Array.from({ length: 12 }, (_, y) => cells.slice(y * 12, y * 12 + 12).join('')) };
}

/** Everything an app can read from a Peek besides its colours. */
export function describe(n) {
  const parts = Object.entries(partsOf(n)).map(([key, part]) => [key, part.name]);
  return { ...Object.fromEntries(parts), wears: wears(n), stars: starsOf(n), rank: RANKS[rankOf(n)].name };
}

/** Lets nextFree offer everything it has, and keeps the offers at some positions, which must go up. */
export async function walk(nextFree, number, at) {
  const seen = new Uint8Array(PEEK_COUNT);
  const offers = [];
  let tried = 0;
  let last;
  const wanted = [...at].sort((a, b) => a - b);
  const end = await nextFree(number, (n) => {
    if (seen[n]++) throw new Error(`${n} is offered twice`);
    if (wanted[offers.length] === tried) offers.push([tried, n]);
    tried++;
    last = n;
    return true;
  });
  if (end !== null) throw new Error('A taken Peek was given out');
  return { tried, last, offers };
}

/**
 * A picture is one face in one colour pair, so these cover everything: every face in the first pair, then every
 * pair with a spread of faces.
 */
export function sample() {
  const faces = PEEK_COUNT / PAIRS.length;
  const out = [];
  for (let face = 0; face < faces; face++) out.push(face);
  for (let pair = 0; pair < PAIRS.length; pair++) for (let face = pair; face < faces; face += 421) out.push(pair * faces + face);
  return out;
}

/** One digest over the digest of each list. */
function digestOf(lists) {
  return fnv(
    lists.flatMap((list) => {
      const digest = fnv(list);
      return [parseInt(digest.slice(0, 8), 16), parseInt(digest.slice(8), 16)];
    }),
  );
}

export const sampleDigest = () => digestOf(sample().map((n) => colours(n)));

/** These Peeks at every offset, and at some that are further away than there is to go. */
export function framesDigest(numbers) {
  const offsets = Array.from({ length: 29 }, (_, i) => i - 14);
  return digestOf(numbers.flatMap((n) => offsets.map((offset) => colours(n, offset))));
}

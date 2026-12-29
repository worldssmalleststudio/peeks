import { readFileSync } from 'node:fs';
import { PEEK_COUNT, RANKS, onFace, partsOf, peekPixels, rankOf, starsOf, wears } from '../dist/index.js';
import { peekFrame, peekMotion } from '../dist/motion.js';

export const EDGES = ['bottom', 'top', 'left', 'right'];

/** Where the numbers of each design are, see spec/SPEC.md. */
export const { blocks: BLOCKS, sets: SETS, kinds: KINDS, dyedPairs: DYED_PAIRS } = JSON.parse(readFileSync(new URL('../../spec/tables.json', import.meta.url), 'utf8'));

/** The colour pair at a position in the range of a block. Dyed hair counts the places in a list of its own. */
export const pairAt = ({ firstPair, dyed }, i) => (dyed === undefined ? firstPair + i : DYED_PAIRS[firstPair + i].pair);

/** How many Peeks of each kind a set can give out: every face in every light pair. */
export const roomsOf = (set) =>
  KINDS.map((_, kind) => BLOCKS.filter((b) => b.kind === kind && b.set <= set).reduce((sum, b) => sum + b.faces * b.named, 0));

/** The block of a number, and which face of that block it is. */
export function placeOf(n) {
  const block = BLOCKS.findLast((b) => b.start <= n);
  return { block, face: (n - block.start) % block.faces };
}

/** Every face of a set, in the first pair it comes in, but at most this many of a block. */
export function facesOf(set, most) {
  const out = [];
  for (const b of BLOCKS.filter((b) => b.set === set)) {
    // Odd, so that both sides of a turned face are among them.
    for (let i = 0; i < b.faces; i += Math.ceil(b.faces / most) | 1) out.push(b.start + i);
  }
  return out;
}

/** The full check looks at very many more Peeks. It takes minutes, see test.sh. */
export const FULL = Boolean(process.env.PEEKS_FULL);

/** Up to 300 faces of every block of a set, spread over all its faces and pairs, and others in each block. */
export function sample(set) {
  return BLOCKS.flatMap((b, at) =>
    Array.from({ length: b.set === set ? Math.min(b.faces, 300) : 0 }, (_, i) => {
      const face = ((i + at * 300) * 3001) % b.faces;
      return b.start + ((i + at) % b.pairs) * b.faces + face;
    }),
  );
}

/** For the full check: the faces of a set, and then every so many of its numbers, over all the pairs. */
export function bigSample(set, step) {
  const mine = BLOCKS.filter((b) => b.set === set);
  const last = mine.at(-1);
  const out = facesOf(set, 50_000);
  for (let n = mine[0].start; n < last.start + last.faces * last.pairs; n += step) out.push(n);
  return out;
}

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
  const mark = onFace(n);
  return { ...Object.fromEntries(parts), wears: wears(n), ...(mark && { onFace: mark }), stars: starsOf(n), rank: RANKS[rankOf(n)].name };
}

/** Lets nextFree offer as many as the limit, and keeps the offers at some positions. */
export async function walk(nextFree, number, set, at, limit) {
  const seen = new Uint8Array(Math.ceil(PEEK_COUNT / 8)); // one bit each
  const offers = [];
  let tried = 0;
  let last;
  const wanted = [...at].sort((a, b) => a - b);
  const end = await nextFree(number, (n) => {
    if ((seen[n >> 3] >> (n & 7)) & 1) throw new Error(`${n} is offered twice`);
    seen[n >> 3] |= 1 << (n & 7);
    if (wanted[offers.length] === tried) offers.push([tried, n]);
    tried++;
    last = n;
    return tried < limit;
  }, set);
  if (end !== null && tried < limit) throw new Error('A taken Peek was given out');
  return { last, offers };
}

/** One digest over the digest of each list. */
export function digestOf(lists) {
  return fnv(
    lists.flatMap((list) => {
      const digest = fnv(list);
      return [parseInt(digest.slice(0, 8), 16), parseInt(digest.slice(8), 16)];
    }),
  );
}

/** These Peeks at every offset, and at some that are further away than there is to go. */
export function framesDigest(numbers) {
  const offsets = Array.from({ length: 29 }, (_, i) => i - 14);
  return digestOf(numbers.flatMap((n) => offsets.map((offset) => colours(n, offset))));
}

/** What a Peek does when it looks every millisecond: the times at which its offset changes, and the new offsets. */
export function timeline(start) {
  const { matchMedia, requestAnimationFrame } = globalThis;
  let now = 0;
  let next;
  globalThis.matchMedia = () => ({ matches: false });
  globalThis.requestAnimationFrame = (frame) => (next = frame);
  performance.now = () => now;
  const seen = [];
  start(peekMotion(0, (_, offset) => seen.push([now, offset])));
  for (; next; now++) {
    const frame = next;
    next = undefined;
    frame(now);
  }
  delete performance.now; // the real one is on its prototype
  Object.assign(globalThis, { matchMedia, requestAnimationFrame });
  return seen;
}

/** Sliding in from some offsets, and a hop. */
export const timelines = () => ({
  slides: [12, 7, 1].map((from) => ({ from, changes: timeline((motion) => motion.slideIn(0, from)) })),
  hop: timeline((motion) => motion.hop()),
});

/** From black, 0, to white, 1. */
const brightness = (css) => {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(css.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
/** How far two colours are apart in brightness, as WCAG has it. */
export const contrast = (a, b) => {
  const [low, high] = [brightness(a), brightness(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
};

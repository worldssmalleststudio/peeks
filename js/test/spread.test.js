import assert from 'node:assert/strict';
import { test } from 'node:test';
import { EYES, HEADS, PAIRS, PEEK_COUNT, POSES, RANKS, WEAR, nextFree, pairOf, partsOf, peekNumber, peekNumberFromId, rankOf, wears } from '../dist/index.js';

const total = 200_000;
const faces = PEEK_COUNT / PAIRS.length;
const light = PAIRS.filter((p) => !p.dark).length;
const numbers = Array.from({ length: total }, (_, i) => peekNumber(`user${i}@example.com`));

/** Fails if the counts are further from the shares than chance explains. */
function fits(what, counts, shares) {
  const all = counts.reduce((a, b) => a + b, 0);
  const whole = shares.reduce((a, b) => a + b, 0);
  const chi = counts.reduce((sum, c, i) => sum + (c - (all * shares[i]) / whole) ** 2 / ((all * shares[i]) / whole), 0);
  // Distance from the chi-squared mean in standard deviations.
  const z = (chi - (counts.length - 1)) / Math.sqrt(2 * (counts.length - 1));
  assert.ok(z < 4, `${what}: z = ${z}, counts ${counts.slice(0, 10)}`);
}
function tally(size, values) {
  const counts = new Array(size).fill(0);
  for (const v of values) counts[v]++;
  return counts;
}

test('200,000 inputs get the ranks at the promised odds', () => {
  fits('ranks', tally(RANKS.length, numbers.map(rankOf)), RANKS.map((r) => r.chance));
});

test('200,000 inputs get each part at its own chance', () => {
  const parts = numbers.map(partsOf);
  const check = (what, list, mine) =>
    fits(what, tally(list.length, mine.map((part) => list.indexOf(part))), list.map((part) => part.chance));
  check('pose', POSES, parts.map((p) => p.pose));
  check('wear', WEAR, parts.map((p) => p.wear));
  // Head and eyes sometimes give way to the others, so look where they are free.
  const free = parts.filter((p) => p.pose === POSES[0] && p.wear === WEAR[0]);
  check('head', HEADS, free.map((p) => p.head));
  check('eyes', EYES, free.map((p) => p.eyes));
});

test('200,000 inputs spread evenly over colours, faces and things to wear', () => {
  fits('colour pairs', tally(light, numbers.map(pairOf)), new Array(light).fill(1)); // and no dark ones
  // The first kind is a run of faces from 0. It is the most common one.
  const plain = Array.from({ length: faces }, (_, f) => f).findIndex((f) => partsOf(f).eyes !== EYES[0]);
  const mine = numbers.map((n) => n % faces).filter((f) => f < plain);
  fits('plain faces', tally(plain, mine), new Array(plain).fill(1));
  const small = numbers.filter((n) => partsOf(n).wear === WEAR[1]).map(wears);
  const names = [...new Set(small)];
  fits('small things', tally(names.length, small.map((name) => names.indexOf(name))), new Array(names.length).fill(1));
});

test('200,000 sign-ups: nobody shares a Peek and nobody loses their rank', async () => {
  const taken = new Set();
  let moved = 0;
  for (const n of numbers) {
    const mine = await nextFree(n, (m) => taken.has(m));
    assert.ok(mine !== null && !taken.has(mine));
    assert.equal(rankOf(mine), rankOf(n));
    if (mine !== n) moved++;
    taken.add(mine);
  }
  assert.equal(taken.size, total);
  assert.ok(moved > 1000, 'the run must really have had clashes');
});

test('540,000 ids that count up: nobody shares a Peek, and every 10,000 get the exact ranks', () => {
  const seen = new Uint8Array(PEEK_COUNT);
  const pairs = new Array(light).fill(0);
  for (let block = 0; block < 54; block++) {
    const counts = new Array(RANKS.length).fill(0);
    for (let i = 0; i < 10_000; i++) {
      const n = peekNumberFromId(block * 10_000 + i);
      assert.ok(!seen[n]++, `id ${block * 10_000 + i} shares`);
      counts[rankOf(n)]++;
      pairs[pairOf(n)]++;
    }
    counts.forEach((count, rank) => assert.ok(Math.abs(count - RANKS[rank].chance * 10) < 1));
  }
  fits('colour pairs', pairs, new Array(light).fill(1));
});

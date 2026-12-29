// The Rust tests check the odds of parts and ranks, and that nobody shares.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { RANKS, pairOf, peekNumber, rankOf, wears } from '../dist/index.js';
import { DEFAULT_SET } from '../build/tables.js';
import { BLOCKS, SETS, placeOf } from './helpers.js';

const total = 100_000;
const light = BLOCKS[0].named;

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

/** For a set, 100,000 emails, with the block and the face of each. */
const emails = (set) => Array.from({ length: total }, (_, i) => peekNumber(`user${i}@example.com`, set));

test('each kind comes up as often as it should, in every set', () => {
  SETS.forEach((chances, i) => {
    const mine = emails(i + 1);
    fits(`kinds of set ${i + 1}`, tally(chances.length, mine.map((n) => placeOf(n).block.kind)), chances);
    // This adds up the chances of the tables that people can read.
    if (i + 1 === DEFAULT_SET) fits('ranks', tally(RANKS.length, mine.map(rankOf)), RANKS.map((r) => r.chance));
  });
});

test('every face and every light colour pair of a kind is equally likely', () => {
  const mine = emails(1);
  const places = mine.map(placeOf);
  // Dyed hair only comes in the pairs where it is strong. Nobody gets a dark one.
  const free = mine.filter((_, i) => places[i].block.dyed === undefined);
  assert.ok(mine.every((n) => pairOf(n) < light));
  fits('colour pairs', tally(light, free.map(pairOf)), new Array(light).fill(1));
  for (const kind of [0, 1, 2, 3, 4, 5]) {
    const blocks = BLOCKS.filter((b) => b.set === 1 && b.kind === kind);
    const own = places.filter(({ block }) => block.kind === kind);
    fits(`blocks of kind ${kind}`, tally(blocks.length, own.map(({ block }) => blocks.indexOf(block))), blocks.map((b) => b.faces));
  }
  const [plain] = BLOCKS;
  fits('plain faces', tally(plain.faces, places.filter(({ block }) => block === plain).map(({ face }) => face)), new Array(plain.faces).fill(1));
});

test('about 44 in 100 wear something, and ordinary names are no different', () => {
  const first = ['Mia', 'Omar', 'Yuki', 'Lena', 'Noah', 'Priya', 'Diego', 'Wei', 'Amara', 'Jonas'];
  const names = Array.from({ length: 20_000 }, (_, i) => `${first[i % 10]} ${String.fromCharCode(65 + (i % 26))}${'aeiou'[i % 5]}${(i * 7).toString(36).replace(/\d/g, 'n')}`);
  for (const texts of [names, names.map((name) => name.replace(' ', '.') + '@example.com')]) {
    const share = texts.filter((text) => wears(peekNumber(text))).length / texts.length;
    assert.ok(share > 0.43 && share < 0.46, String(share));
  }
});

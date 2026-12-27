// The Rust tests check the odds of parts and ranks, and that nobody shares.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { onFace, pairOf, peekNumber, rankOf } from '../dist/index.js';
import { DEFAULT_SET } from '../build/tables.js';
import { BLOCKS, SETS, placeOf } from './helpers.js';

const total = 100_000;
const light = BLOCKS[0].named;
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

test('100,000 inputs spread evenly over colours, faces and things to wear', () => {
  fits('colour pairs', tally(light, numbers.map(pairOf)), new Array(light).fill(1)); // and no dark or later ones
  // Look at the most common parts, and at those of the small things. Each has a block for every thing to wear.
  const places = numbers.map(placeOf);
  for (const parts of ['0,0,0,0', '0,1,0,0']) {
    const blocks = BLOCKS.filter((b) => b.set <= DEFAULT_SET && b.parts.join() === parts);
    const mine = places.filter(({ block }) => blocks.includes(block));
    fits(`blocks of ${parts}`, tally(blocks.length, mine.map(({ block }) => blocks.indexOf(block))), blocks.map((b) => b.weight));
    const [{ faces }] = blocks;
    const inFirst = mine.filter(({ block }) => block === blocks[0]).map(({ face }) => face);
    fits(`faces of ${parts}`, tally(faces, inFirst), new Array(faces).fill(1));
  }
});

test('ranks, tears and stickers of each set come up as often as they should', () => {
  SETS.forEach(({ ranks, EYES }, i) => {
    const mine = Array.from({ length: total }, (_, id) => peekNumber(`user${id}@example.com`, i + 1));
    fits(`ranks of set ${i + 1}`, tally(ranks.length, mine.map(rankOf)), ranks.map((r) => r.chance));
    // They give way to glasses and to every pose but the first, so there are a few less than the chances of the eyes say.
    const most = EYES.slice(4).reduce((sum, { chance }) => sum + chance, 0) / 1000;
    const found = mine.filter((n) => onFace(n)).length / total;
    assert.ok(found <= most && found >= most * 0.85, `${found} in set ${i + 1}`);
  });
});

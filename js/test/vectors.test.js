import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { NEWEST_SET, PEEK_COUNT, nextFree, peekEdge, peekNumber, peekNumberFromId, peekPixels, peekSvg } from '../dist/index.js';
import * as motion from '../dist/motion.js';
import { BLOCKS, EDGES, FULL, describe, facesOf, fnv, framesDigest, picture, walk, timelines } from './helpers.js';

const vectors = JSON.parse(readFileSync(new URL('../../spec/vectors.json', import.meta.url), 'utf8'));

const inEverySet = (get) => Array.from({ length: NEWEST_SET }, (_, i) => get(i + 1));

test('count', () => assert.equal(vectors.count, PEEK_COUNT));

for (const { note, input, repeat = 1, numbers } of vectors.inputs) {
  test(`input: ${note}`, () => assert.deepEqual(inEverySet((set) => peekNumber(input.repeat(repeat), set)), numbers));
}

test('ids that count up', () => {
  for (const [id, ...numbers] of vectors.ids) assert.deepEqual(inEverySet((set) => peekNumberFromId(id, set)), numbers, `id ${id}`);
});

test('one picture of every block, with its parts, stars and rank', () => {
  for (const { number, key, rows, svg, ...about } of vectors.pictures) {
    assert.deepEqual(describe(number), about);
    assert.deepEqual(picture(number), { key, rows });
    assert.equal(peekSvg(number), svg);
  }
});

test('SVG size and title', () => {
  for (const c of vectors.svg) assert.equal(peekSvg(c.number, c), c.svg);
});

test('scaled pixels', () => {
  for (const { number, size, digest } of vectors.scaled) assert.equal(fnv(peekPixels(number, size)), digest);
});

// The full check goes to the very last one in set 1. Otherwise the first case goes past the end of its rank.
test('order of free numbers', async () => {
  for (const [i, { number, set, limit, ...expected }] of vectors.next.entries()) {
    const at = expected.offers.map(([i]) => i);
    if (FULL) assert.deepEqual(await walk(nextFree, number, set, at, limit), expected);
    else {
      const first = i ? 100_000 : 2_000_000;
      const { offers } = await walk(nextFree, number, set, at, first);
      assert.deepEqual(offers, expected.offers.filter(([i]) => i < first));
    }
  }
});

test('edges, frames and timing', () => {
  const { timing, slides, hop, edges, frames, digest } = vectors.motion;
  assert.deepEqual({ slides, hop }, timelines());
  for (const [name, value] of Object.entries(timing)) assert.equal(motion[name], value, name);
  assert.equal(fnv(facesOf(1).map((n) => EDGES.indexOf(peekEdge(n)))), edges);
  for (const { number, edge, offset, key, rows } of frames) {
    assert.equal(peekEdge(number), edge);
    assert.deepEqual(picture(number, offset), { key, rows });
  }
  assert.equal(framesDigest(vectors.pictures.filter((_, i) => BLOCKS[i].set === 1).map((p) => p.number)), digest);
});

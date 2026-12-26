import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { PAIRS, PEEK_COUNT, SCHEME, nextFree, peekNumber, peekNumberFromId, peekPixels, peekSvg } from '../dist/index.js';
import { describe, fnv, picture, sampleDigest, walk } from './helpers.js';

const vectors = JSON.parse(readFileSync(new URL('../../spec/vectors.json', import.meta.url), 'utf8'));

test('scheme and count', () => {
  assert.equal(vectors.scheme, SCHEME);
  assert.equal(vectors.count, PEEK_COUNT);
});

for (const { note, input, repeat = 1, number } of vectors.inputs) {
  test(`input: ${note}`, () => assert.equal(peekNumber(input.repeat(repeat)), number));
}

test('ids that count up', () => {
  for (const [id, number] of vectors.ids) assert.equal(peekNumberFromId(id), number, `id ${id}`);
});

test('one picture of every kind, with its parts, stars and rank', () => {
  for (const { number, key, rows, svg, ...about } of vectors.pictures) {
    assert.deepEqual(describe(number), about);
    assert.deepEqual(picture(number), { key, rows });
    assert.equal(peekSvg(number), svg);
  }
});

test('a digest of every face matches the other languages', () => assert.equal(sampleDigest(), vectors.sample));

test('SVG size and title', () => {
  for (const c of vectors.svg) assert.equal(peekSvg(c.number, c), c.svg);
});

test('scaled pixels', () => {
  for (const { number, size, digest } of vectors.scaled) assert.equal(fnv(peekPixels(number, size)), digest);
});

test('order of free numbers, to the very last one', async () => {
  for (const { number, ...expected } of vectors.next) {
    assert.deepEqual(await walk(nextFree, number, expected.offers.map(([i]) => i)), expected);
  }
});

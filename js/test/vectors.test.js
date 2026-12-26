import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { PAIRS, PEEK_COUNT, SCHEME, peekNumber, peekPixels, peekSvg } from '../dist/index.js';
import { describe, fnv, picture, sampleDigest } from './helpers.js';

const vectors = JSON.parse(readFileSync(new URL('../../spec/vectors.json', import.meta.url), 'utf8'));

test('scheme and count', () => {
  assert.equal(vectors.scheme, SCHEME);
  assert.equal(vectors.count, PEEK_COUNT);
});

for (const { note, input, repeat = 1, number } of vectors.inputs) {
  test(`input: ${note}`, () => assert.equal(peekNumber(input.repeat(repeat)), number));
}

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

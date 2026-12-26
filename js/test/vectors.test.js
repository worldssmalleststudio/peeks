import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { PEEK_COUNT, SCHEME, peekNumber } from '../dist/index.js';

const vectors = JSON.parse(readFileSync(new URL('../../spec/vectors.json', import.meta.url), 'utf8'));

test('scheme and count', () => {
  assert.equal(vectors.scheme, SCHEME);
  assert.equal(vectors.count, PEEK_COUNT);
});

for (const { note, input, repeat = 1, number } of vectors.inputs) {
  test(`input: ${note}`, () => assert.equal(peekNumber(input.repeat(repeat)), number));
}

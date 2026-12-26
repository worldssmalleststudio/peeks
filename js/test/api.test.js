import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PAIRS, PEEK_COUNT, peekDataUrl, peekNumber, peekPixels, peekSvg, withPair } from '../dist/index.js';

test('numbers outside the range are refused', () => {
  for (const n of [-1, PEEK_COUNT, 1.5, NaN, '5']) assert.throws(() => peekSvg(n), RangeError);
  assert.throws(() => withPair(0, PAIRS.length), RangeError);
  assert.throws(() => peekPixels(0, 0), RangeError);
  assert.throws(() => peekNumber(undefined), TypeError);
  assert.throws(() => peekNumber(42), TypeError);
});

test('half an emoji is read as U+FFFD', () => {
  assert.equal(peekNumber('a\ud83d'), peekNumber('a\ufffd'));
});

test('data URL holds the SVG and is safe in CSS', () => {
  const options = { size: 48, title: `it's (me) \ud83d` };
  const url = peekDataUrl(5, options);
  assert.match(url, /^data:image\/svg\+xml,[\w.~!*%-]+$/);
  assert.equal(decodeURIComponent(url.slice(url.indexOf(',') + 1)), peekSvg(5, options));
});

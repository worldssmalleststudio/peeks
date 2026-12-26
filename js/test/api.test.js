import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { PAIRS, PEEK_COUNT, peekDataUrl, peekNumber, peekPixels, peekSvg, withPair } from '../dist/index.js';
import { Peek } from '../dist/react.js';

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

test('React component renders on a server, hidden unless titled', () => {
  const render = (props) => renderToStaticMarkup(createElement(Peek, props));
  const paths = (markup) => [...markup.matchAll(/fill="(.*?)" d="(.*?)"/g)].map((m) => m.slice(1));
  const plain = render({ name: 'mia@example.com' });
  assert.deepEqual(paths(plain), paths(peekSvg(peekNumber('mia@example.com'))));
  assert.match(plain, /aria-hidden="true"/);
  assert.equal(render({ number: peekNumber('mia@example.com') }), plain);
  const titled = render({ name: 'mia@example.com', title: 'Mia', size: 64, className: 'round' });
  assert.match(titled, /<svg[^>]*width="64"[^>]*role="img"[^>]*class="round"[^>]*><title>Mia<\/title>/);
  assert.doesNotMatch(titled, /aria-hidden/);
});

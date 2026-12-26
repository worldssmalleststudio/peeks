import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { PAIRS, PEEK_COUNT, RANKS, pairOf, nextFree, peekDataUrl, peekNumber, peekNumberFromId, peekPixels, peekSvg, rankOf, withPair } from '../dist/index.js';
import { Peek } from '../dist/react.js';

test('numbers outside the range are refused', () => {
  for (const n of [-1, PEEK_COUNT, 1.5, NaN, '5']) assert.throws(() => peekSvg(n), RangeError);
  assert.throws(() => withPair(0, PAIRS.length), RangeError);
  assert.throws(() => peekPixels(0, 0), RangeError);
  assert.throws(() => peekNumber(undefined), TypeError);
  assert.throws(() => peekNumber(42), TypeError);
  for (const id of [-1, 0.5, 2 ** 53, '7', undefined]) assert.throws(() => peekNumberFromId(id), RangeError);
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

test('nextFree stays in the rank and always changes the face and the hair, then moves up', async () => {
  const own = peekNumber('mia@example.com');
  const faces = PEEK_COUNT / PAIRS.length;
  assert.equal(await nextFree(own, () => false), own);
  assert.notEqual(await nextFree(own, async (n) => n === own), own);
  const ranks = Uint8Array.from({ length: faces }, (_, face) => rankOf(face));
  for (const rank of RANKS.keys()) {
    const n = ranks.indexOf(rank);
    let before;
    let tried = 0;
    await nextFree(n, (m) => {
      assert.equal(ranks[m % faces], rank);
      if (before !== undefined) {
        assert.notEqual(m % faces, before % faces);
        assert.notEqual(PAIRS[pairOf(m)].hair, PAIRS[pairOf(before)].hair);
      }
      before = m;
      return ++tried < 10_000;
    });
    // A full rank moves up. When everything above is full too, it takes what is nearest below.
    const next = async (full) => rankOf(await nextFree(n, (m) => full.includes(ranks[m % faces])));
    assert.equal(await next([rank]), rank < 4 ? rank + 1 : 3);
    if (rank > 2) assert.equal(await next([0, 1, 2, 3, 4].slice(rank)), rank - 1);
  }
  // A dark pair somebody chose is fine if it is free, but it is never offered.
  const dark = withPair(own, PAIRS.length - 1);
  assert.equal(await nextFree(dark, () => false), dark);
  for (let pair = PAIRS.findIndex((p) => p.dark); pair < PAIRS.length; pair++) {
    const taken = withPair(own, pair);
    const next = await nextFree(taken, (n) => n === taken);
    assert.equal(PAIRS[pairOf(next)].dark, false);
    assert.notEqual(next % faces, own % faces);
    assert.notEqual(PAIRS[pairOf(next)].hair, PAIRS[pair].hair);
  }
  await assert.rejects(nextFree(-1, () => false), RangeError);
});

test('React component renders on a server, hidden unless titled', () => {
  const render = (props) => renderToStaticMarkup(createElement(Peek, props));
  const paths = (markup) => [...markup.matchAll(/fill="(.*?)" d="(.*?)"/g)].map((m) => m.slice(1));
  const plain = render({ name: 'mia@example.com' });
  assert.deepEqual(paths(plain), paths(peekSvg(peekNumber('mia@example.com'))));
  assert.match(plain, /aria-hidden="true"/);
  assert.equal(render({ number: peekNumber('mia@example.com') }), plain);
  // One that moves is finished on the server, for people without scripts.
  assert.deepEqual(paths(render({ name: 'mia@example.com', motion: true })), paths(plain));
  const titled = render({ name: 'mia@example.com', title: 'Mia', size: 64, className: 'round' });
  assert.match(titled, /<svg[^>]*width="64"[^>]*role="img"[^>]*class="round"[^>]*><title>Mia<\/title>/);
  assert.doesNotMatch(titled, /aria-hidden/);
});

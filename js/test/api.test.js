import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup, renderToString } from 'react-dom/server';
import { NEWEST_SET, PAIRS, PEEK_COUNT, RANKS, candidates, isPeekNumber, nextFree, pairOf, pairsOf, peekDataUrl, peekNumber, peekNumberFromId, peekPixels, peekSvg, rankOf, setFor, withPair } from '../dist/index.js';
import { Peek } from '../dist/react.js';
import { FULL, BLOCKS, DYED_PAIRS, KINDS, pairAt, placeOf } from './helpers.js';

test('numbers outside the range are refused', () => {
  for (const n of [-1, PEEK_COUNT, 1.5, NaN, Infinity, '5', [5], null, undefined]) {
    assert.throws(() => peekSvg(n), RangeError);
    assert.equal(isPeekNumber(n), false);
  }
  for (const n of [0, PEEK_COUNT - 1]) assert.equal(isPeekNumber(n), true);
  assert.throws(() => withPair(0, PAIRS.length), RangeError);
  assert.throws(() => withPair(0, 0.5), RangeError);
  assert.throws(() => peekPixels(0, 0), RangeError);
  assert.throws(() => peekNumber(undefined), TypeError);
  assert.throws(() => peekNumber(42), TypeError);
  for (const id of [-1, 0.5, 2 ** 53, '7', undefined]) assert.throws(() => peekNumberFromId(id), RangeError);
});

test('sets that do not exist are refused', async () => {
  for (const set of [0, NEWEST_SET + 1, 1.5, '1', null]) {
    assert.throws(() => peekNumber('mia', set), RangeError);
    assert.throws(() => peekNumberFromId(7, set), RangeError);
    await assert.rejects(nextFree(7, () => false, set), RangeError);
    assert.throws(() => candidates(7, 1, set), RangeError);
  }
});

test('setFor gives the set an app had when somebody joined', () => {
  const upgrades = ['2027-03-01', new Date('2028-01-01T12:00:00Z')];
  assert.equal(setFor('2026-12-31', []), 1);
  assert.equal(setFor('2027-02-28T23:59:59Z', upgrades), 1);
  assert.equal(setFor('2027-03-01', upgrades), 2);
  assert.equal(setFor(Date.parse('2028-01-01T12:00:00Z'), upgrades), 3);
  assert.throws(() => setFor('yesterday', upgrades), RangeError);
});

test('every number is a Peek: there are no holes', () => {
  let end = 0;
  for (const block of BLOCKS) {
    const { start, faces, pairs, firstPair, named, dyed } = block;
    assert.equal(start, end);
    assert.ok(faces > 0 && named > 0 && named <= pairs && firstPair + pairs <= (dyed === undefined ? PAIRS : DYED_PAIRS).length);
    end += faces * pairs;
    assert.deepEqual([pairOf(start), pairOf(end - 1)], [pairAt(block, 0), pairAt(block, pairs - 1)]);
    const all = pairsOf(start);
    assert.ok(new Set(all).size === all.length && all.includes(pairAt(block, 0)));
    for (const pair of all) assert.equal(pairOf(withPair(start, pair)), pair);
    assert.equal(peekPixels(end - 1).length, 576);
  }
  assert.equal(end, PEEK_COUNT);
  assert.ok(end <= 2 ** 31, 'it fits in a 32-bit column of a database');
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
  assert.equal(await nextFree(own, () => false), own);
  assert.notEqual(await nextFree(own, async (n) => n === own), own);
  const face = (n) => JSON.stringify([placeOf(n).block.start, placeOf(n).face]);
  for (const kind of KINDS.keys()) {
    const n = BLOCKS.find((b) => b.kind === kind).start;
    let before;
    let tried = 0;
    await nextFree(n, (m) => {
      assert.equal(placeOf(m).block.kind, kind);
      if (before !== undefined) {
        assert.notEqual(face(m), face(before));
        assert.notEqual(PAIRS[pairOf(m)].hair, PAIRS[pairOf(before)].hair);
      }
      before = m;
      return ++tried < 300;
    });
  }
  // A full rank moves up. When everything above is full too, it takes what is nearest below. The full check of the Rust tests tries them all.
  for (const [rank, next] of FULL ? [[0, 1], [4, 3]] : [[0, 1]]) {
    const { start, faces, pairs } = BLOCKS.findLast((b) => b.stars === (rank ? 5 : 0));
    assert.equal(rankOf(await nextFree(start + faces * pairs - 1, (m) => rankOf(m) === rank)), next);
  }
  // A dark pair somebody chose is fine if it is free, but it is never offered.
  const dark = withPair(own, pairsOf(own).findLast((i) => PAIRS[i].dark));
  assert.equal(await nextFree(dark, () => false), dark);
  for (const pair of pairsOf(own).filter((i) => PAIRS[i].dark)) {
    const taken = withPair(own, pair);
    const next = await nextFree(taken, (n) => n === taken);
    assert.equal(PAIRS[pairOf(next)].dark, false);
    assert.notEqual(face(next), face(own));
    assert.notEqual(PAIRS[pairOf(next)].hair, PAIRS[pair].hair);
  }
  await assert.rejects(nextFree(-1, () => false), RangeError);
});

test('candidates are the ones that nextFree tries, in the same order', async () => {
  const dark = withPair(7, pairsOf(7).findLast((i) => PAIRS[i].dark));
  for (const [n, set] of [[7], [7, 1], [PEEK_COUNT - 1], [dark]]) {
    const tried = [];
    await nextFree(n, (m) => tried.push(m) < 500, set);
    assert.equal(tried[0], n);
    assert.deepEqual(candidates(n, 500, set), tried);
  }
  assert.deepEqual(candidates(7, 0), []);
  for (const count of [-1, 1.5, undefined]) assert.throws(() => candidates(7, count), RangeError);
});

test('React component renders on a server, hidden unless titled', () => {
  const render = (props) => renderToStaticMarkup(createElement(Peek, props));
  const paths = (markup) => [...markup.matchAll(/fill="(.*?)" d="(.*?)"/g)].map((m) => m.slice(1));
  const plain = render({ name: 'mia@example.com' });
  assert.deepEqual(paths(plain), paths(peekSvg(peekNumber('mia@example.com'))));
  assert.match(plain, /width="48" height="48"[^>]*aria-hidden="true"/);
  assert.equal(render({ number: peekNumber('mia@example.com') }), plain);
  // One that moves is finished on the server, for people without scripts.
  assert.deepEqual(paths(render({ name: 'mia@example.com', motion: true })), paths(plain));
  // Without Suspense, which would hold the first one back for 300 ms in a browser.
  assert.doesNotMatch(renderToString(createElement(Peek, { name: 'mia@example.com', motion: true })), /<!--/);
  // What is about motion does not end up in the page.
  for (const motion of [undefined, true, 'hop']) assert.equal(render({ name: 'mia@example.com', motion, hop: true }), plain);
  const titled = render({ name: 'mia@example.com', title: 'Mia', size: 64, className: 'round' });
  assert.match(titled, /<svg[^>]*width="64"[^>]*role="img"[^>]*class="round"[^>]*><title>Mia<\/title>/);
  assert.doesNotMatch(titled, /aria-hidden/);
});

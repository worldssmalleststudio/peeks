import assert from 'node:assert/strict';
import { test } from 'node:test';
import { peekNumber, peekNumberFromId } from '../dist/index.js';
import { BLOCKS } from '../dist/blocks.js';
import { CHANCES } from '../dist/tables.js';
import { colours, digestOf, fnv, sample } from './helpers.js';

// What must stay as it is for each released set. The Rust and Python tests have the same values. If one of these fails,
// people would get another face than the one they have: change the code back, not the value. A new set adds a line.
const RELEASED = [
  { layout: 'e541761ec3c24d2a', step: 1009, pictures: 'd246e100ea8359ab', numbers: '8ac68c537b3d54b6' },
  { layout: 'ef63fc1c46603182', step: 5003, pictures: '3d51e9dbdfdf8742', numbers: '9b4a4aafbd70bba0' },
];

RELEASED.forEach(({ layout, step, pictures, numbers }, i) => {
  const set = i + 1;
  test(`the chances and blocks of set ${set} never change`, () => {
    const blocks = BLOCKS.filter((b) => b.set === set).map((b) => [
      b.pose, b.wear, b.head, b.eyes, b.weight, b.stars, b.start, b.faces, b.firstPair, b.pairs, b.named,
    ]);
    assert.equal(fnv([...CHANCES[i], ...blocks].flat()), layout);
  });

  test(`the pictures of set ${set} never change`, () => {
    assert.equal(digestOf(sample(set, step).map((n) => colours(n))), pictures);
  });

  test(`names and ids get the same Peek from set ${set} forever`, () => {
    const all = Array.from({ length: 10_000 }, (_, id) => [peekNumber(`user${id}@example.com`, set), peekNumberFromId(id, set)]);
    assert.equal(fnv(all.flat()), numbers);
  });
});

test('without a set it is set 2, until a new major version', () => {
  for (let id = 0; id < 10_000; id++) {
    assert.equal(peekNumber(`user${id}`), peekNumber(`user${id}`, 2));
    assert.equal(peekNumberFromId(id), peekNumberFromId(id, 2));
  }
});

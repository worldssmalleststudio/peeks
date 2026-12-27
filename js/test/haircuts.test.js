// The haircuts that came with set 3: the hair never hides a face, and each of them is really a new one.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { draw } from '../build/draw.js';
import { BLOCKS } from './helpers.js';

const plain = BLOCKS.filter(({ parts: [pose, wear, head, eyes], dyed }) => !pose && !wear && !head && eyes < 2 && dyed === undefined);
const later = plain.filter((b) => b.moreHaircuts);
/** The colour of every cell of every face, with the pair left out. */
const facesOf = (block) => Array.from({ length: block.faces }, (_, face) => draw(block.start + face).cells);
/** The row where the face starts, for each column. */
const shapeOf = (cells) => Array.from({ length: 12 }, (_, x) => cells.findIndex((c, i) => i % 12 === x && c) / 12 | 0).join('');

test('there is no hair on or right next to the eyes, the cheeks and the mouth', () => {
  for (const block of later) {
    for (const cells of facesOf(block)) {
      assert.ok(cells.filter((c) => c === 2).length > 1);
      cells.forEach((c, i) => {
        if (c < 2) return;
        const beside = [i - 12, i % 12 ? i - 1 : i, i % 12 < 11 ? i + 1 : i];
        // The rows of a face are below the hair, so what is above each cell is not hair either.
        if (beside.some((at) => cells[at] === 0)) assert.fail(`${shapeOf(cells)} in the block at ${block.start}`);
      });
    }
  }
});

test('there are 64, each with its mirror picture, and none of them was there before', () => {
  const shapes = (blocks) => new Set(blocks.flatMap(facesOf).map(shapeOf));
  const [before, now] = [shapes(plain.filter((b) => b.set === 1)), shapes(later)];
  assert.equal(before.size, 123);
  assert.equal(now.size, 64);
  for (const shape of now) {
    assert.ok(!before.has(shape), shape);
    assert.ok(now.has([...shape].reverse().join('')), shape);
  }
});

test('no two faces are the same picture', () => {
  const all = plain.filter((b) => b.pairs > 2).flatMap(facesOf).map((cells) => cells.join(''));
  assert.equal(new Set(all).size, all.length);
});

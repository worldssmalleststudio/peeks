// Haircuts: the hair never hides a face, and no two of them are the same.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { draw } from '../build/draw.js';
import { BLOCKS } from './helpers.js';

const { haircuts, cuts } = JSON.parse(readFileSync(new URL('../../spec/tables.json', import.meta.url), 'utf8'));
const plain = BLOCKS.filter(({ parts: [pose, wear, head, eyes], dyed }) => !pose && !wear && !head && eyes < 2 && dyed === undefined);
/** The colour of every cell of every face, with the pair left out. */
const facesOf = (block) => Array.from({ length: block.faces }, (_, face) => draw(block.start + face).cells);
/** The row where the face starts, for each column. */
const shapeOf = (cells) => Array.from({ length: 12 }, (_, x) => cells.findIndex((c, i) => i % 12 === x && c) / 12 | 0).join('');

test('there is no hair on or right next to the eyes, the cheeks and the mouth', () => {
  for (const block of plain) {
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

test('there are 1,082, none of them flat, and any two differ in three cells or more', () => {
  const shapes = [...new Set(plain.flatMap(facesOf).map(shapeOf))].sort();
  assert.deepEqual(shapes, [...haircuts].sort());
  assert.equal(shapes.length, 1082);
  for (const list of [haircuts, cuts]) {
    list.forEach((shape, i) => {
      assert.ok(new Set(shape).size > 1, `${shape} is flat`);
      for (const other of list.slice(0, i)) {
        let cells = 0;
        for (let x = 0; x < 12; x++) cells += Math.abs(shape[x] - other[x]);
        if (cells < 3) assert.fail(`${shape} and ${other}`);
      }
    });
  }
});

test('no two faces are the same picture', () => {
  const all = plain.filter((b) => b.pairs > 2).flatMap(facesOf).map((cells) => cells.join(''));
  assert.equal(new Set(all).size, all.length);
});

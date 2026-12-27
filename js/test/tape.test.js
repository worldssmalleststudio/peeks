// Tape in the hair: all of it is on hair, and it stands out.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HEADS, PAIRS, partsOf, wears } from '../dist/index.js';
import { draw } from '../build/draw.js';
import { BLOCKS, contrast } from './helpers.js';

const blocks = BLOCKS.filter((b) => b.tape !== undefined);
/** How many cells and colours each kind has. */
const KINDS = { 'two strips of tape': [8, 2], 'tape in three colours': [9, 3], 'taped lock': [6, 2], 'little bits of tape': [8, 4] };

test('all of the tape is on hair, with hair below it', () => {
  const seen = new Set();
  for (const block of blocks) {
    const name = wears(block.start);
    const [size, colours] = KINDS[name];
    seen.add(name);
    assert.equal(partsOf(block.start).head, HEADS[3]);
    assert.deepEqual([block.parts[0], block.parts[1]], [0, 0]);
    // The haircut, the side and the colours are in the lowest digits, so this has every one of them.
    const step = Math.max(1, Math.floor(block.faces / 9000) | 1);
    for (let face = 0; face < block.faces; face += step) {
      const { cells } = draw(block.start + face);
      const tape = [...cells.keys()].filter((i) => cells[i] > 4 && cells[i] < 5 + colours && i < 60);
      const bare = tape.every((i) => cells[i + 12] === 0 || tape.includes(i + 12));
      if (tape.length !== size || !bare) assert.fail(`Peek ${block.start + face}`);
    }
  }
  assert.equal(seen.size, 4);
});

test('it stands out from the hair in every pair', () => {
  for (const block of blocks.slice(0, 4)) {
    PAIRS.slice(block.firstPair, block.firstPair + block.pairs).forEach(({ hair }, i) => {
      for (let first = 0; first < 4; first++) {
        const { colours } = draw(block.start + i * block.faces + 2 * first);
        const tape = colours.slice(5);
        assert.equal(new Set(tape).size, tape.length);
        for (const colour of tape) assert.ok(contrast('#' + colour, hair) >= 2.2, `#${colour} on ${hair}`);
      }
    });
  }
});

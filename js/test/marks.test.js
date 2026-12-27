// Tears and stickers: they never cover the eyes or the mouth, and they stand out.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { EYES, PAIRS, onFace, partsOf, peekEdge, starsOf, wears } from '../dist/index.js';
import { draw } from '../build/draw.js';
import { chooseMark, marksFor } from '../build/marks.js';
import { BLOCKS } from './helpers.js';

const blocks = BLOCKS.filter((b) => b.parts[3] > 3);
/** The cells of ink and tongue of each kind of eyes and mouth. */
const EYE_CELLS = { 0: 4, 1: 4, 2: 2, 3: 8, 6: 6 };
const MOUTH_CELLS = [0, 2, 4, 4, 4, 5, 8];
const markOf = ({ parts: [, , head, eyes], accessory, faces }, face) => {
  const choices = marksFor(eyes, accessory === undefined && head !== 1);
  return chooseMark(eyes, Math.floor(face / (faces / choices)));
};

test('they are only where the face is free', () => {
  const seen = new Set();
  for (const block of blocks) {
    // Every face, or for the large blocks some thousands with every choice among them.
    const step = Math.ceil(block.faces / 9000);
    for (let face = 0; face < block.faces; face += step) {
      const { name, look: [eyes, , , mouth], picture, side, lowest } = markOf(block, face);
      const { cells, colours } = draw(block.start + face);
      const count = (test) => cells.reduce((sum, c, i) => sum + test(c, i), 0);
      const first = colours.length - new Set(picture.map(([, , c]) => c)).size;
      assert.equal(count((c) => c === 2 || c === 4), EYE_CELLS[eyes] + MOUTH_CELLS[mouth], `ink of ${block.start + face}`);
      const drawn = count((c) => c >= first);
      const all = picture.length * (side ? 1 : 2);
      // Only what runs down to the edge of the picture may be cut off there.
      assert.ok(/river|trickle/.test(name) ? drawn > all / 4 : drawn === all, `${name} of ${block.start + face}`);
      if (!lowest && first > 5) {
        // Around a drop on the hair there is hair, and no dye.
        cells.forEach((c, i) => {
          if (c < first || i % 12 === 0 || i % 12 === 11) return;
          for (const next of [i - 1, i + 1, i - 12]) assert.ok(next < 0 || cells[next] !== 5, `dye at ${block.start + face}`);
        });
      }
      seen.add(name);
    }
  }
  assert.equal(seen.size, 8);
});

test('no two of them are the same picture', () => {
  for (const block of blocks.filter((b) => b.faces < 100_000)) {
    const all = new Set();
    for (let n = block.start; n < block.start + block.faces; n++) {
      const { cells, colours } = draw(n);
      all.add(cells.join() + colours.join());
    }
    assert.equal(all.size, block.faces, `block at ${block.start}`);
  }
});

test('they stand out from the face, or from the hair', () => {
  const brightness = (css) => {
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(css.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const contrast = (a, b) => {
    const [low, high] = [brightness(a), brightness(b)].sort((x, y) => x - y);
    return (high + 0.05) / (low + 0.05);
  };
  for (const block of blocks.filter((b) => b.accessory === undefined && !b.parts[2])) {
    for (let face = 0; face < block.faces; face += 28 * 5) {
      const { name, lowest, picture } = markOf(block, face);
      PAIRS.slice(block.firstPair, block.firstPair + block.pairs).forEach((pair, i) => {
        const { colours } = draw(block.start + i * block.faces + face);
        const colour = '#' + colours[colours.length - new Set(picture.map(([, , c]) => c)).size];
        const found = contrast(colour, lowest ? pair.face : pair.hair);
        assert.ok(found > 1.88, `${name} in pair ${i}: ${found}`);
      });
    }
  }
});

test('they have names, and as many stars as sunglasses', () => {
  for (const { start, accessory, dyed, parts } of BLOCKS) {
    const name = onFace(start);
    assert.equal(name !== null, parts[3] > 3);
    if (!name) continue;
    assert.equal(EYES[parts[3]].stars, 3);
    assert.ok(starsOf(start) >= 3);
    assert.equal(partsOf(start).eyes.name, /sticker|paint/.test(name) ? 'Cheek sticker' : 'Tears');
    assert.equal(peekEdge(start), 'bottom');
    if (accessory === undefined && dyed === undefined) assert.equal(wears(start), name);
    else assert.notEqual(wears(start), name);
  }
});

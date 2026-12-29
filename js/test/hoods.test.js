// Hoods and the ghost: the face in them is whole, and everything stands out from what it touches.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PAIRS, onFace, partsOf, starsOf, wears } from '../dist/index.js';
import { draw } from '../build/draw.js';
import { BLOCKS, contrast } from './helpers.js';

const blocks = BLOCKS.filter((b) => /hood|ghost/.test(wears(b.start)));
const [HAIR, FACE, INK, CHEEK, TONGUE, HOOD] = [0, 1, 2, 3, 4, 5];

/** Some faces of a block in each of its colour pairs, spread so that every variant is among them. */
function* some(block, count) {
  for (let pair = 0; pair < block.pairs; pair++) {
    for (let i = 0; i < count; i++) {
      const n = block.start + pair * block.faces + (((pair * count + i) * 7919) % block.faces);
      yield { n, pair: PAIRS[block.firstPair + pair], ...draw(n) };
    }
  }
}
const channels = (colour) => [0, 2, 4].map((i) => parseInt(colour.slice(i, i + 2), 16));
const apart = (a, b) => channels(a).reduce((sum, v, i) => sum + Math.abs(v - channels(b)[i]), 0);
const known = new Map();
const contrastOf = (a, b) => {
  const key = a + b;
  if (!known.has(key)) known.set(key, contrast('#' + a, '#' + b));
  return known.get(key);
};

test('there are six hoods and a ghost, with nothing else on', () => {
  const names = new Set(blocks.map((b) => wears(b.start)));
  assert.deepEqual([...names].sort(), ['bear hood', 'bunny hood', 'cat hood', 'dino hood', 'fox hood', 'ghost', 'shark hood']);
  for (const { start, parts, dyed, tape } of blocks) {
    const ghost = wears(start) === 'ghost';
    assert.equal(partsOf(start).wear.name, ghost ? 'A ghost' : 'An animal hood');
    assert.equal(partsOf(start).head.name, 'Plain hair');
    assert.ok(parts[3] < 2 && dyed === undefined && tape === undefined && onFace(start) === null);
    assert.ok(starsOf(start) >= (ghost ? 3 : 2));
  }
});

test('the face stays inside the hood, and nothing touches the eyes', () => {
  for (const block of blocks.filter((b) => b.parts[0] === 0)) {
    const ghost = wears(block.start) === 'ghost';
    for (const { n, cells } of some(block, 3)) {
      cells.forEach((c, i) => {
        const side = i % 12 === 0 || i % 12 === 11;
        if (side && c > HAIR && c <= TONGUE) assert.fail(`face at the edge of ${n}`);
        if (!ghost && (c === INK || c === TONGUE) && i < 72) assert.fail(`eyes or mouth in the hood of ${n}`);
      });
    }
  }
});

test('everything on a hood stands out from what it touches', () => {
  for (const block of blocks.filter((b) => wears(b.start) !== 'ghost')) {
    const name = wears(block.start);
    // Which colours touch is the same in every colour pair.
    const touching = new Set();
    for (let i = 0; i < 400; i++) {
      const { cells } = draw(block.start + ((i * 7919) % block.faces));
      cells.forEach((c, at) => {
        for (const other of [at % 12 < 11 && at + 1, at < 132 && at + 12]) {
          if (other && c !== cells[other] && Math.max(c, cells[other]) > TONGUE) touching.add([c, cells[other]].sort((a, b) => a - b).join());
        }
      });
    }
    for (const { n, colours } of some(block, 6)) {
      for (const pair of touching) {
        const [a, b] = pair.split(',').map(Number);
        if (a === CHEEK) continue; // it sits next to the side of the hood
        if (a === HAIR && colours[b] === '1b1726') continue; // a dark nose has the hood on its other three sides
        const found = contrastOf(colours[a], colours[b]);
        // A hood is as far from the hair and the face as this. The marks on it, and what is behind it, differ in brightness.
        if (a <= FACE && b === HOOD) assert.ok(apart(colours[a], colours[b]) >= 130, `${name} next to the hair or face of ${n}`);
        else if (found < 1.3) assert.fail(`${name} ${n}: ${colours[a]} next to ${colours[b]}, ${found}`);
        // Light teeth, and the light muzzle of a fox, have hair below them.
        if (a === FACE) assert.equal(b, HOOD, `${name} ${n}`);
      }
    }
  }
});

test('a bunny has nothing yellow, and no hood vanishes into a white page', () => {
  for (const block of blocks.filter((b) => wears(b.start) !== 'ghost')) {
    for (const { n, cells, colours } of some(block, 4)) {
      assert.ok(contrastOf(colours[HOOD], 'ffffff') > 1.6, `pale hood of ${n}`);
      if (wears(n) !== 'bunny hood') continue;
      for (const c of new Set(cells.filter((c) => c > TONGUE))) {
        const [red, green, blue] = channels(colours[c]);
        assert.ok(!(red > 180 && green > 180 && blue < 170), `yellow ${colours[c]} in ${n}`);
      }
    }
  }
});

test('a ghost is paler than the face, and stands out from the hair', () => {
  for (const block of blocks.filter((b) => wears(b.start) === 'ghost')) {
    for (const { n, colours, pair } of some(block, 4)) {
      const ghost = colours.slice(HOOD).find((c) => '#' + c !== pair.hair);
      assert.ok(contrast('#' + ghost, pair.hair) > contrast(pair.face, pair.hair), String(n));
    }
  }
});

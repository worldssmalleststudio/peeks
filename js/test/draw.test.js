import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NEWEST_SET, PAIRS, pairOf, pairsOf, peekNumber, peekSvg, rankOf, withPair } from '../dist/index.js';
import { colours, facesOf, sample } from './helpers.js';

const sets = Array.from({ length: NEWEST_SET }, (_, i) => i + 1);
const numbers = sets.flatMap((set) => sample(set, 5003));
const pictures = new Map(numbers.map((n) => [n, colours(n)]));
const rgb = (css) => parseInt(css.slice(1), 16);

// The Rust tests look at every face in every pair.
test('all faces look different, and each shows both its colours', () => {
  for (const [n, picture] of pictures) {
    const { hair, face } = PAIRS[pairOf(n)];
    if (!picture.includes(rgb(hair)) || !picture.includes(rgb(face))) assert.fail(`Peek ${n}`);
  }
  const faces = sets.flatMap(facesOf);
  const looks = new Set(faces.map((n) => Buffer.from(pictures.get(n).buffer).toString('latin1')));
  assert.equal(looks.size, faces.length);
});

test('changing colours keeps the face and the rank', () => {
  const own = peekNumber('mia@example.com');
  const n = withPair(own, 90);
  assert.equal(pairOf(n), 90);
  assert.equal(withPair(n, pairOf(own)), own);
  for (const n of numbers) {
    const pairs = pairsOf(n);
    const other = withPair(n, pairs[n % pairs.length]);
    if (rankOf(other) !== rankOf(n) || withPair(other, pairOf(n)) !== n) assert.fail(`Peek ${n}`);
  }
});

test('the SVG draws the same picture as the pixels, without overlaps', () => {
  for (const n of numbers.filter((_, i) => i % 5 === 0)) {
    const cells = new Array(144).fill(-1);
    for (const [, fill, d] of peekSvg(n).matchAll(/fill="(.*?)" d="(.*?)"/g)) {
      assert.match(d, /^(M\d+ \d+h(\d+)v\d+h-\2z)+$/);
      for (const [, x, y, w, h] of d.matchAll(/M(\d+) (\d+)h(\d+)v(\d+)/g).map((m) => m.map(Number))) {
        for (let i = 0; i < w * h; i++) {
          const at = (y + Math.floor(i / w)) * 12 + x + (i % w);
          if (cells[at] !== -1) assert.fail(`shapes overlap in Peek ${n}`);
          cells[at] = rgb(fill);
        }
      }
    }
    const picture = pictures.get(n);
    if (cells.some((c, i) => c !== picture[i])) assert.fail(`Peek ${n}`);
  }
});

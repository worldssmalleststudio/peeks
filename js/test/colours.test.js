// The colour pairs: all of them are easy to see, and no two look nearly the same.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { PAIRS } from '../dist/index.js';
import { contrast } from './helpers.js';

const { dyes, dyedPairs } = JSON.parse(readFileSync(new URL('../../spec/tables.json', import.meta.url), 'utf8'));
const light = PAIRS.filter(({ dark }) => !dark);

/** Lightness, and how red and how yellow a colour is, as CIELAB has it. */
const lab = (css) => {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(css.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  const f = (t) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116);
  const [x, y, z] = [f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047), f(0.2126 * r + 0.7152 * g + 0.0722 * b), f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883)];
  return [116 * y - 16, 500 * (x - y), 200 * (y - z)];
};
const [sin, cos] = [Math.sin, Math.cos].map((f) => (degrees) => f((degrees * Math.PI) / 180));
/** How far apart two colours look, by CIEDE2000. About 2 is just visible. */
function distance(one, two) {
  const [[l1, a1, b1], [l2, a2, b2]] = [lab(one), lab(two)];
  const grey = (c) => Math.sqrt(c ** 7 / (c ** 7 + 25 ** 7));
  const g = 1.5 - grey((Math.hypot(a1, b1) + Math.hypot(a2, b2)) / 2) / 2;
  const [c1, c2] = [Math.hypot(a1 * g, b1), Math.hypot(a2 * g, b2)];
  const [h1, h2] = [[a1, b1], [a2, b2]].map(([a, b]) => ((Math.atan2(b, a * g) * 180) / Math.PI + 360) % 360);
  const turn = c1 * c2 ? ((h2 - h1 + 540) % 360) - 180 : 0;
  const [l, c] = [(l1 + l2) / 2, (c1 + c2) / 2];
  const h = c1 * c2 ? (h1 + turn / 2 + 360) % 360 : h1 + h2;
  const t = 1 - 0.17 * cos(h - 30) + 0.24 * cos(2 * h) + 0.32 * cos(3 * h + 6) - 0.2 * cos(4 * h - 63);
  const dl = (l2 - l1) / (1 + (0.015 * (l - 50) ** 2) / Math.sqrt(20 + (l - 50) ** 2));
  const dc = (c2 - c1) / (1 + 0.045 * c);
  const dh = (2 * Math.sqrt(c1 * c2) * sin(turn / 2)) / (1 + 0.015 * c * t);
  const mixed = -2 * grey(c) * sin(60 * Math.exp(-(((h - 275) / 25) ** 2)));
  return Math.sqrt(dl ** 2 + dc ** 2 + dh ** 2 + mixed * dc * dh);
}

test('the distance is the one of CIEDE2000', () => {
  // From the values that Sharma, Wu and Dalal give to check it, there is none in RGB. So: known ones, and the same both ways.
  assert.equal(distance('#ffffff', '#ffffff'), 0);
  assert.ok(Math.abs(distance('#ffffff', '#000000') - 100) < 0.01);
  for (const [i, { hair }] of PAIRS.entries()) {
    const other = PAIRS[(i * 7 + 3) % PAIRS.length].hair;
    assert.ok(Math.abs(distance(hair, other) - distance(other, hair)) < 1e-9);
  }
});

test('any two light pairs differ by 10 or more in the hair or in the face', () => {
  const known = new Map();
  const apart = (a, b) => {
    const key = a < b ? a + b : b + a;
    if (!known.has(key)) known.set(key, distance(a, b));
    return known.get(key);
  };
  light.forEach((a, i) => {
    for (const b of light.slice(0, i)) {
      if (apart(a.hair, b.hair) < 10 && apart(a.face, b.face) < 10) assert.fail(`${a.hair} ${a.face} and ${b.hair} ${b.face}`);
    }
  });
});

test('hair and face stand out from each other', () => {
  const least = (pairs) => Math.min(...pairs.map(({ hair, face }) => contrast(hair, face)));
  assert.ok(least(PAIRS) >= 1.99);
  // Only the ones that were there from the start are below 2.5.
  assert.equal(PAIRS.filter(({ hair, face }) => contrast(hair, face) < 2.5).length, 4);
});

/** The hue of a colour, and how strong it is. */
const hueOf = (css) => {
  const [, a, b] = lab(css);
  return { hue: (Math.atan2(b, a) * 180) / Math.PI, chroma: Math.hypot(a, b) };
};

test('dyed hair is strong: two hues that stand out from each other, and from the face where they touch it', () => {
  const colours = dyes.map((dye) => '#' + dye);
  const close = new Set();
  for (const { pair, dyes: own } of dyedPairs) {
    const { hair, face, dark } = PAIRS[pair];
    assert.ok(!dark && new Set(own).size === own.length && [1, 4].includes(own.length));
    for (const dye of own.map((at) => colours[at])) {
      const from = contrast(dye, hair);
      if (from < 4) close.add(`${dye} on ${hair}`);
      assert.ok(from >= 3.25, `${dye} on ${hair}`);
      const [one, two] = [hueOf(dye), hueOf(hair)];
      const turn = Math.abs(((one.hue - two.hue + 540) % 360) - 180);
      // A single bright one may be a much paler sister of the hair.
      assert.ok(turn > 28 || two.chroma < 12 || own.length === 1, `${dye} on ${hair} is ${turn} apart`);
      // No dye is of the same colour family as the face it touches, like green on a green face.
      const skin = hueOf(face);
      if (own.length > 1 && skin.chroma > 12) assert.ok(Math.abs(((one.hue - skin.hue + 540) % 360) - 180) > 24, `${dye} is like ${face}`);
      // Those bright ones are never far from the face in brightness, so they need another hue. The orange on lilac was chosen by eye.
      const least = own.length === 1 ? 1 : face === '#dcd3ff' ? 1.64 : 1.73;
      assert.ok(contrast(dye, face) >= least && distance(dye, face) >= 20, `${dye} on ${face}`);
    }
  }
  assert.deepEqual([...close].sort(), [
    // Violet and red on nearly black hair, and coral and orange on green, blue-green and violet: chosen by eye.
    '#a86bff on #2b2f3a', '#a86bff on #5a0f3c', '#f0485a on #1c1a85', '#f0485a on #1e294d', '#f0485a on #2b2f3a', '#ff6f61 on #054c1e', '#ff6f61 on #14505c', '#ff6f61 on #4c3073', '#ff8a3d on #14505c',
  ]);
});

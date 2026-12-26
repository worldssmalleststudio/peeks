import assert from 'node:assert/strict';
import { test } from 'node:test';
import { PEEK_COUNT, peekEdge, peekPixels, peekSvg } from '../dist/index.js';
import { HIDDEN, peekFrame, peekMotion, peekMovingSvg } from '../dist/motion.js';

/** A screen of 60 frames a second whose clock only goes when the test says so. */
function screen(reduced = false) {
  let now = 0;
  let waiting = [];
  globalThis.matchMedia = () => ({ matches: reduced });
  globalThis.requestAnimationFrame = (frame) => waiting.push(frame);
  test.mock.method(performance, 'now', () => now);
  return {
    get idle() {
      return waiting.length === 0;
    },
    play(ms) {
      for (const end = now + ms; now < end; ) {
        now += 1000 / 60;
        const frames = waiting;
        waiting = [];
        for (const frame of frames) frame(now);
      }
    },
  };
}

function record(n) {
  const seen = [];
  return { seen, motion: peekMotion(n, (...frame) => seen.push(frame)) };
}

test('it slides in, shoots a little past its place, and then nothing runs', () => {
  const clock = screen();
  const { seen, motion } = record(7);
  assert.ok(clock.idle);
  motion.slideIn(7);
  assert.deepEqual(seen, [[7, HIDDEN]]);
  clock.play(1000);
  assert.deepEqual(seen.map(([, offset]) => offset), [12, 10, 8, 6, 5, 4, 2, 1, 0, -1, -2, -1, 0]);
  assert.ok(clock.idle);
});

test('a hop is one pixel, and does nothing while it moves', () => {
  const clock = screen();
  const { seen, motion } = record(7);
  motion.hop();
  motion.hop();
  clock.play(1000);
  assert.deepEqual(seen, [[7, -1], [7, 0]]);
  assert.ok(clock.idle);
});

test('a change ducks, swaps where nobody can see it, and comes back', () => {
  const clock = screen();
  const { seen, motion } = record(7);
  motion.change(8);
  clock.play(100);
  motion.change(9); // the last one wins
  clock.play(1000);
  assert.ok(seen.every(([n]) => n !== 8));
  const swap = seen.findIndex(([n]) => n === 9);
  assert.equal(seen[swap][1], HIDDEN);
  assert.deepEqual(seen.at(-1), [9, 0]);
  motion.leave();
  clock.play(1000);
  assert.deepEqual(seen.at(-1), [9, HIDDEN]);
  assert.ok(clock.idle);
});

test('it can be stopped, and one that fails does not hold up the others', () => {
  const clock = screen();
  const { seen, motion } = record(7);
  motion.slideIn(7);
  motion.stop();
  const broken = peekMotion(1, (n, offset) => {
    if (offset < 6) throw new Error('no canvas');
  });
  const other = record(3);
  broken.slideIn(1);
  other.motion.slideIn(3);
  for (let i = 0; i < 60; i++) {
    try {
      clock.play(1000 / 60);
    } catch (error) {
      assert.equal(error.message, 'no canvas');
    }
  }
  assert.deepEqual(seen, [[7, HIDDEN]]);
  assert.deepEqual(other.seen.at(-1), [3, 0]);
  assert.ok(clock.idle);
});

test('people who prefer reduced motion see the finished Peek at once', () => {
  const clock = screen(true);
  const { seen, motion } = record(7);
  motion.slideIn(7);
  motion.change(8);
  motion.hop();
  assert.deepEqual(seen, [[7, 0], [8, 0]]);
  motion.leave();
  assert.deepEqual(seen.at(-1), [8, HIDDEN]);
  assert.ok(clock.idle);
});

test('frames', () => {
  assert.deepEqual(peekFrame(5, 0, 50), peekPixels(5, 50));
  assert.throws(() => peekFrame(5, 0.5), RangeError);
  assert.throws(() => peekFrame(PEEK_COUNT, 1), RangeError);
});

test('the SVG that moves by itself ends as the ordinary one', () => {
  const options = { size: 48, title: 'Mia' };
  for (const n of [0, PEEK_COUNT - 1]) {
    const svg = peekMovingSvg(n, options);
    const [head, paths] = peekSvg(n, options).split(/(?=<path)(.*)/s);
    assert.ok(svg.startsWith(head) && svg.endsWith(paths.replace('</svg>', '</g></svg>')));
    assert.match(svg, /@media\(prefers-reduced-motion:no-preference\)/);
    assert.ok(svg.includes(`class="peek-${peekEdge(n)}"`));
    assert.match(svg, /% ?\{transform:translate[XY]\(0px\)\}\}/);
  }
});

import { GRID, draw, pixelsOf, type Drawing } from './draw.js';
import { peekEdge } from './blocks.js';
import { peekSvg, type SvgOptions } from './svg.js';

// The offset says how many whole pixels a Peek is behind the edge it comes in from: 0 is the finished picture.

/** At this offset only hair is left. */
export const HIDDEN = 12;
/** Sliding in takes this long, and SLIDE_MS_PER_PIXEL more for every pixel. */
export const SLIDE_MS = 170;
export const SLIDE_MS_PER_PIXEL = 24;
/** How far it shoots past its place on the way in. */
export const SLIDE_OVERSHOOT = 2.1;
/** Going back behind the edge. */
export const DUCK_MS = 150;
/** The first half of a hop is spent one pixel further in. */
export const HOP_MS = 260;

/** Draws a Peek with an offset, as cells. */
export function drawAt(n: number, offset: number): Drawing {
  if (!Number.isInteger(offset)) throw new RangeError(`An offset is a whole number of pixels, got ${offset}`);
  const { colours, cells } = draw(n);
  const edge = peekEdge(n);
  const across = edge === 'left' || edge === 'right';
  const back = edge === 'bottom' || edge === 'right' ? offset : -offset;
  const moved = cells.map((_, i) => {
    const place = [i % GRID, Math.floor(i / GRID)] as [number, number];
    let from = place[across ? 0 : 1] - back;
    if (from < 0 || from >= GRID) {
      if (offset > 0) return 0; // hair fills the frame
      from = from < 0 ? 0 : GRID - 1; // further in than its place, the row at the edge goes on
    }
    place[across ? 0 : 1] = from;
    return cells[place[1] * GRID + place[0]]!;
  });
  return { colours, cells: moved };
}

/**
 * One frame of a moving Peek as RGBA bytes, like `peekPixels`. The offset is how many pixels it is behind its edge: 0 is
 * the finished picture, 12 is only hair, and below 0 it leans further in.
 */
export function peekFrame(n: number, offset: number, size?: number): Uint8ClampedArray<ArrayBuffer> {
  return pixelsOf(drawAt(n, offset), size);
}

/** The offset on the way in, where `t` goes from 0 to 1. */
function slide(from: number, t: number): number {
  const u = t - 1;
  return Math.round(-from * ((SLIDE_OVERSHOOT + 1) * u ** 3 + SLIDE_OVERSHOOT * u ** 2)) || 0;
}
const slideMs = (from: number) => SLIDE_MS + from * SLIDE_MS_PER_PIXEL;

/** One loop for all moving Peeks. It stops as soon as nothing moves. */
const moving = /* @__PURE__ */ new Set<(now: number) => void>();
let waiting = false;
function wait(): void {
  if (waiting || !moving.size) return;
  waiting = true;
  requestAnimationFrame((now) => {
    waiting = false;
    try {
      for (const step of moving) step(now);
    } finally {
      wait();
    }
  });
}

/** Also true where there is nothing to move, as on a server. */
const prefersStill = () =>
  typeof matchMedia === 'undefined' || matchMedia('(prefers-reduced-motion: reduce)').matches;

/** People who prefer reduced motion always see the finished Peek at once. */
export interface PeekMotion {
  /** Shows a Peek that slides in from its edge. */
  slideIn(n: number, from?: number): void;
  /** Goes back behind the edge, and comes in again as this Peek. */
  change(n: number): void;
  /** Goes back behind the edge and stays there. */
  leave(): void;
  /** One pixel in and back, for example when somebody points at it. Does nothing while it is moving. */
  hop(): void;
  /** Stops where it is. Call this when the picture goes away. */
  stop(): void;
}

/** Moves a Peek and calls `show` for every new frame. Draw that with `peekFrame(n, offset)`. */
export function peekMotion(n: number, show: (n: number, offset: number) => void): PeekMotion {
  let offset = 0;
  let step: ((now: number) => void) | undefined;

  const put = (next: number) => {
    offset = next;
    show(n, offset);
  };
  const stop = () => {
    if (step) moving.delete(step);
    step = undefined;
  };
  const run = (ms: number, offsetAt: (t: number) => number, done: () => void) => {
    stop();
    const start = performance.now();
    step = (now) => {
      const t = Math.max(0, (now - start) / ms); // a frame can have begun before the start
      if (t >= 1) {
        stop();
        done();
      } else if (offsetAt(t) !== offset) put(offsetAt(t));
    };
    moving.add(step);
    wait();
  };
  const rest = () => offset && put(0);
  const slideIn = (next: number, from: number = HIDDEN) => {
    stop();
    n = next;
    if (prefersStill()) return put(0);
    put(from);
    run(slideMs(from), (t) => slide(from, t), rest);
  };
  const duck = (done: () => void) => {
    const from = offset;
    run(DUCK_MS, (t) => Math.round(from + (HIDDEN - from) * t * t), done);
  };

  return {
    slideIn,
    change(next) {
      if (prefersStill()) slideIn(next);
      else duck(() => slideIn(next));
    },
    leave() {
      if (!prefersStill()) return duck(() => put(HIDDEN));
      stop();
      put(HIDDEN);
    },
    hop() {
      if (!step && !offset && !prefersStill()) run(HOP_MS, (t) => (t < 0.5 ? -1 : 0), rest);
    },
    stop,
  };
}

/** Shows a Peek on a canvas: it slides in, and hops when somebody points at it. Set the size of the canvas with CSS. */
export function movePeek(canvas: HTMLCanvasElement, n: number): PeekMotion {
  canvas.width = canvas.height = 12;
  canvas.style.imageRendering = 'pixelated';
  const context = canvas.getContext('2d')!;
  const motion = peekMotion(n, (n, offset) =>
    context.putImageData(new ImageData(peekFrame(n, offset), 12), 0, 0),
  );
  canvas.addEventListener('pointerenter', motion.hop);
  motion.slideIn(n);
  return motion;
}

/**
 * An SVG that slides in once by itself, without any script, also inside an `<img>`. It is the picture of `peekSvg` with
 * a little CSS. People who prefer reduced motion see the finished Peek at once.
 */
export function peekMovingSvg(n: number, options?: SvgOptions): string {
  const svg = peekSvg(n, options);
  const { colours, cells } = draw(n);
  const edge = peekEdge(n);
  const across = edge === 'left' || edge === 'right';
  const far = edge === 'bottom' || edge === 'right';

  const ms = slideMs(HIDDEN);
  let last: number | undefined;
  let frames = '';
  for (let at = 0; at <= ms; at++) {
    const offset = at < ms ? slide(HIDDEN, at / ms) : 0;
    if (offset !== last || at === ms) {
      const percent = Number(((at / ms) * 100).toFixed(2));
      frames += `${percent}%{transform:translate${across ? 'X' : 'Y'}(${far ? offset : -offset}px)}`;
    }
    last = offset;
  }
  const name = `peek-${edge}`;
  const style =
    `<style>@media(prefers-reduced-motion:no-preference){.${name}{animation:${name} ${ms}ms step-end}}` +
    `@keyframes ${name}{${frames}}</style>`;

  // When it shoots past its place, what is at the edge goes on for two more cells.
  let more = '';
  for (let i = 0; i < 12; i++) {
    const line = far ? 11 : 0;
    const colour = cells[across ? i * 12 + line : line * 12 + i]!;
    const out = far ? 12 : -2;
    if (colour) more += `<path fill="#${colours[colour]}" d="M${across ? `${out} ${i}h2v1h-2z` : `${i} ${out}h1v2h-1z`}"/>`;
  }
  const start = svg.indexOf('<path');
  return (
    svg.slice(0, start) +
    `${style}<path fill="#${colours[0]}" d="M0 0h12v12h-12z"/><g class="${name}">${more}` +
    svg.slice(start).replace('</svg>', '</g></svg>')
  );
}

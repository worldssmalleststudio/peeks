import { GRID, draw, pixelsOf, type Drawing } from './draw.js';
import { peekEdge } from './kinds.js';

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

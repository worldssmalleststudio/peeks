import { Suspense, createElement, lazy, type ReactElement } from 'react';
import { draw } from './draw.js';
import { peekNumber } from './number.js';
import { svgOf, type SvgPeekProps } from './react-svg.js';

type Who =
  /** An email, user id or any other text. */
  | {
      name: string;
      /** Which designs the name may get, as for `peekNumber`. */
      set?: number;
      number?: never;
    }
  /** A Peek number you have stored. */
  | { number: number; name?: never; set?: never };

export type PeekProps = Who &
  SvgPeekProps & {
    /**
     * It slides in, hops when somebody points at it, and ducks when it changes. The code for that is only loaded when
     * this is set. People who prefer reduced motion see the finished Peek at once.
     */
    motion?: boolean;
  };

// If the code cannot be loaded, the Peek just stands still.
const Moving = /* @__PURE__ */ lazy(() =>
  import('./react-motion.js').catch(() => ({
    default: ({ peek, ...rest }: SvgPeekProps & { peek: number }) => svgOf(draw(peek), rest),
  })),
);

/** A Peek as an inline SVG. Has no state of its own, so it works in server components too. */
export function Peek({ name, set, number, motion, ...rest }: PeekProps): ReactElement {
  const peek = number ?? peekNumber(name as string, set);
  const drawing = draw(peek);
  if (!motion) return svgOf(drawing, rest);
  // While the code loads, a browser shows only the hair, because the face is about to slide in.
  const hidden = typeof matchMedia !== 'undefined' && !matchMedia('(prefers-reduced-motion: reduce)').matches;
  const waiting = hidden ? { ...drawing, cells: new Uint8Array(144) } : drawing;
  return createElement(Suspense, { fallback: svgOf(waiting, rest) }, createElement(Moving, { peek, ...rest }));
}

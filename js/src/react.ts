import { Suspense, createElement, lazy, type ReactElement } from 'react';
import { draw } from './draw.js';
import { peekNumber } from './number.js';
import { svgOf, type MovingProps, type SvgPeekProps } from './react-svg.js';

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
     * this is set. People who prefer reduced motion see the finished Peek at once. With `'hop'` it does not slide in
     * when it appears, for example in a list.
     */
    motion?: boolean | 'hop';
    /**
     * With `motion`: it hops each time this becomes `true`, and no longer when somebody points at the Peek itself. For
     * example, set it while somebody points at the whole row.
     */
    hop?: boolean;
  };

// If the code cannot be loaded, the Peek just stands still.
const Moving = /* @__PURE__ */ lazy(() =>
  import('./react-motion.js').catch(() => ({
    default: ({ peek, slides, hop, ...rest }: MovingProps) => svgOf(draw(peek), rest),
  })),
);

/** A Peek as an inline SVG. Has no state of its own, so it works in server components too. */
export function Peek({ name, set, number, motion, hop, ...rest }: PeekProps): ReactElement {
  const peek = number ?? peekNumber(name as string, set);
  const drawing = draw(peek);
  if (!motion) return svgOf(drawing, rest);
  // While the code loads, a browser shows only the hair, because the face is about to slide in.
  const slides = motion !== 'hop';
  const hidden = slides && typeof matchMedia !== 'undefined' && !matchMedia('(prefers-reduced-motion: reduce)').matches;
  const waiting = hidden ? { ...drawing, cells: new Uint8Array(144) } : drawing;
  return createElement(Suspense, { fallback: svgOf(waiting, rest) }, createElement(Moving, { ...rest, peek, slides, hop }));
}

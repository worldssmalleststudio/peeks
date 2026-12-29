import { createElement, type ReactElement } from 'react';
import { draw } from './draw.js';
import { peekNumber } from './number.js';
import { MovingPeek } from './react-motion.js';
import { svgOf, type SvgPeekProps } from './react-svg.js';

type Who =
  | {
      /** An email, user id or any other text. */
      name: string;
      /** Which designs the name may get, as for `peekNumber`. */
      set?: number;
      number?: never;
    }
  | {
      /** A Peek number you have stored. */
      number: number;
      name?: never;
      set?: never;
    };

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

/** A Peek as an inline SVG. Has no state of its own, so it works in server components too. */
export function Peek({ name, set, number, motion, hop, ...rest }: PeekProps): ReactElement {
  const peek = number ?? peekNumber(name as string, set);
  if (!motion) return svgOf(draw(peek), rest);
  return createElement(MovingPeek, { ...rest, peek, slides: motion !== 'hop', hop });
}

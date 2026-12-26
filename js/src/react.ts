import type { ReactElement } from 'react';
import { draw } from './draw.js';
import { peekNumber } from './number.js';
import { svgOf, type SvgPeekProps } from './react-svg.js';

type Who =
  /** An email, user id or any other text. */
  | { name: string; number?: never }
  /** A Peek number you have stored. */
  | { number: number; name?: never };

export type PeekProps = Who & SvgPeekProps;

/** A Peek as an inline SVG. Has no state of its own, so it works in server components too. */
export function Peek({ name, number, ...rest }: PeekProps): ReactElement {
  return svgOf(draw(number ?? peekNumber(name as string)), rest);
}

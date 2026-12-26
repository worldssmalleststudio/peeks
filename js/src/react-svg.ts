import { createElement, type ReactElement, type SVGProps } from 'react';
import type { Drawing } from './draw.js';
import { shapesOf } from './svg.js';

export type SvgPeekProps = Omit<SVGProps<SVGSVGElement>, 'name' | 'number' | 'children' | 'dangerouslySetInnerHTML'> & {
  /** Width and height. Defaults to 48. The squares are only all the same size at 12, 24, 36, 48 and so on. */
  size?: number | string;
  /** Read out by screen readers. Leave out when the name is already next to the picture. */
  title?: string;
};

export type MovingProps = SvgPeekProps & {
  peek: number;
  /** If it slides in when it appears. */
  slides: boolean;
  /** Set by the app to make it hop. Without it, pointing at the Peek does that. */
  hop: boolean | undefined;
};

export function svgOf(drawing: Drawing, { size = 48, title, ...rest }: SvgPeekProps): ReactElement {
  return createElement(
    'svg',
    {
      xmlns: 'http://www.w3.org/2000/svg',
      viewBox: '0 0 12 12',
      width: size,
      height: size,
      shapeRendering: 'crispEdges',
      ...(title ? { role: 'img' } : { 'aria-hidden': true }),
      ...rest,
    },
    title ? createElement('title', null, title) : null,
    ...shapesOf(drawing).map(({ fill, d }) => createElement('path', { fill, d })),
  );
}

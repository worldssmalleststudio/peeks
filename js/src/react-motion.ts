'use client';
import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { PointerEvent, ReactElement } from 'react';
import { draw } from './draw.js';
import type { PeekMotion } from './motion.js';
import { svgOf, type SvgPeekProps } from './react-svg.js';

type Code = typeof import('./motion.js');
type MovingProps = SvgPeekProps & {
  peek: number;
  /** If it slides in when it appears. */
  slides: boolean;
  /** Set by the app to make it hop. Without it, pointing at the Peek does that. */
  hop: boolean | undefined;
};

const useBeforePaint = typeof document === 'undefined' ? useEffect : useLayoutEffect;
const never = () => () => {};
const prefersStill = () =>
  typeof matchMedia === 'undefined' || matchMedia('(prefers-reduced-motion: reduce)').matches;

/** What moves, once it is loaded. Not through lazy(): React shows what stands in for that for 300 ms or more. */
let code: Code | undefined;
/** Where only hair is left. It is HIDDEN in motion.ts, which is not loaded yet. */
const BEHIND = 12;

export function MovingPeek({ peek, slides, hop, onPointerEnter, ...rest }: MovingProps): ReactElement {
  // A Peek that came with the page is on screen already, so it does not slide in again.
  const cameWithPage = useSyncExternalStore(never, () => false, () => true);
  const [slidesIn] = useState(() => slides && !cameWithPage && !prefersStill());
  const [shown, setShown] = useState({ peek, offset: slidesIn ? BEHIND : 0 });
  const motion = useRef<PeekMotion | null>(null);
  const last = useRef({ peek, hop });

  useBeforePaint(() => {
    let here = true;
    const start = (loaded: Code) => {
      code = loaded;
      if (!here) return;
      motion.current = code.peekMotion(last.current.peek, (peek, offset) => setShown({ peek, offset }));
      if (slidesIn) motion.current.slideIn(last.current.peek);
      else if (last.current.hop) motion.current.hop();
    };
    if (code) start(code);
    // If the code cannot be loaded, the Peek just stands still.
    else import('./motion.js').then(start, () => here && setShown({ peek: last.current.peek, offset: 0 }));
    return () => {
      here = false;
      motion.current?.stop();
      motion.current = null;
    };
  }, [slidesIn]);
  useBeforePaint(() => {
    if (last.current.peek === peek) return;
    last.current.peek = peek;
    if (motion.current) motion.current.change(peek);
    else setShown(({ offset }) => ({ peek, offset }));
  }, [peek]);
  useEffect(() => {
    last.current.hop = hop;
    if (hop) motion.current?.hop();
  }, [hop]);

  const { offset } = shown;
  const drawing =
    offset && code ? code.drawAt(shown.peek, offset) : { ...draw(shown.peek), ...(offset && { cells: new Uint8Array(144) }) };
  return svgOf(drawing, {
    ...rest,
    onPointerEnter: (event: PointerEvent<SVGSVGElement>) => {
      onPointerEnter?.(event);
      if (hop === undefined) motion.current?.hop();
    },
  });
}

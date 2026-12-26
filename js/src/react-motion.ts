'use client';
import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { PointerEvent, ReactElement } from 'react';
import { drawAt, peekMotion, type PeekMotion } from './motion.js';
import { svgOf, type MovingProps } from './react-svg.js';

const useBeforePaint = typeof document === 'undefined' ? useEffect : useLayoutEffect;
const never = () => () => {};

export default function MovingPeek({ peek, slides, hop, onPointerEnter, ...rest }: MovingProps): ReactElement {
  // A Peek that came with the page is on screen already, so it does not slide in again.
  const cameWithPage = useSyncExternalStore(never, () => false, () => true);
  const [onScreen] = useState(cameWithPage || !slides);
  const [shown, setShown] = useState({ peek, offset: 0 });
  const motion = useRef<PeekMotion | null>(null);
  const last = useRef(peek);

  useBeforePaint(() => {
    const mine = peekMotion(last.current, (peek, offset) => setShown({ peek, offset }));
    motion.current = mine;
    if (!onScreen) mine.slideIn(last.current);
    return mine.stop;
  }, [onScreen]);
  useBeforePaint(() => {
    if (last.current !== peek) motion.current!.change(peek);
    last.current = peek;
  }, [peek]);
  useEffect(() => {
    if (hop) motion.current!.hop();
  }, [hop]);

  return svgOf(drawAt(shown.peek, shown.offset), {
    ...rest,
    onPointerEnter: (event: PointerEvent<SVGSVGElement>) => {
      onPointerEnter?.(event);
      if (hop === undefined) motion.current?.hop();
    },
  });
}

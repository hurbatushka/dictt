import { type RefObject, useEffect, useRef } from "react";
import type { DictationState } from "../../shared/api";
import type { Look } from "../../shared/settings";
import { type Frame, PAINTERS } from "./paint";

const demoLevel = (t: number) =>
  Math.min(
    1,
    Math.max(0, 0.35 + 0.3 * Math.sin(t * 2.1) * Math.sin(t * 0.7) + 0.2 * Math.sin(t * 5.3)),
  );

/** Один rAF-цикл: рисует прямо в DOM, без перерисовок React на каждый кадр. */
export function useIndicatorLoop(
  box: RefObject<HTMLElement | null>,
  look: Look,
  count: number,
  state: DictationState,
  level: number,
  demo: boolean,
  resetKey: number,
) {
  const live = useRef({ state, level });
  live.current = { state, level };

  // biome-ignore lint/correctness/useExhaustiveDependencies: count и resetKey меняют набор ячеек
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const paint = PAINTERS[look];
    const cells = Array.from(el.children) as HTMLElement[];
    let smooth = 0;
    let raf = 0;
    const tick = (ms: number) => {
      const t = ms / 1000;
      const target = demo ? demoLevel(t) : live.current.level;
      smooth += (target - smooth) * 0.35;
      const f: Frame = { t, level: smooth, state: live.current.state, reduced };
      paint(cells, f);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [box, look, count, demo, resetKey]);
}

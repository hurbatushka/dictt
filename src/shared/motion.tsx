import { type ReactNode, useLayoutEffect, useRef, useState } from "react";

/** Кривая движения как в direcby: быстрый старт, мягкая остановка. */
export const EASE = "cubic-bezier(0.2, 0.8, 0.2, 1)";

const reduced = () =>
  typeof matchMedia !== "undefined" && matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Зазор flex-родителя: схлопнутый элемент забирает и его, иначе в конце соседи прыгнут. */
function parentGap(el: HTMLElement) {
  const p = el.parentElement;
  if (!p) return 0;
  const cs = getComputedStyle(p);
  if (!cs.display.includes("flex") && !cs.display.includes("grid")) return 0;
  return Number.parseFloat(cs.rowGap) || 0;
}

/** Плавно сворачивает элемент (высота, отступы, прозрачность), потом вызывает done. */
export function collapseOut(el: Element | null | undefined, done: () => void, ms = 240) {
  if (!(el instanceof HTMLElement) || reduced() || !el.animate) {
    done();
    return;
  }
  const cs = getComputedStyle(el);
  const gap = el.previousElementSibling ? parentGap(el) : 0;
  el.style.overflow = "hidden";
  el.style.pointerEvents = "none";
  const a = el.animate(
    [
      {
        height: `${el.offsetHeight}px`,
        opacity: 1,
        paddingTop: cs.paddingTop,
        paddingBottom: cs.paddingBottom,
        marginTop: cs.marginTop,
        marginBottom: cs.marginBottom,
        transform: "scale(1)",
      },
      { opacity: 0, offset: 0.6 },
      {
        height: "0px",
        opacity: 0,
        paddingTop: "0px",
        paddingBottom: "0px",
        marginTop: `${-gap}px`,
        marginBottom: "0px",
        transform: "scale(0.98)",
      },
    ],
    { duration: ms, easing: EASE, fill: "forwards" },
  );
  let called = false;
  const finish = () => {
    if (called) return;
    called = true;
    done();
  };
  a.onfinish = finish;
  a.oncancel = finish;
}

/** Сворачивает несколько элементов разом, done — когда закончили все. */
export function collapseAll(els: Iterable<Element>, done: () => void, ms = 240) {
  const list = [...els];
  if (list.length === 0) {
    done();
    return;
  }
  let left = list.length;
  for (const el of list) collapseOut(el, () => --left === 0 && done(), ms);
}

/** Плавно раскрывает только что показанный элемент. */
export function expandIn(el: Element | null | undefined, ms = 320) {
  if (!(el instanceof HTMLElement) || reduced() || !el.animate) return;
  const cs = getComputedStyle(el);
  const gap = el.previousElementSibling ? parentGap(el) : 0;
  el.style.overflow = "hidden";
  const a = el.animate(
    [
      {
        height: "0px",
        opacity: 0,
        paddingTop: "0px",
        paddingBottom: "0px",
        marginTop: `${-gap}px`,
        marginBottom: "0px",
        transform: "scale(0.98)",
      },
      {
        height: `${el.offsetHeight}px`,
        opacity: 1,
        paddingTop: cs.paddingTop,
        paddingBottom: cs.paddingBottom,
        marginTop: cs.marginTop,
        marginBottom: cs.marginBottom,
        transform: "scale(1)",
      },
    ],
    { duration: ms, easing: EASE },
  );
  a.onfinish = () => {
    el.style.overflow = "";
  };
}

/** Показывает и прячет содержимое плавно: при скрытии оно сворачивается и только потом исчезает. */
export function Presence({
  show,
  children,
  appear = false,
  className,
}: {
  show: boolean;
  children: ReactNode;
  /** раскрывать и при первом показе */
  appear?: boolean;
  className?: string;
}) {
  const [mounted, setMounted] = useState(show);
  const ref = useRef<HTMLDivElement>(null);
  const last = useRef(children);
  const first = useRef(true);
  if (show) last.current = children;

  useLayoutEffect(() => {
    const initial = first.current;
    first.current = false;
    if (show) {
      if (!mounted) setMounted(true);
      else if (!initial || appear) expandIn(ref.current);
      return;
    }
    if (mounted) collapseOut(ref.current, () => setMounted(false));
  }, [show, mounted, appear]);

  if (!mounted) return null;
  return (
    <div ref={ref} className={className}>
      {show ? children : last.current}
    </div>
  );
}

import { useEffect, useRef, useState } from "react";

const BARS = 40;

/** Уровень звука бегущими столбиками: новый справа, старые уплывают влево. */
export function LevelMeter({ level, active }: { level: number; active: boolean }) {
  const [hist, setHist] = useState<number[]>(() => Array(BARS).fill(0));
  const last = useRef(level);
  last.current = level;

  useEffect(() => {
    if (!active) return;
    setHist(Array(BARS).fill(0));
    const t = setInterval(() => {
      setHist((h) => [...h.slice(1), Math.min(1, last.current * 1.6)]);
    }, 70);
    return () => clearInterval(t);
  }, [active]);

  return (
    // biome-ignore lint/a11y/useSemanticElements: столбики рисуем сами, <meter> так не умеет
    <div
      className="mic__meter"
      role="meter"
      aria-label="Уровень звука микрофона"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(level * 100)}
      data-active={active || undefined}
    >
      {hist.map((v, i) => (
        <span
          // biome-ignore lint/suspicious/noArrayIndexKey: столбики — позиции, а не записи
          key={i}
          className="mic__bar"
          data-on={v > 0.04 || undefined}
          style={{ height: `${Math.max(8, v * 100)}%` }}
        />
      ))}
    </div>
  );
}

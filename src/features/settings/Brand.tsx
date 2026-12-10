import { type CSSProperties, useEffect, useRef, useState } from "react";
import { Logo } from "../../shared/Logo";
import { useDictation } from "../hud/useDictation";

/** Шапка сайдбара: знак цвета текста (белый в тёмной теме, чёрный в светлой), во время диктовки светится в такт голосу. */
export function Brand({ collapsed }: { collapsed: boolean }) {
  const { state, level } = useDictation();
  const [lv, setLv] = useState(0);
  const smooth = useRef(0);

  // сглаживаем громкость, чтобы свечение не дёргалось
  useEffect(() => {
    let raf = 0;
    const tick = () => {
      smooth.current += (level - smooth.current) * 0.2;
      setLv(Math.round(smooth.current * 100) / 100);
      if (Math.abs(level - smooth.current) > 0.01) raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [level]);

  const live = state === "listening" || state === "processing";
  return (
    <div className="brand" data-collapsed={collapsed} data-live={live}>
      <span
        className="brand__mark art-workspace__logo"
        style={{ "--lv": Math.min(1, lv * 1.6) } as CSSProperties}
      >
        <Logo width={30} />
      </span>
      {!collapsed && <span className="brand__word">dictt</span>}
    </div>
  );
}

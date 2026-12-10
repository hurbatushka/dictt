import { type CSSProperties, useRef } from "react";
import type { DictationState } from "../../shared/api";
import { colorOf, type IndicatorSettings } from "../../shared/settings";
import { ROWS } from "./paint";
import { useElapsed, useLifecycle } from "./useIndicatorLifecycle";
import { useIndicatorLoop } from "./useIndicatorLoop";
import "./indicator.css";

type Props = {
  settings: IndicatorSettings;
  state: DictationState;
  level: number;
  /** Живая демонстрация для настроек: всегда listening, уровень синтетический. */
  demo?: boolean;
};

function cellCount(s: IndicatorSettings) {
  const island = s.position === "island";
  if (s.look === "bars") return island ? 5 : 7;
  if (s.look === "matrix") return (island ? 12 : s.position === "notch" ? 20 : 22) * ROWS;
  return 2;
}

export function Indicator({ settings, state: given, level, demo = false }: Props) {
  const state = demo ? "listening" : given;
  const { position, look, color, background, opacity } = settings;
  const black = position === "notch" || position === "island";
  const n = cellCount(settings);
  const viz = useRef<HTMLDivElement>(null);
  const { exiting, enterKey } = useLifecycle(state, demo);
  const time = useElapsed(state);
  useIndicatorLoop(viz, look, n, state, level, demo, enterKey);

  const style = { "--c": colorOf(color).rgb, "--op": opacity / 100 } as CSSProperties;

  return (
    <div className="ind-stage" data-top={black} data-demo={demo || undefined}>
      <div
        key={enterKey}
        className="ind"
        data-pos={position}
        data-look={look}
        data-bg={black ? "dark" : background}
        data-black={black}
        data-state={state}
        data-exiting={exiting}
        style={style}
      >
        {position === "island" && (
          <div className="ind__ear">
            <span className="ind__rec" />
            <span className="ind__time">{time}</span>
          </div>
        )}
        <div ref={viz} className="ind__viz" data-look={look}>
          {look === "blob" ? (
            <>
              <i className="ind__ring" />
              <i className="ind__core" />
            </>
          ) : (
            Array.from({ length: n }, (_, i) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: статичный набор ячеек
              <i key={i} className={look === "bars" ? "ind__bar" : "ind__dot"} />
            ))
          )}
        </div>
      </div>
    </div>
  );
}

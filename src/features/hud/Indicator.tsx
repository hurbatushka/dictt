import { type CSSProperties, useRef } from "react";
import type { DictationState } from "../../shared/api";
import { colorOf, type EdgeStyle, type IndicatorSettings } from "../../shared/settings";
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
  if (s.look === "wave" || s.look === "edge") return 1;
  return 2;
}

/** Содержимое ind__viz для каждого вида. */
function Cells({ look, n, edge }: { look: IndicatorSettings["look"]; n: number; edge: EdgeStyle }) {
  if (look === "blob")
    return (
      <>
        <i className="orb__glow" />
        <i className="orb__body">
          <i className="orb__blob orb__blob--a" />
          <i className="orb__blob orb__blob--b" />
          <i className="orb__blob orb__blob--c" />
          <i className="orb__shine" />
        </i>
      </>
    );
  if (look === "wave") return <canvas className="ind__wave" />;
  if (look === "edge") return <canvas className="edge__canvas" data-style={edge} />;
  return (
    <>
      {Array.from({ length: n }, (_, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: статичный набор ячеек
        <i key={i} className={look === "bars" ? "ind__bar" : "ind__dot"} />
      ))}
    </>
  );
}

/** Native glass behind the capsule exists only on macOS; elsewhere the capsule draws it in CSS. */
const NATIVE_GLASS = typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

export function Indicator({ settings, state: given, level, demo = false }: Props) {
  const state = demo ? "listening" : given;
  const { position, look, color, background, opacity } = settings;
  const edge = look === "edge";
  // свечение по краям не зависит от места: рамка всего экрана
  const black = !edge && (position === "notch" || position === "island");
  const n = cellCount(settings);
  const viz = useRef<HTMLDivElement>(null);
  const { exiting, enterKey } = useLifecycle(state, demo);
  const time = useElapsed(state);
  useIndicatorLoop(viz, look, n, state, level, demo, enterKey);

  const style = { "--c": colorOf(color).rgb, "--op": opacity / 100 } as CSSProperties;

  return (
    <div className="ind-stage" data-top={black} data-edge={edge} data-demo={demo || undefined}>
      <div
        key={enterKey}
        className="ind"
        data-pos={edge ? "edge" : position}
        data-look={look}
        data-bg={
          black
            ? "dark"
            : look === "blob" || edge
              ? "none"
              : background === "glass" && !NATIVE_GLASS && !demo
                ? "frost"
                : background
        }
        data-black={black}
        data-state={state}
        data-exiting={exiting}
        style={style}
      >
        {position === "island" && !edge && (
          <div className="ind__ear">
            <span className="ind__rec" />
            <span className="ind__time">{time}</span>
          </div>
        )}
        <div ref={viz} className="ind__viz" data-look={look}>
          <Cells look={look} n={n} edge={settings.edge ?? "aura"} />
        </div>
      </div>
    </div>
  );
}

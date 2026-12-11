import type { EdgeStyle, IndicatorSettings } from "../../../shared/settings";
import { Indicator } from "../../hud/Indicator";

const STYLES: { id: EdgeStyle; label: string }[] = [
  { id: "aura", label: "Сияние" },
  { id: "comet", label: "Комета" },
  { id: "halo", label: "Ореол" },
  { id: "mist", label: "Дымка" },
  { id: "neon", label: "Неон" },
  { id: "horizon", label: "Горизонт" },
  { id: "prism", label: "Призма" },
];

/** Стили свечения по краям экрана с живым превью. */
export function EdgeGrid({
  settings,
  onChange,
}: {
  settings: IndicatorSettings;
  onChange: (edge: EdgeStyle) => void;
}) {
  return (
    <div className="looks looks--edge">
      {STYLES.map((s) => (
        <button
          key={s.id}
          type="button"
          className="tile look"
          aria-pressed={(settings.edge ?? "aura") === s.id}
          onClick={() => onChange(s.id)}
        >
          <span className="tile__screen look__screen look__screen--wide" aria-hidden="true">
            <Indicator
              settings={{ ...settings, look: "edge", edge: s.id }}
              state="listening"
              level={0}
              demo
            />
          </span>
          <span className="tile__label">{s.label}</span>
        </button>
      ))}
    </div>
  );
}

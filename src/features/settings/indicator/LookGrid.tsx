import type { IndicatorSettings, Look } from "../../../shared/settings";
import { Indicator } from "../../hud/Indicator";

const LOOKS: { id: Look; label: string }[] = [
  { id: "bars", label: "Полосы" },
  { id: "matrix", label: "Точки" },
  { id: "wave", label: "Волна" },
  { id: "blob", label: "Капля" },
  { id: "edge", label: "Края экрана" },
];

/** Плитки с живым превью каждого вида индикатора. */
export function LookGrid({
  settings,
  onChange,
}: {
  settings: IndicatorSettings;
  onChange: (look: Look) => void;
}) {
  return (
    <div className="looks">
      {LOOKS.map((l) => (
        <button
          key={l.id}
          type="button"
          className="tile look"
          aria-pressed={settings.look === l.id}
          onClick={() => onChange(l.id)}
        >
          <span className="tile__screen look__screen" aria-hidden="true">
            <Indicator
              settings={{ ...settings, look: l.id, position: "bottom", background: "dark" }}
              state="listening"
              level={0}
              demo
            />
          </span>
          <span className="tile__label">{l.label}</span>
        </button>
      ))}
    </div>
  );
}

import { COLORS, type ColorName } from "../../../shared/settings";

export function ColorSwatches({
  value,
  onChange,
}: {
  value: ColorName;
  onChange: (c: ColorName) => void;
}) {
  return (
    <div className="swatches">
      {COLORS.map((c) => (
        <button
          key={c.id}
          type="button"
          className="swatch"
          aria-label={c.name}
          aria-pressed={value === c.id}
          onClick={() => onChange(c.id)}
        >
          <span
            className="swatch__dot"
            style={{ background: `rgb(${c.rgb})`, boxShadow: `0 0 8px rgba(${c.rgb},.7)` }}
          />
        </button>
      ))}
    </div>
  );
}

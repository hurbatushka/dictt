import type { Position } from "../../../shared/settings";

const TILES: { id: Position; label: string }[] = [
  { id: "bottom", label: "Снизу" },
  { id: "top", label: "Сверху" },
  { id: "notch", label: "Из чёлки" },
  { id: "island", label: "Островок" },
  { id: "cursor", label: "У курсора" },
  { id: "corner", label: "В углу" },
];

export function PositionGrid({
  value,
  onChange,
}: {
  value: Position;
  onChange: (p: Position) => void;
}) {
  return (
    <div className="tiles">
      {TILES.map((t) => (
        <button
          key={t.id}
          type="button"
          className="tile"
          aria-pressed={value === t.id}
          onClick={() => onChange(t.id)}
        >
          <span className="tile__screen">
            <span className="tile__blob" />
            <span className="tile__notch" />
            <span className="tile__mark" data-pos={t.id} />
          </span>
          <span className="tile__label">{t.label}</span>
        </button>
      ))}
    </div>
  );
}

import { useEffect } from "react";
import { Chip, Input, Text, useListTrack } from "../../../shared/ds";
import { useModelPicker } from "./useModelPicker";

type Props = {
  value: string;
  models: string[];
  loading: boolean;
  error: string;
  hint?: string;
  onChange: (v: string) => void;
};

export function ModelPicker({ value, models, loading, error, hint, onChange }: Props) {
  const p = useModelPicker(models, onChange);
  const track = useListTrack("[data-opt]");

  useEffect(() => {
    if (p.open && p.kbd)
      p.box.current?.querySelector('[data-active="true"]')?.scrollIntoView({ block: "nearest" });
  }, [p.open, p.kbd, p.box]);

  let note = hint ?? "";
  if (loading) note = "Загружаю список…";
  else if (error) note = error;

  return (
    <div className="ai__pick" ref={p.box}>
      <Chip
        variant="fill"
        chevron
        aria-expanded={p.open}
        aria-haspopup="listbox"
        onClick={p.toggle}
      >
        {value || "Автоматически"}
      </Chip>
      {p.open && (
        <div className="ai__pop">
          <Input
            size="sm"
            autoFocus
            onKeyDown={p.onKeyDown}
            aria-label="Поиск модели"
            placeholder="Найти или ввести id"
            value={p.q}
            onChange={(e) => p.search(e.target.value)}
          />
          {note && (
            <Text size="xs" tone={3} style={error ? { color: "var(--art-danger)" } : undefined}>
              {note}
            </Text>
          )}
          <div
            className="ai__opts"
            role="listbox"
            {...track.listProps}
            onMouseMove={() => p.setKbd(false)}
          >
            <span className="art-list-track ai__track" aria-hidden="true" {...track.trackProps} />
            {p.options.map((o, i) => (
              <button
                type="button"
                role="option"
                aria-selected={o.value === value}
                className="ai__opt"
                data-opt
                data-active={p.kbd && i === p.idx}
                data-current={o.value === value}
                key={o.value || "auto"}
                onClick={() => p.pick(o.value)}
              >
                {o.label}
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

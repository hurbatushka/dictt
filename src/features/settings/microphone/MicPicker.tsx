import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import type { Microphone } from "../../../shared/api";
import { MonoLabel, Text, useListTrack } from "../../../shared/ds";
import { MicrophoneIcon } from "./MicrophoneIcon";

type Props = {
  value: string;
  devices: Microphone[];
  loading: boolean;
  disabled: boolean;
  onChange: (id: string) => void;
  onRefresh: () => void;
};

type Opt = { id: string; name: string; note?: string };

function Check() {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path
        d="M5 12.5l4.5 4.5L19 7.5"
        stroke="currentColor"
        strokeWidth="2.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function Chevron() {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path
        d="M7 10l5 5 5-5"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function Refresh() {
  return (
    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path
        d="M20 12a8 8 0 1 1-2.3-5.6M20 4v4.5h-4.5"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/** Выбор микрофона: своё поле и выпадающий список в духе Direcby вместо системного select. */
export function MicPicker({ value, devices, loading, disabled, onChange, onRefresh }: Props) {
  const [open, setOpen] = useState(false);
  const [idx, setIdx] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const track = useListTrack("[data-opt]");

  const missing = value !== "" && !devices.some((d) => d.id === value);
  const options: Opt[] = [
    { id: "", name: "Системный по умолчанию", note: "Как в настройках звука" },
    ...(missing ? [{ id: value, name: "Выбранный микрофон", note: "Не подключён" }] : []),
    ...devices,
  ];
  const current = options.find((o) => o.id === value) ?? options[0];

  useEffect(() => {
    if (!open) return;
    const down = (e: MouseEvent) => {
      if (!box.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", down);
    return () => document.removeEventListener("mousedown", down);
  }, [open]);

  useEffect(() => {
    if (open) list.current?.querySelector<HTMLElement>(`[data-i="${idx}"]`)?.focus();
  }, [open, idx]);

  const show = () => {
    setIdx(Math.max(0, options.indexOf(current)));
    setOpen(true);
  };
  const pick = (id: string) => {
    onChange(id);
    setOpen(false);
    box.current?.querySelector<HTMLElement>(".mic__field")?.focus();
  };
  const onKey = (e: KeyboardEvent) => {
    const n = options.length;
    if (e.key === "Escape" && open) {
      e.preventDefault();
      e.stopPropagation();
      setOpen(false);
      box.current?.querySelector<HTMLElement>(".mic__field")?.focus();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) return show();
      setIdx((i) => (i + (e.key === "ArrowDown" ? 1 : n - 1)) % n);
    } else if (e.key === "Home" && open) {
      e.preventDefault();
      setIdx(0);
    } else if (e.key === "End" && open) {
      e.preventDefault();
      setIdx(n - 1);
    }
  };

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: клавиши ловятся на всём комбобоксе
    <div className="mic__pick" ref={box} onKeyDown={onKey}>
      <button
        type="button"
        className="mic__field"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label={`Устройство записи: ${current.name}`}
        data-open={open || undefined}
        data-missing={missing || undefined}
        disabled={disabled}
        onClick={() => (open ? setOpen(false) : show())}
      >
        <span className="mic__glyph">
          <MicrophoneIcon />
        </span>
        <span className="mic__label">
          <span className="mic__name">{current.name}</span>
          {current.note && <span className="mic__note">{current.note}</span>}
        </span>
        <span className="mic__chev">
          <Chevron />
        </span>
      </button>
      {open && (
        <div className="mic__pop">
          <div className="mic__pop-head">
            <MonoLabel>Устройства · {devices.length}</MonoLabel>
            <button type="button" className="mic__refresh" onClick={onRefresh} disabled={loading}>
              <span data-spin={loading || undefined}>
                <Refresh />
              </span>
              {loading ? "Ищу…" : "Обновить"}
            </button>
          </div>
          <div className="mic__opts" role="listbox" ref={list} {...track.listProps}>
            <span className="art-list-track mic__track" aria-hidden="true" {...track.trackProps} />
            {options.map((o, i) => (
              <button
                type="button"
                role="option"
                aria-selected={o.id === value}
                className="mic__opt"
                data-opt
                data-i={i}
                data-current={o.id === value || undefined}
                tabIndex={i === idx ? 0 : -1}
                key={o.id || "default"}
                onFocus={() => setIdx(i)}
                onClick={() => pick(o.id)}
              >
                <span className="mic__opt-text">
                  <span className="mic__name">{o.name}</span>
                  {o.note && <span className="mic__note">{o.note}</span>}
                </span>
                {o.id === value && (
                  <span className="mic__check">
                    <Check />
                  </span>
                )}
              </button>
            ))}
            {devices.length === 0 && !loading && (
              <Text size="xs" tone={3} className="mic__empty">
                Других микрофонов не найдено. Подключите устройство и нажмите «Обновить».
              </Text>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

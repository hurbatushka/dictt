import {
  type KeyboardEvent,
  type ReactNode,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { Chip, Input, Text, useListTrack } from "../../../shared/ds";

export type PickOpt = { value: string; label: string };

type Props = {
  /** что показано на кнопке */
  label: ReactNode;
  options: PickOpt[];
  value?: string;
  onPick: (v: string) => void;
  /** поле поиска над списком */
  search?: string;
  /** пусто — подпись вместо списка */
  empty?: string;
  onOpen?: () => void;
  variant?: "fill" | "filter";
  "aria-label": string;
};

/** Выпадающий список на своих компонентах: поиск, ↑/↓/Enter/Esc, плашка ховера, клик снаружи закрывает. */
export function Picker({
  label,
  options,
  value,
  onPick,
  search,
  empty,
  onOpen,
  variant,
  ...rest
}: Props) {
  const [open, setOpen] = useState(false);
  const [q, setQ] = useState("");
  const [idx, setIdx] = useState(0);
  const [kbd, setKbd] = useState(false);
  const [closing, setClosing] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const track = useListTrack("[data-opt]");

  const shown = useMemo(() => {
    const t = q.trim().toLowerCase();
    return t ? options.filter((o) => o.label.toLowerCase().includes(t)) : options;
  }, [options, q]);

  // закрытие с коротким затуханием, а не мгновенно
  const close = useCallback(() => {
    setClosing(true);
    window.setTimeout(() => {
      setOpen(false);
      setClosing(false);
    }, 140);
  }, []);

  useEffect(() => {
    if (!open) return;
    const down = (e: MouseEvent) => {
      if (!box.current?.contains(e.target as Node)) close();
    };
    document.addEventListener("mousedown", down);
    return () => document.removeEventListener("mousedown", down);
  }, [open, close]);

  const toggle = () => {
    setQ("");
    setIdx(0);
    if (open) close();
    else {
      onOpen?.();
      setOpen(true);
    }
  };
  const pick = (v: string) => {
    onPick(v);
    close();
  };
  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      setKbd(true);
      const n = shown.length;
      if (n) setIdx((i) => (i + (e.key === "ArrowDown" ? 1 : n - 1)) % n);
    } else if (e.key === "Enter") {
      e.preventDefault();
      const o = shown[Math.min(idx, shown.length - 1)];
      if (o) pick(o.value);
    }
  };

  return (
    <div className="ai__pick" ref={box}>
      <Chip
        variant={variant ?? "fill"}
        chevron
        aria-label={rest["aria-label"]}
        aria-expanded={open}
        aria-haspopup="listbox"
        onClick={toggle}
        onKeyDown={open ? onKeyDown : undefined}
      >
        {label}
      </Chip>
      {open && (
        <div className="ai__pop ai__pop--narrow" data-closing={closing}>
          {search && (
            <Input
              size="sm"
              autoFocus
              onKeyDown={onKeyDown}
              aria-label={search}
              placeholder={search}
              value={q}
              onChange={(e) => {
                setQ(e.target.value);
                setIdx(0);
              }}
            />
          )}
          {shown.length === 0 && empty && (
            <Text size="xs" tone={3}>
              {q ? "Ничего не нашлось" : empty}
            </Text>
          )}
          <div
            className="ai__opts"
            role="listbox"
            {...track.listProps}
            onMouseMove={() => setKbd(false)}
          >
            <span className="art-list-track ai__track" aria-hidden="true" {...track.trackProps} />
            {shown.map((o, i) => (
              <button
                type="button"
                role="option"
                aria-selected={o.value === value}
                className="ai__opt"
                data-opt
                data-active={kbd && i === idx}
                data-current={o.value === value}
                key={o.value}
                onClick={() => pick(o.value)}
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

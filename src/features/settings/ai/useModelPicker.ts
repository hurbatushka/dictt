import { type KeyboardEvent, useEffect, useMemo, useRef, useState } from "react";

export type Opt = { value: string; label: string };

/** Состояние выпадающего списка: поиск, клавиши ↑/↓/Enter/Esc, закрытие по клику снаружи. */
export function useModelPicker(models: string[], onPick: (v: string) => void) {
  const [open, setOpen] = useState(false);
  const [q, setQ] = useState("");
  const [idx, setIdx] = useState(0);
  const [kbd, setKbd] = useState(false);
  const box = useRef<HTMLDivElement>(null);

  const options = useMemo<Opt[]>(() => {
    const t = q.trim();
    const list = models
      .filter((m) => m.toLowerCase().includes(t.toLowerCase()))
      .map((m) => ({ value: m, label: m }));
    const head: Opt[] = t ? [] : [{ value: "", label: "Автоматически" }];
    const custom: Opt[] = t && !models.includes(t) ? [{ value: t, label: `Свой id: ${t}` }] : [];
    return [...head, ...custom, ...list];
  }, [models, q]);

  useEffect(() => {
    if (!open) return;
    const down = (e: MouseEvent) => {
      if (!box.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", down);
    return () => document.removeEventListener("mousedown", down);
  }, [open]);

  const toggle = () => {
    setQ("");
    setIdx(0);
    setOpen((o) => !o);
  };
  const pick = (v: string) => {
    onPick(v);
    setOpen(false);
  };
  const onKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      setOpen(false);
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      setKbd(true);
      const n = options.length;
      if (n) setIdx((i) => (i + (e.key === "ArrowDown" ? 1 : n - 1)) % n);
    } else if (e.key === "Enter") {
      e.preventDefault();
      const o = options[Math.min(idx, options.length - 1)];
      if (o) pick(o.value);
    }
  };
  const search = (v: string) => {
    setQ(v);
    setIdx(0);
  };
  return { open, q, idx, kbd, setKbd, box, options, toggle, pick, onKeyDown, search };
}

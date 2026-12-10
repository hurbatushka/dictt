import type { DictationState } from "../../shared/api";
import type { Look } from "../../shared/settings";

export type Frame = { t: number; level: number; state: DictationState; reduced: boolean };

const clamp = (n: number, a = 0, b = 1) => Math.min(b, Math.max(a, n));
export const ROWS = 5;

/** Положение подсветки при обработке: 0..1 слева направо, за краем между проходами. */
const sweep = (t: number, reduced: boolean) => (reduced ? 0.5 : ((t * 0.9) % 1.5) - 0.25);

function paintBars(cells: HTMLElement[], f: Frame) {
  const n = cells.length;
  const p = sweep(f.t, f.reduced);
  cells.forEach((el, i) => {
    const env = Math.sin((Math.PI * (i + 0.5)) / n);
    const jit = 0.5 + 0.5 * Math.sin(f.t * 8 + i * 2.3);
    const hl = Math.max(0, 1 - Math.abs(i / (n - 1) - p) * 3.5);
    let h = 0;
    let o = 1;
    if (f.state === "listening")
      h = 0.08 + 0.92 * clamp(f.level * 1.5) * (0.3 + 0.7 * env) * (0.55 + 0.45 * jit);
    else if (f.state === "processing") {
      h = 0.12 + 0.18 * hl;
      o = 0.35 + 0.65 * hl;
    } else if (f.state === "done") h = 0.55;
    el.style.height = `${(2.5 + h * 11).toFixed(1)}px`;
    el.style.opacity = o.toFixed(2);
  });
}

function paintMatrix(cells: HTMLElement[], f: Frame) {
  const cols = Math.round(cells.length / ROWS);
  const p = sweep(f.t, f.reduced);
  const ribbon = (r: number, y: number) => Math.max(0, 1 - Math.abs(r - y) / 0.85);
  cells.forEach((el, idx) => {
    const c = Math.floor(idx / ROWS);
    const r = idx % ROWS;
    const env = 0.45 + 0.55 * Math.sin((Math.PI * (c + 0.5)) / cols);
    let v = 0;
    if (f.state === "listening" || f.state === "processing") {
      const amp = f.state === "listening" ? 0.2 + 1.9 * clamp(f.level * 1.5) : 0.3;
      const y1 = 2 + amp * env * Math.sin(c * 0.55 + f.t * 5);
      const y2 = 2 + amp * env * 0.8 * Math.sin(c * 0.4 - f.t * 3.7 + 1.6);
      v = Math.max(ribbon(r, y1), ribbon(r, y2));
      if (f.state === "processing") {
        const hl = Math.max(0, 1 - Math.abs(c / (cols - 1) - p) * 4);
        v = Math.max(v * 0.5, hl * (1 - Math.abs(r - 2) / 2.5));
      }
    } else if (f.state === "done") v = 1;
    else if (f.state === "error") v = r === 2 ? 1 : 0;
    if (Math.abs(Number(el.dataset.v ?? -1) - v) > 0.02) {
      el.dataset.v = v.toFixed(2);
      el.style.setProperty("--on", v.toFixed(2));
    }
  });
}

function paintBlob(cells: HTMLElement[], f: Frame) {
  const ring = cells[0];
  if (!ring) return;
  let s = 1;
  if (f.state === "listening") s = 1 + 0.55 * clamp(f.level * 1.5);
  else if (f.state === "processing")
    s = f.reduced ? 1.2 : 1 + 0.2 * (0.5 + 0.5 * Math.sin(f.t * 4));
  else if (f.state === "done") s = 1.55;
  ring.style.transform = `scale(${s.toFixed(3)})`;
}

export const PAINTERS: Record<Look, (cells: HTMLElement[], f: Frame) => void> = {
  bars: paintBars,
  matrix: paintMatrix,
  blob: paintBlob,
};

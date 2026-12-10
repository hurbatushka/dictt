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

/** Шар в стиле AudioOrb: громкость раскладываем на три «полосы» с разной фазой. */
function paintOrb(cells: HTMLElement[], f: Frame) {
  const box = cells[0]?.parentElement;
  if (!box) return;
  let l = 0;
  let a = 0;
  let b = 0;
  let c = 0;
  if (f.state === "listening") {
    l = clamp(f.level * 1.6);
    a = l * (0.75 + 0.25 * Math.sin(f.t * 2.1));
    b = l * (0.55 + 0.45 * Math.sin(f.t * 3.4 + 1.2));
    c = l * (0.5 + 0.5 * Math.sin(f.t * 5.2 + 2.4));
  } else if (f.state === "processing") {
    const p = f.reduced ? 0.5 : 0.5 + 0.5 * Math.sin(f.t * 3);
    l = 0.15 + 0.15 * p;
    a = 0.3 + 0.3 * p;
    b = 0.3 + 0.3 * (1 - p);
    c = 0.25;
  } else if (f.state === "done") {
    l = 0.6;
    a = b = c = 0.7;
  }
  box.style.setProperty("--ol", l.toFixed(3));
  box.style.setProperty("--oa", a.toFixed(3));
  box.style.setProperty("--ob", b.toFixed(3));
  box.style.setProperty("--oc", c.toFixed(3));
}

/** Волна в духе Siri: три цветные синусоиды, сложенные в режиме screen. */
function paintWave(cells: HTMLElement[], f: Frame) {
  const cv = cells[0] as HTMLCanvasElement | undefined;
  if (!cv) return;
  const dpr = window.devicePixelRatio || 1;
  const w = cv.clientWidth;
  const h = cv.clientHeight;
  if (cv.width !== Math.round(w * dpr) || cv.height !== Math.round(h * dpr)) {
    cv.width = Math.round(w * dpr);
    cv.height = Math.round(h * dpr);
  }
  const ctx = cv.getContext("2d");
  if (!ctx) return;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, w, h);
  ctx.globalCompositeOperation = "lighter";
  const base = getComputedStyle(cv).getPropertyValue("--c").trim() || "255, 255, 255";
  const colors = [base, "255, 77, 141", "90, 216, 255"];
  let amp = 0.08;
  if (f.state === "listening") amp = 0.12 + 0.88 * clamp(f.level * 1.6);
  else if (f.state === "processing") amp = f.reduced ? 0.2 : 0.15 + 0.1 * Math.sin(f.t * 4);
  else if (f.state === "done") amp = 0.05;
  const mid = h / 2;
  colors.forEach((rgb, k) => {
    const speed = [3.2, -2.4, 4.1][k];
    const freq = [1.6, 2.3, 1.1][k];
    const scale = [1, 0.75, 0.6][k];
    ctx.beginPath();
    for (let x = 0; x <= w; x += 1) {
      const u = x / w;
      // огибающая: к краям волна затухает
      const env = Math.sin(Math.PI * u) ** 2;
      const y =
        mid + Math.sin(u * Math.PI * 2 * freq + f.t * speed + k) * env * amp * scale * (h / 2 - 1);
      if (x === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.strokeStyle = `rgba(${rgb}, ${k === 0 ? 0.95 : 0.7})`;
    ctx.lineWidth = k === 0 ? 1.6 : 1.2;
    ctx.shadowColor = `rgba(${rgb}, 0.8)`;
    ctx.shadowBlur = 4;
    ctx.stroke();
  });
}

/** Свечение по краям экрана: переливающаяся рамка, толщина от громкости. */
function paintEdge(cells: HTMLElement[], f: Frame) {
  const box = cells[0]?.parentElement;
  if (!box) return;
  let w = 0.25;
  if (f.state === "listening") w = 0.3 + 0.7 * clamp(f.level * 1.6);
  else if (f.state === "processing") w = f.reduced ? 0.35 : 0.3 + 0.15 * Math.sin(f.t * 4);
  else if (f.state === "done") w = 0.6;
  const prev = Number(box.dataset.w ?? 0);
  const next = prev + (w - prev) * 0.25;
  box.dataset.w = String(next);
  box.style.setProperty("--ew", next.toFixed(3));
  box.style.setProperty("--ang", `${f.reduced ? 0 : ((f.t * 40) % 360).toFixed(1)}deg`);
}

export const PAINTERS: Record<Look, (cells: HTMLElement[], f: Frame) => void> = {
  bars: paintBars,
  matrix: paintMatrix,
  blob: paintOrb,
  wave: paintWave,
  edge: paintEdge,
};

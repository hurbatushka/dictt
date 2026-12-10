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

const EDGE_PALETTE = ["255, 77, 141", "167, 123, 255", "90, 216, 255", "255, 196, 61"];

/** Многоцветный конический градиент вокруг центра экрана; яркость участков плывёт во времени. */
function flowGradient(
  ctx: CanvasRenderingContext2D,
  W: number,
  H: number,
  angle: number,
  colors: string[],
  t: number,
  phase: number,
) {
  const g = ctx.createConicGradient(angle, W / 2, H / 2);
  const n = colors.length;
  for (let i = 0; i <= n; i++) {
    const a = 0.45 + 0.55 * (0.5 + 0.5 * Math.sin(t * 0.6 + i * 1.9 + phase));
    g.addColorStop(i / n, `rgba(${colors[i % n]}, ${a.toFixed(3)})`);
  }
  return g;
}

/**
 * Мягкое свечение контура внутрь экрана: несколько проходов одной линии,
 * от широкого и прозрачного к узкому и яркому. Получается плавное затухание без «бусин».
 */
function glowStroke(
  ctx: CanvasRenderingContext2D,
  W: number,
  H: number,
  r: number,
  style: string | CanvasGradient,
  width: number,
  alpha: number,
  passes = 6,
) {
  ctx.strokeStyle = style;
  for (let i = 0; i < passes; i++) {
    const k = 1 - i / passes; // 1 → широко
    ctx.globalAlpha = Math.min(1, alpha * (0.25 + 0.75 * (1 - k) ** 1.5) * (4 / passes));
    // линия идёт по самому краю: внутрь экрана видна половина её толщины
    ctx.lineWidth = Math.max(1, width * 2 * k);
    ctx.beginPath();
    ctx.roundRect(0, 0, W, H, r);
    ctx.stroke();
  }
  ctx.globalAlpha = 1;
}

/**
 * Свечение по краям экрана. Четыре стиля (data-style на холсте):
 * aura — переливающийся многоцветный контур, comet — световой хвост бежит по контуру,
 * halo — ровный ореол выбранного цвета дышит с голосом, mist — широкая пастельная дымка.
 */
function paintEdge(cells: HTMLElement[], f: Frame) {
  const cv = cells[0] as HTMLCanvasElement | undefined;
  if (!cv) return;
  const w = cv.clientWidth;
  const h = cv.clientHeight;
  if (!w || !h) return;
  // свечение мягкое, полного разрешения не нужно: экономим на огромном холсте
  const k = Math.min(1, 1400 / Math.max(w, h));
  if (cv.width !== Math.round(w * k) || cv.height !== Math.round(h * k)) {
    cv.width = Math.round(w * k);
    cv.height = Math.round(h * k);
  }
  const ctx = cv.getContext("2d");
  if (!ctx) return;
  const W = cv.width;
  const H = cv.height;
  ctx.clearRect(0, 0, W, H);
  ctx.globalCompositeOperation = "lighter";
  ctx.lineJoin = "round";

  let energy = 0.2;
  if (f.state === "listening") energy = 0.25 + 0.75 * clamp(f.level * 1.6);
  else if (f.state === "processing") energy = f.reduced ? 0.3 : 0.3 + 0.12 * Math.sin(f.t * 3);
  else if (f.state === "done") energy = 0.5;
  const prev = Number(cv.dataset.e ?? 0);
  const e = prev + (energy - prev) * 0.12;
  cv.dataset.e = String(e);

  const base = getComputedStyle(cv).getPropertyValue("--c").trim() || "255, 255, 255";
  const size = Math.min(W, H);
  const r = Math.max(6, size * 0.025);
  const t = f.reduced ? 0 : f.t;
  const style = cv.dataset.style ?? "aura";

  if (style === "halo") {
    const breath = 0.85 + 0.15 * Math.sin(t * 1.4);
    glowStroke(ctx, W, H, r, `rgb(${base})`, size * (0.035 + 0.1 * e) * breath, 0.35 + 0.5 * e, 8);
    glowStroke(ctx, W, H, r, `rgb(${base})`, Math.max(1, size * 0.004), 0.5 + 0.4 * e, 1);
  } else if (style === "comet") {
    // фаза копится, чтобы скорость менялась плавно вместе с голосом
    const dt = Math.min(0.05, Math.max(0, f.t - Number(cv.dataset.t ?? f.t)));
    cv.dataset.t = String(f.t);
    const ph = (Number(cv.dataset.ph ?? 0) + dt * (0.5 + 2.6 * e)) % (Math.PI * 2);
    cv.dataset.ph = String(f.reduced ? 0 : ph);
    const tail = 0.18 + 0.22 * e;
    const g = ctx.createConicGradient(ph, W / 2, H / 2);
    for (const off of [0, 0.5]) {
      g.addColorStop(off, `rgba(${base}, 0)`);
      g.addColorStop(off + tail * 0.6, `rgba(${EDGE_PALETTE[2]}, 0.35)`);
      g.addColorStop(off + tail, `rgba(${base}, 1)`);
      g.addColorStop(Math.min(off + tail + 0.004, off + 0.5), `rgba(${base}, 0)`);
    }
    glowStroke(ctx, W, H, r, `rgb(${base})`, Math.max(1, size * 0.004), 0.12 + 0.1 * e, 1);
    glowStroke(ctx, W, H, r, g, size * (0.03 + 0.07 * e), 0.6 + 0.4 * e, 7);
    glowStroke(ctx, W, H, r, g, Math.max(1.2, size * 0.006), 1, 1);
  } else if (style === "mist") {
    const cols = [base, ...EDGE_PALETTE];
    const g1 = flowGradient(ctx, W, H, t * 0.12, cols, t, 0);
    const g2 = flowGradient(ctx, W, H, -t * 0.09 + 2, cols.slice().reverse(), t, 2.4);
    glowStroke(ctx, W, H, r, g1, size * (0.09 + 0.16 * e), 0.3 + 0.35 * e, 8);
    glowStroke(ctx, W, H, r, g2, size * (0.06 + 0.12 * e), 0.2 + 0.3 * e, 6);
  } else {
    const cols = [base, ...EDGE_PALETTE];
    const g1 = flowGradient(ctx, W, H, t * 0.35, cols, t, 0);
    const g2 = flowGradient(ctx, W, H, -t * 0.22 + 1.3, cols.slice(1).concat(base), t, 3.1);
    glowStroke(ctx, W, H, r, g1, size * (0.04 + 0.09 * e), 0.4 + 0.5 * e, 7);
    glowStroke(ctx, W, H, r, g2, size * (0.025 + 0.06 * e), 0.25 + 0.35 * e, 5);
    // тонкая яркая кромка
    glowStroke(ctx, W, H, r, g1, Math.max(1.2, size * 0.005), 0.8 + 0.2 * e, 1);
  }
}

export const PAINTERS: Record<Look, (cells: HTMLElement[], f: Frame) => void> = {
  bars: paintBars,
  matrix: paintMatrix,
  blob: paintOrb,
  wave: paintWave,
  edge: paintEdge,
};

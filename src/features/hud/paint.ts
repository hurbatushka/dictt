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
const SPECTRUM = ["255, 59, 78", "255, 196, 61", "47, 194, 91", "61, 160, 255", "157, 92, 255"];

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
    const a = 0.55 + 0.45 * (0.5 + 0.5 * Math.sin(t * 0.6 + i * 1.9 + phase));
    g.addColorStop(i / n, `rgba(${colors[i % n]}, ${a.toFixed(3)})`);
  }
  return g;
}

type Sides = "all" | "bottom";
const masks = new Map<string, HTMLCanvasElement>();
const scratches = new Map<string, HTMLCanvasElement>();

/**
 * Маска свечения: гауссова тень от рамки за краем холста падает внутрь экрана.
 * Затухание идеально плавное (без ступенек от отдельных обводок); маски кэшируются по размеру.
 */
function edgeMask(W: number, H: number, r: number, blur: number, sides: Sides) {
  // ступени по ~18 %: глазу не видно, а масок мало (каждая — целый холст в памяти)
  const q = Math.max(
    2,
    Math.round(1.18 ** Math.round(Math.log(Math.max(2, blur)) / Math.log(1.18))),
  );
  const key = `${W}x${H}:${r}:${q}:${sides}`;
  const hit = masks.get(key);
  if (hit) {
    // в конец очереди: давно не нужные маски уходят первыми
    masks.delete(key);
    masks.set(key, hit);
    return hit;
  }
  if (masks.size >= 40) {
    const oldest = masks.keys().next().value;
    if (oldest !== undefined) masks.delete(oldest);
  }
  const c = document.createElement("canvas");
  c.width = W;
  c.height = H;
  const x = c.getContext("2d");
  if (!x) return c;
  const pad = q * 4 + 10;
  x.shadowColor = "#fff";
  x.shadowBlur = q;
  x.fillStyle = "#fff";
  x.beginPath();
  if (sides === "bottom") {
    x.rect(-pad, H, W + pad * 2, pad);
  } else {
    x.rect(-pad, -pad, W + pad * 2, H + pad * 2);
    x.roundRect(0, 0, W, H, r);
  }
  // дважды: у одной тени на самом краю только половина яркости
  x.fill("evenodd");
  x.fill("evenodd");
  masks.set(key, c);
  return c;
}

/** Слой свечения: маска, окрашенная градиентом, добавляется к картинке со светом («lighter»). */
function glowLayer(
  ctx: CanvasRenderingContext2D,
  mask: HTMLCanvasElement,
  fill: string | CanvasGradient,
  alpha: number,
) {
  const W = ctx.canvas.width;
  const H = ctx.canvas.height;
  // свой рабочий холст на каждый размер: в настройках рядом рисуются превью разных размеров
  const sk = `${W}x${H}`;
  let scratch = scratches.get(sk);
  if (!scratch) {
    if (scratches.size >= 12) scratches.clear();
    scratch = document.createElement("canvas");
    scratch.width = W;
    scratch.height = H;
    scratches.set(sk, scratch);
  }
  const s = scratch.getContext("2d");
  if (!s) return;
  s.globalCompositeOperation = "copy";
  s.drawImage(mask, 0, 0);
  s.globalCompositeOperation = "source-in";
  s.fillStyle = fill;
  s.fillRect(0, 0, W, H);
  ctx.globalAlpha = Math.min(1, Math.max(0, alpha));
  ctx.drawImage(scratch, 0, 0);
  ctx.globalAlpha = 1;
}

/**
 * Свечение по краям экрана. Стили (data-style на холсте):
 * aura — переливающийся многоцветный контур, comet — световые хвосты бегут по контуру,
 * halo — ровный ореол выбранного цвета, mist — широкая пастельная дымка,
 * neon — тонкая яркая неоновая линия, horizon — зарево только снизу, растёт с голосом,
 * prism — быстро вращающийся спектр.
 */
function paintEdge(cells: HTMLElement[], f: Frame) {
  const cv = cells[0] as HTMLCanvasElement | undefined;
  if (!cv) return;
  const w = cv.clientWidth;
  const h = cv.clientHeight;
  if (!w || !h) return;
  // свечение мягкое: холст меньше экрана, браузер плавно растягивает его
  const k = Math.min(1, 800 / Math.max(w, h));
  if (cv.width !== Math.round(w * k) || cv.height !== Math.round(h * k)) {
    cv.width = Math.round(w * k);
    cv.height = Math.round(h * k);
  }
  const ctx = cv.getContext("2d");
  if (!ctx) return;
  const W = cv.width;
  const H = cv.height;
  ctx.globalCompositeOperation = "source-over";
  ctx.clearRect(0, 0, W, H);
  ctx.globalCompositeOperation = "lighter";

  let energy = 0.2;
  if (f.state === "listening") energy = 0.25 + 0.75 * clamp(f.level * 1.6);
  else if (f.state === "processing") energy = f.reduced ? 0.3 : 0.3 + 0.12 * Math.sin(f.t * 3);
  else if (f.state === "done") energy = 0.5;
  const prev = Number(cv.dataset.e ?? 0);
  const e = prev + (energy - prev) * 0.12;
  cv.dataset.e = String(e);

  const base = getComputedStyle(cv).getPropertyValue("--c").trim() || "255, 255, 255";
  const size = Math.min(W, H);
  const r = Math.max(4, size * 0.02);
  const t = f.reduced ? 0 : f.t;
  const style = cv.dataset.style ?? "aura";
  const mask = (blur: number, sides: Sides = "all") => edgeMask(W, H, r, blur, sides);
  const cols = [base, ...EDGE_PALETTE];

  if (style === "halo") {
    const breath = 0.85 + 0.15 * Math.sin(t * 1.4);
    glowLayer(ctx, mask(size * (0.04 + 0.1 * e) * breath), `rgb(${base})`, 0.55 + 0.45 * e);
    glowLayer(ctx, mask(size * 0.012), `rgb(${base})`, 0.35 + 0.3 * e);
  } else if (style === "comet") {
    // фаза копится, чтобы скорость менялась плавно вместе с голосом
    const dt = Math.min(0.05, Math.max(0, f.t - Number(cv.dataset.t ?? f.t)));
    cv.dataset.t = String(f.t);
    const ph = f.reduced ? 0 : (Number(cv.dataset.ph ?? 0) + dt * (0.5 + 2.6 * e)) % (Math.PI * 2);
    cv.dataset.ph = String(ph);
    const tail = 0.18 + 0.22 * e;
    const g = ctx.createConicGradient(ph, W / 2, H / 2);
    for (const off of [0, 0.5]) {
      g.addColorStop(off, `rgba(${base}, 0)`);
      g.addColorStop(off + tail * 0.6, `rgba(${EDGE_PALETTE[2]}, 0.4)`);
      g.addColorStop(off + tail, `rgba(${base}, 1)`);
      g.addColorStop(Math.min(off + tail + 0.01, off + 0.5), `rgba(${base}, 0)`);
    }
    glowLayer(ctx, mask(size * 0.015), `rgb(${base})`, 0.12 + 0.1 * e);
    glowLayer(ctx, mask(size * (0.03 + 0.06 * e)), g, 0.8 + 0.2 * e);
    glowLayer(ctx, mask(size * 0.01), g, 1);
  } else if (style === "mist") {
    const g1 = flowGradient(ctx, W, H, t * 0.12, cols, t, 0);
    const g2 = flowGradient(ctx, W, H, -t * 0.09 + 2, cols.slice().reverse(), t, 2.4);
    glowLayer(ctx, mask(size * (0.12 + 0.16 * e)), g1, 0.45 + 0.35 * e);
    glowLayer(ctx, mask(size * (0.07 + 0.1 * e)), g2, 0.3 + 0.3 * e);
  } else if (style === "neon") {
    const flicker = f.reduced ? 1 : 0.92 + 0.08 * Math.sin(t * 9) * Math.sin(t * 2.3);
    glowLayer(ctx, mask(size * 0.006), `rgb(${base})`, flicker);
    glowLayer(ctx, mask(size * 0.006), `rgb(${base})`, flicker);
    glowLayer(ctx, mask(size * (0.025 + 0.05 * e)), `rgb(${EDGE_PALETTE[0]})`, 0.4 + 0.5 * e);
  } else if (style === "horizon") {
    const g = ctx.createLinearGradient(0, 0, W, 0);
    const n = cols.length;
    for (let i = 0; i <= n; i++) {
      const a = 0.6 + 0.4 * Math.sin(t * 0.8 + i * 1.7);
      g.addColorStop(i / n, `rgba(${cols[(i + Math.floor(t * 0.2)) % n]}, ${a.toFixed(3)})`);
    }
    glowLayer(ctx, mask(size * (0.08 + 0.3 * e), "bottom"), g, 0.6 + 0.4 * e);
    glowLayer(ctx, mask(size * 0.02, "bottom"), `rgb(${base})`, 0.3 + 0.4 * e);
  } else if (style === "prism") {
    const g = flowGradient(ctx, W, H, t * 1.1, SPECTRUM, t, 0);
    glowLayer(ctx, mask(size * (0.04 + 0.08 * e)), g, 0.7 + 0.3 * e);
    glowLayer(ctx, mask(size * 0.012), g, 0.9);
  } else {
    const g1 = flowGradient(ctx, W, H, t * 0.35, cols, t, 0);
    const g2 = flowGradient(ctx, W, H, -t * 0.22 + 1.3, cols.slice(1).concat(base), t, 3.1);
    glowLayer(ctx, mask(size * (0.05 + 0.1 * e)), g1, 0.6 + 0.4 * e);
    glowLayer(ctx, mask(size * (0.025 + 0.04 * e)), g2, 0.45 + 0.35 * e);
    glowLayer(ctx, mask(size * 0.01), g1, 0.8);
  }
}

export const PAINTERS: Record<Look, (cells: HTMLElement[], f: Frame) => void> = {
  bars: paintBars,
  matrix: paintMatrix,
  blob: paintOrb,
  wave: paintWave,
  edge: paintEdge,
};

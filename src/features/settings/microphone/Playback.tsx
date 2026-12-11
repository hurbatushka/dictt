import { useEffect, useRef, useState } from "react";

const fmt = (s: number) =>
  Number.isFinite(s)
    ? `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`
    : "0:00";

function PlayIcon({ playing }: { playing: boolean }) {
  return playing ? (
    <svg width="14" height="14" viewBox="0 0 24 24" aria-hidden="true">
      <rect x="6" y="5" width="4" height="14" rx="1.2" fill="currentColor" />
      <rect x="14" y="5" width="4" height="14" rx="1.2" fill="currentColor" />
    </svg>
  ) : (
    <svg width="14" height="14" viewBox="0 0 24 24" aria-hidden="true">
      <path
        d="M8 5.5v13a1 1 0 0 0 1.5.86l10.5-6.5a1 1 0 0 0 0-1.72L9.5 4.64A1 1 0 0 0 8 5.5z"
        fill="currentColor"
      />
    </svg>
  );
}

/** Прослушивание записи проверки: своя кнопка и дорожка вместо системного плеера. */
export function Playback({ url }: { url: string }) {
  const audio = useRef<HTMLAudioElement | null>(null);
  const [playing, setPlaying] = useState(false);
  const [time, setTime] = useState(0);
  const [dur, setDur] = useState(0);

  useEffect(() => {
    const a = new Audio(url);
    audio.current = a;
    const tick = () => setTime(a.currentTime);
    const meta = () => setDur(a.duration);
    const end = () => {
      setPlaying(false);
      setTime(0);
    };
    a.addEventListener("timeupdate", tick);
    a.addEventListener("loadedmetadata", meta);
    a.addEventListener("ended", end);
    let raf = 0;
    const loop = () => {
      setTime(a.currentTime);
      raf = requestAnimationFrame(loop);
    };
    const play = () => {
      raf = requestAnimationFrame(loop);
    };
    const pause = () => cancelAnimationFrame(raf);
    a.addEventListener("play", play);
    a.addEventListener("pause", pause);
    return () => {
      cancelAnimationFrame(raf);
      a.pause();
      a.removeAttribute("src");
      a.load();
      audio.current = null;
    };
  }, [url]);

  const toggle = () => {
    const a = audio.current;
    if (!a) return;
    if (a.paused) {
      void a.play().then(() => setPlaying(true));
    } else {
      a.pause();
      setPlaying(false);
    }
  };
  const seek = (x: number, w: number) => {
    const a = audio.current;
    if (!a || !dur) return;
    a.currentTime = Math.max(0, Math.min(1, x / w)) * dur;
    setTime(a.currentTime);
  };
  const p = dur ? time / dur : 0;

  return (
    <div className="mic__play">
      <button
        type="button"
        className="mic__play-btn"
        aria-label={playing ? "Пауза" : "Прослушать запись"}
        onClick={toggle}
      >
        <PlayIcon playing={playing} />
      </button>
      <div
        className="mic__seek"
        role="slider"
        tabIndex={0}
        aria-label="Позиция в записи"
        aria-valuemin={0}
        aria-valuemax={Math.round(dur)}
        aria-valuenow={Math.round(time)}
        onPointerDown={(e) => {
          const r = e.currentTarget.getBoundingClientRect();
          seek(e.clientX - r.left, r.width);
        }}
        onKeyDown={(e) => {
          const a = audio.current;
          if (!a || !dur) return;
          if (e.key === "ArrowRight") a.currentTime = Math.min(dur, a.currentTime + 0.5);
          else if (e.key === "ArrowLeft") a.currentTime = Math.max(0, a.currentTime - 0.5);
          else return;
          e.preventDefault();
          setTime(a.currentTime);
        }}
      >
        <span className="mic__seek-fill" style={{ width: `${p * 100}%` }} />
        <span className="mic__seek-knob" style={{ left: `${p * 100}%` }} />
      </div>
      <span className="mic__time">
        {fmt(time)} / {fmt(dur)}
      </span>
    </div>
  );
}

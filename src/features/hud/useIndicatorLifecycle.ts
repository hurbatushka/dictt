import { useEffect, useRef, useState } from "react";
import type { DictationState } from "../../shared/api";

/** Когда капсулу показывать, а когда убирать (done/error показываются чуть дольше). */
export function useLifecycle(state: DictationState, demo: boolean) {
  const [exiting, setExiting] = useState(!demo);
  const [enterKey, setEnterKey] = useState(0);
  const was = useRef(exiting);
  was.current = exiting;

  useEffect(() => {
    if (demo) return setExiting(false);
    if (state === "listening" || state === "processing") {
      if (was.current) setEnterKey((k) => k + 1);
      return setExiting(false);
    }
    if (state === "done" || state === "error") {
      const id = window.setTimeout(() => setExiting(true), state === "done" ? 320 : 900);
      return () => window.clearTimeout(id);
    }
    setExiting(true);
  }, [state, demo]);

  return { exiting, enterKey };
}

/** Секунды с начала записи; во время обработки значение замирает. */
export function useElapsed(state: DictationState) {
  const [sec, setSec] = useState(0);
  useEffect(() => {
    if (state !== "listening") return;
    const start = Date.now();
    setSec(0);
    const id = window.setInterval(() => setSec(Math.floor((Date.now() - start) / 1000)), 250);
    return () => window.clearInterval(id);
  }, [state]);
  return `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, "0")}`;
}

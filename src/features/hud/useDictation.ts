import { useEffect, useState } from "react";
import { type DictationState, listen } from "../../shared/api";

/** Состояние и громкость диктовки из событий Rust. */
export function useDictation() {
  const [state, setState] = useState<DictationState>("idle");
  const [level, setLevel] = useState(0);

  useEffect(() => {
    let dead = false;
    const offs: (() => void)[] = [];
    const keep = (p: Promise<() => void>) =>
      p.then((u) => {
        if (dead) u();
        else offs.push(u);
      });
    keep(listen("dictation://state", (e) => setState(e.state)));
    keep(listen("dictation://level", (e) => setLevel(e.level)));
    return () => {
      dead = true;
      for (const u of offs) u();
    };
  }, []);

  return { state, level: state === "listening" ? level : 0 };
}

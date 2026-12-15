import { useCallback, useEffect, useRef, useState } from "react";
import { api, listen } from "./api";
import { DEFAULT_SETTINGS, type Settings } from "./settings";

export type UpdateSettings = (patch: Partial<Settings>, opts?: { debounce?: boolean }) => void;

/** Настройки с мгновенным локальным обновлением, сохранением через set_settings и подпиской на settings://changed. */
export function useSettings() {
  const [settings, setSettings] = useState<Settings>(DEFAULT_SETTINGS);
  /** настройки уже прочитаны с диска: до этого видны значения по умолчанию */
  const [loaded, setLoaded] = useState(false);
  const latest = useRef(settings);
  const timer = useRef<number>(0);
  // поля, изменённые здесь и ещё не сохранённые: пришедшие извне изменения их не затирают,
  // а остальное (например, слово из «Добавить в словарь?») подхватывается
  const pending = useRef<Partial<Settings>>({});

  const apply = useCallback((next: Settings) => {
    latest.current = next;
    setSettings(next);
  }, []);

  useEffect(() => {
    let off = () => {};
    let dead = false;
    api.getSettings().then((s) => {
      if (dead) return;
      apply(s);
      setLoaded(true);
    });
    listen("settings://changed", (s) => {
      apply(timer.current ? { ...s, ...pending.current } : s);
    }).then((u) => {
      if (dead) u();
      else off = u;
    });
    return () => {
      dead = true;
      off();
    };
  }, [apply]);

  const update = useCallback<UpdateSettings>(
    (patch, opts) => {
      apply({ ...latest.current, ...patch });
      pending.current = { ...pending.current, ...patch };
      window.clearTimeout(timer.current);
      const save = () => {
        timer.current = 0;
        pending.current = {};
        api.setSettings(latest.current);
      };
      if (opts?.debounce) timer.current = window.setTimeout(save, 200);
      else save();
    },
    [apply],
  );

  return { settings, update, loaded };
}

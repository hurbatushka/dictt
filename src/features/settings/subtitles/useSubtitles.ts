import { useCallback, useEffect, useState } from "react";
import { api, listen, type SubtitlesStatus } from "../../../shared/api";

export type SubtitlesApi = ReturnType<typeof useSubtitles>;

/** Субтитры: включены ли, есть ли модель перевода, загрузка и ошибка. */
export function useSubtitles() {
  const [status, setStatus] = useState<SubtitlesStatus>({
    running: false,
    modelReady: false,
    downloadMb: 0,
    diskMb: 0,
  });
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let dead = false;
    const offs: (() => void)[] = [];
    const on = (p: Promise<() => void>) => p.then((u) => (dead ? u() : offs.push(u)));
    api.subtitlesStatus().then((s) => {
      if (dead) return;
      setStatus(s);
      setError(s.error ?? null);
    });
    on(
      listen("subtitles://status", (s) => {
        setStatus(s);
        setError(s.error ?? null);
      }),
    );
    on(listen("subtitles://progress", (p) => setProgress(p.total ? p.done / p.total : 0)));
    on(listen("subtitles://error", (e) => setError(e)));
    return () => {
      dead = true;
      for (const u of offs) u();
    };
  }, []);

  const toggle = useCallback(async (on: boolean) => {
    setBusy(true);
    setError(null);
    try {
      setStatus(await api.setSubtitles(on));
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }, []);

  const download = useCallback(async () => {
    setError(null);
    setProgress(0);
    try {
      setStatus(await api.downloadSubtitlesModel());
    } catch (e) {
      setError(String(e));
    } finally {
      setProgress(null);
    }
  }, []);

  const remove = useCallback(async () => {
    setError(null);
    try {
      setStatus(await api.removeSubtitlesModel());
    } catch (e) {
      setError(String(e));
    }
  }, []);

  return { status, busy, progress, error, toggle, download, remove };
}

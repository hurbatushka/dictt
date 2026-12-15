import { useCallback, useEffect, useState } from "react";
import { api, listen, type UpdateInfo } from "../../../shared/api";

export type Progress = { downloaded: number; total: number | null };

/** Проверка и установка обновлений. Состояние живёт в окне настроек: метка в сайдбаре читает его же. */
export function useUpdater() {
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [checking, setChecking] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let dead = false;
    const offs: (() => void)[] = [];
    const keep = (p: Promise<() => void>) =>
      p.then((u) => {
        if (dead) u();
        else offs.push(u);
      });
    keep(
      listen("update://available", (e) =>
        setInfo((prev) => ({ ...prev, ...e, status: "available" })),
      ),
    );
    // проверка в фоне могла найти обновление ещё до того, как открылось окно
    api.pendingUpdate().then((p) => {
      if (!dead && p) setInfo((prev) => prev ?? p);
    });
    keep(listen("update://progress", setProgress));
    keep(
      listen("update://error", (e) => {
        setInstalling(false);
        setProgress(null);
        setError(e.message);
      }),
    );
    return () => {
      dead = true;
      for (const u of offs) u();
    };
  }, []);

  const check = useCallback(async () => {
    setChecking(true);
    setError(null);
    try {
      setInfo(await api.checkUpdate());
    } catch (e) {
      setInfo({ status: "error", message: String(e) });
    } finally {
      setChecking(false);
    }
  }, []);

  const install = useCallback(async () => {
    setInstalling(true);
    setProgress(null);
    setError(null);
    try {
      await api.installUpdate();
    } catch (e) {
      setInstalling(false);
      setError(String(e));
    }
  }, []);

  return { info, checking, installing, progress, error, check, install };
}

export type Updater = ReturnType<typeof useUpdater>;

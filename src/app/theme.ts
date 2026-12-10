import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useSyncExternalStore } from "react";

export type Theme = "system" | "light" | "dark";
const KEY = "dictt.theme";
const subs = new Set<() => void>();

const read = (): Theme => {
  const v = localStorage.getItem(KEY);
  return v === "light" || v === "dark" ? v : "system";
};

export function setTheme(t: Theme) {
  localStorage.setItem(KEY, t);
  for (const f of subs) f();
}

const subscribe = (f: () => void) => {
  subs.add(f);
  return () => subs.delete(f);
};

/** Выбранная тема окна настроек: «как в системе», светлая или тёмная. */
export function useTheme() {
  const theme = useSyncExternalStore(subscribe, read);
  return { theme, setTheme };
}

/** Красит документ и заголовок окна по выбранной теме; вызывается один раз в окне настроек. */
export function useApplyTheme() {
  const { theme } = useTheme();
  useEffect(() => {
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const apply = () => {
      const light = theme === "light" || (theme === "system" && mq.matches);
      document.documentElement.dataset.theme = light ? "light" : "dark";
    };
    apply();
    mq.addEventListener("change", apply);
    if ("__TAURI_INTERNALS__" in window)
      getCurrentWindow()
        .setTheme(theme === "system" ? null : theme)
        .catch(() => {});
    return () => mq.removeEventListener("change", apply);
  }, [theme]);
}

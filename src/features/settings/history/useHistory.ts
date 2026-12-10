import { useCallback, useEffect, useState } from "react";
import { api, type HistoryEntry, listen } from "../../../shared/api";

export type HistoryApi = ReturnType<typeof useHistory>;

/** Список истории: загрузка, живое добавление через history://added, удаление и очистка. */
export function useHistory() {
  const [items, setItems] = useState<HistoryEntry[]>([]);

  useEffect(() => {
    let off = () => {};
    let dead = false;
    api.getHistory().then((list) => !dead && setItems(list));
    listen("history://added", (e) => {
      setItems((prev) => (prev.some((x) => x.id === e.id) ? prev : [e, ...prev]));
    }).then((u) => {
      if (dead) u();
      else off = u;
    });
    return () => {
      dead = true;
      off();
    };
  }, []);

  const remove = useCallback((id: number) => {
    setItems((prev) => prev.filter((x) => x.id !== id));
    api.deleteHistoryItem(id);
  }, []);

  const clear = useCallback(() => {
    setItems([]);
    api.clearHistory();
  }, []);

  return { items, remove, clear };
}

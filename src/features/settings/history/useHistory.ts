import { useCallback, useEffect, useState } from "react";
import { api, type HistoryEntry, type HistoryKind, listen } from "../../../shared/api";

export type HistoryApi = ReturnType<typeof useHistory>;

const EVENT = { dictated: "history://added", copied: "clipboard://added" } as const;

/** Один список истории: загрузка, живое добавление, удаление и очистка. */
export function useHistory(kind: HistoryKind) {
  const [items, setItems] = useState<HistoryEntry[]>([]);

  useEffect(() => {
    let off = () => {};
    let dead = false;
    api.getHistory(kind).then((list) => !dead && setItems(list));
    listen(EVENT[kind], (e) => {
      // скопировали то же ещё раз: запись поднимается наверх, а не дублируется
      setItems((prev) => [e, ...prev.filter((x) => x.id !== e.id && x.text !== e.text)]);
    }).then((u) => {
      if (dead) u();
      else off = u;
    });
    return () => {
      dead = true;
      off();
    };
  }, [kind]);

  const remove = useCallback(
    (id: number) => {
      setItems((prev) => prev.filter((x) => x.id !== id));
      api.deleteHistoryItem(kind, id);
    },
    [kind],
  );

  const clear = useCallback(() => {
    setItems([]);
    api.clearHistory(kind);
  }, [kind]);

  return { items, remove, clear };
}

import { useCallback, useEffect, useState } from "react";
import { api } from "../../../shared/api";
import type { AiProvider } from "../../../shared/settings";

// последний ответ по каждому сервису: при новом заходе в раздел блок модели сразу нужного вида
const seen = new Map<AiProvider, boolean>();

/** Есть ли ключ в связке ключей. Сам ключ никогда не читается. */
export function useAiKey(provider: AiProvider) {
  const [stored, setStored] = useState(() => seen.get(provider) ?? false);
  // ответ связки ключей уже пришёл: до него не знаем, настроен ли сервис
  const [known, setKnown] = useState(() => seen.has(provider));
  useEffect(() => {
    let dead = false;
    setStored(seen.get(provider) ?? false);
    setKnown(seen.has(provider));
    api.hasAiKey(provider).then((v) => {
      seen.set(provider, v);
      if (dead) return;
      setStored(v);
      setKnown(true);
    });
    return () => {
      dead = true;
    };
  }, [provider]);

  const save = useCallback(
    async (key: string) => {
      await api.setAiKey(provider, key.trim());
      const v = await api.hasAiKey(provider);
      seen.set(provider, v);
      setStored(v);
    },
    [provider],
  );
  const remove = useCallback(async () => {
    await api.setAiKey(provider, "");
    seen.set(provider, false);
    setStored(false);
  }, [provider]);
  return { stored, known, save, remove };
}

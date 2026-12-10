import { useCallback, useEffect, useState } from "react";
import { api } from "../../../shared/api";
import type { AiProvider } from "../../../shared/settings";

/** Есть ли ключ в связке ключей. Сам ключ никогда не читается. */
export function useAiKey(provider: AiProvider) {
  const [stored, setStored] = useState(false);
  useEffect(() => {
    let dead = false;
    setStored(false);
    api.hasAiKey(provider).then((v) => !dead && setStored(v));
    return () => {
      dead = true;
    };
  }, [provider]);

  const save = useCallback(
    async (key: string) => {
      await api.setAiKey(provider, key.trim());
      setStored(await api.hasAiKey(provider));
    },
    [provider],
  );
  const remove = useCallback(async () => {
    await api.setAiKey(provider, "");
    setStored(false);
  }, [provider]);
  return { stored, save, remove };
}

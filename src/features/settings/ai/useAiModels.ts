import { useEffect, useState } from "react";
import { api } from "../../../shared/api";
import type { AiProvider } from "../../../shared/settings";

type State = { models: string[]; loading: boolean; error: string };

/** Список моделей сервиса; перезагружается при смене сервиса, ключа или адреса. */
export function useAiModels(provider: AiProvider, ready: boolean, baseUrl: string) {
  const [st, setSt] = useState<State>({ models: [], loading: false, error: "" });
  // biome-ignore lint/correctness/useExhaustiveDependencies: baseUrl нужен как триггер перезагрузки
  useEffect(() => {
    if (!ready) {
      setSt({ models: [], loading: false, error: "" });
      return;
    }
    let dead = false;
    setSt((s) => ({ ...s, loading: true, error: "" }));
    api
      .listAiModels(provider)
      .then((models) => !dead && setSt({ models, loading: false, error: "" }))
      .catch((e) => !dead && setSt({ models: [], loading: false, error: String(e) }));
    return () => {
      dead = true;
    };
  }, [provider, ready, baseUrl]);
  return st;
}

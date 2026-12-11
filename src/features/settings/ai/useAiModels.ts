import { useEffect, useState } from "react";
import { api } from "../../../shared/api";
import type { AiProvider } from "../../../shared/settings";

type State = { models: string[]; loading: boolean; error: string };

/** Список моделей сервиса; перезагружается при смене сервиса, ключа или адреса. */
export function useAiModels(provider: AiProvider, ready: boolean, baseUrl: string) {
  const [st, setSt] = useState<State>({ models: [], loading: false, error: "" });
  useEffect(() => {
    if (!ready) {
      setSt({ models: [], loading: false, error: "" });
      return;
    }
    let dead = false;
    setSt((s) => ({ ...s, loading: true, error: "" }));
    // адрес набирают по буквам: спрашиваем, когда ввод на полсекунды затих
    const t = setTimeout(() => {
      api
        .listAiModels(provider, baseUrl)
        .then((models) => !dead && setSt({ models, loading: false, error: "" }))
        .catch((e) => !dead && setSt({ models: [], loading: false, error: String(e) }));
    }, 500);
    return () => {
      dead = true;
      clearTimeout(t);
    };
  }, [provider, ready, baseUrl]);
  return st;
}

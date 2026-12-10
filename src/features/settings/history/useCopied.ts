import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../../../shared/api";

/** Копирует текст и на 1.2 с помечает запись как скопированную. */
export function useCopied() {
  const [copiedId, setCopiedId] = useState<number | null>(null);
  const timer = useRef(0);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const copy = useCallback((id: number, text: string) => {
    api.copyText(text).then(
      () => {
        setCopiedId(id);
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => setCopiedId(null), 1200);
      },
      () => {},
    );
  }, []);

  return { copiedId, copy };
}

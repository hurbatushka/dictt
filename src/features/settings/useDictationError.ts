import { useEffect, useState } from "react";
import { listen } from "../../shared/api";

/** Keep the last error visible after the short-lived recording indicator hides. */
export function useDictationError() {
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let dead = false;
    let off = () => {};
    listen("dictation://state", (event) => {
      if (event.state === "error") setError(event.message ?? "Не удалось выполнить диктовку");
      else if (event.state === "listening") setError(null);
    }).then((unsubscribe) => {
      if (dead) unsubscribe();
      else off = unsubscribe;
    });
    return () => {
      dead = true;
      off();
    };
  }, []);
  return error;
}

import { useEffect, useState } from "react";
import { api, listen } from "../../shared/api";
import "./suggest.css";

type Pair = { from: string; to: string };

/** Карточка «Добавить в словарь?» после того, как человек поправил вставленное слово. */
export function useSuggestion(listening: boolean) {
  const [pair, setPair] = useState<Pair | null>(null);
  useEffect(() => {
    const off = listen("dictionary://suggest", setPair);
    return () => {
      off.then((u) => u());
    };
  }, []);
  // новая диктовка важнее подсказки
  useEffect(() => {
    if (listening) setPair(null);
  }, [listening]);
  return { pair, close: () => setPair(null) };
}

export function SuggestionCard({ pair, onClose }: { pair: Pair; onClose: () => void }) {
  const answer = (accept: boolean) => {
    onClose();
    api.answerSuggestion(accept, pair.from, pair.to).catch(() => {});
  };
  // сама уходит через 12 секунд
  // biome-ignore lint/correctness/useExhaustiveDependencies: таймер на одну подсказку
  useEffect(() => {
    const t = setTimeout(() => answer(false), 12_000);
    return () => clearTimeout(t);
  }, [pair]);

  return (
    <div className="sugg" role="dialog" aria-label="Добавить в словарь">
      <div className="sugg__text">
        <span className="sugg__title">Добавить в словарь?</span>
        <span className="sugg__pair">
          <span className="sugg__from">{pair.from}</span>
          <span aria-hidden="true">→</span>
          <span className="sugg__to">{pair.to}</span>
        </span>
      </div>
      <button type="button" className="sugg__btn" onClick={() => answer(false)}>
        Нет
      </button>
      <button type="button" className="sugg__btn sugg__btn--yes" onClick={() => answer(true)}>
        Добавить
      </button>
    </div>
  );
}

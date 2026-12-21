import { useEffect, useState } from "react";
import { api } from "../../../shared/api";
import { Button, Switch } from "../../../shared/ds";
import type { AiSettings } from "../../../shared/settings";
import { RowGroup } from "../RowGroup";

const plural = (n: number) => {
  const d = n % 10;
  const h = n % 100;
  if (d === 1 && h !== 11) return "ответ";
  if (d >= 2 && d <= 4 && (h < 12 || h > 14)) return "ответа";
  return "ответов";
};

/** Кэш ответов (у dictt) и кэш промпта (у сервиса) — каждый своим переключателем. */
export function CacheBlock({
  ai,
  patch,
}: {
  ai: AiSettings;
  patch: (p: Partial<AiSettings>) => void;
}) {
  const [count, setCount] = useState<number | null>(null);
  useEffect(() => {
    api.aiCacheCount().then(setCount);
  }, []);

  return (
    <RowGroup
      title="Кэш"
      rows={[
        {
          label: "Запоминать ответы",
          caption:
            "Тот же текст в том же режиме получает сохранённый ответ сразу, без запроса и без оплаты. Хранится на этом компьютере 30 дней.",
          control: (
            <Switch
              aria-label="Запоминать ответы"
              checked={ai.cache}
              onCheckedChange={(cache) => patch({ cache })}
            />
          ),
        },
        {
          label: "Кэш промпта у сервиса",
          caption:
            "Сервис запоминает постоянную часть запроса — инструкции и словарь, — и следующие запросы дешевле и быстрее. Заметно при длинном словаре или своих промптах; работает у Anthropic*, OpenAI, Gemini и Claude через OpenRouter*. * Кэш живёт 5 минут, а запись в него на 25% дороже: если диктовать реже, эта часть запроса выходит дороже, а не дешевле.",
          control: (
            <Switch
              aria-label="Кэш промпта у сервиса"
              checked={ai.promptCache}
              onCheckedChange={(promptCache) => patch({ promptCache })}
            />
          ),
        },
        {
          label: "Сохранённые ответы",
          caption: count === null ? "…" : count === 0 ? "Пусто" : `${count} ${plural(count)}`,
          control: (
            <Button
              variant="secondary"
              size="sm"
              disabled={!count}
              onClick={() => {
                api.clearAiCache();
                setCount(0);
              }}
            >
              Очистить
            </Button>
          ),
        },
      ]}
    />
  );
}

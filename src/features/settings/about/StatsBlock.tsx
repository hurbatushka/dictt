import { useEffect, useState } from "react";
import { api, type Stats } from "../../../shared/api";
import { Text } from "../../../shared/ds";

/** Средняя скорость набора на клавиатуре, слов в минуту. */
const TYPING_WPM = 40;
const DAYS = 14;

const num = (n: number) => n.toLocaleString("ru-RU");

function duration(min: number) {
  const m = Math.round(min);
  if (m < 60) return `${m} мин`;
  const h = Math.floor(m / 60);
  return m % 60 ? `${h} ч ${m % 60} мин` : `${h} ч`;
}

function plural(n: number, one: string, few: string, many: string) {
  const a = n % 100;
  const b = n % 10;
  if (a >= 11 && a <= 14) return many;
  if (b === 1) return one;
  if (b >= 2 && b <= 4) return few;
  return many;
}

function lastDays(days: Record<string, number>) {
  const out: { day: string; words: number }[] = [];
  for (let i = DAYS - 1; i >= 0; i--) {
    const d = new Date(Date.now() - i * 86_400_000);
    const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    out.push({ day: key, words: days[key] ?? 0 });
  }
  return out;
}

/** Сколько надиктовано и сколько времени это сэкономило по сравнению с набором. */
export function StatsBlock() {
  const [s, setS] = useState<Stats | null>(null);
  useEffect(() => {
    api.getStats().then(setS, () => setS(null));
  }, []);
  if (!s || s.words === 0) return null;

  const speaking = s.speakingMs / 60_000;
  const saved = Math.max(0, s.words / TYPING_WPM - speaking);
  const pace = speaking > 0.5 ? Math.round(s.words / speaking) : 0;
  const recent = lastDays(s.days);
  const week = recent.slice(-7).reduce((a, d) => a + d.words, 0);
  const top = Math.max(1, ...recent.map((d) => d.words));

  return (
    <div className="stats">
      <Text weight="semibold">Статистика</Text>
      <div className="card stats__tiles">
        <div className="stats__tile">
          <span className="stats__value">{num(s.words)}</span>
          <Text size="xs" tone={3}>
            {plural(s.words, "слово надиктовано", "слова надиктовано", "слов надиктовано")}
          </Text>
        </div>
        <div className="stats__tile">
          <span className="stats__value">≈ {duration(saved)}</span>
          <Text size="xs" tone={3}>
            сэкономлено против набора
          </Text>
        </div>
        <div className="stats__tile">
          <span className="stats__value">{num(week)}</span>
          <Text size="xs" tone={3}>
            {plural(week, "слово", "слова", "слов")} за неделю
          </Text>
        </div>
      </div>
      <div className="stats__bars" role="img" aria-label={`Слов по дням за ${DAYS} дней`}>
        {recent.map((d) => (
          <span
            key={d.day}
            className="stats__bar"
            style={{ height: `${Math.max(4, (d.words / top) * 100)}%` }}
            data-empty={d.words === 0}
            title={`${d.day.slice(8)}.${d.day.slice(5, 7)}: ${num(d.words)}`}
          />
        ))}
      </div>
      <Text size="xs" tone={3}>
        {num(s.dictations)} {plural(s.dictations, "диктовка", "диктовки", "диктовок")}
        {pace > 0 && ` · вы говорите ${pace} слов в минуту, печатают в среднем ${TYPING_WPM}`}
        {s.since && ` · с ${s.since.slice(8)}.${s.since.slice(5, 7)}.${s.since.slice(0, 4)}`}
      </Text>
    </div>
  );
}

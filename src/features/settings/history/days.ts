import type { HistoryEntry } from "../../../shared/api";

export type DayGroup = { key: string; label: string; items: HistoryEntry[] };

const dayStart = (t: number) => {
  const d = new Date(t);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
};

const dayLabel = (start: number, today: number) => {
  const diff = Math.round((today - start) / 86_400_000);
  if (diff === 0) return "Сегодня";
  if (diff === 1) return "Вчера";
  const d = new Date(start);
  const sameYear = d.getFullYear() === new Date(today).getFullYear();
  return d.toLocaleDateString("ru-RU", {
    day: "numeric",
    month: "long",
    ...(sameYear ? {} : { year: "numeric" }),
  });
};

/** Группирует записи (уже от новых к старым) по дням. */
export function groupByDay(items: HistoryEntry[]): DayGroup[] {
  const today = dayStart(Date.now());
  const groups: DayGroup[] = [];
  for (const e of items) {
    const start = dayStart(e.at);
    const last = groups[groups.length - 1];
    if (last && last.key === String(start)) last.items.push(e);
    else groups.push({ key: String(start), label: dayLabel(start, today), items: [e] });
  }
  return groups;
}

export const formatTime = (at: number) =>
  new Date(at).toLocaleTimeString("ru-RU", { hour: "2-digit", minute: "2-digit" });

import { useMemo, useState } from "react";
import { IconSearch, Input, Switch, Text } from "../../../shared/ds";
import { RowGroup } from "../RowGroup";
import { Section, type SectionProps } from "../Section";
import { ClearFooter } from "./ClearFooter";
import { DayCard } from "./DayCard";
import { groupByDay } from "./days";
import { useCopied } from "./useCopied";
import type { HistoryApi } from "./useHistory";
import "./history.css";

export function HistorySection({
  settings,
  update,
  history,
}: SectionProps & { history: HistoryApi }) {
  const [query, setQuery] = useState("");
  const { copiedId, copy } = useCopied();
  const { items, remove, clear } = history;

  const groups = useMemo(() => {
    const q = query.trim().toLowerCase();
    return groupByDay(q ? items.filter((e) => e.text.toLowerCase().includes(q)) : items);
  }, [items, query]);

  return (
    <Section
      group="Текст"
      title="История"
      lead="Всё, что вы надиктовали. Хранится только на этом компьютере."
    >
      <RowGroup
        rows={[
          {
            label: "Сохранять историю",
            caption: "Последние 1000 фраз",
            control: (
              <Switch
                aria-label="Сохранять историю"
                checked={settings.historyEnabled}
                onCheckedChange={(historyEnabled) => update({ historyEnabled })}
              />
            ),
          },
        ]}
      />
      <Input
        aria-label="Найти в истории"
        placeholder="Найти в истории"
        icon={<IconSearch />}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      {items.length === 0 && (
        <Text tone={3} className="hist__empty">
          Пока пусто. Зажмите клавишу и скажите что-нибудь.
        </Text>
      )}
      {items.length > 0 && groups.length === 0 && (
        <Text tone={3} className="hist__empty">
          Ничего не нашлось
        </Text>
      )}
      {groups.map((g) => (
        <DayCard
          key={g.key}
          label={g.label}
          items={g.items}
          copiedId={copiedId}
          onCopy={(e) => copy(e.id, e.text)}
          onRemove={remove}
        />
      ))}
      <ClearFooter count={items.length} onClear={clear} />
    </Section>
  );
}

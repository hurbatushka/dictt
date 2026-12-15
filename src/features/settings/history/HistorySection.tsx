import { useMemo, useState } from "react";
import { IconSearch, Input, Switch, Tabs, Text } from "../../../shared/ds";
import { collapseAll } from "../../../shared/motion";
import { RowGroup } from "../RowGroup";
import { Section, type SectionProps } from "../Section";
import { ClearFooter } from "./ClearFooter";
import { DayCard } from "./DayCard";
import { groupByDay } from "./days";
import { useCopied } from "./useCopied";
import type { HistoryApi } from "./useHistory";
import "./history.css";

type Tab = "dictated" | "copied";

const TEXT = {
  dictated: {
    lead: "Всё, что вы надиктовали. Хранится только на этом компьютере.",
    label: "Сохранять историю",
    caption: "Последние 5000 фраз",
    empty: "Пока пусто. Зажмите клавишу и скажите что-нибудь.",
  },
  copied: {
    lead: "Текст, который вы копировали сами. То, что вставляет dictt, и пароли из менеджеров паролей сюда не попадают. Хранится только на этом компьютере.",
    label: "Запоминать скопированное",
    caption: "Последние 2000 записей",
    empty: "Пока пусто. Скопируйте текст в любой программе, и он появится здесь.",
  },
} as const;

export function HistorySection({
  settings,
  update,
  history,
  copied,
}: SectionProps & { history: HistoryApi; copied: HistoryApi }) {
  const [tab, setTab] = useState<Tab>("dictated");
  const [query, setQuery] = useState("");
  const { copiedId, copy } = useCopied();
  const { items, remove, clear } = tab === "dictated" ? history : copied;
  const t = TEXT[tab];
  const enabled = tab === "dictated" ? settings.historyEnabled : settings.clipboardHistory;

  const groups = useMemo(() => {
    const q = query.trim().toLowerCase();
    return groupByDay(q ? items.filter((e) => e.text.toLowerCase().includes(q)) : items);
  }, [items, query]);

  return (
    <Section group="Текст" title="История" lead={t.lead}>
      <Tabs
        aria-label="Какая история"
        variant="segmented"
        items={[
          { value: "dictated", label: "Надиктовано" },
          { value: "copied", label: "Скопировано" },
        ]}
        value={tab}
        onValueChange={setTab}
      />
      <RowGroup
        rows={[
          {
            label: t.label,
            caption: t.caption,
            control: (
              <Switch
                aria-label={t.label}
                checked={enabled}
                onCheckedChange={(v) =>
                  update(tab === "dictated" ? { historyEnabled: v } : { clipboardHistory: v })
                }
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
          {t.empty}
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
      <ClearFooter
        count={items.length}
        onClear={() => collapseAll(document.querySelectorAll(".hist__day"), clear)}
      />
    </Section>
  );
}

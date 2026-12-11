import { type FormEvent, useState } from "react";
import {
  Badge,
  Button,
  IconButton,
  IconTrash,
  Input,
  Switch,
  Text,
  useListTrack,
} from "../../../shared/ds";
import type { DictionaryEntry } from "../../../shared/settings";
import { isMac } from "../indicator/FullscreenField";
import { RowGroup } from "../RowGroup";
import { FieldBlock, Section, type SectionProps } from "../Section";
import "./dictionary.css";

function DictionaryList({
  entries,
  onRemove,
}: {
  entries: DictionaryEntry[];
  onRemove: (e: DictionaryEntry) => void;
}) {
  const track = useListTrack("[data-row]");
  if (entries.length === 0) {
    return (
      <Text tone={3} className="dict__empty">
        Пока пусто. Добавь слово, которое dictt слышит не так, как ты его пишешь.
      </Text>
    );
  }
  return (
    <div className="card dict__list" {...track.listProps}>
      <span className="art-list-track dict__track" aria-hidden="true" {...track.trackProps} />
      {entries.map((e) => (
        <div className="dict__row" data-row key={`${e.from}\u0000${e.to}`}>
          <span className="dict__pair">
            <span>{e.from}</span>
            <span className="dict__arrow">→</span>
            <span>{e.to}</span>
          </span>
          <Badge tone={e.learned ? "accent" : "neutral"} look="soft">
            {e.learned ? "выучено" : "сам"}
          </Badge>
          <IconButton
            icon={<IconTrash />}
            label="Удалить"
            variant="quiet"
            size="sm"
            onClick={() => onRemove(e)}
          />
        </div>
      ))}
    </div>
  );
}

export function DictionarySection({ settings, update }: SectionProps) {
  const [from, setFrom] = useState("");
  const [to, setTo] = useState("");
  const dict = settings.dictionary;

  const add = (ev: FormEvent) => {
    ev.preventDefault();
    const f = from.trim();
    const t = to.trim();
    if (!f || !t) return;
    const rest = dict.filter((e) => e.from.toLowerCase() !== f.toLowerCase());
    update({ dictionary: [...rest, { from: f, to: t, learned: false }] });
    setFrom("");
    setTo("");
  };

  return (
    <Section
      group="Текст"
      title="Словарь"
      lead="Замены работают после распознавания, без учёта регистра."
    >
      <RowGroup
        rows={[
          {
            label: "Предлагать после правки",
            caption: isMac
              ? "Поправили слово после вставки — dictt предложит запомнить замену"
              : "Пока работает только на Mac",
            control: (
              <Switch
                aria-label="Предлагать после правки"
                checked={settings.learn}
                onCheckedChange={(learn) => update({ learn })}
              />
            ),
          },
        ]}
      />
      <form className="dict__form" onSubmit={add}>
        <FieldBlock label="Как слышится">
          <Input
            aria-label="Как слышится"
            placeholder="ёдекс"
            value={from}
            onChange={(e) => setFrom(e.target.value)}
          />
        </FieldBlock>
        <FieldBlock label="Как писать">
          <Input
            aria-label="Как писать"
            placeholder="Yodesk"
            value={to}
            onChange={(e) => setTo(e.target.value)}
          />
        </FieldBlock>
        <Button type="submit" variant="primary" disabled={!from.trim() || !to.trim()}>
          Добавить
        </Button>
      </form>
      <DictionaryList
        entries={dict}
        onRemove={(e) => update({ dictionary: dict.filter((x) => x !== e) })}
      />
    </Section>
  );
}

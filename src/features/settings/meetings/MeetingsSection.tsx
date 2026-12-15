import { useEffect, useMemo, useState } from "react";
import { api } from "../../../shared/api";
import { Callout } from "../../../shared/Callout";
import { Button, IconSearch, Input, Switch, Text } from "../../../shared/ds";
import { RowGroup } from "../RowGroup";
import { FieldBlock, Section, type SectionProps } from "../Section";
import type { MeetingApi } from "./useMeeting";
import "./meetings.css";

const clock = (ms: number) => {
  const s = Math.max(0, Math.floor(ms / 1000));
  const hh = Math.floor(s / 3600);
  const mm = String(Math.floor((s / 60) % 60)).padStart(2, "0");
  const ss = String(s % 60).padStart(2, "0");
  return hh ? `${hh}:${mm}:${ss}` : `${mm}:${ss}`;
};

function useNow(on: boolean) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    if (!on) return;
    const t = setInterval(() => setNow(Date.now()), 500);
    return () => clearInterval(t);
  }, [on]);
  return now;
}

function RecordGlyph({ recording }: { recording: boolean }) {
  return recording ? (
    <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true">
      <rect x="6" y="6" width="12" height="12" rx="2.5" fill="currentColor" />
    </svg>
  ) : (
    <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true">
      <circle cx="12" cy="12" r="7" fill="currentColor" />
    </svg>
  );
}

const when = (date: string) => {
  const [d, t] = date.split(" ");
  const [y, m, day] = (d ?? "").split("-").map(Number);
  if (!y) return date;
  const months = [
    "янв",
    "фев",
    "мар",
    "апр",
    "мая",
    "июн",
    "июл",
    "авг",
    "сен",
    "окт",
    "ноя",
    "дек",
  ];
  return `${day} ${months[m - 1]}${y !== new Date().getFullYear() ? ` ${y}` : ""}, ${t ?? ""}`;
};

export function MeetingsSection({
  settings,
  update,
  meeting,
}: SectionProps & { meeting: MeetingApi }) {
  const { status, lines, files, error, busy, consentAsked, start, stop } = meeting;
  const m = settings.meetings;
  const now = useNow(status.recording);
  const [folder, setFolder] = useState("");
  const [query, setQuery] = useState("");
  const setMeetings = (patch: Partial<typeof m>) => update({ meetings: { ...m, ...patch } });

  useEffect(() => {
    api.meetingsFolder().then(setFolder);
  }, []);

  const shown = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return files;
    return files.filter((f) => `${f.title} ${f.summary ?? ""}`.toLowerCase().includes(q));
  }, [files, query]);

  const state = status.recording ? "live" : status.summarizing ? "busy" : "idle";
  const headline = status.recording
    ? "Идёт запись"
    : status.summarizing
      ? "ИИ пишет разбор встречи…"
      : "Готово к записи";
  const sub = status.recording
    ? status.systemAudio
      ? "Вы — с микрофона, собеседники — со звука компьютера"
      : (status.warning ?? "Пишется только микрофон")
    : status.summarizing
      ? "Расшифровка уже сохранена, разбор допишется сверху"
      : m.systemAudio
        ? "Микрофон и голоса собеседников из Zoom, Meet, Telegram и других программ"
        : "Только микрофон";

  return (
    <Section
      group="Запись"
      title="Встречи"
      lead="Записывает созвоны и встречи и сохраняет расшифровку в Markdown: кто что сказал и когда, а сверху — краткий итог, решения и задачи. Распознавание идёт на этом компьютере."
    >
      {(!m.consentSeen || consentAsked) && (
        <Callout
          tone="warn"
          title="Предупредите собеседников"
          action={
            !m.consentSeen && (
              <Button
                variant="secondary"
                size="sm"
                onClick={() => setMeetings({ consentSeen: true })}
              >
                Понятно
              </Button>
            )
          }
        >
          Записывать разговор можно только с ведома всех участников. Скажите в начале встречи, что
          ведёте запись.
        </Callout>
      )}

      <div className="mt__rec" data-state={state}>
        <button
          type="button"
          className="mt__rec-btn"
          aria-label={status.recording ? "Остановить запись встречи" : "Записать встречу"}
          disabled={busy}
          onClick={status.recording ? stop : start}
        >
          <RecordGlyph recording={status.recording} />
        </button>
        <span className="mt__rec-text">
          <span className="mt__rec-head">
            <span className="mt__dot" aria-hidden="true" />
            <Text weight="semibold">{headline}</Text>
            {status.recording && status.startedAt && (
              <span className="mt__clock">{clock(now - status.startedAt)}</span>
            )}
          </span>
          <Text size="xs" tone={3}>
            {sub}
          </Text>
        </span>
        {status.recording ? (
          <Button variant="secondary" size="sm" onClick={stop}>
            Остановить
          </Button>
        ) : (
          <Button variant="primary" size="sm" loading={busy} onClick={start}>
            Записать
          </Button>
        )}
      </div>

      {error && (
        <div role="alert">
          <Callout tone="warn" title="Запись не началась">
            {error}
          </Callout>
        </div>
      )}

      {status.recording && (
        <div className="mt__live" aria-live="polite">
          {lines.length === 0 ? (
            <Text size="sm" tone={3}>
              Реплики появятся здесь, как только кто-нибудь заговорит.
            </Text>
          ) : (
            lines.map((l) => (
              <p className="mt__line" key={`${l.who}-${l.at}-${l.text}`}>
                <span className="mt__at">{clock(l.at * 1000)}</span>
                <span className="mt__who" data-me={l.who === "Я" || undefined}>
                  {l.who}
                </span>
                <span className="mt__said">{l.text}</span>
              </p>
            ))
          )}
          {status.path && (
            <Button variant="ghost" size="xs" onClick={() => api.openMeeting(status.path)}>
              Открыть файл
            </Button>
          )}
        </div>
      )}

      <RowGroup
        rows={[
          {
            label: "Записывать собеседников",
            caption:
              "Звук компьютера: голоса из Zoom, Meet, Telegram и других программ. На Mac нужна macOS 14.2 и разрешение «Запись системного звука».",
            control: (
              <Switch
                aria-label="Записывать собеседников"
                checked={m.systemAudio}
                onCheckedChange={(v) => setMeetings({ systemAudio: v })}
              />
            ),
          },
          {
            label: "ИИ-разбор после встречи",
            caption: settings.ai.model
              ? `Краткий итог, решения и задачи через ${settings.ai.provider}. Уходит только текст.`
              : "Краткий итог, решения и задачи. Сервис ИИ выбирается в разделе «ИИ-обработка», уходит только текст.",
            control: (
              <Switch
                aria-label="ИИ-разбор после встречи"
                checked={m.summary}
                onCheckedChange={(v) => setMeetings({ summary: v })}
              />
            ),
          },
        ]}
      />

      <FieldBlock
        label="Папка для встреч"
        hint="Можно указать папку хранилища Obsidian: встречи окажутся рядом с заметками."
      >
        <div className="mt__folder">
          <Input
            aria-label="Папка для встреч"
            placeholder={folder}
            value={m.folder}
            onChange={(e) => setMeetings({ folder: e.target.value })}
          />
          <Button variant="secondary" size="md" onClick={() => api.openMeeting()}>
            Открыть
          </Button>
        </div>
      </FieldBlock>

      {files.length > 0 && (
        <Input
          aria-label="Найти встречу"
          placeholder="Найти встречу"
          icon={<IconSearch />}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
      )}
      {files.length === 0 && (
        <Text tone={3} className="mt__empty">
          Пока нет записанных встреч. Нажмите «Записать» или выберите «Записать встречу» в меню
          dictt.
        </Text>
      )}
      {files.length > 0 && shown.length === 0 && (
        <Text tone={3} className="mt__empty">
          Ничего не нашлось
        </Text>
      )}
      {shown.length > 0 && (
        <ul className="mt__list">
          {shown.map((f) => (
            <li key={f.path}>
              <button type="button" className="mt__file" onClick={() => api.openMeeting(f.path)}>
                <span className="mt__file-top">
                  <Text weight="semibold" className="mt__title">
                    {f.title}
                  </Text>
                  <span className="mt__meta">
                    {when(f.date)}
                    {f.duration ? ` · ${f.duration}` : ""}
                  </span>
                </span>
                {f.summary && f.summary !== "—" && (
                  <Text size="sm" tone={2} className="mt__summary">
                    {f.summary}
                  </Text>
                )}
              </button>
            </li>
          ))}
        </ul>
      )}
    </Section>
  );
}

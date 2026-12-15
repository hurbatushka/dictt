import { useEffect, useState } from "react";
import { api } from "../../../shared/api";
import { Button, IconInfo, Notice, Progress, Slider, Switch, Tabs, Text } from "../../../shared/ds";
import type { SubtitlesSource } from "../../../shared/settings";
import { isMac } from "../indicator/FullscreenField";
import { RowGroup } from "../RowGroup";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { shortcutFromEvent, shortcutLabel } from "./shortcut";
import type { SubtitlesApi } from "./useSubtitles";
import "./subtitles.css";

/** «auto»: язык слышит отдельная модель и включает нужную модель речи.
 *  Остальное — модели tinyasr: язык определяется сам, но только среди языков одной модели. */
const GROUPS: { value: string; label: string }[] = [
  { value: "auto", label: "Определять сам" },
  { value: "en-es-it-pt", label: "Английский, испанский, итальянский, португальский" },
  { value: "en-ru-uk", label: "Английский, русский, украинский" },
  { value: "en-fa", label: "Английский, персидский" },
  { value: "en-km", label: "Английский, кхмерский" },
  { value: "uz", label: "Узбекский, английский" },
];

const LANG_NAMES: Record<string, string> = {
  ru: "Русский",
  en: "Английский",
  uk: "Украинский",
  es: "Испанский",
  it: "Итальянский",
  pt: "Португальский",
  de: "Немецкий",
  fr: "Французский",
  fa: "Персидский",
  km: "Кхмерский",
  uz: "Узбекский",
};
const TARGETS = ["ru", "en", "uk", "es", "it", "pt", "de", "fr"];

/** Плитки выбора, как у языка речи в «Основном». */
function Tiles({
  items,
  value,
  onChange,
  label,
  wide,
}: {
  items: { value: string; label: string }[];
  value: string;
  onChange: (v: string) => void;
  label: string;
  wide?: boolean;
}) {
  return (
    <fieldset className="langs subs__tiles" data-wide={wide || undefined} aria-label={label}>
      {items.map((i) => (
        <button
          key={i.value}
          type="button"
          className="lang"
          aria-pressed={value === i.value}
          onClick={() => onChange(i.value)}
        >
          <span className="lang__name">{i.label}</span>
        </button>
      ))}
    </fieldset>
  );
}

const SOURCES: { value: SubtitlesSource; label: string }[] = [
  { value: "system", label: "Звук компьютера" },
  { value: "microphone", label: "Микрофон" },
];

/** Поле сочетания: нажать и ввести новое; Esc — отмена. */
function ShortcutField({ value, onChange }: { value: string; onChange: (v: string) => void }) {
  const [waiting, setWaiting] = useState(false);
  useEffect(() => {
    if (!waiting) return;
    const onDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.code === "Escape") {
        setWaiting(false);
        return;
      }
      const accel = shortcutFromEvent(e);
      if (accel) {
        setWaiting(false);
        onChange(accel);
      }
    };
    window.addEventListener("keydown", onDown, true);
    return () => window.removeEventListener("keydown", onDown, true);
  }, [waiting, onChange]);

  return (
    <FieldBlock
      label="Горячая клавиша"
      hint={
        waiting
          ? "Нажмите сочетание с ⌃, ⌥ или ⌘ (на Windows — Ctrl или Alt). Esc — отмена."
          : "Включает и выключает субтитры из любой программы."
      }
    >
      <div className="subs__shortcut">
        <button
          type="button"
          className="hotkey-btn"
          data-waiting={waiting}
          onClick={() => setWaiting(true)}
        >
          {waiting ? "Нажмите сочетание…" : value ? shortcutLabel(value, isMac) : "Не задана"}
        </button>
        {value && !waiting && (
          <Button variant="ghost" size="sm" onClick={() => onChange("")}>
            Убрать
          </Button>
        )}
      </div>
    </FieldBlock>
  );
}

export function SubtitlesSection({
  settings,
  update,
  subtitles,
}: SectionProps & { subtitles: SubtitlesApi }) {
  const { status, busy, progress, error, toggle, download, remove } = subtitles;
  const s = settings.subtitles;
  const set = (patch: Partial<typeof s>, debounce?: boolean) =>
    update({ subtitles: { ...s, ...patch } }, { debounce });
  const key = s.shortcut ? shortcutLabel(s.shortcut, isMac) : "";
  const downloading = progress !== null;

  return (
    <Section
      group="Запись"
      title="Субтитры"
      lead="Переводит речь прямо на экране: видео, созвон, вебинар. Язык речи определяется сам, перевод — на выбранный язык. Всё работает на этом компьютере, без интернета."
    >
      <FieldBlock
        label="Язык видео"
        hint={
          s.group === "auto"
            ? "Узнаёт английский, русский, украинский, испанский, итальянский и португальский."
            : "Определяется сам среди языков группы. Другие языки распознаются хуже."
        }
      >
        <Tiles
          label="Язык видео"
          wide
          items={GROUPS}
          value={s.group}
          onChange={(v) => set({ group: v })}
        />
      </FieldBlock>

      <FieldBlock label="Субтитры на языке">
        <Tiles
          label="Субтитры на языке"
          items={TARGETS.map((t) => ({ value: t, label: LANG_NAMES[t] }))}
          value={s.target}
          onChange={(v) => set({ target: v })}
        />
      </FieldBlock>

      {!status.modelReady && (
        <div className="subs__model">
          <span className="subs__model-text">
            <Text weight="semibold">Модели для этих языков</Text>
            <Text size="xs" tone={3}>
              Скачиваются один раз, около {status.downloadMb} МБ. Потом субтитры работают без
              интернета.
            </Text>
            {downloading && <Progress value={Math.round((progress ?? 0) * 100)} size="sm" />}
          </span>
          <Button variant="primary" size="sm" disabled={downloading} onClick={download}>
            {downloading ? `${Math.round((progress ?? 0) * 100)}%` : "Скачать"}
          </Button>
        </div>
      )}

      {error && (
        <div role="alert">
          <Notice icon={<IconInfo />} title="Субтитры не включились" description={error} />
        </div>
      )}

      <RowGroup
        rows={[
          {
            label: "Показывать субтитры",
            caption:
              status.running && status.lang
                ? `Сейчас слышно: ${(LANG_NAMES[status.lang] ?? status.lang).toLowerCase()}.`
                : status.modelReady
                  ? key
                    ? `Или нажмите ${key} в любой программе.`
                    : "Внизу экрана, поверх всех окон."
                  : "Сначала скачайте модели для выбранных языков.",
            control: (
              <Switch
                aria-label="Показывать субтитры"
                checked={status.running}
                onCheckedChange={(v) => !busy && status.modelReady && toggle(v)}
              />
            ),
          },
          {
            label: "Показывать оригинал",
            caption: "Сказанное мелко над переводом.",
            control: (
              <Switch
                aria-label="Показывать оригинал"
                checked={s.original}
                onCheckedChange={(v) => set({ original: v })}
              />
            ),
          },
        ]}
      />

      <FieldBlock
        label="Что переводить"
        hint={
          s.source === "system"
            ? isMac
              ? "Голоса из Zoom, Meet, YouTube и других программ. Нужна macOS 14.2 и разрешение «Запись системного звука»."
              : "Голоса из Zoom, Meet, YouTube и других программ."
            : "Речь в микрофон: например, собеседник рядом."
        }
      >
        <Tabs
          aria-label="Что переводить"
          variant="segmented"
          items={SOURCES}
          value={s.source}
          onValueChange={(v) => set({ source: v })}
        />
      </FieldBlock>

      <FieldBlock label="Размер текста">
        <div className="subs__size">
          <Slider
            value={s.fontSize}
            min={16}
            max={48}
            step={2}
            format={(n) => `${n} px`}
            onValueChange={(v) => set({ fontSize: v }, true)}
          />
          <Button
            variant="secondary"
            size="sm"
            disabled={status.running}
            onClick={() => api.previewSubtitles()}
          >
            Показать пример
          </Button>
        </div>
      </FieldBlock>

      <ShortcutField value={s.shortcut} onChange={(v) => set({ shortcut: v })} />

      {status.modelReady && (
        <div className="subs__model subs__model--ready">
          <span className="subs__model-text">
            <Text weight="medium">Модели скачаны</Text>
            <Text size="xs" tone={3}>
              Перевод для выбранных языков, около {status.diskMb} МБ на диске. «Удалить» убирает все
              модели перевода.
            </Text>
          </span>
          <Button variant="ghost" size="sm" onClick={remove}>
            Удалить
          </Button>
        </div>
      )}
    </Section>
  );
}

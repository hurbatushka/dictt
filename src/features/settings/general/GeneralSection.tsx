import { type Theme, useTheme } from "../../../app/theme";
import { Slider, Switch, Tabs } from "../../../shared/ds";
import type { Mode } from "../../../shared/settings";
import { isMac } from "../indicator/FullscreenField";
import { RowGroup, type RowItem } from "../RowGroup";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { HotkeyField } from "./HotkeyField";
import { LanguageField } from "./LanguageField";
import { PermissionsNotice } from "./PermissionsNotice";
import { gigaamServes, RecognizerField } from "./RecognizerField";

const MODES = [
  { value: "hold", label: "Удерживать" },
  { value: "tap", label: "Двойной тап" },
  { value: "both", label: "Оба способа" },
] as const;

const THEMES: { value: Theme; label: string }[] = [
  { value: "system", label: "Как в системе" },
  { value: "light", label: "Светлая" },
  { value: "dark", label: "Тёмная" },
];

const HINTS: Record<Mode, string> = {
  hold: "Держи клавишу, пока говоришь. Отпустил, и текст вставился.",
  tap: "Нажми дважды, чтобы начать, и ещё раз, чтобы закончить.",
  both: "Короткая фраза: держи. Длинная: нажми дважды и говори свободно.",
};

export function GeneralSection({ settings: s, update }: SectionProps) {
  const { theme, setTheme } = useTheme();
  const toggle = (
    label: string,
    key: "launchAtLogin" | "escCancels" | "sounds" | "restoreClipboard" | "showInDock",
    caption?: string,
  ): RowItem => ({
    label,
    caption,
    control: (
      <Switch aria-label={label} checked={s[key]} onCheckedChange={(v) => update({ [key]: v })} />
    ),
  });

  return (
    <Section group="Диктовка" title="Основное" lead="Клавиша и поведение записи.">
      <PermissionsNotice />
      <HotkeyField hotkey={s.hotkey} onChange={(hotkey) => update({ hotkey })} />
      <FieldBlock label="Как включать запись" hint={HINTS[s.mode]}>
        <Tabs
          variant="segmented"
          items={[...MODES]}
          value={s.mode}
          onValueChange={(mode) => update({ mode })}
          aria-label="Как включать запись"
        />
      </FieldBlock>
      {s.mode !== "hold" && (
        <Slider
          label="Пауза двойного нажатия"
          min={200}
          max={600}
          step={50}
          value={s.doubleTapMs}
          format={(n) => `${n} мс`}
          onValueChange={(doubleTapMs) => update({ doubleTapMs }, { debounce: true })}
        />
      )}
      <RowGroup
        title="Запуск"
        rows={[
          toggle(
            "Запускать вместе с системой",
            "launchAtLogin",
            isMac ? "dictt тихо появится в строке меню" : "dictt тихо появится в трее",
          ),
          // Dock есть только на Mac; на Windows dictt и так живёт в трее
          ...(isMac
            ? [toggle("Значок в Dock", "showInDock", "Обычно dictt живёт только в строке меню")]
            : []),
        ]}
      />
      <RowGroup
        title="Запись"
        rows={[
          toggle("Отменять запись клавишей Esc", "escCancels"),
          toggle("Звук в начале и в конце", "sounds"),
          toggle(
            "Возвращать буфер обмена",
            "restoreClipboard",
            "После вставки там снова то, что было",
          ),
        ]}
      />
      <FieldBlock label="Оформление">
        <Tabs
          variant="segmented"
          items={THEMES}
          value={theme}
          onValueChange={setTheme}
          aria-label="Оформление"
        />
      </FieldBlock>
      <FieldBlock label="Язык речи">
        <LanguageField value={s.language} onChange={(language) => update({ language })} />
      </FieldBlock>
      <FieldBlock label="Модель распознавания">
        <RecognizerField
          value={s.recognizer}
          language={s.language}
          onChange={(recognizer) => update({ recognizer })}
        />
      </FieldBlock>
      <RowGroup
        title="Распознавание"
        rows={[
          {
            label: "Писать на лету",
            caption: gigaamServes(s.recognizer, s.language)
              ? "С GigaAM текст появится после остановки записи"
              : "Текст появляется, пока говоришь, а знаки препинания поправятся сами",
            control: (
              <Switch
                aria-label="Писать на лету"
                checked={s.liveTyping}
                onCheckedChange={(liveTyping) => update({ liveTyping })}
              />
            ),
          },
        ]}
      />
    </Section>
  );
}

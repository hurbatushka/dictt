import { useEffect, useState } from "react";
import { api, type Lang } from "../../../shared/api";
import { Switch, Text } from "../../../shared/ds";
import type { AiSettings } from "../../../shared/settings";
import { RowGroup } from "../RowGroup";
import { FieldBlock } from "../Section";
import { AppRules } from "./AppRules";
import { Picker } from "./Picker";

const TRANSLATE = "translate";

const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

/** Перевод на лету: фразой в начале речи, всегда или в отдельных программах. */
export function TranslateTab({
  ai,
  patch,
}: {
  ai: AiSettings;
  patch: (p: Partial<AiSettings>) => void;
}) {
  const [langs, setLangs] = useState<Lang[]>([]);
  useEffect(() => {
    api.translateLanguages().then(setLangs);
  }, []);
  const tr = ai.translate;
  const name = langs.find((l) => l.code === tr.to)?.name ?? tr.to;
  const always = ai.mode === TRANSLATE;

  return (
    <>
      <FieldBlock label="Язык перевода">
        <Picker
          aria-label="Язык перевода"
          label={cap(name)}
          value={tr.to}
          search="Найти язык"
          options={langs.map((l) => ({ value: l.code, label: cap(l.name) }))}
          onPick={(to) => patch({ translate: { ...tr, to } })}
        />
      </FieldBlock>
      <RowGroup
        rows={[
          {
            label: "Переводить по фразе",
            caption: `Начните с «Переведи на ${name}» — переведётся только эта фраза. Язык можно назвать любой из списка.`,
            control: (
              <Switch
                aria-label="Переводить по фразе"
                checked={tr.phrase}
                onCheckedChange={(phrase) => patch({ translate: { ...tr, phrase } })}
              />
            ),
          },
          {
            label: "Переводить всё",
            caption: `Всё надиктованное вставляется уже переведённым на ${name}.`,
            control: (
              <Switch
                aria-label="Переводить всё"
                checked={always}
                onCheckedChange={(on) => patch({ mode: on ? TRANSLATE : "clean" })}
              />
            ),
          },
        ]}
      />
      <FieldBlock label="Как сказать">
        <div className="card ai__asks">
          <Text className="ai__ask">«Переведи на английский: встреча переносится на пятницу»</Text>
          <Text className="ai__ask">«На немецком, спасибо за ужин»</Text>
          <Text className="ai__ask">«По-французски: два кофе, пожалуйста»</Text>
        </div>
      </FieldBlock>
      <Text size="xs" tone={3}>
        После «На немецком» и «По-французски» сделайте паузу, иначе dictt примет это за обычную
        фразу.
      </Text>
      <AppRules
        ai={ai}
        patch={patch}
        modes={[]}
        only={TRANSLATE}
        label="Режим по программам"
        hint={`В этих программах всё надиктованное переводится на ${name}. Например, в Telegram — всегда на английском.`}
      />
    </>
  );
}

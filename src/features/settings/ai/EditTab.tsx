import { Callout } from "../../../shared/Callout";
import { Switch, Text } from "../../../shared/ds";
import type { AiSettings } from "../../../shared/settings";
import { RowGroup } from "../RowGroup";
import { FieldBlock } from "../Section";

const ASKS = [
  "Сделай короче",
  "Исправь ошибки",
  "Переведи на английский",
  "Сделай вежливее",
  "Оформи списком",
  "Добавь в конце, что встреча в пятницу",
];

/** «Правка выделенного»: выделил текст, сказал, что сделать, dictt заменил. */
export function EditTab({
  ai,
  patch,
}: {
  ai: AiSettings;
  patch: (p: Partial<AiSettings>) => void;
}) {
  return (
    <>
      <RowGroup
        rows={[
          {
            label: "Править выделенное голосом",
            caption:
              "Выделите текст, зажмите клавишу диктовки и скажите, что с ним сделать. dictt заменит выделенное.",
            control: (
              <Switch
                aria-label="Править выделенное голосом"
                checked={ai.edit}
                onCheckedChange={(edit) => patch({ edit })}
              />
            ),
          },
        ]}
      />
      <FieldBlock label="Что можно сказать">
        <div className="card ai__asks">
          {ASKS.map((a) => (
            <Text key={a} className="ai__ask">
              «{a}»
            </Text>
          ))}
        </div>
      </FieldBlock>
      <Text size="xs" tone={3}>
        Ничего не выделено — обычная диктовка. Если вместо просьбы продиктовать новый текст, он
        просто заменит выделенное. Не получилось — выделенное останется как было.
      </Text>
      <Callout title="Выделенный текст уходит ИИ-сервису вместе с просьбой">
        На Windows работает там, где программа показывает выделенное: Word, браузеры, большинство
        редакторов.
      </Callout>
    </>
  );
}

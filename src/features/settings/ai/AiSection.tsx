import { useEffect, useState } from "react";
import { api, type BuiltinMode } from "../../../shared/api";
import { Button, Switch, Text } from "../../../shared/ds";
import { RowGroup } from "../RowGroup";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { AppRules } from "./AppRules";
import { KeyField } from "./KeyField";
import { ModelPicker } from "./ModelPicker";
import { allModes, ModesBlock } from "./ModesBlock";
import { ProviderChips } from "./ProviderChips";
import { PROVIDERS } from "./providers";
import { TestBlock } from "./TestBlock";
import { useAiKey } from "./useAiKey";
import { useAiModels } from "./useAiModels";
import "./ai.css";

export function AiSection({ settings, update }: SectionProps) {
  const ai = settings.ai;
  const patch = (p: Partial<typeof ai>, debounce = false) =>
    update({ ai: { ...ai, ...p } }, { debounce });
  const keyState = useAiKey(ai.provider);
  const local = PROVIDERS.find((p) => p.id === ai.provider)?.local ?? false;
  const models = useAiModels(ai.provider, local || keyState.stored, ai.baseUrl);
  const hint = local || keyState.stored ? undefined : "Сначала сохраните ключ";
  const [builtins, setBuiltins] = useState<BuiltinMode[]>([]);
  useEffect(() => {
    api.aiBuiltinModes().then(setBuiltins);
  }, []);

  return (
    <Section
      group="Текст"
      title="ИИ-обработка"
      lead="Необязательная чистка текста после распознавания."
    >
      <RowGroup
        rows={[
          {
            label: "Обрабатывать текст ИИ",
            caption:
              "После распознавания текст уходит выбранному сервису. Без этого всё остаётся на компьютере.",
            control: (
              <Switch
                aria-label="Обрабатывать текст ИИ"
                checked={ai.enabled}
                onCheckedChange={(enabled) => patch({ enabled })}
              />
            ),
          },
        ]}
      />
      <div className="ai__body" data-off={!ai.enabled} {...(ai.enabled ? {} : { inert: "" })}>
        {builtins.length > 0 && (
          <>
            <ModesBlock ai={ai} patch={patch} builtins={builtins} />
            <AppRules ai={ai} patch={patch} modes={allModes(ai, builtins)} />
          </>
        )}
        <RowGroup
          rows={[
            {
              label: "Учитывать предыдущие фразы",
              caption:
                "ИИ видит последние фразы за полчаса и лучше понимает тему и термины. Только в памяти.",
              control: (
                <Switch
                  aria-label="Учитывать предыдущие фразы"
                  checked={ai.context}
                  onCheckedChange={(context) => patch({ context })}
                />
              ),
            },
            {
              label: "Новая тема",
              caption: "Забыть предыдущие фразы",
              control: (
                <Button variant="secondary" size="sm" onClick={() => api.clearAiContext()}>
                  Забыть
                </Button>
              ),
            },
          ]}
        />
        <FieldBlock label="Сервис">
          <ProviderChips
            value={ai.provider}
            onChange={(provider) => patch({ provider, model: "", baseUrl: "" })}
          />
        </FieldBlock>
        <KeyField ai={ai} keyState={keyState} onUrl={(baseUrl) => patch({ baseUrl }, true)} />
        <FieldBlock label="Модель">
          <ModelPicker
            value={ai.model}
            models={models.models}
            loading={models.loading}
            error={models.error}
            hint={hint}
            onChange={(model) => patch({ model })}
          />
        </FieldBlock>
        <TestBlock />
        <Text size="xs" tone={3}>
          Ключ хранится в связке ключей системы, не в файле настроек.
        </Text>
      </div>
    </Section>
  );
}

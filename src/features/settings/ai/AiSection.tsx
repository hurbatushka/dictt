import { Tabs, Text } from "../../../shared/ds";
import type { AiMode } from "../../../shared/settings";
import { RowGroup } from "../RowGroup";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { KeyField } from "./KeyField";
import { ModelPicker } from "./ModelPicker";
import { ProviderChips } from "./ProviderChips";
import { PROVIDERS } from "./providers";
import { TestBlock } from "./TestBlock";
import { useAiKey } from "./useAiKey";
import { useAiModels } from "./useAiModels";
import "./ai.css";
import { api } from "../../../shared/api";
import { Button, Switch } from "../../../shared/ds";

const MODES = [
  { value: "clean", label: "Почистить" },
  { value: "rewrite", label: "Переписать" },
  { value: "structure", label: "Структурировать" },
  { value: "task", label: "Задача агенту" },
] as const;

const HINTS: Record<AiMode, string> = {
  clean: "Знаки препинания, без «э-э» и повторов. Слова ваши.",
  rewrite: "Связный письменный текст: ИИ может перестроить фразы.",
  structure:
    "Мысли подряд превращаются в вводную фразу и пронумерованный список: похожее объединено, порядок логичный.",
  task: "Поток мыслей, недовольство и «э-э» превращаются в постановку: цель, требования, критерии готовности.",
};

export function AiSection({ settings, update }: SectionProps) {
  const ai = settings.ai;
  const patch = (p: Partial<typeof ai>, debounce = false) =>
    update({ ai: { ...ai, ...p } }, { debounce });
  const keyState = useAiKey(ai.provider);
  const local = PROVIDERS.find((p) => p.id === ai.provider)?.local ?? false;
  const models = useAiModels(ai.provider, local || keyState.stored, ai.baseUrl);
  const hint = local || keyState.stored ? undefined : "Сначала сохраните ключ";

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
        <FieldBlock label="Что делать" hint={HINTS[ai.mode]}>
          <Tabs
            variant="segmented"
            items={[...MODES]}
            value={ai.mode}
            onValueChange={(mode) => patch({ mode })}
            aria-label="Что делать"
          />
        </FieldBlock>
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

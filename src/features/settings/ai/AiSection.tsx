import { useEffect, useState } from "react";
import { api, type BuiltinMode } from "../../../shared/api";
import { Button, Switch, Tabs, Text } from "../../../shared/ds";
import { Presence } from "../../../shared/motion";
import type { AiSettings } from "../../../shared/settings";
import { RowGroup } from "../RowGroup";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { AppRules } from "./AppRules";
import { CacheBlock } from "./CacheBlock";
import { EditTab } from "./EditTab";
import { KeyField } from "./KeyField";
import { ModelPicker } from "./ModelPicker";
import { allModes, ModesBlock } from "./ModesBlock";
import { modelWeight } from "./modelWeight";
import { ProviderChips } from "./ProviderChips";
import { PROVIDERS } from "./providers";
import { TestBlock } from "./TestBlock";
import { TranslateTab } from "./TranslateTab";
import { useAiKey } from "./useAiKey";
import { useAiModels } from "./useAiModels";
import "./ai.css";
import { Callout } from "../../../shared/Callout";

type Tab = "modes" | "edit" | "translate";

export function AiSection({ settings, update }: SectionProps) {
  const ai = settings.ai;
  const patch = (p: Partial<typeof ai>, debounce = false) =>
    update({ ai: { ...ai, ...p } }, { debounce });
  const keyState = useAiKey(ai.provider);
  const local = PROVIDERS.find((p) => p.id === ai.provider)?.local ?? false;
  const models = useAiModels(ai.provider, local || keyState.stored, ai.baseUrl);
  const hint = local || keyState.stored ? undefined : "Сначала сохраните ключ";
  const [builtins, setBuiltins] = useState<BuiltinMode[]>([]);
  const [tab, setTab] = useState<Tab>("modes");
  // модель ИИ общая для всех вкладок: свёрнута в строку, пока не нужно её менять
  const [open, setOpen] = useState(false);
  const needsSetup = keyState.known && !local && !keyState.stored;
  const providerName = PROVIDERS.find((p) => p.id === ai.provider)?.name ?? ai.provider;
  const heavy = modelWeight(ai.provider, ai.model)?.level === "heavy";
  const summary = needsSetup
    ? "Не настроена: выберите сервис и вставьте ключ."
    : `${providerName} · ${ai.model || "подбирается автоматически"}${heavy ? " · медленная для диктовки" : ""}`;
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
        <div className="card ai__model">
          <div className="ai__model-head">
            <span className="ai__model-sum">
              <Text weight="medium">Модель ИИ</Text>
              <Text size="xs" tone={3}>
                {summary}
              </Text>
            </span>
            <Button variant="secondary" size="sm" onClick={() => setOpen((o) => !o)}>
              {open ? "Свернуть" : needsSetup ? "Настроить" : "Изменить"}
            </Button>
          </div>
          <Presence show={open}>
            <div className="ai__model-body">
              <FieldBlock label="Сервис">
                <Text tone={2} className="ai__about">
                  Нейросеть, которая обрабатывает надиктованное: чистит, переписывает, переводит и
                  правит выделенное. Без неё работают только распознавание и словарь.
                </Text>
                <Text size="xs" tone={3} className="ai__about">
                  Облачным сервисам нужен ключ с их сайта. OpenRouter — один ключ ко многим моделям,
                  проще всего начать с него. Ollama и LM Studio работают на вашем компьютере без
                  интернета, но нужна установленная программа и модель.
                </Text>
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
                <ModelWeightNote provider={ai.provider} model={ai.model} />
              </FieldBlock>
              <TestBlock />
              <Text size="xs" tone={3}>
                Ключ хранится в связке ключей системы, не в файле настроек.
              </Text>
            </div>
          </Presence>
        </div>
        <Tabs
          aria-label="Раздел ИИ"
          variant="segmented"
          className="ai__tabs"
          items={[
            { value: "modes", label: "Обработка" },
            { value: "edit", label: "Правка" },
            { value: "translate", label: "Перевод" },
          ]}
          value={tab}
          onValueChange={setTab}
        />
        {tab === "modes" && (
          <>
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
          </>
        )}
        {tab === "edit" && <EditTab ai={ai} patch={patch} />}
        {tab === "translate" && <TranslateTab ai={ai} patch={patch} />}
        <CacheBlock ai={ai} patch={patch} />
      </div>
    </Section>
  );
}

/** Предупреждение, если выбранная модель для диктовки медленная или дорогая. */
function ModelWeightNote({ provider, model }: { provider: AiSettings["provider"]; model: string }) {
  const w = modelWeight(provider, model);
  if (!w) return null;
  return (
    <Callout className="ai__weight" tone={w.level === "heavy" ? "warn" : "info"} title={w.title}>
      {w.text}
    </Callout>
  );
}

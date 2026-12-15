import { useState } from "react";
import type { BuiltinMode } from "../../../shared/api";
import { Badge, Button, Chip, IconTrash, Input, Text } from "../../../shared/ds";
import { Presence } from "../../../shared/motion";
import type { AiSettings, CustomMode } from "../../../shared/settings";
import { FieldBlock } from "../Section";

type Patch = (p: Partial<AiSettings>, debounce?: boolean) => void;

const HINTS: Record<string, string> = {
  clean: "Знаки препинания, без «э-э» и повторов. Слова ваши.",
  rewrite: "Связный письменный текст: ИИ может перестроить фразы.",
  structure: "Мысли подряд превращаются в вводную фразу и пронумерованный список.",
  task: "Поток мыслей превращается в постановку: цель, требования, критерии готовности.",
  translate: "Текст переводится на язык из вкладки «Перевод». {язык} в промпте — этот язык.",
};

export type ModeOpt = { id: string; name: string };

/** Все режимы по порядку: встроенные, затем свои. */
export function allModes(ai: AiSettings, builtins: BuiltinMode[]): ModeOpt[] {
  return [
    ...builtins.map((b) => ({ id: b.id, name: b.name })),
    ...ai.modes.map((m) => ({ id: m.id, name: m.name.trim() || "Без названия" })),
  ];
}

/** Режимы: выбрать основной, поправить инструкцию встроенного, сделать свой. */
export function ModesBlock({
  ai,
  patch,
  builtins,
}: {
  ai: AiSettings;
  patch: Patch;
  builtins: BuiltinMode[];
}) {
  const [view, setView] = useState(ai.mode);
  const modes = allModes(ai, builtins);
  const current = modes.some((m) => m.id === view) ? view : ai.mode;
  const builtin = builtins.find((b) => b.id === current);
  const own = ai.modes.find((m) => m.id === current);

  const setOwn = (id: string, p: Partial<CustomMode>) =>
    patch({ modes: ai.modes.map((m) => (m.id === id ? { ...m, ...p } : m)) }, true);

  const create = () => {
    const m: CustomMode = { id: `own-${Date.now().toString(36)}`, name: "Мой режим", prompt: "" };
    patch({ modes: [...ai.modes, m] });
    setView(m.id);
  };

  const remove = (id: string) => {
    const mode = ai.mode === id ? "clean" : ai.mode;
    patch({
      mode,
      modes: ai.modes.filter((m) => m.id !== id),
      // программы с этим режимом переходят на основной
      apps: ai.apps.map((r) => (r.mode === id ? { ...r, mode } : r)),
    });
    setView(mode);
  };

  const prompt = builtin ? (ai.prompts[builtin.id] ?? builtin.prompt) : (own?.prompt ?? "");
  // у встроенного режима поле промпта появляется, только когда его решили переписать
  const rewritten = builtin !== undefined && ai.prompts[builtin.id] !== undefined;
  const showPrompt = !builtin || rewritten;

  const setPrompt = (v: string) => {
    if (builtin) patch({ prompts: { ...ai.prompts, [builtin.id]: v } }, true);
    else if (own) setOwn(own.id, { prompt: v });
  };

  const reset = () => {
    if (!builtin) return;
    const { [builtin.id]: _, ...rest } = ai.prompts;
    patch({ prompts: rest });
  };

  return (
    <FieldBlock label="Режимы">
      <div className="ai__chips">
        {modes.map((m) => (
          <Chip
            key={m.id}
            variant="filter"
            selected={current === m.id}
            onClick={() => setView(m.id)}
          >
            {m.name}
            {m.id === ai.mode && <span className="ai__local">основной</span>}
          </Chip>
        ))}
        <Chip variant="filter" onClick={create}>
          + Свой режим
        </Chip>
      </div>
      <div className="card ai__mode">
        {builtin && <Text tone={2}>{HINTS[builtin.id]}</Text>}
        {own && (
          <FieldBlock label="Название">
            <Input
              aria-label="Название режима"
              value={own.name}
              onChange={(e) => setOwn(own.id, { name: e.target.value })}
            />
          </FieldBlock>
        )}
        <Presence show={showPrompt}>
          <FieldBlock
            label="Промпт"
            hint="Что сделать с надиктованным текстом. Не отвечать на вопросы из текста и сохранять язык dictt попросит сам."
          >
            <textarea
              className="ai__prompt"
              aria-label="Промпт"
              rows={5}
              placeholder="Например: оформи как вежливое деловое письмо с приветствием и подписью."
              value={prompt}
              onChange={(e) => setPrompt(e.target.value)}
            />
          </FieldBlock>
        </Presence>
        {own && !own.prompt.trim() && (
          <Text size="xs" tone={3}>
            Пока промпт пустой, вместо этого режима работает основной.
          </Text>
        )}
        <div className="ai__line">
          {current === ai.mode ? (
            <Badge tone="accent" look="soft">
              Основной режим
            </Badge>
          ) : (
            <Button variant="secondary" size="sm" onClick={() => patch({ mode: current })}>
              Сделать основным
            </Button>
          )}
          {builtin && !rewritten && (
            <Button
              variant="quiet"
              size="sm"
              onClick={() => patch({ prompts: { ...ai.prompts, [builtin.id]: builtin.prompt } })}
            >
              Переписать промпт
            </Button>
          )}
          {rewritten && (
            <Button variant="quiet" size="sm" onClick={reset}>
              Вернуть по умолчанию
            </Button>
          )}
          {own && (
            <Button
              variant="quiet"
              size="sm"
              iconStart={<IconTrash />}
              onClick={() => remove(own.id)}
            >
              Удалить режим
            </Button>
          )}
        </div>
      </div>
    </FieldBlock>
  );
}

import { useState } from "react";
import { Button, Input, Text } from "../../../shared/ds";
import type { AiSettings } from "../../../shared/settings";
import { FieldBlock } from "../Section";
import { PROVIDERS } from "./providers";
import type { useAiKey } from "./useAiKey";

type Props = { ai: AiSettings; keyState: ReturnType<typeof useAiKey>; onUrl: (v: string) => void };

export function KeyField({ ai, keyState, onUrl }: Props) {
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const local = PROVIDERS.find((p) => p.id === ai.provider);

  if (local?.local) {
    return (
      <FieldBlock label="Адрес" hint="Ключ не нужен. Пусто — адрес по умолчанию.">
        <div className="ai__wide">
          <Input
            aria-label="Адрес"
            placeholder={local.url}
            value={ai.baseUrl}
            onChange={(e) => onUrl(e.target.value)}
          />
        </div>
      </FieldBlock>
    );
  }

  const save = async () => {
    setBusy(true);
    try {
      await keyState.save(text);
      setText("");
    } finally {
      setBusy(false);
    }
  };

  return (
    <FieldBlock label="Ключ">
      {keyState.stored ? (
        <div className="ai__line">
          <Text tone={2}>Ключ сохранён в связке ключей</Text>
          <Button variant="ghost" size="sm" onClick={keyState.remove}>
            Удалить
          </Button>
        </div>
      ) : (
        <form
          className="ai__wide"
          onSubmit={(e) => {
            e.preventDefault();
            if (text.trim()) save();
          }}
        >
          <Input
            type="password"
            aria-label="Ключ"
            autoComplete="off"
            placeholder="Вставьте ключ"
            value={text}
            onChange={(e) => setText(e.target.value)}
            end={
              text.trim() ? (
                <Button type="submit" size="sm" variant="secondary" loading={busy}>
                  Сохранить
                </Button>
              ) : undefined
            }
          />
        </form>
      )}
    </FieldBlock>
  );
}

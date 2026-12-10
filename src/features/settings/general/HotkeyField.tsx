import { useState } from "react";
import { api } from "../../../shared/api";
import type { Hotkey } from "../../../shared/settings";
import { FieldBlock } from "../Section";

export function HotkeyField({
  hotkey,
  onChange,
}: {
  hotkey: Hotkey;
  onChange: (h: Hotkey) => void;
}) {
  const [waiting, setWaiting] = useState(false);

  const capture = async () => {
    setWaiting(true);
    try {
      onChange(await api.captureHotkey());
    } catch {
      // таймаут или отмена: оставляем прежнюю клавишу
    } finally {
      setWaiting(false);
    }
  };

  return (
    <FieldBlock label="Горячая клавиша">
      <button
        type="button"
        className="hotkey-btn"
        data-waiting={waiting}
        disabled={waiting}
        onClick={capture}
      >
        {waiting ? "Нажми клавишу…" : hotkey.label}
      </button>
    </FieldBlock>
  );
}

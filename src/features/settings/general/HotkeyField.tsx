import { useEffect, useRef, useState } from "react";
import { api } from "../../../shared/api";
import type { Hotkey } from "../../../shared/settings";
import { isMac } from "../indicator/FullscreenField";
import { FieldBlock } from "../Section";

/** Windows virtual-key codes for KeyboardEvent.code: the window's own fallback when the system hook is silent. */
function windowsVk(code: string): number | undefined {
  const fixed: Record<string, number> = {
    AltLeft: 0xa4,
    AltRight: 0xa5,
    ControlLeft: 0xa2,
    ControlRight: 0xa3,
    ShiftLeft: 0xa0,
    ShiftRight: 0xa1,
    MetaLeft: 0x5b,
    MetaRight: 0x5c,
    CapsLock: 0x14,
    Space: 0x20,
    Escape: 0x1b,
  };
  if (code in fixed) return fixed[code];
  const letter = code.match(/^Key([A-Z])$/);
  if (letter) return letter[1].charCodeAt(0);
  const digit = code.match(/^Digit(\d)$/);
  if (digit) return 0x30 + Number(digit[1]);
  const f = code.match(/^F(\d{1,2})$/);
  if (f && Number(f[1]) >= 1 && Number(f[1]) <= 24) return 0x6f + Number(f[1]);
  return undefined;
}

export function HotkeyField({
  hotkey,
  onChange,
}: {
  hotkey: Hotkey;
  onChange: (h: Hotkey) => void;
}) {
  const [waiting, setWaiting] = useState(false);
  const [missed, setMissed] = useState(false);
  const done = useRef(true);
  const session = useRef(0);

  const finish = (h: Hotkey | null) => {
    if (done.current) return;
    done.current = true;
    setWaiting(false);
    if (h) onChange(h);
    setMissed(!h);
  };

  const capture = () => {
    const id = ++session.current;
    done.current = false;
    setMissed(false);
    setWaiting(true);
    api.captureHotkey().then(
      (h) => {
        if (session.current === id) finish(h);
      },
      () => {
        if (session.current === id) finish(null);
      },
    );
  };

  // Windows: the settings window also listens, in case the system hook misses the key.
  // Keys are collected while held; the combination is taken on the first release.
  const keys = useRef<number[]>([]);
  // biome-ignore lint/correctness/useExhaustiveDependencies: finish reads refs only, re-subscribing per render is not needed
  useEffect(() => {
    if (!waiting || isMac) return;
    keys.current = [];
    let ctrlAt = -1;
    let claimed = false;
    const onDown = (e: KeyboardEvent) => {
      e.preventDefault();
      if (claimed) return;
      const vk = windowsVk(e.code);
      if (vk === undefined || keys.current.includes(vk)) return;
      if (vk === 0xa2) ctrlAt = e.timeStamp;
      // AltGr: Windows sends a fake Left Ctrl right before Right Alt; the hook skips it, so do we
      if (vk === 0xa5 && e.timeStamp - ctrlAt < 40)
        keys.current = keys.current.filter((k) => k !== 0xa2);
      keys.current.push(vk);
    };
    const onUp = (e: KeyboardEvent) => {
      e.preventDefault();
      if (done.current || claimed || keys.current.length === 0) return;
      claimed = true;
      const all = keys.current;
      keys.current = [];
      // Claim this capture before cancelling the hook: cancellation rejects its
      // pending promise and used to win the race with hotkeyFromCode.
      const id = ++session.current;
      void api.cancelHotkeyCapture().catch(() => {});
      api.hotkeyFromCode(all[all.length - 1], all.slice(0, -1)).then(
        (h) => {
          if (session.current === id) finish(h);
        },
        () => {
          if (session.current === id) finish(null);
        },
      );
    };
    window.addEventListener("keydown", onDown, true);
    window.addEventListener("keyup", onUp, true);
    return () => {
      window.removeEventListener("keydown", onDown, true);
      window.removeEventListener("keyup", onUp, true);
    };
  }, [waiting]);

  return (
    <FieldBlock
      label="Горячая клавиша"
      hint={
        missed
          ? "Не поймал нажатие. Нажми на поле и сразу нажми нужную клавишу."
          : waiting
            ? "Одна клавиша или сочетание: зажми все клавиши вместе и отпусти."
            : undefined
      }
    >
      <button
        type="button"
        className="hotkey-btn"
        data-waiting={waiting}
        disabled={waiting}
        onClick={capture}
      >
        {waiting ? "Нажми клавишу или сочетание…" : hotkey.label}
      </button>
    </FieldBlock>
  );
}

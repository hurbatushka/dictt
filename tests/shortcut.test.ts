// bun test tests/
import { describe, expect, test } from "bun:test";
import { shortcutFromEvent, shortcutLabel } from "../src/features/settings/subtitles/shortcut";

const ev = (code: string, mods: Partial<Record<"ctrl" | "alt" | "shift" | "meta", boolean>> = {}) => ({
  code,
  ctrlKey: !!mods.ctrl,
  altKey: !!mods.alt,
  shiftKey: !!mods.shift,
  metaKey: !!mods.meta,
});

describe("shortcutFromEvent", () => {
  test("builds an accelerator", () => {
    expect(shortcutFromEvent(ev("KeyS", { alt: true, shift: true }))).toBe("Alt+Shift+KeyS");
    expect(shortcutFromEvent(ev("Digit1", { ctrl: true, meta: true }))).toBe("Control+Super+Digit1");
  });
  test("waits while only modifiers are held", () => {
    expect(shortcutFromEvent(ev("AltLeft", { alt: true }))).toBeNull();
    expect(shortcutFromEvent(ev("ShiftRight", { shift: true }))).toBeNull();
  });
  test("refuses plain typing keys", () => {
    expect(shortcutFromEvent(ev("KeyS"))).toBeNull();
    expect(shortcutFromEvent(ev("KeyS", { shift: true }))).toBeNull();
  });
  test("allows a lone function key", () => {
    expect(shortcutFromEvent(ev("F9"))).toBe("F9");
  });
});

describe("shortcutLabel", () => {
  test("mac symbols", () => {
    expect(shortcutLabel("Alt+Shift+KeyS", true)).toBe("⌥⇧S");
    expect(shortcutLabel("Control+Super+Digit1", true)).toBe("⌃⌘1");
  });
  test("windows names", () => {
    expect(shortcutLabel("Alt+Shift+KeyS", false)).toBe("Alt+Shift+S");
    expect(shortcutLabel("Control+Space", false)).toBe("Ctrl+Пробел");
  });
  test("empty", () => {
    expect(shortcutLabel("", true)).toBe("");
  });
});

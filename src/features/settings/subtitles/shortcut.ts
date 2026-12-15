/** Сочетания для субтитров в формате плагина global-shortcut: "Alt+Shift+KeyS". */

const MODS = ["Control", "Alt", "Shift", "Super"] as const;
type Mod = (typeof MODS)[number];

const MAC: Record<Mod, string> = { Control: "⌃", Alt: "⌥", Shift: "⇧", Super: "⌘" };
const WIN: Record<Mod, string> = { Control: "Ctrl", Alt: "Alt", Shift: "Shift", Super: "Win" };

const NAMED: Record<string, string> = {
  Space: "Пробел",
  Enter: "Enter",
  Backquote: "`",
  Minus: "-",
  Equal: "=",
  BracketLeft: "[",
  BracketRight: "]",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  Comma: ",",
  Period: ".",
  Slash: "/",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
};

/** Подпись основной клавиши по KeyboardEvent.code: KeyS → S, Digit1 → 1. */
function keyLabel(code: string) {
  const m = code.match(/^(?:Key|Digit)(.)$/);
  if (m) return m[1];
  return NAMED[code] ?? code;
}

/** Строка сочетания для людей: ⌥⇧S на Mac, Alt+Shift+S на Windows. */
export function shortcutLabel(accel: string, mac: boolean) {
  if (!accel) return "";
  const parts = accel.split("+");
  const key = parts.pop() ?? "";
  const mods = MODS.filter((m) => parts.includes(m));
  const names = mac ? MAC : WIN;
  const label = keyLabel(key);
  return mac
    ? `${mods.map((m) => names[m]).join("")}${label}`
    : [...mods.map((m) => names[m]), label].join("+");
}

const MODIFIER_CODES = /^(Shift|Control|Alt|Meta|OS)(Left|Right)?$/;
const FKEY = /^F([1-9]|1[0-9]|2[0-4])$/;

/**
 * Сочетание из нажатия клавиши, когда поле ждёт ввода. null — ещё не готово (нажат только модификатор)
 * или так нельзя (буква без модификатора перехватила бы обычный набор текста).
 */
export function shortcutFromEvent(e: {
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}): string | null {
  if (MODIFIER_CODES.test(e.code) || e.code === "CapsLock" || !e.code) return null;
  const mods: Mod[] = [];
  if (e.ctrlKey) mods.push("Control");
  if (e.altKey) mods.push("Alt");
  if (e.shiftKey) mods.push("Shift");
  if (e.metaKey) mods.push("Super");
  // одна F-клавиша — можно; остальным нужен хотя бы один модификатор кроме Shift
  const strong = mods.some((m) => m !== "Shift");
  if (!strong && !FKEY.test(e.code)) return null;
  return [...mods, e.code].join("+");
}

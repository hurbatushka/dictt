/** mods — клавиши, которые держат вместе с основной (Ctrl, Shift…); пусто = одна клавиша. */
export type Hotkey = { code: number; label: string; mods?: number[] };
export type Mode = "hold" | "tap" | "both";
export type Position = "bottom" | "top" | "notch" | "island" | "cursor" | "corner";
/** blob — шар AudioOrb, wave — волна Siri, edge — свечение по краям экрана */
export type Look = "matrix" | "bars" | "blob" | "wave" | "edge";
export type ColorName = "white" | "amber" | "ember" | "ice" | "iris" | "mint";
type Background = "dark" | "glass" | "none";
export type Language = "ru" | "uk" | "en" | "es" | "it" | "pt" | "fa" | "km" | "uz" | "auto";

export type FullscreenPosition = "same" | "notch" | "island" | "top" | "cursor" | "hidden";

export type EdgeStyle = "aura" | "comet" | "halo" | "mist" | "neon" | "horizon" | "prism";

export type IndicatorSettings = {
  position: Position;
  look: Look;
  color: ColorName;
  background: Background;
  opacity: number;
  /** macOS: indicator place over full-screen apps */
  fullscreen: FullscreenPosition;
  /** стиль свечения для вида «Края экрана» */
  edge: EdgeStyle;
};

/** Встроенный режим (clean, rewrite, structure, task) или id своего режима. */
export type AiMode = string;
/** Свой режим: название и инструкция для ИИ. */
export type CustomMode = { id: string; name: string; prompt: string };
/** В этой программе свой режим; mode "off" — без ИИ. */
export type AppRule = { app: string; name: string; mode: string };
export type AiProvider =
  | "openrouter"
  | "openai"
  | "anthropic"
  | "groq"
  | "gemini"
  | "ollama"
  | "lmstudio";
export type AiSettings = {
  enabled: boolean;
  /** режим по умолчанию */
  mode: AiMode;
  /** свои формулировки встроенных режимов, по id */
  prompts: Record<string, string>;
  modes: CustomMode[];
  apps: AppRule[];
  provider: AiProvider;
  model: string;
  baseUrl: string;
  /** учитывать недавние фразы */
  context: boolean;
  /** выделенный текст при начале диктовки меняется по просьбе голосом */
  edit: boolean;
  translate: {
    /** язык режима «Перевести», код из translate_languages */
    to: string;
    /** «Переведи на английский …» в начале речи переводит эту фразу */
    phrase: boolean;
  };
  /** тот же текст в том же режиме — сохранённый ответ, без запроса */
  cache: boolean;
  /** сервис кэширует постоянную часть запроса */
  promptCache: boolean;
};

type MeetingsSettings = {
  /** пусто — Документы/dictt/Встречи */
  folder: string;
  /** записывать звук системы — голоса собеседников */
  systemAudio: boolean;
  /** ИИ-разбор после встречи */
  summary: boolean;
  /** пользователь видел напоминание предупредить собеседников */
  consentSeen: boolean;
};

export type SubtitlesSource = "system" | "microphone";
type SubtitlesSettings = {
  /** звук компьютера (созвон, видео) или микрофон */
  source: SubtitlesSource;
  /** "auto": язык слышит отдельная модель; иначе модель tinyasr, среди её языков язык определяется сам */
  group: string;
  /** язык субтитров */
  target: string;
  /** размер русского текста, px */
  fontSize: number;
  /** показывать английский текст над переводом */
  original: boolean;
  /** сочетание для вкл/выкл, например "Alt+Shift+KeyS"; пусто — нет */
  shortcut: string;
};

export type DictionaryEntry = { from: string; to: string; learned: boolean };

export type Settings = {
  hotkey: Hotkey;
  mode: Mode;
  doubleTapMs: number;
  escCancels: boolean;
  sounds: boolean;
  restoreClipboard: boolean;
  showInDock: boolean;
  autoUpdate: boolean;
  launchAtLogin: boolean;
  liveTyping: boolean;
  indicator: IndicatorSettings;
  language: Language;
  /** чем распознаётся диктовка: пусто — tinyasr, иначе id модели GigaAM */
  recognizer: string;
  microphone: string;
  dictionary: DictionaryEntry[];
  ai: AiSettings;
  historyEnabled: boolean;
  clipboardHistory: boolean;
  meetings: MeetingsSettings;
  subtitles: SubtitlesSettings;
  /** предлагать добавить в словарь слово, которое поправили после вставки */
  learn: boolean;
  /** первая настройка пройдена или пропущена */
  onboarded: boolean;
};

export const DEFAULT_SETTINGS: Settings = {
  hotkey: { code: 61, label: "Правый ⌥ Option" },
  mode: "both",
  doubleTapMs: 350,
  escCancels: true,
  sounds: false,
  restoreClipboard: true,
  showInDock: false,
  autoUpdate: true,
  launchAtLogin: true,
  liveTyping: true,
  indicator: {
    position: "bottom",
    look: "bars",
    color: "white",
    background: "glass",
    opacity: 45,
    fullscreen: "same",
    edge: "aura",
  },
  language: "ru",
  recognizer: "",
  microphone: "",
  dictionary: [],
  ai: {
    enabled: false,
    mode: "clean",
    prompts: {},
    modes: [],
    apps: [],
    provider: "openrouter",
    model: "",
    baseUrl: "",
    context: true,
    edit: true,
    translate: { to: "en", phrase: true },
    cache: true,
    promptCache: true,
  },
  historyEnabled: true,
  clipboardHistory: true,
  meetings: { folder: "", systemAudio: true, summary: true, consentSeen: false },
  subtitles: {
    source: "system",
    group: "auto",
    target: "ru",
    fontSize: 26,
    original: false,
    shortcut: "Alt+Shift+KeyS",
  },
  learn: true,
  onboarded: false,
};

export const COLORS: { id: ColorName; name: string; rgb: string }[] = [
  { id: "white", name: "Белый", rgb: "255,255,255" },
  { id: "amber", name: "Янтарь", rgb: "255,196,61" },
  { id: "ember", name: "Угли", rgb: "255,122,69" },
  { id: "ice", name: "Лёд", rgb: "120,200,255" },
  { id: "iris", name: "Ирис", rgb: "170,120,255" },
  { id: "mint", name: "Мята", rgb: "120,230,180" },
];

export const colorOf = (id: ColorName) => COLORS.find((c) => c.id === id) ?? COLORS[0];

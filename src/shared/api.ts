import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";
import {
  type AiProvider,
  DEFAULT_SETTINGS,
  type Hotkey,
  type Position,
  type Settings,
} from "./settings";

export type DictationState = "idle" | "listening" | "processing" | "done" | "error" | "cancelled";
export type Permissions = {
  microphone: "granted" | "denied" | "unknown";
  accessibility: boolean;
  /** macOS «Мониторинг ввода»: без него dictt не видит клавишу */
  inputMonitoring: boolean;
};
export type PermissionKind = "microphone" | "accessibility" | "input";
export type UpdateInfo = {
  status: "upToDate" | "available" | "notConfigured" | "error";
  version?: string;
  notes?: string;
  date?: string;
  message?: string;
};

export type RunningApp = { id: string; name: string };
export type BuiltinMode = { id: string; name: string; prompt: string };
export type Lang = { code: string; name: string };
export type Stats = {
  words: number;
  dictations: number;
  speakingMs: number;
  /** первая диктовка, YYYY-MM-DD */
  since: string;
  /** слов по дням, YYYY-MM-DD */
  days: Record<string, number>;
};

export type AiTestResult = { ok: boolean; ms: number; sample?: string; message?: string };

export type HistoryEntry = { id: number; at: number; text: string };
/** «Надиктовано» или «Скопировано» самим пользователем. */
export type HistoryKind = "dictated" | "copied";
export type Microphone = { id: string; name: string };
export type MicrophoneTestResult = {
  hasSignal: boolean;
  receivedAudio: boolean;
  cancelled: boolean;
  wavBase64: string;
};

export type SpeechModel = {
  name: string;
  langs: string[];
  sizeMb: number;
  downloaded: boolean;
  active: boolean;
};

/** Модель GigaAM, которой можно распознавать диктовку вместо tinyasr. */
export type Recognizer = {
  id: string;
  title: string;
  note: string;
  sizeMb: number;
  downloaded: boolean;
  /** загружена и сейчас распознаёт диктовку */
  active: boolean;
};

export type MeetingStatus = {
  recording: boolean;
  startedAt?: number;
  path?: string;
  /** звук собеседников тоже пишется */
  systemAudio: boolean;
  warning?: string;
  /** файл, для которого ИИ пишет разбор */
  summarizing?: string;
};
export type MeetingFile = {
  path: string;
  title: string;
  date: string;
  duration?: string;
  summary?: string;
  modified: number;
};
export type MeetingLine = { who: string; at: number; text: string };

export type SubtitlesStatus = {
  running: boolean;
  source?: "system" | "microphone" | null;
  /** все модели для выбранных языков скачаны */
  modelReady: boolean;
  /** сколько ещё скачать, МБ */
  downloadMb: number;
  /** сколько модели перевода занимают на диске, МБ */
  diskMb: number;
  /** язык, который слышно сейчас */
  lang?: string | null;
  error?: string | null;
};
export type SubtitleLine = { original: string; text: string; lang: string; live: boolean };

type Commands = {
  subtitles_status: { args: undefined; ret: SubtitlesStatus };
  set_subtitles: { args: { on: boolean }; ret: SubtitlesStatus };
  download_subtitles_model: { args: undefined; ret: SubtitlesStatus };
  remove_subtitles_model: { args: undefined; ret: SubtitlesStatus };
  preview_subtitles: { args: undefined; ret: undefined };
  meeting_status: { args: undefined; ret: MeetingStatus };
  start_meeting: { args: undefined; ret: MeetingStatus };
  stop_meeting: { args: undefined; ret: undefined };
  list_meetings: { args: undefined; ret: MeetingFile[] };
  meetings_folder: { args: undefined; ret: string };
  open_meeting: { args: { path?: string }; ret: undefined };
  list_microphones: { args: undefined; ret: Microphone[] };
  test_microphone: { args: { microphone: string; testId: string }; ret: MicrophoneTestResult };
  stop_microphone_test: { args: { testId: string }; ret: undefined };
  get_history: { args: { kind: HistoryKind }; ret: HistoryEntry[] };
  delete_history_item: { args: { id: number; kind: HistoryKind }; ret: undefined };
  clear_history: { args: { kind: HistoryKind }; ret: undefined };
  copy_text: { args: { text: string }; ret: undefined };
  set_ai_key: { args: { provider: AiProvider; key: string }; ret: undefined };
  has_ai_key: { args: { provider: AiProvider }; ret: boolean };
  list_ai_models: { args: { provider: AiProvider; baseUrl?: string }; ret: string[] };
  test_ai: { args: undefined; ret: AiTestResult };
  ai_cache_count: { args: undefined; ret: number };
  clear_ai_cache: { args: undefined; ret: undefined };
  running_apps: { args: undefined; ret: RunningApp[] };
  app_from_path: { args: { path: string }; ret: RunningApp | null };
  choose_app: { args: undefined; ret: RunningApp | null };
  ai_builtin_modes: { args: undefined; ret: BuiltinMode[] };
  translate_languages: { args: undefined; ret: Lang[] };
  get_stats: { args: undefined; ret: Stats };
  pending_update: { args: undefined; ret: UpdateInfo | null };
  clear_ai_context: { args: undefined; ret: undefined };
  get_settings: { args: undefined; ret: Settings };
  speech_models: { args: undefined; ret: SpeechModel[] };
  answer_suggestion: { args: { accept: boolean; from: string; to: string }; ret: undefined };
  prepare_language: { args: { lang: string }; ret: undefined };
  recognizers: { args: undefined; ret: Recognizer[] };
  prepare_recognizer: { args: { id: string }; ret: undefined };
  remove_recognizer: { args: { id: string }; ret: undefined };
  set_settings: { args: { settings: Settings }; ret: Settings };
  capture_hotkey: { args: undefined; ret: Hotkey };
  cancel_hotkey_capture: { args: undefined; ret: undefined };
  hotkey_from_code: { args: { code: number; mods?: number[] }; ret: Hotkey };
  permissions_status: { args: undefined; ret: Permissions };
  open_permission_settings: { args: { kind: PermissionKind }; ret: undefined };
  request_accessibility: { args: undefined; ret: boolean };
  restart_app: { args: undefined; ret: undefined };
  open_logs: { args: undefined; ret: undefined };
  start_dictation: { args: undefined; ret: undefined };
  stop_dictation: { args: undefined; ret: undefined };
  cancel_dictation: { args: undefined; ret: undefined };
  get_last_text: { args: undefined; ret: string | null };
  check_update: { args: undefined; ret: UpdateInfo };
  install_update: { args: undefined; ret: undefined };
};

export type Events = {
  "microphone://test-level": { testId: string; level: number };
  "dictation://state": { state: DictationState; message?: string };
  "dictation://level": { level: number };
  "dictation://partial": { text: string };
  "dictation://inserted": { text: string };
  "settings://changed": Settings;
  "history://added": HistoryEntry;
  "clipboard://added": HistoryEntry;
  "hud://position": { position: Position };
  "update://available": { version?: string; notes?: string };
  "update://progress": { downloaded: number; total: number | null };
  "update://error": { message: string };
  "dictionary://suggest": { from: string; to: string };
  "models://progress": { name: string; done: number; total: number };
  "meeting://status": MeetingStatus;
  "meeting://line": MeetingLine;
  "meeting://saved": string;
  "meeting://error": string;
  "meeting://consent": null;
  "subtitles://status": SubtitlesStatus;
  "subtitles://text": { lines: SubtitleLine[] };
  "subtitles://progress": { done: number; total: number };
  "subtitles://error": string;
};

const inTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

// Браузерный режим: настройки в памяти, чтобы интерфейс можно было смотреть без Tauri.
let memory: Settings = structuredClone(DEFAULT_SETTINGS);
const bus = new EventTarget();

function emitLocal<K extends keyof Events>(name: K, payload: Events[K]) {
  bus.dispatchEvent(new CustomEvent(name, { detail: payload }));
}

function sampleHistory(): HistoryEntry[] {
  const at = (days: number, h: number, m: number) => {
    const d = new Date();
    d.setDate(d.getDate() - days);
    d.setHours(h, m, 0, 0);
    return d.getTime();
  };
  return [
    { id: 3, at: at(0, 16, 42), text: "Привет, это тестовая диктовка. Всё работает." },
    { id: 2, at: at(0, 9, 15), text: "Завтра в десять созвон по поводу дизайна." },
    { id: 1, at: at(1, 21, 3), text: "Купить молоко, хлеб и яйца." },
  ];
}
const historyMemory: Record<HistoryKind, HistoryEntry[]> = {
  dictated: sampleHistory(),
  copied: [
    { id: 12, at: Date.now() - 60_000, text: "https://github.com/hurbatushka/dictt" },
    { id: 11, at: Date.now() - 3_600_000, text: "npm run tauri build" },
  ],
};
// браузерный режим: события можно посылать из консоли, чтобы смотреть экраны без Tauri
if (typeof window !== "undefined" && !inTauri())
  (window as unknown as { dicttEmit: typeof emitLocal }).dicttEmit = emitLocal;
const modelsMemory: SpeechModel[] = [
  { name: "en-ru-uk", langs: ["ru", "uk", "en"], sizeMb: 31.9, downloaded: true, active: true },
  {
    name: "en-es-it-pt",
    langs: ["es", "it", "pt", "en"],
    sizeMb: 30.7,
    downloaded: false,
    active: false,
  },
  { name: "en-fa", langs: ["fa", "en"], sizeMb: 28.7, downloaded: false, active: false },
  { name: "en-km", langs: ["km", "en"], sizeMb: 28.7, downloaded: false, active: false },
  { name: "uz", langs: ["uz", "en"], sizeMb: 32.6, downloaded: false, active: false },
];
const recognizersMemory: Recognizer[] = [
  {
    id: "gigaam-v4",
    title: "GigaAM-v4",
    note: "Модель Сбера, точнее tinyasr на русской речи",
    sizeMb: 243.3,
    downloaded: false,
    active: false,
  },
  {
    id: "gigaam-dev",
    title: "GigaAM-Dev",
    note: "GigaAM-v4, дообученная на IT-терминах: Claude Code, GitHub, vLLM",
    sizeMb: 243.3,
    downloaded: false,
    active: false,
  },
];

function toneWav(): string {
  const rate = 8000;
  const n = rate * 2;
  const buf = new DataView(new ArrayBuffer(44 + n * 2));
  const str = (o: number, t: string) => {
    for (let i = 0; i < t.length; i++) buf.setUint8(o + i, t.charCodeAt(i));
  };
  str(0, "RIFF");
  buf.setUint32(4, 36 + n * 2, true);
  str(8, "WAVEfmt ");
  buf.setUint32(16, 16, true);
  buf.setUint16(20, 1, true);
  buf.setUint16(22, 1, true);
  buf.setUint32(24, rate, true);
  buf.setUint32(28, rate * 2, true);
  buf.setUint16(32, 2, true);
  buf.setUint16(34, 16, true);
  str(36, "data");
  buf.setUint32(40, n * 2, true);
  for (let i = 0; i < n; i++)
    buf.setInt16(44 + i * 2, Math.sin((i / rate) * 2 * Math.PI * 440) * 3000, true);
  let bin = "";
  const bytes = new Uint8Array(buf.buffer);
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin);
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

// браузерный режим: встреча «идёт», реплики появляются раз в пару секунд
let subtitlesMemory: SubtitlesStatus = {
  running: false,
  modelReady: false,
  downloadMb: 960,
  diskMb: 470,
};
let meetingMemory: MeetingStatus = { recording: false, systemAudio: false };
let meetingTimer: ReturnType<typeof setInterval> | undefined;
const MOCK_LINES: MeetingLine[] = [
  { who: "Собеседники", at: 3, text: "Давайте начнём с макетов экрана настроек." },
  { who: "Я", at: 7, text: "Да, я посмотрел, в целом нравится." },
  { who: "Собеседники", at: 12, text: "Тогда к пятнице доделаю тёмную тему." },
];
const meetingsMemory: MeetingFile[] = [
  {
    path: "/Users/me/Documents/dictt/Встречи/2026-12-14 11-00 Планирование релиза 1.1.md",
    title: "Планирование релиза 1.1",
    date: "2026-12-14 11:00",
    duration: "38 мин",
    summary: "Решили выпустить запись встреч в 1.1, разделение по голосам — следующим шагом.",
    modified: Date.now() - 3_600_000,
  },
  {
    path: "/Users/me/Documents/dictt/Встречи/2026-12-12 16-30 Созвон с дизайнером.md",
    title: "Созвон с дизайнером",
    date: "2026-12-12 16:30",
    duration: "1 ч 5 мин",
    summary: "Обсудили страницу микрофона и индикатор над полноэкранными окнами.",
    modified: Date.now() - 2 * 86_400_000,
  },
];

const fallbacks: {
  [K in keyof Commands]: (args: Commands[K]["args"]) => Promise<Commands[K]["ret"]>;
} = {
  meeting_status: async () => meetingMemory,
  start_meeting: async () => {
    meetingMemory = { recording: true, startedAt: Date.now(), systemAudio: true, path: "demo.md" };
    let i = 0;
    meetingTimer = setInterval(() => {
      const line = MOCK_LINES[i++ % MOCK_LINES.length];
      emitLocal("meeting://line", {
        ...line,
        at: (Date.now() - (meetingMemory.startedAt ?? 0)) / 1000,
      });
    }, 2500);
    emitLocal("meeting://status", meetingMemory);
    return meetingMemory;
  },
  stop_meeting: async () => {
    clearInterval(meetingTimer);
    meetingMemory = { recording: false, systemAudio: false, summarizing: "demo.md" };
    emitLocal("meeting://status", meetingMemory);
    await sleep(2500);
    meetingMemory = { recording: false, systemAudio: false };
    meetingsMemory.unshift({
      path: "/Users/me/Documents/dictt/Встречи/demo.md",
      title: "Обсуждение макетов",
      date: new Date().toISOString().slice(0, 16).replace("T", " "),
      duration: "1 мин",
      summary: "Макеты одобрены, тёмная тема к пятнице.",
      modified: Date.now(),
    });
    emitLocal("meeting://saved", "demo.md");
    emitLocal("meeting://status", meetingMemory);
  },
  subtitles_status: async () => subtitlesMemory,
  set_subtitles: async ({ on }) => {
    if (on && !subtitlesMemory.modelReady) throw "Сначала скачайте модель перевода";
    subtitlesMemory = {
      ...subtitlesMemory,
      running: on,
      source: on ? "system" : null,
      lang: on ? "es" : null,
    };
    emitLocal("subtitles://status", subtitlesMemory);
    return subtitlesMemory;
  },
  download_subtitles_model: async () => {
    const total = subtitlesMemory.downloadMb * 1_000_000;
    for (let i = 1; i <= 25; i++) {
      await sleep(80);
      emitLocal("subtitles://progress", { done: (total * i) / 25, total });
    }
    subtitlesMemory = { ...subtitlesMemory, modelReady: true, downloadMb: 0 };
    return subtitlesMemory;
  },
  remove_subtitles_model: async () => {
    subtitlesMemory = { ...subtitlesMemory, running: false, modelReady: false, downloadMb: 960 };
    return subtitlesMemory;
  },
  preview_subtitles: async () => {},
  list_meetings: async () => meetingsMemory,
  meetings_folder: async () => "/Users/me/Documents/dictt/Встречи",
  open_meeting: async () => {},
  list_microphones: async () => [
    { id: "builtin", name: "Микрофон MacBook Pro" },
    { id: "airpods", name: "AirPods Pro" },
    { id: "usb", name: "Shure MV7+ USB" },
  ],
  test_microphone: async ({ testId }) => {
    // браузерный режим: изображаем речь и отдаём короткий тон, чтобы было что послушать
    for (let i = 0; i < 40; i++) {
      await sleep(70);
      emitLocal("microphone://test-level", {
        testId,
        level: Math.abs(Math.sin(i / 3)) * (0.25 + Math.random() * 0.35),
      });
    }
    return { hasSignal: true, receivedAudio: true, cancelled: false, wavBase64: toneWav() };
  },
  stop_microphone_test: async () => {},
  get_history: async (a) => historyMemory[a.kind],
  delete_history_item: async (a) => {
    historyMemory[a.kind] = historyMemory[a.kind].filter((e) => e.id !== a.id);
  },
  clear_history: async (a) => {
    historyMemory[a.kind] = [];
  },
  copy_text: async (a) => {
    await navigator.clipboard?.writeText(a?.text ?? "").catch(() => {});
  },
  get_settings: async () => memory,
  speech_models: async () => modelsMemory,
  answer_suggestion: async ({ accept, from, to }) => {
    if (accept) {
      memory = { ...memory, dictionary: [...memory.dictionary, { from, to, learned: true }] };
      emitLocal("settings://changed", memory);
    }
  },
  prepare_language: async ({ lang }) => {
    const m = modelsMemory.find((x) => x.langs.includes(lang)) ?? modelsMemory[0];
    if (!m.downloaded) {
      const total = m.sizeMb * 1_048_576;
      for (let i = 1; i <= 20; i++) {
        await sleep(90);
        emitLocal("models://progress", { name: m.name, done: (total * i) / 20, total });
      }
      m.downloaded = true;
    }
    for (const x of modelsMemory) x.active = x === m;
  },
  recognizers: async () => recognizersMemory.map((r) => ({ ...r })),
  prepare_recognizer: async ({ id }) => {
    const r = recognizersMemory.find((x) => x.id === id);
    if (r && !r.downloaded) {
      const total = r.sizeMb * 1_048_576;
      for (let i = 1; i <= 20; i++) {
        await sleep(90);
        emitLocal("models://progress", { name: r.id, done: (total * i) / 20, total });
      }
      r.downloaded = true;
    }
    for (const x of recognizersMemory) x.active = x === r;
  },
  remove_recognizer: async ({ id }) => {
    if (memory.recognizer === id) throw new Error("Сначала выберите другую модель");
    const r = recognizersMemory.find((x) => x.id === id);
    if (r) Object.assign(r, { downloaded: false, active: false });
  },
  set_settings: async (a) => {
    memory = a?.settings ?? memory;
    emitLocal("settings://changed", memory);
    return memory;
  },
  cancel_hotkey_capture: async () => {},
  hotkey_from_code: async ({ code, mods }) => ({
    code,
    mods,
    label: [...(mods ?? []), code].map((c) => `Клавиша ${c}`).join(" + "),
  }),
  clear_ai_context: async () => {},
  capture_hotkey: async () => {
    await sleep(900);
    return { code: 2, mods: [55, 56], label: "⌘ + ⇧ + D" };
  },
  permissions_status: async () => ({
    microphone: "granted",
    accessibility: true,
    inputMonitoring: true,
  }),
  open_permission_settings: async () => {},
  request_accessibility: async () => true,
  restart_app: async () => {},
  open_logs: async () => {},
  start_dictation: async () => {},
  stop_dictation: async () => {},
  cancel_dictation: async () => {},
  get_last_text: async () => null,
  check_update: async () => ({ status: "notConfigured" }),
  install_update: async () => {},
  set_ai_key: async () => {},
  has_ai_key: async () => false,
  list_ai_models: async () => ["llama3.1:8b", "qwen2.5:72b", "deepseek-r1:7b"],
  ai_cache_count: async () => 37,
  clear_ai_cache: async () => {},
  test_ai: async () => ({ ok: false, ms: 0, message: "Только в приложении" }),
  app_from_path: async ({ path }) => {
    const file = path.split(/[\\/]/).pop() ?? "";
    const m = file.match(/^(.+)\.(app|exe)$/i);
    return m ? { id: file.toLowerCase(), name: m[1] } : null;
  },
  choose_app: async () => ({ id: "org.telegram.desktop", name: "Telegram" }),
  running_apps: async () => [
    { id: "com.apple.mail", name: "Почта" },
    { id: "ru.keepcoder.Telegram", name: "Telegram" },
    { id: "com.todesktop.230313mzl4w4u92", name: "Cursor" },
    { id: "com.google.Chrome", name: "Google Chrome" },
    { id: "com.apple.Notes", name: "Заметки" },
  ],
  ai_builtin_modes: async () => [
    {
      id: "clean",
      name: "Почистить",
      prompt:
        "Расставь знаки препинания и заглавные буквы, убери слова-паразиты и повторы, исправь явные ошибки распознавания. Слова не меняй.",
    },
    {
      id: "rewrite",
      name: "Переписать",
      prompt:
        "Сделай понятный письменный текст, сохрани смысл. Можно перестроить фразы и разбить текст на абзацы или списки.",
    },
    {
      id: "structure",
      name: "Структурировать",
      prompt:
        "Человек надиктовал мысли подряд. Упорядочи их: вводная фраза с двоеточием, затем нумерованный список пунктов.",
    },
    {
      id: "task",
      name: "Задача агенту",
      prompt:
        "Человек надиктовал задачу для ИИ-агента как поток мыслей. Преврати это в чёткую постановку: цель, требования, «Готово, когда:».",
    },
    {
      id: "translate",
      name: "Перевести",
      prompt:
        "Переведи текст на {язык} язык. Пиши естественно, как написал бы носитель языка: сохрани смысл, тон и форматирование, убери слова-паразиты и повторы.",
    },
  ],
  translate_languages: async () => [
    { code: "en", name: "английский" },
    { code: "ru", name: "русский" },
    { code: "de", name: "немецкий" },
    { code: "fr", name: "французский" },
    { code: "es", name: "испанский" },
    { code: "zh", name: "китайский" },
  ],
  get_stats: async () => {
    const days: Record<string, number> = {};
    for (let i = 0; i < 14; i++) {
      const d = new Date(Date.now() - i * 86_400_000).toISOString().slice(0, 10);
      days[d] = Math.round(120 + 300 * Math.abs(Math.sin(i)));
    }
    return { words: 18_420, dictations: 1_134, speakingMs: 8_400_000, since: "2026-12-10", days };
  },
  pending_update: async () => ({
    status: "available",
    version: "1.2.0",
    notes:
      "## Что нового\n\n- **Свои режимы ИИ.** Промпт можно переписать.\n- **Режим для каждой программы.**\n- **Статистика** в «О приложении».\n\n## Скачать\n\nСкачайте установщик ниже:",
  }),
};

function invoke<K extends keyof Commands>(
  cmd: K,
  ...rest: Commands[K]["args"] extends undefined ? [] : [Commands[K]["args"]]
): Promise<Commands[K]["ret"]> {
  const args = rest[0] as Commands[K]["args"];
  if (inTauri()) return tauriInvoke(cmd, args as Record<string, unknown> | undefined);
  return fallbacks[cmd](args);
}

export async function listen<K extends keyof Events>(
  name: K,
  cb: (payload: Events[K]) => void,
): Promise<() => void> {
  if (inTauri()) return tauriListen<Events[K]>(name, (e) => cb(e.payload));
  const handler = (e: Event) => cb((e as CustomEvent<Events[K]>).detail);
  bus.addEventListener(name, handler);
  return () => bus.removeEventListener(name, handler);
}

export async function getAppVersion(): Promise<string> {
  if (!inTauri()) return "0.1.0";
  const { getVersion } = await import("@tauri-apps/api/app");
  return getVersion();
}

/** Файлы, перетащенные в окно: пути и подсветка зоны, пока их держат над окном. */
export async function onFileDrop(cb: (e: { over: boolean; paths?: string[] }) => void) {
  if (!inTauri()) return () => {};
  const { getCurrentWebview } = await import("@tauri-apps/api/webview");
  return getCurrentWebview().onDragDropEvent(({ payload: p }) => {
    if (p.type === "enter" || p.type === "over") cb({ over: true });
    else if (p.type === "leave") cb({ over: false });
    else cb({ over: false, paths: p.paths });
  });
}

export const api = {
  listMicrophones: () => invoke("list_microphones"),
  testMicrophone: (microphone: string, testId: string) =>
    invoke("test_microphone", { microphone, testId }),
  stopMicrophoneTest: (testId: string) => invoke("stop_microphone_test", { testId }),
  getSettings: () => invoke("get_settings"),
  speechModels: () => invoke("speech_models"),
  answerSuggestion: (accept: boolean, from: string, to: string) =>
    invoke("answer_suggestion", { accept, from, to }),
  prepareLanguage: (lang: string) => invoke("prepare_language", { lang }),
  recognizers: () => invoke("recognizers"),
  prepareRecognizer: (id: string) => invoke("prepare_recognizer", { id }),
  removeRecognizer: (id: string) => invoke("remove_recognizer", { id }),
  setSettings: (settings: Settings) => invoke("set_settings", { settings }),
  captureHotkey: () => invoke("capture_hotkey"),
  clearAiContext: () => invoke("clear_ai_context"),
  cancelHotkeyCapture: () => invoke("cancel_hotkey_capture"),
  hotkeyFromCode: (code: number, mods?: number[]) => invoke("hotkey_from_code", { code, mods }),
  permissionsStatus: () => invoke("permissions_status"),
  openPermissionSettings: (kind: PermissionKind) => invoke("open_permission_settings", { kind }),
  requestAccessibility: () => invoke("request_accessibility"),
  restartApp: () => invoke("restart_app"),
  openLogs: () => invoke("open_logs"),
  startDictation: () => invoke("start_dictation"),
  stopDictation: () => invoke("stop_dictation"),
  cancelDictation: () => invoke("cancel_dictation"),
  getLastText: () => invoke("get_last_text"),
  checkUpdate: () => invoke("check_update"),
  pendingUpdate: () => invoke("pending_update"),
  runningApps: () => invoke("running_apps"),
  appFromPath: (path: string) => invoke("app_from_path", { path }),
  chooseApp: () => invoke("choose_app"),
  aiBuiltinModes: () => invoke("ai_builtin_modes"),
  translateLanguages: () => invoke("translate_languages"),
  getStats: () => invoke("get_stats"),
  installUpdate: () => invoke("install_update"),
  setAiKey: (provider: AiProvider, key: string) => invoke("set_ai_key", { provider, key }),
  hasAiKey: (provider: AiProvider) => invoke("has_ai_key", { provider }),
  listAiModels: (provider: AiProvider, baseUrl?: string) =>
    invoke("list_ai_models", { provider, baseUrl }),
  testAi: () => invoke("test_ai"),
  aiCacheCount: () => invoke("ai_cache_count"),
  clearAiCache: () => invoke("clear_ai_cache"),
  getHistory: (kind: HistoryKind) => invoke("get_history", { kind }),
  deleteHistoryItem: (kind: HistoryKind, id: number) => invoke("delete_history_item", { id, kind }),
  clearHistory: (kind: HistoryKind) => invoke("clear_history", { kind }),
  copyText: (text: string) => invoke("copy_text", { text }),
  meetingStatus: () => invoke("meeting_status"),
  startMeeting: () => invoke("start_meeting"),
  stopMeeting: () => invoke("stop_meeting"),
  listMeetings: () => invoke("list_meetings"),
  meetingsFolder: () => invoke("meetings_folder"),
  openMeeting: (path?: string) => invoke("open_meeting", { path }),
  subtitlesStatus: () => invoke("subtitles_status"),
  setSubtitles: (on: boolean) => invoke("set_subtitles", { on }),
  downloadSubtitlesModel: () => invoke("download_subtitles_model"),
  removeSubtitlesModel: () => invoke("remove_subtitles_model"),
  previewSubtitles: () => invoke("preview_subtitles"),
};

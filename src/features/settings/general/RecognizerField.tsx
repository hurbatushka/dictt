import { type CSSProperties, useCallback, useEffect, useRef, useState } from "react";
import { api, listen, type Recognizer } from "../../../shared/api";
import { Button, Text } from "../../../shared/ds";
import type { Language } from "../../../shared/settings";

/** Языки речи, которые знает GigaAM (как gigaam::LANGS в Rust); остальные распознаёт tinyasr. */
const GIGAAM_LANGS: Language[] = ["auto", "ru", "en"];

/** Диктовку распознаёт GigaAM: модель выбрана и язык речи ей знаком. */
export function gigaamServes(recognizer: string, language: Language) {
  return recognizer !== "" && GIGAAM_LANGS.includes(language);
}

/** Чем распознаётся диктовка: встроенной tinyasr или моделью GigaAM, которая скачивается при выборе. */
export function RecognizerField({
  value,
  language,
  onChange,
}: {
  value: string;
  language: Language;
  onChange: (recognizer: string) => void;
}) {
  const [list, setList] = useState<Recognizer[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const busyRef = useRef<string | null>(null);
  const [progress, setProgress] = useState(0);
  const [error, setError] = useState("");

  const refresh = useCallback(() => {
    api
      .recognizers()
      .then(setList)
      .catch(() => {});
  }, []);
  useEffect(() => {
    refresh();
    // тот же канал шлёт загрузку моделей языков: берём только свою
    const off = listen("models://progress", (p) => {
      if (p.name === busyRef.current) setProgress(p.total ? p.done / p.total : 0);
    });
    return () => {
      off.then((u) => u());
    };
  }, [refresh]);

  const run = async (id: string, job: () => Promise<unknown>) => {
    if (busy !== null) return;
    setError("");
    setProgress(0);
    busyRef.current = id;
    setBusy(id);
    try {
      await job();
    } catch (e) {
      setError(String(e));
    } finally {
      busyRef.current = null;
      setBusy(null);
      refresh();
    }
  };
  const chosen = list.find((r) => r.id === value);
  // выбранная модель не загружена (файл удалён или повреждён): повторный клик скачает и загрузит её
  const broken = chosen !== undefined && !chosen.active;
  const pick = (id: string) => {
    if (id === value && !broken) return;
    run(id, async () => {
      await api.prepareRecognizer(id);
      onChange(id);
    });
  };

  // языки — прямо на плитке: GigaAM знает только русский и английский
  const tiles = [
    { id: "", title: "tinyasr", langs: "все языки", downloaded: true, sizeMb: 0 },
    ...list.map((r) => ({
      id: r.id,
      title: r.title,
      langs: "RU · EN",
      downloaded: r.downloaded,
      sizeMb: r.sizeMb,
    })),
  ];
  const removable = list.filter((r) => r.downloaded && r.id !== value);

  let hint = "Встроенная модель: пишет на лету и знает все языки из списка выше.";
  if (chosen) {
    hint = gigaamServes(value, language)
      ? `${chosen.note}. Знает русский и английский; на других языках речи диктовку распознаёт tinyasr, а выбор модели сохраняется.`
      : `Выбранный язык речи ${chosen.title} не знает, поэтому сейчас диктовку распознаёт tinyasr. Для русского и английского снова включится ${chosen.title}, выбирать заново не нужно.`;
    hint +=
      " Распознаёт запись целиком после остановки, поэтому «Писать на лету» с ней не работает.";
    if (broken)
      hint = `${chosen.title} не загружена, пока диктовку распознаёт tinyasr. Нажмите на плитку, чтобы скачать её снова.`;
  }

  return (
    <div className="langs-wrap">
      <div className="langs langs--wide">
        {tiles.map((t) => {
          const loading = busy === t.id;
          return (
            <button
              key={t.id || "tinyasr"}
              type="button"
              aria-pressed={value === t.id}
              className="lang"
              data-loading={loading || undefined}
              disabled={busy !== null && !loading}
              onClick={() => pick(t.id)}
              style={{ "--p": progress } as CSSProperties}
            >
              <span className="lang__name">{t.title}</span>
              <span className="lang__meta">
                {loading
                  ? t.downloaded
                    ? "…"
                    : `${Math.round(progress * 100)}%`
                  : t.downloaded
                    ? t.langs
                    : `${t.langs} · ↓ ${Math.round(t.sizeMb)} МБ`}
              </span>
            </button>
          );
        })}
      </div>
      {error ? (
        <Text size="xs" style={{ color: "var(--art-danger)" }}>
          {error}
        </Text>
      ) : (
        <Text size="xs" tone={3}>
          {hint}
        </Text>
      )}
      {removable.length > 0 && (
        <div className="recognizers__remove">
          {removable.map((r) => (
            <Button
              key={r.id}
              variant="quiet"
              size="xs"
              disabled={busy !== null}
              onClick={() => run(`remove:${r.id}`, () => api.removeRecognizer(r.id))}
            >
              Удалить {r.title} ({Math.round(r.sizeMb)} МБ)
            </Button>
          ))}
        </div>
      )}
    </div>
  );
}

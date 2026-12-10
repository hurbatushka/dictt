import { type CSSProperties, useCallback, useEffect, useState } from "react";
import { api, listen, type SpeechModel } from "../../../shared/api";
import { Text } from "../../../shared/ds";
import type { Language } from "../../../shared/settings";

const LANGS: { value: Language; label: string; hint?: string }[] = [
  { value: "auto", label: "Сам определит" },
  { value: "ru", label: "Русский" },
  { value: "uk", label: "Українська" },
  { value: "en", label: "English" },
  { value: "es", label: "Español" },
  { value: "it", label: "Italiano" },
  { value: "pt", label: "Português" },
  { value: "fa", label: "فارسی" },
  { value: "km", label: "ខ្មែរ" },
  { value: "uz", label: "Oʻzbekcha" },
];
const NAME = Object.fromEntries(LANGS.map((l) => [l.value, l.label]));

/** Модель, которой распознаётся язык: текущая, если она его знает, иначе первая подходящая (как в Rust). */
function modelFor(models: SpeechModel[], lang: Language) {
  const active = models.find((m) => m.active);
  if (active && (lang === "auto" || active.langs.includes(lang))) return active;
  return models.find((m) => m.langs.includes(lang)) ?? active;
}

/** Выбор языка речи. Языки, чьей модели нет на компьютере, скачиваются при выборе (~30 МБ). */
export function LanguageField({
  value,
  onChange,
}: {
  value: Language;
  onChange: (lang: Language) => void;
}) {
  const [models, setModels] = useState<SpeechModel[]>([]);
  const [busy, setBusy] = useState<Language | null>(null);
  const [progress, setProgress] = useState(0);
  const [error, setError] = useState("");

  const refresh = useCallback(() => {
    api
      .speechModels()
      .then(setModels)
      .catch(() => {});
  }, []);
  useEffect(() => {
    refresh();
    const off = listen("models://progress", (p) => setProgress(p.total ? p.done / p.total : 0));
    return () => {
      off.then((u) => u());
    };
  }, [refresh]);

  const pick = async (lang: Language) => {
    if (busy || lang === value) return;
    setError("");
    setProgress(0);
    setBusy(lang);
    try {
      await api.prepareLanguage(lang);
      onChange(lang);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
      refresh();
    }
  };

  const active = models.find((m) => m.active);
  return (
    <div className="langs-wrap">
      <div className="langs">
        {LANGS.map((l) => {
          const m = modelFor(models, l.value);
          const need = m && !m.downloaded;
          const loading = busy === l.value;
          return (
            <button
              key={l.value}
              type="button"
              aria-pressed={value === l.value}
              className="lang"
              data-loading={loading || undefined}
              disabled={busy !== null && !loading}
              onClick={() => pick(l.value)}
              style={{ "--p": progress } as CSSProperties}
            >
              <span className="lang__name">{l.label}</span>
              {loading ? (
                <span className="lang__meta">{need ? `${Math.round(progress * 100)}%` : "…"}</span>
              ) : (
                need && <span className="lang__meta">↓ {Math.round(m.sizeMb)} МБ</span>
              )}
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
          {value === "auto" && active
            ? `Определит сам среди языков модели: ${active.langs.map((l) => NAME[l] ?? l).join(", ")}.`
            : "Всё распознаётся на компьютере. Новые языки скачиваются один раз, около 30 МБ."}
        </Text>
      )}
    </div>
  );
}

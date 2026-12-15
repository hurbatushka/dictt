import { type CSSProperties, useEffect, useState } from "react";
import { listen, type SubtitleLine } from "../../shared/api";
import { useSettings } from "../../shared/useSettings";
import "./subtitles.css";

/** Строки гаснут, если речь стихла (сервер тоже очищает их через несколько секунд). */
const FADE_MS = 6000;

/** Окно субтитров: последние 1–2 фразы по-русски внизу экрана, клики проходят насквозь. */
export function SubtitlesWindow() {
  const { settings } = useSettings();
  const [lines, setLines] = useState<SubtitleLine[]>([]);
  const [fresh, setFresh] = useState(false);

  useEffect(() => {
    const off = listen("subtitles://text", (p) => {
      setLines(p.lines);
      setFresh(p.lines.length > 0);
    });
    return () => {
      off.then((u) => u());
    };
  }, []);

  useEffect(() => {
    if (!fresh) return;
    const t = setTimeout(() => setFresh(false), FADE_MS);
    return () => clearTimeout(t);
  }, [fresh]);

  const s = settings.subtitles;
  return (
    <div
      className="sub"
      data-shown={fresh || undefined}
      style={{ "--sub-size": `${s.fontSize}px` } as CSSProperties}
      aria-live="polite"
    >
      <div className="sub__box">
        {lines.map((l, i) => (
          // ключ по порядку: живая строка меняет текст, но остаётся той же строкой
          // biome-ignore lint/suspicious/noArrayIndexKey: строки — позиции на экране
          <p className="sub__line" data-live={l.live || undefined} key={i}>
            {s.original && l.lang !== s.target && <span className="sub__en">{l.original}</span>}
            <span className="sub__ru">{l.text || "…"}</span>
          </p>
        ))}
      </div>
    </div>
  );
}

import type { AiProvider } from "../../../shared/settings";

export type Weight = { level: "heavy" | "medium"; title: string; text: string };

const FAST: Partial<Record<AiProvider, string>> = {
  anthropic: "claude-haiku-5-5",
  openrouter: "anthropic/claude-haiku-5-5",
  openai: "gpt-5-mini",
  gemini: "gemini-2.5-flash",
  groq: "llama-3.1-8b-instant",
};

/** Размер локальной модели из названия: «qwen2.5:72b» → 72. */
function billions(id: string) {
  const m = id.match(/(?:^|[^a-z0-9.])(\d+(?:\.\d+)?)b(?![a-z])/);
  return m ? Number(m[1]) : 0;
}

/**
 * Подсказка к выбранной модели, если для диктовки она медленная: думает перед ответом или
 * слишком большая. Обычная чистка ждёт ответ 8 секунд, остальные режимы — 24.
 */
export function modelWeight(provider: AiProvider, model: string): Weight | null {
  const id = model.toLowerCase().replace(/^[a-z0-9-]+\//, "");
  if (!id) return null;
  const fast = FAST[provider];
  const instead = fast
    ? `Для диктовки лучше быстрая модель, например ${fast}, или «Автоматически».`
    : "Для диктовки лучше модель поменьше.";

  const local = provider === "ollama" || provider === "lmstudio";
  if (local) {
    const b = billions(id);
    if (b >= 30)
      return {
        level: "heavy",
        title: "Большая модель для этого компьютера",
        text: `Модель на ${b} млрд параметров отвечает долго даже на мощном компьютере и занимает много памяти. Обычная чистка ждёт ответ 8 секунд: не успеет — вставится текст без обработки. ${instead}`,
      };
    if (/(^|[^a-z])(r1|qwq|thinking|reason)/.test(id))
      return {
        level: "heavy",
        title: "Думающая модель",
        text: `Она сначала долго рассуждает, а потом отвечает: на компьютере это десятки секунд. Обычная чистка ждёт ответ 8 секунд: не успеет — вставится текст без обработки. ${instead}`,
      };
    return null;
  }

  const thinking =
    /(opus|fable|mythos)/.test(id) ||
    /^o\d/.test(id) ||
    (/^gpt-5/.test(id) && !/(mini|nano)/.test(id)) ||
    /(gemini-[\d.]+-pro|-pro-|deepseek-r1|reasoner|thinking|qwq)/.test(id);
  if (thinking)
    return {
      level: "heavy",
      title: "Тяжёлая модель для диктовки",
      text: `Она сначала думает, а потом отвечает: обработка фразы займёт 5–20 секунд и стоит в несколько раз дороже. Обычная чистка ждёт ответ 8 секунд, другие режимы — 24: не успеет — вставится текст без обработки. Такая модель оправдана для «Задачи агенту», правки выделенного и разбора встреч, но не для каждой фразы. ${instead}`,
    };

  if (/sonnet/.test(id) || (/^gpt-4o/.test(id) && !/mini/.test(id)))
    return {
      level: "medium",
      title: "Средняя по скорости модель",
      text: `Обычно отвечает за 2–5 секунд и дороже быстрых. Для чистки текста хватит модели попроще: ${fast ?? "поменьше"}.`,
    };
  return null;
}

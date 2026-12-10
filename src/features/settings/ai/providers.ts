import type { AiProvider } from "../../../shared/settings";

export const PROVIDERS: { id: AiProvider; name: string; local?: boolean; url?: string }[] = [
  { id: "openrouter", name: "OpenRouter" },
  { id: "openai", name: "OpenAI" },
  { id: "anthropic", name: "Anthropic" },
  { id: "groq", name: "Groq" },
  { id: "gemini", name: "Gemini" },
  { id: "ollama", name: "Ollama", local: true, url: "http://localhost:11434/v1" },
  { id: "lmstudio", name: "LM Studio", local: true, url: "http://localhost:1234/v1" },
];

export const SAMPLE = "ну короче завтра в десять созвон с ёдеском э по поводу дизайна";

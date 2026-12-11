import { useCallback, useEffect, useRef, useState } from "react";
import { api, type Microphone } from "../../../shared/api";
import { Button, IconInfo, Notice, Text } from "../../../shared/ds";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { useMicrophoneTest } from "./useMicrophoneTest";
import "./microphone.css";

export function MicrophoneIcon() {
  return (
    <svg
      width="20"
      height="20"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <rect x="9" y="2" width="6" height="12" rx="3" />
      <path d="M5 10v1a7 7 0 0 0 14 0v-1M12 18v4M8 22h8" />
    </svg>
  );
}

function MicrophonePlayback({ url }: { url: string }) {
  const player = useRef<HTMLAudioElement>(null);
  useEffect(() => {
    const audio = player.current;
    return () => {
      audio?.pause();
      audio?.removeAttribute("src");
      audio?.load();
    };
  }, []);
  return (
    // biome-ignore lint/a11y/useMediaCaption: this is a raw microphone sample for evaluating sound quality, without speech recognition
    <audio
      ref={player}
      className="microphone-playback"
      controls
      preload="metadata"
      src={url}
      aria-label="Прослушать запись проверки микрофона"
    />
  );
}

export function MicrophoneSection({ settings, update }: SectionProps) {
  const test = useMicrophoneTest(settings.microphone ?? "");
  const [devices, setDevices] = useState<Microphone[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const request = useRef(0);
  const refresh = useCallback(async () => {
    const id = ++request.current;
    setLoading(true);
    setError(null);
    try {
      const next = await api.listMicrophones();
      if (request.current === id) setDevices(next);
    } catch (e) {
      if (request.current === id) setError(String(e));
    } finally {
      if (request.current === id) setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
    window.addEventListener("focus", refresh);
    return () => {
      ++request.current;
      window.removeEventListener("focus", refresh);
    };
  }, [refresh]);

  const selected = settings.microphone ?? "";
  const missing = selected !== "" && !devices.some((device) => device.id === selected);
  return (
    <Section
      group="Диктовка"
      title="Микрофон"
      lead="Выберите, откуда dictt будет записывать голос."
    >
      <FieldBlock
        label="Устройство записи"
        hint="Выбор сохраняется автоматически и применяется со следующей записи."
      >
        <div className="microphone-controls">
          <select
            aria-label="Устройство записи"
            className="microphone-select"
            value={selected}
            disabled={loading || test.checking}
            onChange={(event) => update({ microphone: event.target.value })}
          >
            <option value="">Системный по умолчанию</option>
            {missing && <option value={selected}>Выбранный микрофон недоступен</option>}
            {devices.map((device) => (
              <option key={device.id} value={device.id}>
                {device.name}
              </option>
            ))}
          </select>
          <Button variant="secondary" disabled={loading || test.checking} onClick={refresh}>
            {loading ? "Поиск…" : "Обновить список"}
          </Button>
        </div>
      </FieldBlock>
      <FieldBlock
        label="Проверка микрофона"
        hint="Проверка длится 5 секунд. Скажите несколько слов и следите за уровнем звука."
      >
        <div className="microphone-test">
          <Button
            variant={test.checking ? "secondary" : "primary"}
            disabled={!test.checking && (loading || missing || devices.length === 0 || !!error)}
            onClick={test.checking ? test.stop : test.start}
          >
            {test.checking ? "Остановить проверку" : "Проверить микрофон"}
          </Button>
          <meter
            className="microphone-meter"
            aria-label="Уровень звука микрофона"
            min={0}
            max={100}
            value={Math.round(test.level * 100)}
          />
          <div role="status" aria-live="polite">
            {test.checking
              ? "Говорите в микрофон…"
              : test.result
                ? test.result.hasSignal
                  ? "Микрофон работает — звук поступает."
                  : test.result.receivedAudio
                    ? "Микрофон доступен, но звук не обнаружен. Проверьте громкость и кнопку отключения микрофона."
                    : "Проверка остановлена."
                : "Нажмите кнопку, чтобы проверить выбранный микрофон."}
          </div>
        </div>
      </FieldBlock>
      {test.recordingUrl && !test.checking && (
        <FieldBlock
          label="Прослушать запись проверки"
          hint="Нажмите воспроизведение, чтобы оценить громкость, шум и качество звука."
        >
          <MicrophonePlayback key={test.recordingUrl} url={test.recordingUrl} />
        </FieldBlock>
      )}
      {test.error && (
        <div role="alert">
          <Notice
            icon={<IconInfo />}
            title="Не удалось проверить микрофон"
            description={test.error}
          />
        </div>
      )}
      {error && (
        <div role="alert">
          <Notice icon={<IconInfo />} title="Не удалось получить микрофоны" description={error} />
        </div>
      )}
      {!loading && !error && missing && (
        <Notice
          icon={<IconInfo />}
          title="Микрофон недоступен"
          description="Подключите выбранное устройство или выберите другое. При его отсутствии запись не начнётся."
        />
      )}
      {!loading && !error && devices.length === 0 && (
        <Text tone={2}>Микрофоны не найдены. Подключите устройство и обновите список.</Text>
      )}
    </Section>
  );
}

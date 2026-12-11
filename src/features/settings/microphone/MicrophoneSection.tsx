import { useCallback, useEffect, useRef, useState } from "react";
import { api, type Microphone } from "../../../shared/api";
import { Button, IconInfo, Notice, Text } from "../../../shared/ds";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { LevelMeter } from "./LevelMeter";
import { MicPicker } from "./MicPicker";
import { MicrophoneIcon as MicIcon } from "./MicrophoneIcon";
import { Playback } from "./Playback";
import { useMicrophoneTest } from "./useMicrophoneTest";
import "./microphone.css";

export function MicrophoneIcon() {
  return <MicIcon size={20} />;
}

type Status = { tone: "idle" | "live" | "ok" | "warn"; title: string; hint: string };

function useDevices() {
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
  return { devices, loading, error, refresh };
}

export function MicrophoneSection({ settings, update }: SectionProps) {
  const selected = settings.microphone ?? "";
  const test = useMicrophoneTest(selected);
  const { devices, loading, error, refresh } = useDevices();
  const missing = selected !== "" && !loading && !devices.some((d) => d.id === selected);

  const status: Status = test.checking
    ? { tone: "live", title: "Слушаю…", hint: "Скажите несколько слов, проверка идёт 5 секунд." }
    : test.result?.hasSignal
      ? {
          tone: "ok",
          title: "Микрофон работает",
          hint: "Звук поступает. Прослушайте запись, чтобы оценить качество.",
        }
      : test.result?.receivedAudio
        ? {
            tone: "warn",
            title: "Звука не слышно",
            hint: "Микрофон доступен, но молчит. Проверьте громкость и кнопку отключения.",
          }
        : test.result
          ? { tone: "idle", title: "Проверка остановлена", hint: "Можно запустить ещё раз." }
          : {
              tone: "idle",
              title: "Проверьте микрофон",
              hint: "Запишем 5 секунд и покажем уровень звука.",
            };

  return (
    <Section
      group="Диктовка"
      title="Микрофон"
      lead="Выберите, откуда dictt будет записывать голос."
    >
      <FieldBlock label="Устройство записи" hint="Применяется со следующей записи.">
        <MicPicker
          value={selected}
          devices={devices}
          loading={loading}
          disabled={test.checking}
          onChange={(microphone) => update({ microphone })}
          onRefresh={refresh}
        />
      </FieldBlock>
      {missing && (
        <Notice
          icon={<IconInfo />}
          title="Микрофон не подключён"
          description="Подключите его или выберите другой: без него запись не начнётся."
        />
      )}
      <FieldBlock label="Проверка">
        <div className="card mic__test" data-state={status.tone}>
          <div className="mic__test-head">
            <div className="mic__status" role="status" aria-live="polite">
              <span className="mic__dot" />
              <span className="mic__status-text">
                <Text weight="medium">{status.title}</Text>
                <Text size="xs" tone={3}>
                  {status.hint}
                </Text>
              </span>
            </div>
            <Button
              variant={test.checking ? "secondary" : "primary"}
              disabled={!test.checking && (loading || missing || !!error)}
              onClick={test.checking ? test.stop : test.start}
            >
              {test.checking ? "Остановить" : test.result ? "Ещё раз" : "Проверить"}
            </Button>
          </div>
          <LevelMeter level={test.level} active={test.checking} />
          {test.recordingUrl && !test.checking && (
            <Playback key={test.recordingUrl} url={test.recordingUrl} />
          )}
        </div>
      </FieldBlock>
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
    </Section>
  );
}

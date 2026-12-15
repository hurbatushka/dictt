import { type ReactNode, useEffect, useState } from "react";
import { api, listen } from "../../shared/api";
import { Button, Display, MonoLabel, Text, useListTrack } from "../../shared/ds";
import type { Settings } from "../../shared/settings";
import type { UpdateSettings } from "../../shared/useSettings";
import { Brand } from "../settings/Brand";
import { usePermissions } from "../settings/general/usePermissions";
import { isMac } from "../settings/indicator/FullscreenField";
import { useMicrophoneTest } from "../settings/microphone/useMicrophoneTest";
import "./onboarding.css";

type StepProps = {
  n: number;
  done: boolean;
  title: string;
  caption: ReactNode;
  children?: ReactNode;
};

function Step({ n, done, title, caption, children }: StepProps) {
  return (
    <div className="onb__step" data-row data-done={done}>
      <span className="onb__num" aria-hidden="true">
        {done ? "✓" : n}
      </span>
      <span className="onb__text">
        <Text weight="medium">{title}</Text>
        <Text size="xs" tone={3}>
          {caption}
        </Text>
      </span>
      <span className="onb__action">
        {done ? (
          <Text size="xs" tone={3}>
            Готово
          </Text>
        ) : (
          children
        )}
      </span>
    </div>
  );
}

/** Первая настройка: разрешения по шагам с проверкой и пробная диктовка. */
export function Onboarding({ settings, update }: { settings: Settings; update: UpdateSettings }) {
  const perms = usePermissions();
  const mic = useMicrophoneTest(settings.microphone);
  const [dictated, setDictated] = useState("");
  const [askedRestart, setAskedRestart] = useState(false);
  const track = useListTrack("[data-row]");

  // разрешения выдаются в системных настройках: пока окно открыто, статус обновляется сам
  const [, tick] = useState(0);
  useEffect(() => {
    const t = window.setInterval(() => tick((x) => x + 1), 1500);
    return () => window.clearInterval(t);
  }, []);

  useEffect(() => {
    let dead = false;
    let off = () => {};
    listen("dictation://inserted", (e) => setDictated(e.text)).then((u) => {
      if (dead) u();
      else off = u;
    });
    return () => {
      dead = true;
      off();
    };
  }, []);

  const micOk = perms?.microphone === "granted" || mic.result?.hasSignal === true;
  const micDenied = perms?.microphone === "denied" || (mic.result && !mic.result.hasSignal);
  const access = perms?.accessibility ?? false;
  const input = perms?.inputMonitoring ?? false;
  const finish = () => update({ onboarded: true });

  let n = 0;
  return (
    <div className="onb">
      <div className="onb__head">
        <Brand collapsed={false} />
      </div>
      <div className="onb__body">
        <MonoLabel>Первый запуск</MonoLabel>
        <Display as="h1" size="xs">
          Настроим dictt
        </Display>
        <Text tone={2}>
          {isMac
            ? "Нужны три разрешения macOS и одна пробная фраза. Займёт пару минут."
            : "Проверим микрофон и попробуем надиктовать фразу. Займёт минуту."}
        </Text>

        <div className="card onb__steps" {...track.listProps}>
          <span className="art-list-track onb__track" aria-hidden="true" {...track.trackProps} />
          <Step
            n={++n}
            done={micOk}
            title="Микрофон"
            caption={
              micDenied
                ? "Звука нет. Разрешите dictt микрофон в настройках системы и проверьте ещё раз."
                : mic.checking
                  ? "Скажите что-нибудь…"
                  : "dictt слышит вас, только пока зажата клавиша."
            }
          >
            {mic.checking ? (
              <span className="onb__level" role="img" aria-label="Громкость">
                <span style={{ transform: `scaleX(${Math.min(1, mic.level * 3)})` }} />
              </span>
            ) : (
              <span className="onb__buttons">
                {micDenied && (
                  <Button
                    variant="quiet"
                    size="sm"
                    onClick={() => api.openPermissionSettings("microphone")}
                  >
                    Настройки
                  </Button>
                )}
                <Button size="sm" onClick={mic.start}>
                  {micDenied ? "Ещё раз" : "Проверить"}
                </Button>
              </span>
            )}
          </Step>
          {isMac && (
            <Step
              n={++n}
              done={access}
              title="Универсальный доступ"
              caption="Чтобы вставлять текст в любую программу. Включите dictt в списке."
            >
              <Button
                size="sm"
                onClick={async () => {
                  await api.requestAccessibility();
                  api.openPermissionSettings("accessibility");
                }}
              >
                Открыть
              </Button>
            </Step>
          )}
          {isMac && (
            <Step
              n={++n}
              done={input}
              title="Мониторинг ввода"
              caption={
                askedRestart
                  ? "Включили? Перезапустите dictt, чтобы он начал слышать клавишу."
                  : "Чтобы dictt видел, что вы зажали клавишу. Включите dictt в списке."
              }
            >
              <span className="onb__buttons">
                {askedRestart && (
                  <Button variant="secondary" size="sm" onClick={() => api.restartApp()}>
                    Перезапустить
                  </Button>
                )}
                <Button
                  size="sm"
                  variant={askedRestart ? "quiet" : undefined}
                  onClick={() => {
                    setAskedRestart(true);
                    api.openPermissionSettings("input");
                  }}
                >
                  Открыть
                </Button>
              </span>
            </Step>
          )}
          <Step
            n={++n}
            done={dictated !== ""}
            title="Пробная фраза"
            caption={
              <>
                Нажмите в поле ниже, зажмите <b>{settings.hotkey.label}</b> и скажите «Привет, это
                проверка».
              </>
            }
          />
        </div>

        <textarea
          className="onb__try"
          aria-label="Поле для пробной фразы"
          rows={3}
          placeholder="Здесь появится текст"
          defaultValue=""
        />
        {dictated && <Text tone={2}>Работает. Так же текст вставится в любую программу.</Text>}
        {isMac && (access === false || input === false) && (
          <Text size="xs" tone={3}>
            Если dictt в списке уже включён, а шаг не отмечается, уберите его кнопкой «−» и добавьте
            снова.
          </Text>
        )}

        <div className="onb__foot">
          <Button variant="quiet" onClick={finish}>
            Пропустить
          </Button>
          <Button onClick={finish} disabled={!dictated}>
            Готово
          </Button>
        </div>
      </div>
    </div>
  );
}

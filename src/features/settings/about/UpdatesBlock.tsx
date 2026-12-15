import { useEffect, useState } from "react";
import { getAppVersion } from "../../../shared/api";
import { Callout } from "../../../shared/Callout";
import { Badge, Button, Progress, Switch, Text } from "../../../shared/ds";
import { RowGroup } from "../RowGroup";
import type { SectionProps } from "../Section";
import { Markdown } from "./Markdown";
import type { Updater } from "./useUpdater";

/** Из текста релиза — только «Что нового»: инструкция по скачиванию в приложении не нужна. */
export function whatsNew(notes: string) {
  const text = notes.split(/^##\s*Скачать.*$/m)[0] ?? "";
  const body = text.replace(/^##\s*Что нового\s*$/m, "").trim();
  // старые релизы без списка: там только инструкция по скачиванию
  return body.startsWith("Скачайте установщик") ? "" : body;
}

function Status({ u }: { u: Updater }) {
  const info = u.info;
  if (!info) return <Text tone={2}>Пока не проверяли.</Text>;
  if (info.status === "upToDate") return <Text tone={2}>У вас последняя версия</Text>;
  if (info.status === "notConfigured") return <Text tone={2}>Обновления ещё не настроены</Text>;
  if (info.status === "error")
    return (
      <Text style={{ color: "var(--art-danger)" }}>{info.message ?? "Не удалось проверить"}</Text>
    );
  return (
    <div className="upd__avail">
      <div className="upd__line">
        <Text weight="semibold">Доступна версия {info.version}</Text>
        <Badge tone="accent">новое</Badge>
      </div>
      {info.notes && whatsNew(info.notes) && (
        <div className="card upd__notes">
          <Markdown text={whatsNew(info.notes)} />
        </div>
      )}
    </div>
  );
}

export function UpdatesBlock({
  settings,
  update,
  updater: u,
}: SectionProps & { updater: Updater }) {
  const [version, setVersion] = useState("");
  useEffect(() => {
    getAppVersion().then(setVersion);
  }, []);
  const pct =
    u.progress?.total && u.progress.total > 0
      ? u.progress.downloaded / u.progress.total
      : undefined;
  const available = u.info?.status === "available";

  return (
    <div className="upd">
      <Text weight="semibold">Обновления</Text>
      <Text size="xs" tone={3}>
        Сейчас стоит версия {version}
      </Text>
      <Status u={u} />
      {u.installing && <Progress value={pct} showValue label="Скачиваю обновление" />}
      {u.error && (
        <Callout tone="warn" title="Не получилось обновить">
          {u.error}
        </Callout>
      )}
      <div>
        {available ? (
          <Button variant="primary" press loading={u.installing} onClick={u.install}>
            Установить и перезапустить
          </Button>
        ) : (
          <Button variant="secondary" loading={u.checking} onClick={u.check}>
            Проверить
          </Button>
        )}
      </div>
      <RowGroup
        rows={[
          {
            label: "Проверять автоматически",
            caption: "Раз в 6 часов, скачивание только с вашего согласия",
            control: (
              <Switch
                aria-label="Проверять автоматически"
                checked={settings.autoUpdate}
                onCheckedChange={(autoUpdate) => update({ autoUpdate })}
              />
            ),
          },
        ]}
      />
    </div>
  );
}

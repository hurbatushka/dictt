import { useCallback, useEffect, useState } from "react";
import { api, type RunningApp } from "../../../shared/api";
import { IconButton, IconTrash } from "../../../shared/ds";
import { collapseOut } from "../../../shared/motion";
import type { AiSettings } from "../../../shared/settings";
import { RowGroup } from "../RowGroup";
import { FieldBlock } from "../Section";
import type { ModeOpt } from "./ModesBlock";
import { Picker } from "./Picker";

const OFF = "off";

/** Режим ИИ для отдельных программ: почта — письмо, Cursor — задача агенту, терминал — без ИИ. */
export function AppRules({
  ai,
  patch,
  modes,
}: {
  ai: AiSettings;
  patch: (p: Partial<AiSettings>) => void;
  modes: ModeOpt[];
}) {
  const [running, setRunning] = useState<RunningApp[]>([]);
  const load = useCallback(() => {
    api.runningApps().then(setRunning, () => setRunning([]));
  }, []);
  useEffect(load, [load]);

  const options = [
    { value: OFF, label: "Без ИИ" },
    ...modes.map((m) => ({ value: m.id, label: m.name })),
  ];
  const nameOf = (id: string) => options.find((o) => o.value === id)?.label ?? "Основной";
  const free = running.filter(
    (a) => !ai.apps.some((r) => r.app.toLowerCase() === a.id.toLowerCase()),
  );

  const setMode = (app: string, mode: string) =>
    patch({ apps: ai.apps.map((r) => (r.app === app ? { ...r, mode } : r)) });

  return (
    <FieldBlock
      label="Режим по программам"
      hint="dictt смотрит, в какую программу вставляется текст. В остальных работает основной режим."
    >
      {ai.apps.length > 0 && (
        <div className="ai__apps">
          <RowGroup
            rows={ai.apps.map((r) => ({
              label: r.name,
              control: (
                <span className="ai__app">
                  <Picker
                    aria-label={`Режим для ${r.name}`}
                    label={nameOf(r.mode)}
                    value={r.mode}
                    options={options}
                    onPick={(m) => setMode(r.app, m)}
                  />
                  <IconButton
                    icon={<IconTrash />}
                    label="Убрать программу"
                    variant="quiet"
                    size="sm"
                    onClick={(ev) => {
                      const el =
                        ai.apps.length === 1
                          ? ev.currentTarget.closest(".ai__apps")
                          : ev.currentTarget.closest("[data-row]");
                      collapseOut(el, () =>
                        patch({ apps: ai.apps.filter((x) => x.app !== r.app) }),
                      );
                    }}
                  />
                </span>
              ),
            }))}
          />
        </div>
      )}
      <Picker
        aria-label="Добавить программу"
        variant="filter"
        label="+ Добавить программу"
        search="Найти программу"
        empty="Откройте нужную программу, и она появится здесь"
        options={free.map((a) => ({ value: a.id, label: a.name }))}
        onOpen={load}
        onPick={(id) => {
          const a = running.find((x) => x.id === id);
          if (a) patch({ apps: [...ai.apps, { app: a.id, name: a.name, mode: ai.mode }] });
        }}
      />
    </FieldBlock>
  );
}

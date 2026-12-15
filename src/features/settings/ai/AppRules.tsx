import { useCallback, useEffect, useRef, useState } from "react";
import { api, onFileDrop, type RunningApp } from "../../../shared/api";
import { Chip, IconButton, IconTrash, Text } from "../../../shared/ds";
import { collapseOut } from "../../../shared/motion";
import type { AiSettings } from "../../../shared/settings";
import { isMac } from "../indicator/FullscreenField";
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
  only,
  label = "Режим по программам",
  hint = "dictt смотрит, в какую программу вставляется текст. В остальных работает основной режим.",
}: {
  ai: AiSettings;
  patch: (p: Partial<AiSettings>) => void;
  modes: ModeOpt[];
  /** показывать только программы с этим режимом и добавлять новые сразу с ним (вкладка «Перевод») */
  only?: string;
  label?: string;
  hint?: string;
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
  const rules = only ? ai.apps.filter((r) => r.mode === only) : ai.apps;
  const free = running.filter(
    (a) => !rules.some((r) => r.app.toLowerCase() === a.id.toLowerCase()),
  );

  const setMode = (app: string, mode: string) =>
    patch({ apps: ai.apps.map((r) => (r.app === app ? { ...r, mode } : r)) });

  // программы добавляются разом: из списка, из окна выбора или перетаскиванием
  const add = (list: RunningApp[]) => {
    let apps = ai.apps;
    for (const a of list) {
      const has = apps.find((r) => r.app.toLowerCase() === a.id.toLowerCase());
      // в «Переводе» программа с другим режимом просто переключается на перевод
      if (has) {
        if (only) apps = apps.map((r) => (r === has ? { ...r, mode: only } : r));
      } else apps = [...apps, { app: a.id, name: a.name, mode: only ?? ai.mode }];
    }
    if (apps !== ai.apps) patch({ apps });
  };
  const addRef = useRef(add);
  addRef.current = add;

  const [over, setOver] = useState(false);
  const [notApp, setNotApp] = useState(false);
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    onFileDrop(async ({ over, paths }) => {
      setOver(over);
      if (!paths?.length) return;
      const found = (await Promise.all(paths.map((p) => api.appFromPath(p)))).filter(
        (a): a is RunningApp => a !== null,
      );
      setNotApp(found.length === 0);
      addRef.current(found);
    }).then((f) => {
      if (alive) off = f;
      else f();
    });
    return () => {
      alive = false;
      off?.();
    };
  }, []);

  const choose = async () => {
    const a = await api.chooseApp();
    if (a) add([a]);
  };

  return (
    <FieldBlock label={label} hint={hint}>
      <div className="ai__drop" data-over={over}>
        {rules.length > 0 && (
          <div className="ai__apps">
            <RowGroup
              rows={rules.map((r) => ({
                label: r.name,
                control: (
                  <span className="ai__app">
                    {!only && (
                      <Picker
                        aria-label={`Режим для ${r.name}`}
                        label={nameOf(r.mode)}
                        value={r.mode}
                        options={options}
                        onPick={(m) => setMode(r.app, m)}
                      />
                    )}
                    <IconButton
                      icon={<IconTrash />}
                      label="Убрать программу"
                      variant="quiet"
                      size="sm"
                      onClick={(ev) => {
                        const el =
                          rules.length === 1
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
        <div className="ai__add">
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
              if (a) add([a]);
            }}
          />
          {isMac && (
            <Chip variant="filter" onClick={choose}>
              Выбрать в «Программах»…
            </Chip>
          )}
        </div>
        <Text size="xs" tone={3}>
          {notApp
            ? "Это не программа. Перетащите .app, .exe или ярлык программы."
            : isMac
              ? "Нет в списке — выберите в «Программах» или перетащите её из Finder."
              : "Нет в списке — перетащите сюда .exe или ярлык программы из меню «Пуск»."}
        </Text>
        {over && <div className="ai__drop-hint">Отпустите, чтобы добавить программу</div>}
      </div>
    </FieldBlock>
  );
}

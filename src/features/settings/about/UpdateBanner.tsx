import { useState } from "react";
import { Button, IconButton, IconInfo, Notice } from "../../../shared/ds";
import { Presence } from "../../../shared/motion";
import type { Updater } from "./useUpdater";

const DISMISSED_KEY = "dictt.update.dismissed";

/** Плашка над любым разделом: вышла новая версия. «Позже» прячет её до следующей версии. */
export function UpdateBanner({
  updater: u,
  onDetails,
}: {
  updater: Updater;
  onDetails: () => void;
}) {
  const [dismissed, setDismissed] = useState(() => localStorage.getItem(DISMISSED_KEY));
  const v = u.info?.status === "available" ? u.info.version : undefined;
  const later = () => {
    if (!v) return;
    localStorage.setItem(DISMISSED_KEY, v);
    setDismissed(v);
  };
  return (
    <Presence show={!!v && dismissed !== v} className="upd-banner">
      <Notice
        icon={<IconInfo />}
        title={`Вышел dictt ${v}`}
        description="Установка займёт минуту, dictt перезапустится сам."
        action={
          <div className="upd-banner__actions">
            <Button size="sm" loading={u.installing} onClick={u.install}>
              Обновить
            </Button>
            <Button variant="quiet" size="sm" onClick={onDetails}>
              Что нового
            </Button>
            <IconButton
              icon={<span aria-hidden="true">×</span>}
              label="Позже"
              variant="quiet"
              size="sm"
              onClick={later}
            />
          </div>
        }
      />
    </Presence>
  );
}

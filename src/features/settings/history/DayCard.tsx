import type { HistoryEntry } from "../../../shared/api";
import { IconButton, IconCopy, IconTrash, MonoLabel, Text, useListTrack } from "../../../shared/ds";
import { collapseOut } from "../../../shared/motion";
import { formatTime } from "./days";

type Props = {
  label: string;
  items: HistoryEntry[];
  copiedId: number | null;
  onCopy: (e: HistoryEntry) => void;
  onRemove: (id: number) => void;
};

/** Карточка одного дня со своей бегущей плашкой ховера. */
export function DayCard({ label, items, copiedId, onCopy, onRemove }: Props) {
  const track = useListTrack("[data-row]");
  return (
    <div className="hist__day">
      <MonoLabel>{label}</MonoLabel>
      <div className="card hist__list" {...track.listProps}>
        <span className="art-list-track hist__track" aria-hidden="true" {...track.trackProps} />
        {items.map((e) => (
          // biome-ignore lint/a11y/useSemanticElements: в строке есть вложенные кнопки
          <div
            className="hist__row"
            data-row
            key={e.id}
            role="button"
            tabIndex={0}
            onClick={() => onCopy(e)}
            onKeyDown={(ev) => {
              if (ev.target === ev.currentTarget && (ev.key === "Enter" || ev.key === " ")) {
                ev.preventDefault();
                onCopy(e);
              }
            }}
          >
            <span className="hist__time">{formatTime(e.at)}</span>
            <span className="hist__text">{e.text}</span>
            {copiedId === e.id && (
              <Text size="xs" tone={3} className="hist__copied">
                Скопировано
              </Text>
            )}
            <span className="hist__actions">
              <IconButton
                icon={<IconCopy />}
                label="Скопировать"
                variant="quiet"
                size="sm"
                onClick={(ev) => {
                  ev.stopPropagation();
                  onCopy(e);
                }}
              />
              <IconButton
                icon={<IconTrash />}
                label="Удалить"
                variant="quiet"
                size="sm"
                onClick={(ev) => {
                  ev.stopPropagation();
                  // последняя запись дня: уходит вся карточка дня вместе с датой
                  const el =
                    items.length === 1
                      ? ev.currentTarget.closest(".hist__day")
                      : ev.currentTarget.closest("[data-row]");
                  collapseOut(el, () => onRemove(e.id));
                }}
              />
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}

import type { ReactNode } from "react";
import { Text, useListTrack } from "../../shared/ds";
import "./rowgroup.css";

export type RowItem = { label: string; caption?: ReactNode; control: ReactNode };

/** Строки настроек в одной карточке: разделители, плашка ховера, подпись слева, контрол справа. */
export function RowGroup({ rows, title }: { rows: RowItem[]; title?: ReactNode }) {
  const track = useListTrack("[data-row]");
  return (
    <div className="rg">
      {title && <span className="rg__title">{title}</span>}
      <div className="rg__card" {...track.listProps}>
        <span className="art-list-track rg__track" aria-hidden="true" {...track.trackProps} />
        {rows.map((r) => (
          <div className="rg__row" data-row key={r.label}>
            <span className="rg__label">
              <Text weight="medium">{r.label}</Text>
              {r.caption && (
                <Text size="xs" tone={3}>
                  {r.caption}
                </Text>
              )}
            </span>
            <span className="rg__control">{r.control}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

import type { ReactNode } from "react";
import { Display, MonoLabel, Text } from "../../shared/ds";
import type { Settings } from "../../shared/settings";
import type { UpdateSettings } from "../../shared/useSettings";

export type SectionProps = { settings: Settings; update: UpdateSettings };

type Props = { group: string; title: string; lead?: string; children: ReactNode };

export function Section({ group, title, lead, children }: Props) {
  return (
    <div className="sec">
      <MonoLabel>Настройки · {group}</MonoLabel>
      <Display as="h1" size="xs">
        {title}
      </Display>
      {lead && <Text tone={2}>{lead}</Text>}
      <div className="sec__body">{children}</div>
    </div>
  );
}

/** Подпись поля над контролом. */
export function FieldBlock({
  label,
  hint,
  children,
}: {
  label: ReactNode;
  hint?: ReactNode;
  children: ReactNode;
}) {
  return (
    <div className="fb">
      <span className="fb__label">{label}</span>
      {children}
      {hint && (
        <Text size="xs" tone={3}>
          {hint}
        </Text>
      )}
    </div>
  );
}

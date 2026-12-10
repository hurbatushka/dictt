import { Chip } from "../../../shared/ds";
import type { AiProvider } from "../../../shared/settings";
import { PROVIDERS } from "./providers";

export function ProviderChips({
  value,
  onChange,
}: {
  value: AiProvider;
  onChange: (p: AiProvider) => void;
}) {
  return (
    <div className="ai__chips">
      {PROVIDERS.map((p) => (
        <Chip key={p.id} variant="filter" selected={value === p.id} onClick={() => onChange(p.id)}>
          {p.name}
          {p.local && <span className="ai__local">локально</span>}
        </Chip>
      ))}
    </div>
  );
}

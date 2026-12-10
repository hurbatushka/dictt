import { useState } from "react";
import { type AiTestResult, api } from "../../../shared/api";
import { Button, Text } from "../../../shared/ds";
import { SAMPLE } from "./providers";

export function TestBlock({ disabled }: { disabled?: boolean }) {
  const [busy, setBusy] = useState(false);
  const [res, setRes] = useState<AiTestResult | null>(null);

  const run = async () => {
    setBusy(true);
    try {
      setRes(await api.testAi());
    } catch (e) {
      setRes({ ok: false, ms: 0, message: String(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="ai__test">
      <div className="ai__line">
        <Button variant="secondary" loading={busy} disabled={disabled} onClick={run}>
          Проверить
        </Button>
        {res?.ok && <Text style={{ color: "var(--art-success)" }}>Работает · {res.ms} мс</Text>}
        {res && !res.ok && (
          <Text style={{ color: "var(--art-danger)" }}>{res.message ?? "Не получилось"}</Text>
        )}
      </div>
      {res?.ok && res.sample && (
        <div className="card ai__ba">
          <Text size="xs" tone={3}>
            Было
          </Text>
          <Text tone={2}>{SAMPLE}</Text>
          <Text size="xs" tone={3}>
            Стало
          </Text>
          <Text>{res.sample}</Text>
        </div>
      )}
    </div>
  );
}

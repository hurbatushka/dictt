import { api, type PermissionKind } from "../../../shared/api";
import { Callout } from "../../../shared/Callout";
import { Button } from "../../../shared/ds";
import { usePermissions } from "./usePermissions";

export function PermissionsNotice() {
  const perms = usePermissions();
  if (!perms) return null;
  const missing: { kind: PermissionKind; name: string }[] = [];
  if (!perms.accessibility)
    missing.push({ kind: "accessibility", name: "Универсальный доступ (печатать текст)" });
  if (perms.inputMonitoring === false)
    missing.push({ kind: "input", name: "Мониторинг ввода (видеть клавишу)" });
  if (perms.microphone === "denied") missing.push({ kind: "microphone", name: "Микрофон" });
  if (missing.length === 0) return null;

  const what = missing.map((m) => m.name).join(", ");
  return (
    <Callout
      tone="warn"
      title="Нужны разрешения"
      action={
        <Button
          variant="secondary"
          size="sm"
          onClick={() => api.openPermissionSettings(missing[0].kind)}
        >
          Открыть настройки
        </Button>
      }
    >
      {`${what}. Без них диктовка не заработает. Если галочка у dictt уже стоит, уберите его из списка кнопкой «−» и добавьте снова.`}
    </Callout>
  );
}

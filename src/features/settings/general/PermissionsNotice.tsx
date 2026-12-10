import { api } from "../../../shared/api";
import { Button, IconInfo, Notice } from "../../../shared/ds";
import { usePermissions } from "./usePermissions";

export function PermissionsNotice() {
  const perms = usePermissions();
  if (!perms) return null;
  const noAccess = !perms.accessibility;
  const noMic = perms.microphone === "denied";
  if (!noAccess && !noMic) return null;

  const what = [noAccess && "Универсальный доступ (для клавиши)", noMic && "Микрофон"]
    .filter(Boolean)
    .join(" и ");
  return (
    <Notice
      icon={<IconInfo />}
      title="Нужны разрешения"
      description={`${what}. Без них диктовка не заработает. Если галочка у dictt уже стоит, уберите его из списка кнопкой «−» и добавьте снова.`}
      action={
        <Button
          variant="secondary"
          size="sm"
          onClick={() => api.openPermissionSettings(noAccess ? "accessibility" : "microphone")}
        >
          Открыть настройки
        </Button>
      }
    />
  );
}

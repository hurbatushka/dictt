import { useEffect, useState } from "react";
import { api, type Permissions } from "../../../shared/api";

export function usePermissions() {
  const [perms, setPerms] = useState<Permissions | null>(null);
  useEffect(() => {
    const load = () => api.permissionsStatus().then(setPerms);
    load();
    // Человек возвращается из системных настроек: обновить статус.
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  }, []);
  return perms;
}

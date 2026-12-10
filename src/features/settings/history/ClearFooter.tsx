import { useState } from "react";
import { Button, Text } from "../../../shared/ds";

/** «Очистить историю» с подтверждением прямо в строке, без системных окон. */
export function ClearFooter({ count, onClear }: { count: number; onClear: () => void }) {
  const [asking, setAsking] = useState(false);
  if (count === 0) return null;
  if (!asking) {
    return (
      <div className="hist__footer">
        <Button variant="ghost" onClick={() => setAsking(true)}>
          Очистить историю
        </Button>
      </div>
    );
  }
  return (
    <div className="hist__footer">
      <Text>Удалить все {count} записей?</Text>
      <Button
        variant="danger"
        onClick={() => {
          setAsking(false);
          onClear();
        }}
      >
        Удалить
      </Button>
      <Button variant="ghost" onClick={() => setAsking(false)}>
        Отмена
      </Button>
    </div>
  );
}

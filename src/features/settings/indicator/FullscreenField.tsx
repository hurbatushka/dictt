import { Tabs, Text } from "../../../shared/ds";
import type { FullscreenPosition } from "../../../shared/settings";
import { FieldBlock } from "../Section";

const OPTIONS: { value: FullscreenPosition; label: string }[] = [
  { value: "same", label: "Как обычно" },
  { value: "notch", label: "Из чёлки" },
  { value: "island", label: "Островок" },
  { value: "top", label: "Сверху" },
  { value: "cursor", label: "У курсора" },
  { value: "hidden", label: "Не показывать" },
];

export const isMac = typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

/** macOS only: separate indicator place over full-screen apps. */
export function FullscreenField({
  value,
  onChange,
}: {
  value: FullscreenPosition;
  onChange: (v: FullscreenPosition) => void;
}) {
  return (
    <FieldBlock label="В полноэкранных приложениях">
      <Tabs
        variant="segmented"
        items={OPTIONS}
        value={value}
        onValueChange={onChange}
        aria-label="Индикатор в полноэкранных приложениях"
      />
      <Text size="xs" tone={3}>
        На весь экран macOS прячет строку меню, а вокруг чёлки остаётся чёрная полоса. Индикатор из
        чёлки или островок сливаются с ней, а капсула снизу может закрыть видео или игру. Диктовка
        работает при любом выборе.
      </Text>
    </FieldBlock>
  );
}

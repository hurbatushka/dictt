import { Slider, Tabs, Text } from "../../../shared/ds";
import { colorOf, type IndicatorSettings } from "../../../shared/settings";
import { Indicator } from "../../hud/Indicator";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { ColorSwatches } from "./ColorSwatches";
import { FullscreenField, isMac } from "./FullscreenField";
import { PositionGrid } from "./PositionGrid";
import "./indicator.css";

const LOOKS = [
  { value: "matrix", label: "Точки" },
  { value: "bars", label: "Полосы" },
  { value: "blob", label: "Капля" },
] as const;
const BACKGROUNDS = [
  { value: "dark", label: "Тёмный" },
  { value: "glass", label: "Стекло" },
  { value: "none", label: "Без фона" },
] as const;

export function IndicatorSection({ settings, update }: SectionProps) {
  const ind = settings.indicator;
  const set = (patch: Partial<IndicatorSettings>, debounce = false) =>
    update({ indicator: { ...ind, ...patch } }, { debounce });
  const black = ind.position === "notch" || ind.position === "island";

  return (
    <Section group="Диктовка" title="Индикатор" lead="Где и как показывать, что идёт запись.">
      <PositionGrid value={ind.position} onChange={(position) => set({ position })} />
      <div className="ind-cols">
        <div className="ind-col">
          <FieldBlock label="Вид">
            <Tabs
              variant="segmented"
              items={[...LOOKS]}
              value={ind.look}
              onValueChange={(look) => set({ look })}
              aria-label="Вид индикатора"
            />
          </FieldBlock>
          <FieldBlock label={`Цвет точек · ${colorOf(ind.color).name}`}>
            <ColorSwatches value={ind.color} onChange={(color) => set({ color })} />
          </FieldBlock>
        </div>
        <div className="ind-col">
          <FieldBlock label="Фон капсулы">
            <Tabs
              variant="segmented"
              items={[...BACKGROUNDS]}
              value={ind.background}
              onValueChange={(background) => set({ background })}
              aria-label="Фон капсулы"
            />
          </FieldBlock>
          <Slider
            label="Плотность"
            min={0}
            max={100}
            step={5}
            value={ind.opacity}
            disabled={black || ind.background === "none"}
            format={(n) => `${n}%`}
            onValueChange={(opacity) => set({ opacity }, true)}
          />
          <Text size="xs" tone={3}>
            Из чёлки и островок всегда чёрные, как сам вырез. Стекло — для плавающей капсулы.
          </Text>
        </div>
      </div>
      {isMac && (
        <FullscreenField
          value={ind.fullscreen ?? "same"}
          onChange={(fullscreen) => set({ fullscreen })}
        />
      )}
      <div className="ind-preview" aria-hidden="true">
        <Indicator settings={ind} state="listening" level={0} demo />
      </div>
    </Section>
  );
}

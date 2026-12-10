import { Slider, Tabs, Text } from "../../../shared/ds";
import { colorOf, type IndicatorSettings } from "../../../shared/settings";
import { Indicator } from "../../hud/Indicator";
import { FieldBlock, Section, type SectionProps } from "../Section";
import { ColorSwatches } from "./ColorSwatches";
import { EdgeGrid } from "./EdgeGrid";
import { FullscreenField, isMac } from "./FullscreenField";
import { LookGrid } from "./LookGrid";
import { PositionGrid } from "./PositionGrid";
import "./indicator.css";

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
  const ownLook = ind.look === "blob" || ind.look === "edge";

  return (
    <Section group="Диктовка" title="Индикатор" lead="Где и как показывать, что идёт запись.">
      <FieldBlock label="Вид">
        <LookGrid settings={ind} onChange={(look) => set({ look })} />
      </FieldBlock>
      {ind.look === "edge" ? (
        <FieldBlock label="Стиль краёв">
          <EdgeGrid settings={ind} onChange={(edge) => set({ edge })} />
          <Text size="xs" tone={3}>
            Весь край экрана светится, пока вы говорите. Место выбирать не нужно.
          </Text>
        </FieldBlock>
      ) : (
        <FieldBlock label="Где">
          <PositionGrid value={ind.position} onChange={(position) => set({ position })} />
        </FieldBlock>
      )}
      <div className="ind-cols">
        <div className="ind-col">
          <FieldBlock label={`Цвет · ${colorOf(ind.color).name}`}>
            <ColorSwatches value={ind.color} onChange={(color) => set({ color })} />
          </FieldBlock>
        </div>
        {/* шар и края экрана рисуют себя сами, фон капсулы им не нужен */}
        <div
          className="ind-col"
          data-off={ownLook || undefined}
          {...(ownLook ? { inert: "" } : {})}
        >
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
            {ownLook
              ? "У капли и краёв экрана нет капсулы, фон им не нужен."
              : "Из чёлки и островок всегда чёрные, как сам вырез. Стекло — для плавающей капсулы."}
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

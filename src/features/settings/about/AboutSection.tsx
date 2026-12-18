import { api } from "../../../shared/api";
import { Button, Text } from "../../../shared/ds";
import { RowGroup } from "../RowGroup";
import { Section, type SectionProps } from "../Section";
import { StatsBlock } from "./StatsBlock";
import { UpdatesBlock } from "./UpdatesBlock";
import type { Updater } from "./useUpdater";
import "./about.css";

export function AboutSection({ updater, ...props }: SectionProps & { updater: Updater }) {
  return (
    <Section group="Приложение" title="О dictt">
      <Text tone={2}>
        Локальная диктовка, всё распознаётся на этом компьютере: tinyasr (модель и библиотека под
        GPL-3.0) или, по выбору в «Основном», GigaAM через transcribe.cpp (обе под MIT).
      </Text>
      <StatsBlock />
      <UpdatesBlock {...props} updater={updater} />
      <RowGroup
        rows={[
          {
            label: "Журнал работы",
            caption: "Если что-то не работает, пришлите файл dictt.log из этой папки",
            control: (
              <Button variant="secondary" size="sm" onClick={() => api.openLogs()}>
                Открыть папку
              </Button>
            ),
          },
        ]}
      />
    </Section>
  );
}

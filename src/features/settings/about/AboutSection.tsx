import { Text } from "../../../shared/ds";
import { Section, type SectionProps } from "../Section";
import { UpdatesBlock } from "./UpdatesBlock";
import type { Updater } from "./useUpdater";
import "./about.css";

export function AboutSection({ updater, ...props }: SectionProps & { updater: Updater }) {
  return (
    <Section group="Приложение" title="О dictt">
      <Text tone={2}>
        Локальная диктовка. Распознавание: tinyasr, работает на этом компьютере. Лицензия модели и
        библиотеки: GPL-3.0.
      </Text>
      <UpdatesBlock {...props} updater={updater} />
    </Section>
  );
}

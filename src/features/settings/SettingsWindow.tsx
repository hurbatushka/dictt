import { type ReactNode, useState } from "react";
import {
  IconClock,
  IconInfo,
  IconPencil,
  IconScreen,
  IconSliders,
  IconWand,
  Sidebar,
  SideGroup,
  SideItem,
  Text,
} from "../../shared/ds";
import { Logo } from "../../shared/Logo";
import { useSettings } from "../../shared/useSettings";
import { AboutSection } from "./about/AboutSection";
import { useUpdater } from "./about/useUpdater";
import { AiSection } from "./ai/AiSection";
import { DictionarySection } from "./dictionary/DictionarySection";
import { GeneralSection } from "./general/GeneralSection";
import { HistorySection } from "./history/HistorySection";
import { useHistory } from "./history/useHistory";
import { IndicatorSection } from "./indicator/IndicatorSection";
import type { SectionProps } from "./Section";
import "./settings.css";

type Id = "general" | "indicator" | "ai" | "history" | "dictionary" | "about";

export function SettingsWindow() {
  const { settings, update } = useSettings();
  const updater = useUpdater();
  const history = useHistory();
  const [active, setActive] = useState<Id>("general");
  const props: SectionProps = { settings, update };

  const item = (id: Id, label: string, icon: ReactNode, end?: ReactNode) => (
    <SideItem
      label={label}
      icon={icon}
      end={end}
      active={active === id}
      href="#"
      onClick={(e) => {
        e.preventDefault();
        setActive(id);
      }}
    />
  );

  return (
    <div className="settings">
      <Sidebar
        aria-label="Разделы настроек"
        head={
          <div className="brand">
            <span className="brand__mark">
              <Logo />
            </span>
            <span className="brand__text">
              <Text weight="semibold">dictt</Text>
              <Text size="xs" tone={3}>
                tinyasr · офлайн
              </Text>
            </span>
          </div>
        }
      >
        <SideGroup title="Диктовка">
          {item("general", "Основное", <IconSliders />)}
          {item("indicator", "Индикатор", <IconScreen />)}
        </SideGroup>
        <SideGroup title="Текст">
          {item(
            "ai",
            "ИИ-обработка",
            <IconWand />,
            settings.ai?.enabled ? (
              <span className="dot-new" role="img" aria-label="Включено" />
            ) : undefined,
          )}
          {item("history", "История", <IconClock />, history.items.length)}
          {item("dictionary", "Словарь", <IconPencil />, settings.dictionary.length)}
        </SideGroup>
        <SideGroup title="Приложение">
          {item(
            "about",
            "О dictt",
            <IconInfo />,
            updater.info?.status === "available" ? (
              <span className="dot-new" role="img" aria-label="Есть обновление" />
            ) : undefined,
          )}
        </SideGroup>
      </Sidebar>
      <main className="settings__main">
        {active === "general" && <GeneralSection {...props} />}
        {active === "indicator" && <IndicatorSection {...props} />}
        {active === "ai" && <AiSection {...props} />}
        {active === "history" && <HistorySection {...props} history={history} />}
        {active === "dictionary" && <DictionarySection {...props} />}
        {active === "about" && <AboutSection {...props} updater={updater} />}
      </main>
    </div>
  );
}

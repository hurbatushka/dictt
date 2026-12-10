import { type ReactNode, useState } from "react";
import { useApplyTheme } from "../../app/theme";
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
} from "../../shared/ds";
import { useSettings } from "../../shared/useSettings";
import { AboutSection } from "./about/AboutSection";
import { useUpdater } from "./about/useUpdater";
import { AiSection } from "./ai/AiSection";
import { Brand } from "./Brand";
import { DictionarySection } from "./dictionary/DictionarySection";
import { GeneralSection } from "./general/GeneralSection";
import { HistorySection } from "./history/HistorySection";
import { useHistory } from "./history/useHistory";
import { IndicatorSection } from "./indicator/IndicatorSection";
import type { SectionProps } from "./Section";
import "./settings.css";

const COLLAPSED_KEY = "dictt.sidebar.collapsed";

type Id = "general" | "indicator" | "ai" | "history" | "dictionary" | "about";

export function SettingsWindow() {
  const { settings, update } = useSettings();
  const updater = useUpdater();
  const history = useHistory();
  useApplyTheme();
  const [active, setActive] = useState<Id>("general");
  const [collapsed, setCollapsed] = useState(() => localStorage.getItem(COLLAPSED_KEY) === "1");
  const toggleCollapsed = (v: boolean) => {
    setCollapsed(v);
    localStorage.setItem(COLLAPSED_KEY, v ? "1" : "0");
  };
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
        collapsed={collapsed}
        onCollapsedChange={toggleCollapsed}
        head={<Brand collapsed={collapsed} />}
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
            "О приложении",
            <IconInfo />,
            updater.info?.status === "available" ? (
              <span className="dot-new" role="img" aria-label="Есть обновление" />
            ) : undefined,
          )}
        </SideGroup>
      </Sidebar>
      <main className="settings__main" key={active}>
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

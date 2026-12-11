import { type ReactNode, useState } from "react";
import { useApplyTheme } from "../../app/theme";
import { api } from "../../shared/api";
import {
  Button,
  IconClock,
  IconInfo,
  IconPencil,
  IconScreen,
  IconSliders,
  IconWand,
  Notice,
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
import { MicrophoneIcon, MicrophoneSection } from "./microphone/MicrophoneSection";
import type { SectionProps } from "./Section";
import { useDictationError } from "./useDictationError";
import "./settings.css";

const COLLAPSED_KEY = "dictt.sidebar.collapsed";

type Id = "general" | "indicator" | "microphone" | "ai" | "history" | "dictionary" | "about";

export function SettingsWindow() {
  const { settings, update } = useSettings();
  const dictationError = useDictationError();
  const updater = useUpdater();
  const history = useHistory("dictated");
  const copied = useHistory("copied");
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
          {item("microphone", "Микрофон", <MicrophoneIcon />)}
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
        {dictationError && (
          <div role="alert">
            <Notice
              icon={<IconInfo />}
              title="Ошибка диктовки"
              description={dictationError}
              action={
                <Button variant="secondary" size="sm" onClick={() => api.openLogs()}>
                  Открыть журнал
                </Button>
              }
            />
          </div>
        )}
        {active === "general" && <GeneralSection {...props} />}
        {active === "indicator" && <IndicatorSection {...props} />}
        {active === "microphone" && <MicrophoneSection {...props} />}
        {active === "ai" && <AiSection {...props} />}
        {active === "history" && <HistorySection {...props} history={history} copied={copied} />}
        {active === "dictionary" && <DictionarySection {...props} />}
        {active === "about" && <AboutSection {...props} updater={updater} />}
      </main>
    </div>
  );
}

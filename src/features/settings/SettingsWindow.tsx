import { type ReactNode, useEffect, useState } from "react";
import { useApplyTheme } from "../../app/theme";
import { api, listen } from "../../shared/api";
import {
  Button,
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
import { Onboarding } from "../onboarding/Onboarding";
import { AboutSection } from "./about/AboutSection";
import { UpdateBanner } from "./about/UpdateBanner";
import { useUpdater } from "./about/useUpdater";
import { AiSection } from "./ai/AiSection";
import { Brand } from "./Brand";
import { DictionarySection } from "./dictionary/DictionarySection";
import { GeneralSection } from "./general/GeneralSection";
import { HistorySection } from "./history/HistorySection";
import { useHistory } from "./history/useHistory";
import { IndicatorSection } from "./indicator/IndicatorSection";
import { MeetingsIcon } from "./meetings/MeetingsIcon";
import { MeetingsSection } from "./meetings/MeetingsSection";
import { useMeeting } from "./meetings/useMeeting";
import { MicrophoneIcon, MicrophoneSection } from "./microphone/MicrophoneSection";
import type { SectionProps } from "./Section";
import { SubtitlesIcon } from "./subtitles/SubtitlesIcon";
import { SubtitlesSection } from "./subtitles/SubtitlesSection";
import { useSubtitles } from "./subtitles/useSubtitles";
import { useDictationError } from "./useDictationError";
import "./settings.css";
import { Callout } from "../../shared/Callout";

const COLLAPSED_KEY = "dictt.sidebar.collapsed";

type Id =
  | "general"
  | "indicator"
  | "microphone"
  | "meetings"
  | "subtitles"
  | "ai"
  | "history"
  | "dictionary"
  | "about";

export function SettingsWindow() {
  const { settings, update, loaded } = useSettings();
  const dictationError = useDictationError();
  const updater = useUpdater();
  const history = useHistory("dictated");
  const copied = useHistory("copied");
  const meeting = useMeeting();
  const subtitles = useSubtitles();
  useApplyTheme();
  const [active, setActive] = useState<Id>("general");
  // из меню dictt: первая запись встречи и ошибки записи открывают раздел «Встречи»
  useEffect(() => {
    let dead = false;
    const offs: (() => void)[] = [];
    for (const name of ["meeting://consent", "meeting://error"] as const)
      listen(name, () => setActive("meetings")).then((u) => (dead ? u() : offs.push(u)));
    // субтитры не включились по горячей клавише: показать почему
    listen("subtitles://error", () => setActive("subtitles")).then((u) =>
      dead ? u() : offs.push(u),
    );
    return () => {
      dead = true;
      for (const u of offs) u();
    };
  }, []);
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

  if (!loaded) return null;
  if (!settings.onboarded) return <Onboarding settings={settings} update={update} />;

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
        <SideGroup title="Запись">
          {item(
            "meetings",
            "Встречи",
            <MeetingsIcon />,
            meeting.status.recording ? (
              <span className="dot-rec" role="img" aria-label="Идёт запись" />
            ) : (
              meeting.files.length || undefined
            ),
          )}
          {item(
            "subtitles",
            "Субтитры",
            <SubtitlesIcon />,
            subtitles.status.running ? (
              <span className="dot-new" role="img" aria-label="Включены" />
            ) : undefined,
          )}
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
        {active !== "about" && (
          <UpdateBanner updater={updater} onDetails={() => setActive("about")} />
        )}
        {dictationError && (
          <div role="alert">
            <Callout
              tone="warn"
              title="Ошибка диктовки"
              action={
                <Button variant="secondary" size="sm" onClick={() => api.openLogs()}>
                  Открыть журнал
                </Button>
              }
            >
              {dictationError}
            </Callout>
          </div>
        )}
        {active === "general" && <GeneralSection {...props} />}
        {active === "indicator" && <IndicatorSection {...props} />}
        {active === "microphone" && <MicrophoneSection {...props} />}
        {active === "meetings" && <MeetingsSection {...props} meeting={meeting} />}
        {active === "subtitles" && <SubtitlesSection {...props} subtitles={subtitles} />}
        {active === "ai" && <AiSection {...props} />}
        {active === "history" && <HistorySection {...props} history={history} copied={copied} />}
        {active === "dictionary" && <DictionarySection {...props} />}
        {active === "about" && <AboutSection {...props} updater={updater} />}
      </main>
    </div>
  );
}

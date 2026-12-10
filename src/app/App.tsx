import { useEffect, useState } from "react";
import { HudWindow } from "../features/hud/HudWindow";
import { SettingsWindow } from "../features/settings/SettingsWindow";
import { Root } from "../shared/ds";

const route = () => (location.hash.startsWith("#/hud") ? "hud" : "settings");

export function App() {
  const [current, setCurrent] = useState(route);
  useEffect(() => {
    const on = () => setCurrent(route());
    window.addEventListener("hashchange", on);
    return () => window.removeEventListener("hashchange", on);
  }, []);
  useEffect(() => {
    document.body.dataset.route = current;
  }, [current]);

  return (
    <Root style={{ height: "100%" }}>{current === "hud" ? <HudWindow /> : <SettingsWindow />}</Root>
  );
}

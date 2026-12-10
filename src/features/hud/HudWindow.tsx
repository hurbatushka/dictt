import { useEffect, useState } from "react";
import { listen } from "../../shared/api";
import type { Position } from "../../shared/settings";
import { useSettings } from "../../shared/useSettings";
import { Indicator } from "./Indicator";
import { useDictation } from "./useDictation";

/** Position actually used right now: Rust overrides it over full-screen apps on macOS. */
function useHudPosition() {
  const [position, setPosition] = useState<Position | null>(null);
  useEffect(() => {
    const off = listen("hud://position", (p) => setPosition(p.position));
    return () => {
      off.then((f) => f());
    };
  }, []);
  return position;
}

export function HudWindow() {
  const { settings } = useSettings();
  const { state, level } = useDictation();
  const position = useHudPosition() ?? settings.indicator.position;
  return <Indicator settings={{ ...settings.indicator, position }} state={state} level={level} />;
}

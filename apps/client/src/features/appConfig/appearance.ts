import { savedAppearance } from "../../shared/preferences.ts";
import { Signal } from "../../shared/signal.ts";
import { activeMode, applyTheme } from "../../shared/theme/applyTheme.ts";
import type { ModeTheme } from "../../shared/theme/types.ts";
import type { AppConfig } from "./types.ts";

export const appearance = new Signal(savedAppearance());

export function followTheme(config: Signal<AppConfig>): Signal<ModeTheme> {
  const systemDark = matchMedia("(prefers-color-scheme: dark)");
  const pick = () => {
    const { theme } = config.value;
    const mode = activeMode(theme.mode, appearance.value, systemDark.matches);
    applyTheme(document.documentElement, mode, theme[mode].ui);
    return theme[mode];
  };
  const active = new Signal(pick());
  config.subscribe(() => active.set(pick()));
  appearance.subscribe(() => active.set(pick()));
  systemDark.addEventListener("change", () => active.set(pick()));
  return active;
}

import type { ThemeChoice, ThemeMode, UiTheme } from "./types.ts";

const COLOR_VARIABLES = {
  "--background": "background",
  "--surface": "surface",
  "--surface-raised": "surfaceRaised",
  "--text": "text",
  "--muted-text": "mutedText",
  "--accent": "accent",
  "--on-accent": "onAccent",
  "--line": "line",
  "--danger": "danger",
  "--success": "success",
  "--warning": "warning",
} as const;

export function applyTheme(element: HTMLElement, mode: ThemeMode, theme: UiTheme): void {
  for (const [variable, name] of Object.entries(COLOR_VARIABLES)) {
    element.style.setProperty(variable, theme[name]);
  }
  element.style.setProperty("--corner-radius", `${theme.cornerRadius}px`);
  element.style.setProperty("--font-scale", String(theme.fontScale));
  element.style.colorScheme = mode;
}

export function activeMode(
  serverChoice: ThemeChoice,
  playerChoice: ThemeChoice,
  isSystemDark: boolean,
): ThemeMode {
  const choice = serverChoice === "auto" ? playerChoice : serverChoice;
  if (choice !== "auto") return choice;
  return isSystemDark ? "dark" : "light";
}

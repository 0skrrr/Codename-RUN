import type { AppConfig } from "./types.ts";

export function announcementText(
  { isShown, text, untilMs }: AppConfig["app"]["announcement"],
  nowMs: number,
  localized: (texts: Readonly<Record<string, string>>) => string,
): string {
  const isOver = untilMs !== null && untilMs <= nowMs;
  return isShown && !isOver ? localized(text) : "";
}

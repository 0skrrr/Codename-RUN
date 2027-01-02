import { call } from "../../shared/api/backend.ts";
import { Signal } from "../../shared/signal.ts";
import type { AppConfig } from "./types.ts";

const REFRESH_INTERVAL_MS = 60_000;

export async function loadAppConfig(): Promise<Signal<AppConfig>> {
  const config = new Signal(await call<AppConfig>("app_config"));
  const refresh = async () => {
    try {
      const fresh = await call<AppConfig>("refresh_app_config");
      if (JSON.stringify(fresh) !== JSON.stringify(config.value)) config.set(fresh);
    } catch (error) {
      console.warn("The app settings could not be refreshed", error);
    }
  };
  void refresh();
  setInterval(() => void refresh(), REFRESH_INTERVAL_MS);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) void refresh();
  });
  return config;
}

export function announcementText(
  { isShown, text, untilMs }: AppConfig["app"]["announcement"],
  nowMs: number,
  localized: (texts: Readonly<Record<string, string>>) => string,
): string {
  const isOver = untilMs !== null && untilMs <= nowMs;
  return isShown && !isOver ? localized(text) : "";
}

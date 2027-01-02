import { language } from "./i18n.ts";

const MINUTE_MS = 60_000;
const dateAndTime = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" });

export function formatTime(timeMs: number): string {
  return dateAndTime.format(timeMs);
}

export function toLocalInput(timeMs: number): string {
  const offsetMs = new Date(timeMs).getTimezoneOffset() * MINUTE_MS;
  return new Date(timeMs - offsetMs).toISOString().slice(0, "yyyy-mm-ddThh:mm".length);
}

export function fromLocalInput(text: string): number | null {
  const timeMs = new Date(text).getTime();
  return Number.isNaN(timeMs) ? null : timeMs;
}

const METERS_PER_KILOMETER = 1000;
const MILLISECONDS_PER_SECOND = 1000;
const SECONDS_PER_MINUTE = 60;
const MINUTES_PER_HOUR = 60;
const SLOWEST_SHOWN_PACE_SECONDS = 60 * SECONDS_PER_MINUTE;
const NO_VALUE = "–";

export function formatDistance(meters: number, language: string): string {
  return new Intl.NumberFormat(language, {
    style: "unit",
    unit: "kilometer",
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(meters / METERS_PER_KILOMETER);
}

export function formatDuration(milliseconds: number): string {
  const totalSeconds = Math.floor(milliseconds / MILLISECONDS_PER_SECOND);
  const seconds = totalSeconds % SECONDS_PER_MINUTE;
  const totalMinutes = Math.floor(totalSeconds / SECONDS_PER_MINUTE);
  const minutes = totalMinutes % MINUTES_PER_HOUR;
  const hours = Math.floor(totalMinutes / MINUTES_PER_HOUR);
  return hours > 0
    ? `${hours}:${twoDigits(minutes)}:${twoDigits(seconds)}`
    : `${minutes}:${twoDigits(seconds)}`;
}

export function formatPace(secondsPerKm: number | null): string {
  if (secondsPerKm === null || secondsPerKm > SLOWEST_SHOWN_PACE_SECONDS) return NO_VALUE;
  return formatDuration(Math.round(secondsPerKm) * MILLISECONDS_PER_SECOND);
}

export function formatStart(startedAtMs: number, language: string): string {
  return new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" }).format(
    startedAtMs,
  );
}

function twoDigits(value: number): string {
  return String(value).padStart(2, "0");
}

import type { TrackSummary } from './trackSummary.ts';

const METERS_PER_KILOMETER = 1000;
const MS_PER_SECOND = 1000;
const SECONDS_PER_MINUTE = 60;

export function formatDuration(durationMs: number): string {
  const totalSeconds = Math.max(0, Math.floor(durationMs / MS_PER_SECOND));
  const seconds = totalSeconds % SECONDS_PER_MINUTE;
  const totalMinutes = Math.floor(totalSeconds / SECONDS_PER_MINUTE);
  const hours = Math.floor(totalMinutes / SECONDS_PER_MINUTE);
  const minutes = totalMinutes % SECONDS_PER_MINUTE;
  return [hours, minutes, seconds].map((part) => String(part).padStart(2, '0')).join(':');
}

export function formatDistance(distanceMeters: number, locale: string): string {
  return new Intl.NumberFormat(locale, {
    style: 'unit',
    unit: 'kilometer',
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(distanceMeters / METERS_PER_KILOMETER);
}

export function summaryRows(summary: TrackSummary, durationMs: number, locale: string): [string, string][] {
  const formatCount = (count: number) => new Intl.NumberFormat(locale).format(count);
  return [
    ['duration', formatDuration(durationMs)],
    ['distance', formatDistance(summary.distanceMeters, locale)],
    ['points', formatCount(summary.pointCount)],
    ['longestGap', formatDuration(summary.longestGapMs)],
    ['steps', formatCount(summary.totalSteps)],
    ['mocked', formatCount(summary.mockedPointCount)],
  ];
}

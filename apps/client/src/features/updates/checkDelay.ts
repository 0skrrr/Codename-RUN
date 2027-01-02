const SECOND_MS = 1000;
export const MINUTE_MS = 60 * SECOND_MS;
const RETRY_DELAYS_MS = [5 * SECOND_MS, 15 * SECOND_MS, MINUTE_MS, 5 * MINUTE_MS];
const REGULAR_DELAY_MS = 3 * 60 * MINUTE_MS;

export function nextCheckDelay(failuresInARow: number): number {
  if (failuresInARow === 0) return REGULAR_DELAY_MS;
  return RETRY_DELAYS_MS[Math.min(failuresInARow, RETRY_DELAYS_MS.length) - 1] ?? REGULAR_DELAY_MS;
}

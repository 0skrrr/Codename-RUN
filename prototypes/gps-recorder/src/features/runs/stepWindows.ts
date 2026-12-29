export const STEP_WINDOW_MS = 60_000;

export function stepWindowEnds(startedAt: number, stoppedAt: number): number[] {
  const windowCount = Math.ceil((stoppedAt - startedAt) / STEP_WINDOW_MS);
  return Array.from({ length: Math.max(0, windowCount) }, (_, index) =>
    Math.min(startedAt + (index + 1) * STEP_WINDOW_MS, stoppedAt),
  );
}

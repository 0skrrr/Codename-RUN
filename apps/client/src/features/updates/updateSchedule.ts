import { MINUTE_MS, nextCheckDelay } from "./checkDelay.ts";
import type { UpdateChecker } from "./updateState.ts";

const STALE_AFTER_MS = 15 * MINUTE_MS;

export function keepChecking(checker: UpdateChecker): void {
  let failuresInARow = 0;
  let lastCheckAt = 0;
  let timer: number | undefined;

  const check = async () => {
    window.clearTimeout(timer);
    lastCheckAt = Date.now();
    await checker.check();
    failuresInARow = checker.hasFailed ? failuresInARow + 1 : 0;
    window.clearTimeout(timer);
    timer = window.setTimeout(() => void check(), nextCheckDelay(failuresInARow));
  };

  window.addEventListener("online", () => void check());
  document.addEventListener("visibilitychange", () => {
    const isStale = checker.hasFailed || Date.now() - lastCheckAt > STALE_AFTER_MS;
    if (document.visibilityState === "visible" && isStale) void check();
  });
  void check();
}

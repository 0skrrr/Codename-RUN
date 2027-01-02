import { setTimeout as sleep } from "node:timers/promises";

const CHECK_EVERY_MS = 500;

export async function waitUntil(
  what: string,
  timeoutMs: number,
  isTrue: () => boolean,
): Promise<void> {
  const deadline = Date.now() + timeoutMs;
  while (!isTrue()) {
    if (Date.now() > deadline) throw new Error(`Timed out waiting for ${what}`);
    await sleep(CHECK_EVERY_MS);
  }
}

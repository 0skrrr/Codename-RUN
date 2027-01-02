import type { Fetched } from "./api/commands.ts";
import { problemCode, problemText } from "./problems.ts";
import { Signal } from "./signal.ts";

export const isPlaying = new Signal(false);
export const isOnline = new Signal(true);
export const isSessionEnded = new Signal(false);
export const isUpdateRequired = new Signal(false);

export async function load<Value>(
  request: () => Promise<Fetched<Value>>,
): Promise<Value | null> {
  if (!isPlaying.value) return null;
  try {
    const { value, isLive } = await request();
    isOnline.set(isLive);
    return value;
  } catch (error) {
    noteProblem(error);
    return null;
  }
}

export function noteProblem(error: unknown): void {
  const code = problemCode(error);
  if (code === "unreachable") isOnline.set(false);
  if (code === "unauthorized" && isPlaying.value) isSessionEnded.set(true);
  if (code === "updateRequired") isUpdateRequired.set(true);
}

export async function attempt(
  button: HTMLButtonElement,
  message: HTMLElement,
  action: () => Promise<void>,
): Promise<boolean> {
  button.disabled = true;
  message.textContent = "";
  try {
    await action();
    isOnline.set(true);
    return true;
  } catch (error) {
    noteProblem(error);
    message.textContent = problemText(error);
    return false;
  } finally {
    button.disabled = false;
  }
}

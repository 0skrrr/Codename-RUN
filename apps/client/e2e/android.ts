import { execFileSync } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";

export const APP_ID = "cz.codenamerun.client";
const DEVTOOLS_PORT = 9333;
const ANSWER_TIMEOUT_MS = 15_000;
const COMMAND_TIMEOUT_MS = 120_000;

export function adb(...args: string[]): string {
  return execFileSync("adb", args, {
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
    timeout: COMMAND_TIMEOUT_MS,
  }).trim();
}

export function screenshot(): Buffer {
  return execFileSync("adb", ["exec-out", "screencap", "-p"], {
    maxBuffer: 64 * 1024 * 1024,
    timeout: COMMAND_TIMEOUT_MS,
  });
}

export function processId(name: string): string | null {
  try {
    return adb("shell", "pidof", name).split(" ")[0] || null;
  } catch {
    return null;
  }
}

export function killProcess(name: string): void {
  const id = processId(name);
  if (!id) throw new Error(`${name} is not running`);
  adb("shell", "run-as", APP_ID, "kill", "-9", id);
}

export async function waitFor<Value>(
  what: string,
  timeoutMs: number,
  read: () => Promise<Value | null | false> | Value | null | false,
): Promise<Value> {
  const deadline = Date.now() + timeoutMs;
  let lastError: unknown = null;
  while (Date.now() < deadline) {
    try {
      const value = await read();
      if (value !== null && value !== false) return value;
    } catch (error) {
      lastError = error;
    }
    await sleep(500);
  }
  throw new Error(`Timed out waiting for ${what}`, { cause: lastError });
}

export class AppPage {
  readonly #socket: WebSocket;
  #lastId = 0;

  private constructor(socket: WebSocket) {
    this.#socket = socket;
  }

  static async open(): Promise<AppPage> {
    adb("shell", "am", "start", "-n", `${APP_ID}/.MainActivity`);
    return waitFor("the app page", 60_000, async () => {
      const id = processId(APP_ID);
      if (!id) return null;
      adb("forward", `tcp:${DEVTOOLS_PORT}`, `localabstract:webview_devtools_remote_${id}`);
      const response = await fetch(`http://127.0.0.1:${DEVTOOLS_PORT}/json`);
      const pages = (await response.json()) as { webSocketDebuggerUrl: string }[];
      const url = pages[0]?.webSocketDebuggerUrl;
      if (!url) return null;
      const socket = new WebSocket(url);
      await new Promise((resolve, reject) => {
        socket.addEventListener("open", resolve, { once: true });
        socket.addEventListener("error", reject, { once: true });
      });
      const page = new AppPage(socket);
      if (await page.evaluate("!document.getElementById('run').hidden")) return page;
      page.close();
      return null;
    });
  }

  close(): void {
    this.#socket.close();
  }

  async click(id: string): Promise<void> {
    await waitFor(`the button ${id}`, 10_000, () =>
      this.evaluate<boolean>(
        `(() => { const b = document.getElementById('${id}'); if (b.hidden || b.disabled) return false; b.click(); return true; })()`,
      ),
    );
  }

  async text(id: string): Promise<string> {
    return this.evaluate<string>(`document.getElementById('${id}').innerText`);
  }

  async isShown(id: string): Promise<boolean> {
    return this.evaluate<boolean>(`!document.getElementById('${id}').hidden`);
  }

  async evaluate<Value>(expression: string): Promise<Value> {
    const id = ++this.#lastId;
    const answer = new Promise<Value>((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("The app didn't answer")), ANSWER_TIMEOUT_MS);
      const listen = (event: MessageEvent) => {
        const data = JSON.parse(String(event.data)) as {
          id?: number;
          result?: { result: { value: Value } };
        };
        if (data.id !== id) return;
        clearTimeout(timer);
        this.#socket.removeEventListener("message", listen);
        if (data.result) resolve(data.result.result.value);
        else reject(new Error(String(event.data)));
      };
      this.#socket.addEventListener("message", listen);
    });
    this.#socket.send(
      JSON.stringify({ id, method: "Runtime.evaluate", params: { expression, returnByValue: true } }),
    );
    return answer;
  }
}

type Method = "GET" | "POST" | "PUT" | "DELETE";

const TIMEOUT_MS = 20_000;
const NO_CONTENT = 204;

export async function request(method: Method, path: string, body?: unknown): Promise<unknown> {
  const response = await send(method, path, body);
  if (response.status === NO_CONTENT) return null;
  const answer: unknown = await response.json().catch(() => null);
  if (response.ok) return answer;
  throw errorCode(answer);
}

export const get = (path: string) => request("GET", path);

export async function live(path: string): Promise<unknown> {
  return { value: await get(path), isLive: true };
}

export function query(values: Readonly<Record<string, unknown>>): string {
  const entries = Object.entries(values).map(([name, value]) => [name, String(value)] as const);
  return `?${new URLSearchParams(Object.fromEntries(entries))}`;
}

async function send(method: Method, path: string, body: unknown): Promise<Response> {
  try {
    return await fetch(new URL(`v1/${path}`, document.baseURI), {
      method,
      signal: AbortSignal.timeout(TIMEOUT_MS),
      ...(body === undefined
        ? {}
        : { body: JSON.stringify(body), headers: { "content-type": "application/json" } }),
    });
  } catch {
    throw "unreachable";
  }
}

function errorCode(answer: unknown): string {
  const code = (answer as { code?: unknown } | null)?.code;
  return typeof code === "string" ? code : "unavailable";
}

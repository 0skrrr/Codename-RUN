import { t } from "./i18n.ts";

const API_ROOT = new URL("../v1/", document.baseURI);
const NO_CONTENT = 204;

export interface Problem {
  key: string;
  code: string;
  otherKey?: string;
}

export class ApiFailure extends Error {
  readonly code: string;
  readonly problems: readonly Problem[];

  constructor(code: string, problems: readonly Problem[] = []) {
    super(code);
    this.code = code;
    this.problems = problems;
  }
}

let signedOutListener: () => void = () => {};

export function onSignedOut(listener: () => void): void {
  signedOutListener = listener;
}

export async function call<Result = void>(method: string, path: string, input?: unknown): Promise<Result> {
  const request: RequestInit = { method, credentials: "same-origin" };
  if (input !== undefined) {
    request.body = JSON.stringify(input);
    request.headers = { "Content-Type": "application/json" };
  }
  const response = await fetch(new URL(path, API_ROOT), request).catch(() => {
    throw new ApiFailure("offline");
  });
  if (response.status === NO_CONTENT) return undefined as Result;
  const answer: unknown = await response.json().catch(() => ({}));
  if (response.ok) return answer as Result;
  const failure = answer as { code?: string; problems?: Problem[] };
  if (failure.code === "signedOut") signedOutListener();
  throw new ApiFailure(failure.code ?? "unavailable", failure.problems);
}

export function failureText(error: unknown): string {
  const code = error instanceof ApiFailure ? error.code : "unknown";
  const key = `admin.failure.${code}`;
  const text = t(key);
  return text === key ? t("admin.failure.unknown") : text;
}

import type { ServerState, UpdateState } from "./updateState.ts";

export interface Compatibility {
  readonly status: "supported" | "updateRequired";
  readonly minimumVersion: string;
  readonly serverVersion: string;
}

export interface AvailableUpdate {
  readonly version: string;
}

export interface StatusMessage {
  readonly key: string;
  readonly values?: Readonly<Record<string, string>>;
}

const KNOWN_ERRORS: readonly unknown[] = ["notConfigured", "unreachable", "installFailed"];
const FALLBACK_ERROR = "unreachable";

export function serverMessage(state: ServerState): StatusMessage {
  if (state.step === "checking") return { key: "client.server.checking" };
  if (state.step === "failed") return errorMessage("server", state.error);
  const { status, minimumVersion, serverVersion } = state.compatibility;
  return status === "supported"
    ? { key: "client.server.supported", values: { version: serverVersion } }
    : { key: "client.server.updateRequired", values: { version: minimumVersion } };
}

export function updateMessage(state: UpdateState, language: string): StatusMessage {
  switch (state.step) {
    case "checking":
      return { key: "client.update.checking" };
    case "current":
      return { key: "client.update.none" };
    case "available":
      return { key: "client.update.available", values: { version: state.update.version } };
    case "downloading":
      return downloadMessage(state.percent, language);
    case "confirming":
      return { key: "client.update.confirm" };
    case "installFailed":
      return state.error === "unreachable"
        ? { key: "client.update.downloadFailed" }
        : { key: "client.update.installFailed" };
    case "failed":
      return errorMessage("update", state.error);
  }
}

function downloadMessage(percent: number | null, language: string): StatusMessage {
  if (percent === null) return { key: "client.update.installing" };
  const share = new Intl.NumberFormat(language, { style: "percent" }).format(percent / 100);
  return { key: "client.update.downloading", values: { percent: share } };
}

function errorMessage(area: "server" | "update", error: unknown): StatusMessage {
  const name = KNOWN_ERRORS.includes(error) ? String(error) : FALLBACK_ERROR;
  return { key: `client.${area}.${name}` };
}

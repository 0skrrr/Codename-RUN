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

export function serverMessage(compatibility: Compatibility): StatusMessage {
  return compatibility.status === "supported"
    ? { key: "client.server.supported", values: { version: compatibility.serverVersion } }
    : { key: "client.server.updateRequired", values: { version: compatibility.minimumVersion } };
}

export function updateMessage(update: AvailableUpdate | null): StatusMessage {
  return update
    ? { key: "client.update.available", values: { version: update.version } }
    : { key: "client.update.none" };
}

export function errorMessage(area: "server" | "update", error: unknown): StatusMessage {
  const name = KNOWN_ERRORS.includes(error) ? String(error) : FALLBACK_ERROR;
  return { key: `client.${area}.${name}` };
}

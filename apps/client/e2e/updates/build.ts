import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const OLD_VERSION = "0.1.0";
export const NEW_VERSION = "0.2.0";
export const WORK_DIRECTORY = realpathSync(mkdtempSync(join(tmpdir(), "codename-run-update-")));

const CLIENT_DIRECTORY = fileURLToPath(new URL("../../", import.meta.url));
const PAGE_SEEN_FROM_TAURI = "../e2e/updates/page";
const KEY_FILE = join(WORK_DIRECTORY, "updater.key");
const KEY_PASSWORD = "throwaway";

export function createUpdaterKey(): void {
  tauri("signer", "generate", "--ci", "--password", KEY_PASSWORD, "--write-keys", KEY_FILE);
}

export function buildVersion(version: string, endpoint: string, ...args: string[]): void {
  const config = {
    version,
    build: { beforeBuildCommand: "", frontendDist: PAGE_SEEN_FROM_TAURI },
    app: { withGlobalTauri: true, security: { csp: null } },
    bundle: { createUpdaterArtifacts: true },
    plugins: {
      updater: {
        pubkey: readFileSync(`${KEY_FILE}.pub`, "utf8"),
        endpoints: [endpoint],
        dangerousInsecureTransportProtocol: true,
      },
    },
  };
  tauri(...args, "--ci", "--debug", "--config", JSON.stringify(config));
}

function tauri(...args: string[]): void {
  execFileSync(process.execPath, [tauriProgram(), ...args], {
    cwd: CLIENT_DIRECTORY,
    stdio: "inherit",
    env: {
      ...process.env,
      TAURI_SIGNING_PRIVATE_KEY: KEY_FILE,
      TAURI_SIGNING_PRIVATE_KEY_PASSWORD: KEY_PASSWORD,
    },
  });
}

function tauriProgram(): string {
  return join(CLIENT_DIRECTORY, "node_modules/@tauri-apps/cli/tauri.js");
}

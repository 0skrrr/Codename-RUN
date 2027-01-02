import { execFileSync, spawn } from "node:child_process";
import { chmodSync, cpSync, globSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { DESKTOP_UPDATES } from "../../../../packages/release/src/updateManifest.ts";
import { buildVersion, createUpdaterKey, NEW_VERSION, OLD_VERSION, WORK_DIRECTORY } from "./build.ts";
import { PORT, UpdateServer } from "./server.ts";
import { waitUntil } from "./wait.ts";

const SERVER_URL = `http://127.0.0.1:${PORT}`;
const ENDPOINT = `${SERVER_URL}/{{current_version}}/latest.json`;
const BUNDLES = fileURLToPath(new URL("../../../../target/debug/bundle/", import.meta.url));
const UPDATE_TIMEOUT_MS = 180_000;

interface DesktopPlatform {
  readonly bundle: string;
  readonly update: string;
  readonly installOldVersion: () => string;
}

const platforms: Partial<Record<NodeJS.Platform, DesktopPlatform>> = {
  darwin: {
    bundle: "app",
    update: "macos/*.app.tar.gz",
    installOldVersion: () => {
      const app = join(WORK_DIRECTORY, "Codename RUN.app");
      cpSync(onlyFile("macos/*.app"), app, { recursive: true, verbatimSymlinks: true });
      return join(app, "Contents/MacOS/codename-run-client");
    },
  },
  linux: {
    bundle: "appimage",
    update: "appimage/*.AppImage",
    installOldVersion: () => {
      const app = join(WORK_DIRECTORY, "codename-run.AppImage");
      cpSync(onlyFile("appimage/*.AppImage"), app);
      chmodSync(app, 0o755);
      return app;
    },
  },
  win32: {
    bundle: "nsis",
    update: "nsis/*-setup.exe",
    installOldVersion: () => {
      execFileSync(onlyFile("nsis/*-setup.exe"), ["/S"]);
      return join(process.env.LOCALAPPDATA ?? "", "Codename RUN", "codename-run-client.exe");
    },
  },
};

const platform = platforms[process.platform];
if (!platform) throw new Error(`There is no update test for ${process.platform}`);

createUpdaterKey();
buildVersion(OLD_VERSION, ENDPOINT, "build", "--debug", "--bundles", platform.bundle);
const program = platform.installOldVersion();
removeBundles();
buildVersion(NEW_VERSION, ENDPOINT, "build", "--debug", "--bundles", platform.bundle);
const updateFile = onlyFile(platform.update);

const signature = readFileSync(`${updateFile}.sig`, "utf8");
const update = { url: `${SERVER_URL}/update`, signature };
const server = new UpdateServer(
  {
    version: NEW_VERSION,
    platforms: Object.fromEntries(Object.keys(DESKTOP_UPDATES).map((name) => [name, update])),
  },
  updateFile,
);
const app = spawn(program, { stdio: "inherit" });
try {
  await waitUntil("the old version to ask for updates", UPDATE_TIMEOUT_MS, () =>
    server.hasRequest(`/${OLD_VERSION}/latest.json`),
  );
  await waitUntil("the app to come back as the new version", UPDATE_TIMEOUT_MS, () =>
    server.hasRequest(`/${NEW_VERSION}/latest.json`),
  );
  console.log(`Updated from ${OLD_VERSION} to ${NEW_VERSION} and restarted`);
} finally {
  app.kill();
  server.close();
}
process.exit();

function onlyFile(pattern: string): string {
  const files = globSync(pattern, { cwd: BUNDLES });
  const [file] = files;
  if (!file || files.length > 1) throw new Error(`Expected one ${pattern}, found ${files.length}`);
  return join(BUNDLES, file);
}

function removeBundles(): void {
  rmSync(BUNDLES, { recursive: true });
}

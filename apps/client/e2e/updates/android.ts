import { execFileSync } from "node:child_process";
import { globSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { buildVersion, createUpdaterKey, NEW_VERSION, OLD_VERSION, WORK_DIRECTORY } from "./build.ts";
import { PORT, UpdateServer } from "./server.ts";
import { waitUntil } from "./wait.ts";

const APP_ID = "cz.codenamerun.client";
const ENDPOINT = `http://10.0.2.2:${PORT}/release/latest.json`;
const OUTPUTS = fileURLToPath(
  new URL("../../src-tauri/gen/android/app/build/outputs/apk/", import.meta.url),
);
const WINDOW_DUMP = "/sdcard/window.xml";
const STEP_TIMEOUT_MS = 120_000;
const KEYSTORE = join(WORK_DIRECTORY, "android.keystore");
const KEYSTORE_PASSWORD = "throwaway";

createUpdaterKey();
createKeystore();
const oldApk = buildApk(OLD_VERSION);
const newApk = buildApk(NEW_VERSION);
execFileSync("bash", [fileURLToPath(new URL("start-emulator.sh", import.meta.url))], {
  stdio: "inherit",
});

const server = new UpdateServer({ version: NEW_VERSION }, newApk);
try {
  adb("install", oldApk);
  adb("shell", "appops", "set", APP_ID, "REQUEST_INSTALL_PACKAGES", "allow");
  adb("shell", "am", "start", "-n", `${APP_ID}/.MainActivity`);
  await waitUntil("the download", STEP_TIMEOUT_MS, () =>
    server.hasRequest("/release/codename-run-android.apk"),
  );
  await waitUntil("the update window", STEP_TIMEOUT_MS, () => tap("Update"));
  await waitUntil("the new version", STEP_TIMEOUT_MS, () =>
    adb("shell", "dumpsys", "package", APP_ID).includes(`versionName=${NEW_VERSION}`),
  );
  server.forgetRequests();
  await waitUntil("the button that opens the app", STEP_TIMEOUT_MS, () => tap("Open"));
  await waitUntil("the new version to start", STEP_TIMEOUT_MS, () =>
    server.hasRequest("/release/latest.json"),
  );
  console.log(`Updated from ${OLD_VERSION} to ${NEW_VERSION} and opened`);
} catch (error) {
  console.log(readWindow());
  console.log(appLog());
  throw error;
} finally {
  server.close();
}

function createKeystore(): void {
  execFileSync("keytool", [
    ...["-genkeypair", "-keystore", KEYSTORE, "-storepass", KEYSTORE_PASSWORD],
    ...["-alias", "test", "-keyalg", "RSA", "-dname", "CN=Update test"],
  ]);
}

function buildApk(version: string): string {
  buildVersion(version, ENDPOINT, "android", "build", "--apk", "--target", "x86_64");
  const [built] = globSync("**/*-release-unsigned.apk", { cwd: OUTPUTS });
  if (!built) throw new Error("The build made no APK");
  const apk = join(WORK_DIRECTORY, `${version}.apk`);
  execFileSync(buildTool("zipalign"), ["-P", "16", "-f", "4", join(OUTPUTS, built), apk]);
  execFileSync(buildTool("apksigner"), [
    ...["sign", "--ks", KEYSTORE, "--ks-pass", `pass:${KEYSTORE_PASSWORD}`],
    ...["--v4-signing-enabled", "false", apk],
  ]);
  return apk;
}

function buildTool(name: string): string {
  const directory = join(process.env.ANDROID_HOME ?? "", "build-tools");
  const newest = globSync(`*/${name}`, { cwd: directory })
    .toSorted((a, b) => a.localeCompare(b, "en", { numeric: true }))
    .at(-1);
  if (!newest) throw new Error(`Missing Android build tool ${name}`);
  return join(directory, newest);
}

function tap(label: string): boolean {
  const button = new RegExp(`text="${label}"[^>]*bounds="\\[(\\d+),(\\d+)\\]\\[(\\d+),(\\d+)\\]"`, "i");
  const bounds = button.exec(readWindow())?.slice(1).map(Number);
  if (!bounds) return false;
  const [left = 0, top = 0, right = 0, bottom = 0] = bounds;
  adb("shell", "input", "tap", String((left + right) / 2), String((top + bottom) / 2));
  return true;
}

function readWindow(): string {
  try {
    adb("shell", "uiautomator", "dump", WINDOW_DUMP);
    return adb("shell", "cat", WINDOW_DUMP);
  } catch {
    return "";
  }
}

function appLog(): string {
  const user = /\buid=(\d+)/.exec(adb("shell", "dumpsys", "package", APP_ID))?.[1];
  return adb("logcat", "-d", ...(user ? [`--uid=${user}`] : ["-t", "500"]));
}

function adb(...args: string[]): string {
  return execFileSync("adb", args, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
}

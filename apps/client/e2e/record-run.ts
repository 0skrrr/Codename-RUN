import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { adb, APP_ID, AppPage, killProcess, processId, screenshot, waitFor } from "./android.ts";

const RECORDER = `${APP_ID}:recorder`;
const PERMISSIONS = [
  "ACCESS_FINE_LOCATION",
  "ACCESS_COARSE_LOCATION",
  "POST_NOTIFICATIONS",
  "ACTIVITY_RECOGNITION",
];
const RUNS_DIRECTORY = "no_backup/runs";
const RESULTS = new URL("results/", import.meta.url);
const SPEED_METERS_PER_SECOND = 3;
const METERS_PER_LATITUDE_DEGREE = 111_195;
const SCREEN_ON_SECONDS = 30;
const SCREEN_OFF_SECONDS = 120;
const LOWEST_SHARE_OF_SCREEN_ON_RATE = 0.9;
const MOVE_TIMEOUT_MS = 5000;
const FIRST_POSITIONS = 5;
const LONGEST_ALLOWED_GAP_MS = 5000;

interface Entry {
  readonly type: string;
  readonly atMs?: number;
  readonly recordedAtMs?: number;
  readonly latitude?: number;
  readonly longitude?: number;
  readonly accuracyMeters?: number;
}

const apk = process.argv[2];
if (!apk) throw new Error("Usage: node e2e/record-run.ts <apk>");
mkdirSync(RESULTS, { recursive: true });

adb("install", "-r", apk);
for (const permission of PERMISSIONS) {
  adb("shell", "pm", "grant", APP_ID, `android.permission.${permission}`);
}
adb("shell", "cmd", "location", "set-location-enabled", "true");

let missedMoves = 0;
const walkStart = Date.now();
const walking = setInterval(moveOn, 1000);
try {
  await recordWithTheScreenOff();
  await surviveACrashOfTheApp();
  await surviveACrashOfTheRecorder();
  await finishTheRun();
  report("Everything passed");
} finally {
  clearInterval(walking);
  report(`Moves the emulator missed: ${missedMoves}`);
  collect("the last screenshot", () => save("at-the-end"));
  collect("the log", () => writeFileSync(new URL("logcat.txt", RESULTS), adb("logcat", "-d")));
}
process.exit();

async function recordWithTheScreenOff(): Promise<void> {
  const page = await AppPage.open();
  save("ready");
  await page.click("run-record");
  await waitFor("a first distance", 60_000, async () => (await distanceKm(page)) > 0.01).finally(
    async () => {
      report(`Screen: ${(await page.text("run")).replaceAll("\n", " ")}`);
      report(`First positions: ${firstPositions()}`);
    },
  );
  save("recording");
  const screenOnRate = (await recordFor(SCREEN_ON_SECONDS)).length / SCREEN_ON_SECONDS;
  report(`Screen on: ${screenOnRate.toFixed(2)} points per second`);

  adb("shell", "dumpsys", "battery", "unplug");
  adb("shell", "input", "keyevent", "KEYCODE_SLEEP");
  await waitFor("the screen to go off", 10_000, () =>
    /mWakefulness=(Asleep|Dozing)/.test(adb("shell", "dumpsys", "power")),
  );
  report(`Deep sleep: ${adb("shell", "dumpsys", "deviceidle", "force-idle", "deep")}`);
  const recorded = await recordFor(SCREEN_OFF_SECONDS);
  const longestGap = Math.max(
    ...recorded.slice(1).map((time, index) => time - (recorded[index] ?? time)),
  );
  report(`Screen off for ${SCREEN_OFF_SECONDS} s: ${recorded.length} points, longest gap ${longestGap} ms`);
  wake();
  const screenOffRate = recorded.length / SCREEN_OFF_SECONDS;
  assert.ok(screenOffRate >= screenOnRate * LOWEST_SHARE_OF_SCREEN_ON_RATE, "Points are missing");
  assert.ok(longestGap <= LONGEST_ALLOWED_GAP_MS, "The gap is too long");

  const expectedKm = (SCREEN_OFF_SECONDS * SPEED_METERS_PER_SECOND) / 1000;
  await waitFor("the distance to catch up", 10_000, async () => (await distanceKm(page)) > expectedKm);
  report(`After the screen came back: ${(await page.text("run-stats")).replaceAll("\n", " ")}`);
  save("after-screen-off");
  page.close();
}

async function recordFor(seconds: number): Promise<number[]> {
  const before = points().length;
  await sleep(seconds * 1000);
  return points().slice(before);
}

async function surviveACrashOfTheApp(): Promise<void> {
  const recorder = processId(RECORDER);
  assert.ok(recorder, "The recorder has no process of its own");
  killProcess(APP_ID);
  await sleep(3000);
  assert.equal(processId(RECORDER), recorder, "The recorder went down with the app");
  const page = await AppPage.open();
  assert.ok(await page.isShown("run-pause"), "The reopened app doesn't show the recording");
  report("App crash: the recording went on");
  page.close();
}

async function surviveACrashOfTheRecorder(): Promise<void> {
  const page = await AppPage.open();
  killProcess(RECORDER);
  await sleep(10_000);
  const isRecording = await page.isShown("run-pause");
  report(`Recorder crash with the app open: ${isRecording ? "restarted by Android" : "waits for the player"}`);
  if (!isRecording) await page.click("run-record");
  await waitFor("the recording to go on", 15_000, () => page.isShown("run-pause"));

  adb("shell", "input", "keyevent", "KEYCODE_HOME");
  adb("shell", "input", "keyevent", "KEYCODE_SLEEP");
  await sleep(10_000);
  killProcess(RECORDER);
  await sleep(20_000);
  const before = points().length;
  await sleep(5000);
  const isBack = points().length > before;
  report(`Recorder crash with the screen off: ${isBack ? "restarted by Android" : "waits for the player"}`);
  wake();
  page.close();
  const reopened = await AppPage.open();
  if (!(await reopened.isShown("run-pause"))) await reopened.click("run-record");
  await waitFor("the recording to go on", 15_000, () => reopened.isShown("run-pause"));
  reopened.close();
}

async function finishTheRun(): Promise<void> {
  const page = await AppPage.open();
  await sleep(5000);
  await page.click("run-pause");
  await waitFor("the pause", 10_000, () => page.isShown("run-finish"));
  save("paused");
  const pausedPoints = points().length;
  await sleep(3000);
  assert.equal(points().length, pausedPoints, "Points were recorded in the pause");
  await page.click("run-finish");
  const list = await waitFor("the run in the list", 15_000, async () => {
    const text = await page.text("past-runs-list");
    return text.includes("km") && text;
  });
  report(`Past run: ${list.replaceAll("\n", " ")}`);
  assert.equal(entries().at(-1)?.type, "finished");
  await waitFor("the upload", 30_000, async () => {
    const isMarked = adb("shell", "run-as", APP_ID, "ls", `${RUNS_DIRECTORY}/uploads`).includes(".uploaded");
    return isMarked && (await page.text("uploads-waiting")) === "";
  });
  report("Uploaded to the server");
  await waitFor("the recorder to stop", 15_000, () => !isServiceRunning());
  save("finished");
  page.close();
}

function moveOn(): void {
  const meters = ((Date.now() - walkStart) / 1000) * SPEED_METERS_PER_SECOND;
  const latitude = 49.2265 + meters / METERS_PER_LATITUDE_DEGREE;
  const command = ["emu", "geo", "fix", "17.6707", latitude.toFixed(7), "230"];
  execFile("adb", command, { timeout: MOVE_TIMEOUT_MS }, (error) => {
    if (error) missedMoves += 1;
  });
}

function collect(what: string, write: () => void): void {
  try {
    write();
  } catch (error) {
    report(`Could not save ${what}: ${String(error)}`);
  }
}

function wake(): void {
  adb("shell", "dumpsys", "deviceidle", "unforce");
  adb("shell", "input", "keyevent", "KEYCODE_WAKEUP");
  adb("shell", "wm", "dismiss-keyguard");
}

function entries(): Entry[] {
  return adb("shell", "run-as", APP_ID, "sh", "-c", `'cat ${RUNS_DIRECTORY}/*.jsonl'`)
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => JSON.parse(line) as Entry);
}

function points(): number[] {
  return entries().flatMap(({ recordedAtMs }) => (recordedAtMs === undefined ? [] : [recordedAtMs]));
}

function firstPositions(): string {
  const positions = entries().filter(({ type }) => type === "point");
  const first = positions
    .slice(0, FIRST_POSITIONS)
    .map(({ latitude, longitude, accuracyMeters }) => `${latitude},${longitude} ±${accuracyMeters} m`);
  return `${first.join(" | ")} (${positions.length} in total)`;
}

function isServiceRunning(): boolean {
  return adb("shell", "dumpsys", "activity", "services", APP_ID).includes("RunRecorderService");
}

async function distanceKm(page: AppPage): Promise<number> {
  const distance = await page.evaluate<string>(
    "document.querySelector('#run-stats dd')?.textContent ?? ''",
  );
  return Number.parseFloat(distance.replace(",", ".")) || 0;
}

function save(name: string): void {
  writeFileSync(new URL(`${name}.png`, RESULTS), screenshot());
}

function report(line: string): void {
  console.log(line);
}

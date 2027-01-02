import { requiredElement } from "../../shared/elements.ts";
import { language, t } from "../../shared/i18n.ts";
import { finishRun, openBatterySettings, pauseRun, recordRun, runStatus } from "./commands.ts";
import { formatDistance, formatDuration, formatPace } from "./format.ts";
import { showPastRuns } from "./pastRunsList.ts";
import { runErrorKey, runView } from "./runView.ts";
import { keepUploading, uploadWaitingRuns } from "./uploads.ts";
import type { RunPhase, RunStats, RunStatus } from "./types.ts";

const REFRESH_INTERVAL_MS = 1000;

const phase = requiredElement("run-phase");
const stats = requiredElement("run-stats");
const message = requiredElement("run-message");
const recordButton = requiredElement<HTMLButtonElement>("run-record");
const pauseButton = requiredElement<HTMLButtonElement>("run-pause");
const finishButton = requiredElement<HTMLButtonElement>("run-finish");
const batteryHelp = requiredElement("run-battery");
const buttons = [recordButton, pauseButton, finishButton];

let shownPhase: RunPhase = "idle";
let isActing = false;
let isRefreshing = false;

export function isRunActive(): boolean {
  return shownPhase === "recording" || shownPhase === "paused";
}

export async function startRunScreen(): Promise<void> {
  const status = await firstStatus();
  if (status.phase === "unsupported") return;

  pauseButton.textContent = t("runs.action.pause");
  finishButton.textContent = t("runs.action.finish");
  requiredElement("run-battery-title").textContent = t("runs.battery.title");
  requiredElement("run-battery-text").textContent = t("runs.battery.text");
  const batteryButton = requiredElement("run-battery-open");
  batteryButton.textContent = t("runs.battery.open");

  recordButton.addEventListener("click", () => void act(() => recordRun(notificationTexts())));
  pauseButton.addEventListener("click", () => void act(pauseRun));
  finishButton.addEventListener("click", () => void finish());
  batteryButton.addEventListener("click", () => void openBatterySettings().catch(showError));
  document.addEventListener("visibilitychange", () => void refresh());
  setInterval(() => void refresh(), REFRESH_INTERVAL_MS);

  show(status);
  requiredElement("run").hidden = false;
  await showPastRuns(showError);
  keepUploading();
}

async function firstStatus(): Promise<RunStatus> {
  try {
    return await runStatus();
  } catch (error) {
    showError(error);
    return { phase: "idle", hasPosition: false, stats: null };
  }
}

async function refresh(): Promise<void> {
  if (isActing || isRefreshing || document.hidden) return;
  isRefreshing = true;
  try {
    const status = await runStatus();
    if (!isActing) show(status);
  } catch (error) {
    showError(error);
  } finally {
    isRefreshing = false;
  }
}

async function act(action: () => Promise<RunStatus>): Promise<void> {
  if (isActing) return;
  isActing = true;
  message.textContent = "";
  setDisabled(true);
  try {
    show(await action());
  } catch (error) {
    showError(error);
  } finally {
    setDisabled(false);
    isActing = false;
  }
}

async function finish(): Promise<void> {
  await act(finishRun);
  await showPastRuns(showError);
  void uploadWaitingRuns();
}

function show(status: RunStatus): void {
  shownPhase = status.phase;
  const view = runView(status);
  setText(phase, t(view.phaseKey));
  setText(recordButton, t(view.recordKey));
  recordButton.hidden = !view.canRecord;
  pauseButton.hidden = !view.canPause;
  finishButton.hidden = !view.canFinish;
  batteryHelp.hidden = !view.showsBatteryHelp;
  stats.replaceChildren(...(status.stats ? statElements(status.stats) : []));
}

function statElements(values: RunStats): HTMLElement[] {
  const entries: readonly (readonly [string, string])[] = [
    ["runs.stat.distance", formatDistance(values.distanceMeters, language)],
    ["runs.stat.time", formatDuration(values.durationMs)],
    ["runs.stat.currentPace", formatPace(values.currentPaceSecondsPerKm)],
    ["runs.stat.averagePace", formatPace(values.averagePaceSecondsPerKm)],
  ];
  return entries.map(([key, value]) => {
    const label = document.createElement("dt");
    label.textContent = t(key);
    const content = document.createElement("dd");
    content.textContent = value;
    const group = document.createElement("div");
    group.append(label, content);
    return group;
  });
}

function notificationTexts() {
  return {
    channelName: t("runs.notification.channel"),
    recording: t("runs.notification.recording"),
    paused: t("runs.notification.paused"),
    pauseAction: t("runs.action.pause"),
    resumeAction: t("runs.action.resume"),
  };
}

function showError(error: unknown): void {
  setText(message, t(runErrorKey(error)));
}

function setDisabled(isDisabled: boolean): void {
  for (const button of buttons) button.disabled = isDisabled;
}

function setText(element: HTMLElement, text: string): void {
  if (element.textContent !== text) element.textContent = text;
}

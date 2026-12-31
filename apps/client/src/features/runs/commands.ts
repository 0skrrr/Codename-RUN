import { invoke } from "@tauri-apps/api/core";
import type { NotificationTexts, PastRun, RunStatus, UploadSummary } from "./types.ts";

export const runStatus = () => invoke<RunStatus>("run_status");
export const recordRun = (texts: NotificationTexts) => invoke<RunStatus>("record_run", { texts });
export const pauseRun = () => invoke<RunStatus>("pause_run");
export const finishRun = () => invoke<RunStatus>("finish_run");
export const pastRuns = () => invoke<PastRun[]>("past_runs");
export const deleteRun = (id: string) => invoke<void>("delete_run", { id });
export const openBatterySettings = () => invoke<void>("open_battery_settings");
export const uploadRuns = () => invoke<UploadSummary | null>("upload_runs");

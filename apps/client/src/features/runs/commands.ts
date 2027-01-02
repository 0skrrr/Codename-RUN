import { call } from "../../shared/api/backend.ts";
import type { NotificationTexts, PastRun, RunPlan, RunStatus, Track, UploadSummary } from "./types.ts";

export const runStatus = () => call<RunStatus>("run_status");
export const recordRun = (plan: RunPlan, texts: NotificationTexts) =>
  call<RunStatus>("record_run", { plan, texts });
export const pauseRun = () => call<RunStatus>("pause_run");
export const finishRun = () => call<RunStatus>("finish_run");
export const pastRuns = () => call<PastRun[]>("past_runs");
export const deleteRun = (id: string) => call<void>("delete_run", { id });
export const openBatterySettings = () => call<void>("open_battery_settings");
export const uploadRuns = () => call<UploadSummary | null>("upload_runs");
export const liveTrack = () => call<Track>("live_track");
export const runTrack = (id: string) => call<Track>("run_track", { id });

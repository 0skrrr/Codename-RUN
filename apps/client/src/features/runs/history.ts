import type { RunResult, RunSummary } from "../../shared/api/types.ts";
import type { Activity, PastRun } from "./types.ts";

export type RunState = "waiting" | "refused" | RunResult["status"];

export interface HistoryRun {
  readonly id: string;
  readonly startedAtMs: number;
  readonly durationMs: number;
  readonly distanceMeters: number | null;
  readonly activity: Activity | null;
  readonly isOnPhone: boolean;
  readonly isOnServer: boolean;
  readonly state: RunState;
  readonly result: RunResult | null;
}

export function mergeRuns(
  phoneRuns: readonly PastRun[],
  serverRuns: readonly RunSummary[],
): HistoryRun[] {
  const byId = new Map(serverRuns.map((run) => [run.runId, run]));
  const fromPhone = phoneRuns.map((run) => phoneRun(run, byId.get(run.id)));
  const phoneIds = new Set(phoneRuns.map(({ id }) => id));
  const onlyOnServer = serverRuns.filter(({ runId }) => !phoneIds.has(runId)).map(serverRun);
  return [...fromPhone, ...onlyOnServer].sort((a, b) => b.startedAtMs - a.startedAtMs);
}

function phoneRun(run: PastRun, summary: RunSummary | undefined): HistoryRun {
  const result = summary?.result ?? null;
  const uploadState = run.upload === "uploaded" ? "processing" : run.upload;
  return {
    id: run.id,
    startedAtMs: run.startedAtMs,
    durationMs: run.stats.durationMs,
    distanceMeters: run.stats.distanceMeters,
    activity: run.plan.activity,
    isOnPhone: true,
    isOnServer: summary !== undefined,
    state: result?.status ?? uploadState,
    result,
  };
}

function serverRun({ runId, startedAtMs, finishedAtMs, result }: RunSummary): HistoryRun {
  return {
    id: runId,
    startedAtMs,
    durationMs: finishedAtMs - startedAtMs,
    distanceMeters: result?.distanceMeters ?? null,
    activity: null,
    isOnPhone: false,
    isOnServer: true,
    state: result?.status ?? "processing",
    result: result ?? null,
  };
}

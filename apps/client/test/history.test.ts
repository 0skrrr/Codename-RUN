import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { mergeRuns } from "../src/features/runs/history.ts";
import type { PastRun, UploadState } from "../src/features/runs/types.ts";
import type { RunResult, RunSummary } from "../src/shared/api/types.ts";

const COUNTED: RunResult = {
  status: "counted",
  reason: null,
  distanceMeters: 5000,
  countedDistanceMeters: 5000,
  claimedHexes: 12,
  loopHexes: 0,
  takenHexes: 0,
  strengthenedHexes: 0,
  weakenedHexes: 0,
  startedHexes: 0,
  visitedPoints: 0,
  tradeRouteId: null,
  strengthenedRouteHexes: 0,
};

function phoneRun(id: string, startedAtMs: number, upload: UploadState): PastRun {
  return {
    id,
    startedAtMs,
    stats: {
      distanceMeters: 5000,
      durationMs: 1500,
      averagePaceSecondsPerKm: null,
      currentPaceSecondsPerKm: null,
    },
    plan: { activity: "run", kind: "territory" },
    upload,
  };
}

function serverRun(runId: string, startedAtMs: number, result?: RunResult): RunSummary {
  const run = { runId, platform: "garmin", startedAtMs, finishedAtMs: startedAtMs + 1000 };
  return result ? { ...run, result } : run;
}

describe("run history", () => {
  it("shows a run that is on the phone and the server once, with its result", () => {
    const runs = mergeRuns([phoneRun("a", 1, "uploaded")], [serverRun("a", 1, COUNTED)]);

    assert.equal(runs.length, 1);
    assert.deepEqual([runs[0]?.state, runs[0]?.isOnPhone], ["counted", true]);
  });

  it("puts runs from a watch and waiting runs in one list, newest first", () => {
    const runs = mergeRuns(
      [phoneRun("old", 1, "refused"), phoneRun("new", 3, "waiting")],
      [serverRun("watch", 2)],
    );

    assert.deepEqual(
      runs.map(({ id, state }) => [id, state]),
      [
        ["new", "waiting"],
        ["watch", "processing"],
        ["old", "refused"],
      ],
    );
  });
});

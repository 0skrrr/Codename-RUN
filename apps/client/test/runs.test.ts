import assert from "node:assert/strict";
import { describe, it } from "node:test";
import cs from "../../../locales/cs.json" with { type: "json" };
import en from "../../../locales/en.json" with { type: "json" };
import { formatDistance, formatDuration, formatPace } from "../src/features/runs/format.ts";
import { runErrorKey, runView } from "../src/features/runs/runView.ts";
import type { RunPhase } from "../src/features/runs/types.ts";

const phases: readonly RunPhase[] = ["idle", "recording", "paused", "interrupted"];
const errors = [
  "notSupported",
  "locationDenied",
  "locationOff",
  "recorderFailed",
  "storageFailed",
];

describe("run values", () => {
  it("show time with hours only when needed", () => {
    assert.equal(formatDuration(0), "0:00");
    assert.equal(formatDuration(65_999), "1:05");
    assert.equal(formatDuration(3_725_000), "1:02:05");
  });

  it("show pace in minutes and seconds, and nothing while standing", () => {
    assert.equal(formatPace(299.6), "5:00");
    assert.equal(formatPace(null), "–");
    assert.equal(formatPace(9000), "–");
  });

  it("show distance the way the language writes numbers", () => {
    assert.equal(formatDistance(5012, "en"), "5.01 km");
    assert.match(formatDistance(5012, "cs"), /^5,01\skm$/);
  });
});

describe("run screen", () => {
  it("offers pause while recording and finish only when halted", () => {
    const recording = runView({ phase: "recording", hasPosition: true });
    assert.deepEqual(
      [recording.canRecord, recording.canPause, recording.canFinish],
      [false, true, false],
    );
    for (const phase of ["paused", "interrupted"] as const) {
      const halted = runView({ phase, hasPosition: false });
      assert.deepEqual([halted.canRecord, halted.canPause, halted.canFinish], [true, false, true]);
    }
  });

  it("has every text in every language", () => {
    const views = phases.flatMap((phase) =>
      [true, false].map((hasPosition) => runView({ phase, hasPosition })),
    );
    const keys = [
      ...views.flatMap(({ phaseKey, recordKey }) => [phaseKey, recordKey]),
      ...errors.map(runErrorKey),
      runErrorKey(new Error("boom")),
      "runs.upload.waiting",
      "runs.upload.refused",
    ];
    for (const messages of [en, cs]) {
      for (const key of keys) assert.ok(key in messages, key);
    }
  });
});

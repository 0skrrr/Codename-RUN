import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, it } from "node:test";
import { move, openLinkedWatch, openWatch, link, pointAfter, recordRun, TestServer, TOKEN } from "./support.ts";
import { TEST_APP_VERSION } from "./simulator/watch.ts";
import { readTrackHeader } from "./track.ts";

const FIXTURE = join(import.meta.dirname, "fixtures/uploaded-run.json");

const pointCounts = (server: TestServer) =>
  server.uploads().flatMap(({ path, content }) => (path.includes("/parts/") ? [readTrackHeader(content).pointCount] : []));
const finishedRun = (server: TestServer) => server.uploads().find(({ path }) => !path.includes("/parts/"))!.content;
const hasStoredParts = (storage: Map<string, unknown>) => [...storage.keys()].some((key) => key.startsWith("part."));

describe("recording a run", () => {
  it("sends the run in the form the server tests read", () => {
    const { watch, server } = openLinkedWatch();
    watch.hardware.randomByte = 0xab;
    watch.pressStart();
    move(watch, 3);
    watch.move(pointAfter(3, { quality: 2, altitude: null, cadence: 86 }));
    watch.pressStart();
    watch.hardware.passTime(60_000);
    watch.choose("Resume");
    watch.move(pointAfter(-5, { latitude: -33.9, longitude: -70.5, quality: 3, altitude: -12.5, speed: 70, cadence: null }));
    watch.pressStart();
    watch.choose("Finish");
    watch.answerAll(server.answer);

    const uploads = server.uploads().map(({ path, content }) => ({ path, content }));
    if (process.env["UPDATE_FIXTURES"]) writeFileSync(FIXTURE, `${JSON.stringify(uploads, null, 2)}\n`);
    assert.deepEqual(uploads, JSON.parse(readFileSync(FIXTURE, "utf8")));
  });

  it("splits a long run into parts and removes it from the watch afterwards", () => {
    const { watch, server } = openLinkedWatch();
    recordRun(watch, 600);
    watch.answerAll(server.answer);

    assert.deepEqual(pointCounts(server), [240, 240, 120]);
    assert.equal(finishedRun(server)["partCount"], 3);
    assert.ok(server.uploads().every(({ token, client }) => token === TOKEN && client === `garmin/${TEST_APP_VERSION}`));
    assert.equal(hasStoredParts(watch.hardware.storage), false);
    assert.deepEqual(watch.hardware.sessionEvents, ["start", "stop", "save"]);
  });

  it("keeps a run that the watch interrupted, except for the last seconds", () => {
    const { watch, server } = openLinkedWatch();
    watch.pressStart();
    move(watch, 100);
    watch.crash();
    watch.open();
    watch.answerAll(server.answer);

    assert.deepEqual(pointCounts(server), [90]);
  });

  it("finishes the run when the app is closed", () => {
    const { watch, server } = openLinkedWatch();
    watch.pressStart();
    move(watch, 10);
    watch.close();

    assert.equal(watch.hardware.isBackgroundEventRegistered, true);
    watch.runInBackground(server.answer);
    assert.deepEqual(pointCounts(server), [10]);
    assert.equal(watch.hardware.isBackgroundEventRegistered, false);
    assert.equal(watch.hardware.hasBackgroundExited, true);
  });

  it("throws a discarded run away", () => {
    const { watch } = openLinkedWatch();
    watch.pressStart();
    move(watch, 40);
    watch.pressStart();
    watch.choose("Discard");
    watch.confirm();

    assert.equal(hasStoredParts(watch.hardware.storage), false);
    assert.equal(watch.hardware.requests.length, 0);
    assert.ok(watch.texts().includes("Press START"));
  });

  it("starts a new part after a long gap or a jump", () => {
    const { watch, server } = openLinkedWatch();
    watch.pressStart();
    watch.move(pointAfter(0));
    watch.move(pointAfter(1), 300);
    watch.move(pointAfter(2, { latitude: 49.9 }));
    watch.pressStart();
    watch.choose("Finish");
    watch.answerAll(server.answer);

    assert.deepEqual(pointCounts(server), [1, 1, 1]);
  });

  it("saves fewer points when the storage fills up", () => {
    const { watch, server } = openLinkedWatch();
    recordRun(watch, 9000);
    watch.answerAll(server.answer);

    const points = pointCounts(server).reduce((sum, count) => sum + count, 0);
    assert.ok(points > 6000 && points < 8000, `${points} points`);
  });

  it("keeps what it has when the storage is full", () => {
    const { watch, server } = openLinkedWatch();
    watch.hardware.storageLimitBytes = 5000;
    watch.pressStart();
    move(watch, 800);
    assert.ok(watch.texts().includes("Watch full, map track stopped"));
    watch.pressStart();
    watch.choose("Finish");
    watch.answerAll(server.answer);

    assert.deepEqual(pointCounts(server), [240, 210]);
    assert.equal(finishedRun(server)["partCount"], 2);
  });
});

describe("sending a run", () => {
  it("waits without a phone and continues where it stopped", () => {
    const { watch, server } = openLinkedWatch();
    recordRun(watch, 600);
    watch.answerNext(server.answer);
    watch.answerNext(() => ({ status: -104 }));
    assert.ok(watch.texts().includes("Waiting to send: 1"));

    watch.hardware.passTime(30_000);
    watch.answerAll(server.answer);
    assert.deepEqual(server.paths(), [
      "PUT /v1/watch/runs/{id}/parts/0",
      "PUT /v1/watch/runs/{id}/parts/1",
      "PUT /v1/watch/runs/{id}/parts/2",
      "PUT /v1/watch/runs/{id}",
      "GET /v1/runs/{id}/result",
    ]);
  });

  it("sends every part again when the server lost one", () => {
    const { watch, server } = openLinkedWatch();
    recordRun(watch, 10);
    watch.answerNext(server.answer);
    server.failures = [{ status: 409 }];
    watch.answerAll(server.answer);

    assert.deepEqual(pointCounts(server), [10, 10]);
    assert.equal(hasStoredParts(watch.hardware.storage), false);
  });

  it("keeps runs recorded before linking", () => {
    const { watch, server } = openWatch();
    recordRun(watch, 10);
    assert.equal(server.uploads().length, 0);

    link(watch, server);
    assert.deepEqual(pointCounts(server), [10]);
  });

  it("keeps a refused run and still sends the next one", () => {
    const { watch, server } = openLinkedWatch();
    recordRun(watch, 10);
    server.failures = [{ status: 400 }];
    watch.answerAll(server.answer);
    watch.hardware.randomByte = 2;
    recordRun(watch, 20);
    watch.answerAll(server.answer);

    assert.deepEqual(pointCounts(server), [10, 20]);
    watch.openMenu();
    watch.choose("Delete refused runs");
    watch.confirm();
    assert.equal(hasStoredParts(watch.hardware.storage), false);
  });

  it("forgets a revoked link but not the run", () => {
    const { watch, server } = openLinkedWatch();
    recordRun(watch, 10);
    server.failures = [{ status: 401 }];
    watch.answerAll(server.answer);

    assert.ok(watch.texts().includes("Not linked yet"));
    assert.equal(hasStoredParts(watch.hardware.storage), true);
  });
});

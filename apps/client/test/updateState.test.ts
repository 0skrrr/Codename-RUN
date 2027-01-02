import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { nextCheckDelay } from "../src/features/updates/checkDelay.ts";
import {
  isUpdateRequired,
  UpdateChecker,
  type UpdateCommands,
  type UpdateState,
} from "../src/features/updates/updateState.ts";

const update = { version: "0.2.0" };
const supported = { status: "supported", minimumVersion: "0.1.0", serverVersion: "0.2.0" } as const;

function checkerWith(commands: Partial<UpdateCommands> = {}): UpdateChecker {
  return new UpdateChecker({
    checkServer: () => Promise.resolve(supported),
    findUpdate: () => Promise.resolve(update),
    installUpdate: () => Promise.resolve(),
    ...commands,
  });
}

describe("update checker", () => {
  it("shows the download and then asks for confirmation", async () => {
    const checker = checkerWith({
      installUpdate: (showPercent) => {
        showPercent(50);
        return Promise.resolve();
      },
    });
    const seen: UpdateState[] = [];
    await checker.check();
    checker.subscribe((status) => seen.push(status.update));
    await checker.install();

    assert.deepEqual(seen, [
      { step: "available", update },
      { step: "downloading", update, percent: null },
      { step: "downloading", update, percent: 50 },
      { step: "confirming", update },
    ]);
  });

  it("lets the player try again after a failed install", async () => {
    const checker = checkerWith({ installUpdate: () => Promise.reject("installFailed") });
    await checker.check();
    await checker.install();
    assert.equal(checker.status.update.step, "installFailed");

    await checker.check();
    assert.equal(checker.status.update.step, "available");
  });

  it("keeps a found update when a later check has no connection", async () => {
    let isOnline = true;
    const checker = checkerWith({
      findUpdate: () => (isOnline ? Promise.resolve(update) : Promise.reject("unreachable")),
    });
    await checker.check();
    isOnline = false;
    await checker.check();

    assert.equal(checker.status.update.step, "available");
  });

  it("keeps blocking an outdated app when the server goes away", async () => {
    let isOnline = true;
    const checker = checkerWith({
      checkServer: () =>
        isOnline
          ? Promise.resolve({ ...supported, status: "updateRequired" })
          : Promise.reject("unreachable"),
    });
    await checker.check();
    isOnline = false;
    await checker.check();

    assert.ok(isUpdateRequired(checker.status));
  });

  it("does not check or install twice at the same time", async () => {
    let checks = 0;
    let installs = 0;
    const checker = checkerWith({
      findUpdate: () => Promise.resolve((checks++, update)),
      installUpdate: () => Promise.resolve(void installs++),
    });
    await Promise.all([checker.check(), checker.check()]);
    await Promise.all([checker.install(), checker.install()]);

    assert.deepEqual([checks, installs], [1, 1]);
  });

  it("retries a lost connection but not a build without settings", async () => {
    const offline = checkerWith({ checkServer: () => Promise.reject("unreachable") });
    const unconfigured = checkerWith({ findUpdate: () => Promise.reject("notConfigured") });
    await Promise.all([offline.check(), unconfigured.check()]);

    assert.equal(offline.hasFailed, true);
    assert.equal(unconfigured.hasFailed, false);
  });
});

describe("time until the next check", () => {
  it("grows with every failure and is longest when everything works", () => {
    const delays = [1, 2, 3, 4, 5, 0].map(nextCheckDelay);

    assert.deepEqual(delays, delays.toSorted((a, b) => a - b));
    assert.equal(nextCheckDelay(100), nextCheckDelay(4));
  });
});

import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { move, openLinkedWatch, openWatch, PLAYER, recordRun, TestServer } from "./support.ts";

const COLORS = {
  background: "#171a33",
  surface: "#20244a",
  text: "#ffffff",
  mutedText: "#b8bce0",
  accent: "#ff9a5c",
  onAccent: "#171a33",
  success: "#5ee08a",
  warning: "#ffc857",
  danger: "#ff8a8a",
};
const SETTINGS = {
  formatVersion: 1,
  revision: 12,
  colors: COLORS,
  isWatchEnabled: true,
  isRecordingEnabled: true,
  isUploadingEnabled: true,
  isMaintenanceOn: false,
  maintenanceText: { en: "", cs: "" },
};

function openWith(settings: Record<string, unknown>) {
  const server = new TestServer();
  server.settings = { ...SETTINGS, ...settings };
  return openWatch(server);
}

const savedTheme = (watch: ReturnType<typeof openWatch>["watch"]) => watch.hardware.storage.get("theme");

describe("linking", () => {
  it("shows a code and then the player's name", () => {
    const { watch, server } = openWatch();
    watch.openMenu();
    watch.choose("Link watch");
    watch.answerNext(server.answer);
    assert.deepEqual(watch.texts(), ["Enter this code", "K7PM2QX", "in the app on your phone"]);

    watch.hardware.passTime(4000);
    watch.answerNext(() => ({ status: 202, content: {} }));
    watch.hardware.passTime(4000);
    watch.answerNext(server.answer);
    assert.deepEqual(watch.texts(), ["Linked", PLAYER]);
    watch.pressStart();
    assert.ok(watch.texts().includes(PLAYER));
  });

  it("offers a new code when the old one expired", () => {
    const { watch, server } = openWatch();
    watch.openMenu();
    watch.choose("Link watch");
    watch.answerNext(server.answer);
    watch.hardware.passTime(4000);
    watch.answerNext(() => ({ status: 410 }));
    assert.deepEqual(watch.texts(), ["The code expired", "START: try again"]);

    watch.pressStart();
    watch.answerNext(server.answer);
    assert.ok(watch.texts().includes("K7PM2QX"));
  });

  it("asks for an update when the server refuses this version", () => {
    const { watch } = openWatch();
    watch.openMenu();
    watch.choose("Link watch");
    watch.answerNext(() => ({ status: 426, content: { code: "updateRequired" } }));
    assert.deepEqual(watch.texts(), ["Update this app in the", "Connect IQ store"]);
  });

  it("stops asking when the screen is left", () => {
    const { watch, server } = openWatch();
    watch.openMenu();
    watch.choose("Link watch");
    watch.answerNext(server.answer);
    watch.goBack();
    watch.hardware.passTime(4000);
    assert.equal(watch.hardware.requests.length, 0);
  });

  it("can be undone on the watch", () => {
    const { watch } = openLinkedWatch();
    watch.openMenu();
    watch.choose("Unlink watch");
    watch.confirm();
    assert.ok(watch.texts().includes("Not linked yet"));
  });
});

describe("results", () => {
  function resultTexts(result: Record<string, unknown>): string[] {
    const { watch, server } = openLinkedWatch();
    server.result = { ...server.result, ...result };
    recordRun(watch, 10);
    watch.answerAll(server.answer);
    watch.openMenu();
    watch.choose("Latest result");
    return watch.texts();
  }

  it("counts claimed, encircled and taken hexes", () => {
    assert.deepEqual(resultTexts({}), [
      "Run counted",
      "17",
      "new hexes",
      "Taken from others: 2",
      "Strengthened: 3",
      "Rivals weakened: 4",
    ]);
  });

  it("explains runs that did not count", () => {
    assert.deepEqual(resultTexts({ status: "rejected", reason: "tooFast" }), ["Run not counted", "It was too fast"]);
    assert.deepEqual(resultTexts({ status: "rejected", reason: "somethingNew" }), [
      "Run not counted",
      "See the app for details",
    ]);
    assert.deepEqual(resultTexts({ status: "held" }), ["Being checked.", "The result comes later."]);
  });

  it("asks again while the server is still working", () => {
    const { watch, server } = openLinkedWatch();
    const counted = server.result;
    server.result = { ...counted, status: "processing" };
    recordRun(watch, 10);
    watch.answerAll(server.answer);
    server.result = counted;
    watch.hardware.passTime(30_000);
    watch.answerAll(server.answer);
    watch.openMenu();
    watch.choose("Latest result");
    assert.ok(watch.texts().includes("Run counted"));
  });
});

describe("live settings", () => {
  it("uses the server's colours, also after a restart without a connection", () => {
    const { watch } = openWith({});
    const theme = savedTheme(watch);
    assert.ok(theme);
    watch.close();
    watch.open();
    assert.equal(savedTheme(watch), theme);
  });

  it("ignores colours that cannot be read", () => {
    for (const text of ["#20244a", "white", "#xyzxyz", null]) {
      assert.equal(savedTheme(openWith({ colors: { ...COLORS, text } }).watch), undefined);
    }
  });

  it("ignores a newer format", () => {
    assert.equal(savedTheme(openWith({ formatVersion: 2 }).watch), undefined);
  });

  it("stops new runs when recording is off", () => {
    const { watch } = openWith({ isRecordingEnabled: false });
    watch.pressStart();
    assert.ok(watch.texts().includes("Recording is off right now"));
  });

  it("shows the maintenance text and still records", () => {
    const { watch } = openWith({ isMaintenanceOn: true, maintenanceText: { en: "Back at noon", cs: "" } });
    assert.ok(watch.texts().includes("Back at noon"));
    watch.pressStart();
    move(watch, 2);
    assert.equal(watch.texts()[0], "Recording");
  });

  it("keeps runs while sending is off", () => {
    const { watch, server } = openLinkedWatch();
    server.settings = { ...SETTINGS, isUploadingEnabled: false };
    watch.close();
    watch.open();
    watch.answerAll(server.answer);
    recordRun(watch, 10);
    watch.answerAll(server.answer);
    assert.equal(server.uploads().length, 0);
    assert.ok(watch.texts().includes("Waiting to send: 1"));
  });
});

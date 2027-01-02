import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, it, mock } from "node:test";
import { callWebsite, trackOf } from "../src/shared/api/website/commands.ts";

interface Sent {
  readonly method: string;
  readonly path: string;
}

const saved = new Map<string, string>();
let sent: Sent[] = [];

function answer(status: number, body: unknown): void {
  mock.method(globalThis, "fetch", async (url: URL, options: RequestInit) => {
    sent.push({ method: options.method ?? "", path: url.pathname + url.search });
    return new Response(status === 204 ? null : JSON.stringify(body), { status });
  });
}

describe("website requests", () => {
  beforeEach(() => {
    sent = [];
    saved.clear();
    Object.assign(globalThis, {
      document: { baseURI: "https://example.org/run/play/" },
      localStorage: {
        getItem: (key: string) => saved.get(key) ?? null,
        setItem: (key: string, value: string) => saved.set(key, value),
        removeItem: (key: string) => saved.delete(key),
      },
    });
  });
  afterEach(() => mock.restoreAll());

  it("remembers that somebody plays here, but never a token", async () => {
    answer(201, { playerId: "p" });
    await callWebsite("sign_in", { name: "a", password: "b" });

    assert.deepEqual(sent, [{ method: "POST", path: "/run/play/v1/sessions" }]);
    assert.equal(await callWebsite("has_player", {}), true);
    assert.deepEqual([...saved.values()], ["true"]);

    answer(204, null);
    await callWebsite("sign_out", {});
    assert.equal(await callWebsite("has_player", {}), false);
  });

  it("passes on the error code of the server", async () => {
    answer(401, { code: "wrongCredentials" });
    await assert.rejects(callWebsite("me", {}), (error) => error === "wrongCredentials");
    answer(502, "no json");
    await assert.rejects(callWebsite("me", {}), (error) => error === "unavailable");
  });

  it("keeps hostile ids inside their part of the address", async () => {
    answer(200, {});
    await callWebsite("hex_detail", { hex: "../admin?x" });
    assert.equal(sent[0]?.path, "/run/play/v1/hexes/..%2Fadmin%3Fx");
  });

  it("draws only segments with a line", () => {
    const point = { longitude: 1, latitude: 2 };
    assert.deepEqual(trackOf({ segments: [{ points: [point] }, { points: [point, point] }] }), [
      [
        [1, 2],
        [1, 2],
      ],
    ]);
  });
});

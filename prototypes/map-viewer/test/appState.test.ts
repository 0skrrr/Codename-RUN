import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { changedTheme, defaultState, parseState, serializeState } from "../src/app/appState.ts";
import { lookValues } from "../src/app/catalog.ts";

const WATER = "theme.light.map.ground.water";

describe("app view state", () => {
  it("keeps changes through saving and loading", () => {
    const state = { ...defaultState(), look: "paper", mode: "dark" as const, theme: { ...lookValues("paper"), [WATER]: "#123456" } };

    const loaded = parseState(serializeState(state));

    assert.deepEqual(loaded, state);
    assert.deepEqual(changedTheme(loaded), { [WATER]: "#123456" });
  });

  it("falls back to the defaults for broken or unknown values", () => {
    const broken = { mode: "pink", look: "gone", theme: { [WATER]: "url(x)", unknown: 1 }, town: { players: 1e9 } };

    assert.deepEqual(parseState(JSON.stringify(broken)), defaultState());
    assert.deepEqual(parseState("not json"), defaultState());
    assert.deepEqual(parseState(null), defaultState());
  });
});

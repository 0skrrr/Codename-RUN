import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { Draft } from "../src/features/settings/draft.ts";
import type { SettingsOverview } from "../src/features/settings/types.ts";

const NAME = "app.brand.name";
const TAGLINE = "app.brand.tagline";
const TEXT = "en:client.title";

const overview: SettingsOverview = {
  revision: 3,
  looks: [],
  groups: [
    {
      id: "app.brand",
      isServerOnly: false,
      settings: [
        { key: NAME, kind: "text", minLength: 1, maxLength: 30, default: "Codename RUN" },
        { key: TAGLINE, kind: "localizedText", maxLength: 80, default: { en: "Run", cs: "Běž" } },
      ],
    },
  ],
  texts: { en: { "client.title": "Codename RUN" } },
  document: { settings: { [NAME]: "Hex Run" }, texts: {} },
};

describe("draft", () => {
  it("keeps only differences from what is published", () => {
    const draft = new Draft(overview);
    draft.set(NAME, "Town Run");
    assert.deepEqual(draft.changes(), [{ key: NAME, before: "Hex Run", after: "Town Run" }]);

    draft.set(NAME, "Hex Run");
    assert.deepEqual(draft.changes(), []);
  });

  it("does not see another order of languages as a change", () => {
    const draft = new Draft(overview);
    draft.set(TAGLINE, { cs: "Běž", en: "Run" });

    assert.deepEqual(draft.changes(), []);
  });

  it("builds the whole document, with changed texts", () => {
    const draft = new Draft(overview);
    draft.set(TEXT, "Run!");

    assert.deepEqual(draft.document(), {
      settings: { [NAME]: "Hex Run" },
      texts: { en: { "client.title": "Run!" } },
    });
  });

  it("goes back to the default, which is itself a change", () => {
    const draft = new Draft(overview);
    draft.reset([NAME]);

    assert.equal(draft.value(NAME), "Codename RUN");
    assert.equal(draft.isChanged(NAME), true);
  });

  it("drops stored changes of settings that no longer exist", () => {
    const draft = new Draft(overview, [["removed.key", 1], [NAME, "Town Run"]]);

    assert.deepEqual(draft.entries(), [[NAME, "Town Run"]]);
  });

  it("compares two versions", () => {
    const draft = new Draft(overview);
    const older = { settings: {}, texts: { en: { "client.title": "Run!" } } };

    assert.deepEqual(draft.changesBetween(older, overview.document), [
      { key: TEXT, before: "Run!", after: "Codename RUN" },
      { key: NAME, before: "Codename RUN", after: "Hex Run" },
    ]);
  });
});

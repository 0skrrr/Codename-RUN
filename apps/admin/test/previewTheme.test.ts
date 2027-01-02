import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { Draft } from "../src/features/settings/draft.ts";
import { previewTheme } from "../src/features/settings/previewTheme.ts";
import type { SettingsOverview } from "../src/features/settings/types.ts";

const setting = (key: string, value: string | number) => ({ key, kind: "color", default: value });
const overview = {
  groups: [
    { id: "theme.light.ui", settings: [setting("theme.light.ui.accent", "#111111")] },
    { id: "theme.dark.ui", settings: [setting("theme.dark.ui.accent", "#eeeeee")] },
    { id: "theme.dark.map.you", settings: [setting("theme.dark.map.you.color", "#22aa22")] },
  ],
  texts: {},
  looks: [],
  revision: 0,
  document: { settings: {}, texts: {} },
} as unknown as SettingsOverview;

describe("previewTheme", () => {
  it("shapes the edited settings of one mode like the theme of the app", () => {
    const draft = new Draft(overview);
    draft.set("theme.dark.ui.accent", "#ff0000");

    assert.deepEqual(previewTheme(draft, "dark"), {
      ui: { accent: "#ff0000" },
      map: { you: { color: "#22aa22" } },
    });
  });
});

import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { defaultThemeValues, LOOK_IDS, lookValues, ruleNumber, themeFor, THEME_MODES } from "../src/app/catalog.ts";

interface MapTheme {
  ui: { background: string };
  map: { ground: { water: string }; rivals: { colors: string[] }; trade: { minSize: number; maxSize: number } };
}

describe("app catalog", () => {
  it("builds a complete theme for both modes from the app's own settings", () => {
    for (const mode of THEME_MODES) {
      const theme = themeFor<MapTheme>(defaultThemeValues(), mode);

      assert.match(theme.map.ground.water, /^#[0-9a-f]{6}$/);
      assert.ok(theme.map.rivals.colors.length >= 3);
      assert.ok(theme.map.trade.minSize <= theme.map.trade.maxSize);
    }
  });

  it("only changes known settings in every ready-made look", () => {
    const known = Object.keys(defaultThemeValues());

    for (const look of LOOK_IDS) assert.deepEqual(Object.keys(lookValues(look)).sort(), [...known].sort(), look);
  });

  it("reads the game numbers and refuses unknown ones", () => {
    assert.ok(ruleNumber("rules.hexes.maxStrength") >= 1);
    assert.throws(() => ruleNumber("rules.hexes.unknown"));
  });
});

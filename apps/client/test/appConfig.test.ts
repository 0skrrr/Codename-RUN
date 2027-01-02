import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { announcementText } from "../src/features/appConfig/announcement.ts";
import { activeMode } from "../src/shared/theme/applyTheme.ts";
import { pluralKey } from "../src/shared/translate.ts";

const english = (texts: Readonly<Record<string, string>>) => texts.en ?? "";

describe("server settings in the app", () => {
  it("shows an announcement only while it is on and not over", () => {
    const announcement = { isShown: true, level: "info", text: { en: "Hi" }, untilMs: 100 } as const;

    assert.equal(announcementText(announcement, 99, english), "Hi");
    assert.equal(announcementText(announcement, 100, english), "");
    assert.equal(announcementText({ ...announcement, isShown: false }, 0, english), "");
    assert.equal(announcementText({ ...announcement, untilMs: null }, 1e15, english), "Hi");
  });

  it("lets admins force an appearance, then the player, then the device choose", () => {
    assert.equal(activeMode("dark", "light", false), "dark");
    assert.equal(activeMode("auto", "light", true), "light");
    assert.equal(activeMode("auto", "auto", true), "dark");
  });

  it("uses the plural forms of the language", () => {
    const forms = [1, 3, 5].map((count) => pluralKey("hexes", count, "cs"));
    assert.deepEqual(forms, ["hexes.one", "hexes.few", "hexes.other"]);
  });
});

import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { readAppFile, readStrings, sourceFiles } from "./simulator/watch.ts";

const MODULE_PERMISSIONS: Record<string, string> = {
  ActivityRecording: "Fit",
  Background: "Background",
  Communications: "Communications",
  Position: "Positioning",
};
const SHARED_BY_LANGUAGES = ["AppVersion"];
const placeholders = (text: string) => text.match(/\$\d\$/g) ?? [];
const source = sourceFiles.map(readAppFile).join("\n");

describe("resources", () => {
  const english = readStrings("resources");
  const czech = readStrings("resources-ces");

  it("have every text in both languages", () => {
    const translated = Object.keys(english).filter((id) => !SHARED_BY_LANGUAGES.includes(id));
    assert.deepEqual(Object.keys(czech), translated);
    for (const id of translated) assert.deepEqual(placeholders(czech[id]!), placeholders(english[id]!), id);
  });

  it("have exactly the texts the app uses", () => {
    const used = new Set([...source.matchAll(/Rez\.Strings\.(\w+)/g)].map(([, id]) => id!));
    assert.deepEqual([...used].sort(), Object.keys(english).sort());
  });

  it("ask for exactly the permissions the app needs", () => {
    const manifest = readAppFile("manifest.xml");
    const granted = [...manifest.matchAll(/uses-permission id="(\w+)"/g)].map(([, id]) => id!);
    const needed = Object.entries(MODULE_PERMISSIONS).flatMap(([module, permission]) =>
      source.includes(`import Toybox.${module};`) ? [permission] : [],
    );
    assert.deepEqual(granted.sort(), needed.sort());
  });
});

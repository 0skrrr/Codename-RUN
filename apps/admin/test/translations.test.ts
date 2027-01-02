import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { describe, it } from "node:test";
import cs from "../../../locales/cs.json" with { type: "json" };
import en from "../../../locales/en.json" with { type: "json" };
import type { Setting, SettingGroup } from "../src/features/settings/types.ts";

const CATALOG_FOLDER = new URL("../../../packages/live-settings/catalog/", import.meta.url);
const SOURCE_FOLDER = new URL("../src/", import.meta.url);
const LOOKS_FILE = "looks.json";
const USED_KEY = /\bt\("(admin\.[^"]+)"/g;
const locales: Record<string, Record<string, string>> = { en, cs };

type CatalogGroup = Omit<SettingGroup, "settings"> & { settings: readonly (Setting & { name: string })[] };

function readCatalog<Content>(file: string): Content {
  return JSON.parse(readFileSync(new URL(file, CATALOG_FOLDER), "utf8")) as Content;
}

function lookKeys(): string[] {
  return readCatalog<{ id: string }[]>(LOOKS_FILE).map((look) => `admin.look.ready.${look.id}`);
}

function settingKeys(): string[] {
  const files = readdirSync(CATALOG_FOLDER).filter((file) => file !== LOOKS_FILE);
  return files.flatMap((file) => {
    const catalog = readCatalog<{ groups: CatalogGroup[] }>(file);
    return catalog.groups.flatMap((group) => {
      const id = group.id.replace("{mode}.", "");
      const settings = group.settings.flatMap((setting) => {
        const key = `${id}.${setting.name}`;
        const options = setting.kind === "choice" ? setting.options : [];
        return [`admin.setting.${key}`, ...options.map((option) => `admin.option.${key}.${option}`)];
      });
      return [`admin.group.${id}`, ...settings];
    });
  });
}

function keysInCode(): string[] {
  const files = readdirSync(SOURCE_FOLDER, { recursive: true, encoding: "utf8" });
  return files
    .filter((file) => file.endsWith(".ts"))
    .flatMap((file) => [...readFileSync(new URL(file, SOURCE_FOLDER), "utf8").matchAll(USED_KEY)])
    .map((match) => match[1] ?? "");
}

describe("admin translations", () => {
  for (const [language, messages] of Object.entries(locales)) {
    it(`has text for every setting and every used key in ${language}`, () => {
      const missing = [...settingKeys(), ...lookKeys(), ...keysInCode()].filter((key) => typeof messages[key] !== "string");

      assert.deepEqual(missing, []);
    });
  }
});

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { describe, it } from "node:test";
import cs from "../../../locales/cs.json" with { type: "json" };
import en from "../../../locales/en.json" with { type: "json" };

const SOURCE_FOLDER = new URL("../src/", import.meta.url);
const ERROR_CODES_FILE = new URL("../../../packages/api-contract/src/errors.rs", import.meta.url);
const USED_KEY = /\bt\(\s*"([^"]+)"/g;
const COUNTED_KEY = /\btCount\(\s*"([^"]+)"/g;
const ERROR_CODE = /^ {4}([A-Z]\w+),$/gm;
const PLURALS = ["one", "few", "many", "other"];
const SERVER_ONLY_CODES = ["mapAreaNotFound", "runConflict", "runTooLarge", "alreadyDecided", "pointNotFound", "unknown"];
const RUN_REASONS = [
  "tooShort",
  "tooFast",
  "tooLate",
  "invalidTimes",
  "noUsablePoints",
  "duplicateTrack",
  "overlapsAnotherRun",
  "accountRequired",
  "activityNotAllowed",
  "noTradeRoute",
  "underReview",
  "reviewRejected",
  "revoked",
  "unknown",
];
const RUN_STATES = ["waiting", "refused", "processing", "counted", "held", "rejected", "unknown"];
const locales: Record<string, Record<string, string>> = { en, cs };

function keysInCode(pattern: RegExp): string[] {
  return readdirSync(SOURCE_FOLDER, { recursive: true, encoding: "utf8" })
    .filter((file) => file.endsWith(".ts"))
    .flatMap((file) => [...readFileSync(new URL(file, SOURCE_FOLDER), "utf8").matchAll(pattern)])
    .map((match) => match[1] ?? "");
}

function problemKeys(): string[] {
  return [...readFileSync(ERROR_CODES_FILE, "utf8").matchAll(ERROR_CODE)]
    .map(([, name = ""]) => name.charAt(0).toLowerCase() + name.slice(1))
    .filter((code) => !SERVER_ONLY_CODES.includes(code))
    .map((code) => `problem.${code}`);
}

describe("app translations", () => {
  const keys = [
    ...keysInCode(USED_KEY),
    ...keysInCode(COUNTED_KEY).flatMap((key) => PLURALS.map((plural) => `${key}.${plural}`)),
    ...problemKeys(),
    ...RUN_REASONS.map((reason) => `runs.reason.${reason}`),
    ...RUN_STATES.flatMap((state) => [`runs.state.${state}`, `runs.stateText.${state}`]),
  ];
  for (const [language, messages] of Object.entries(locales)) {
    it(`has every used text, error and run state in ${language}`, () => {
      assert.ok(problemKeys().length > 0);
      assert.deepEqual(keys.filter((key) => typeof messages[key] !== "string"), []);
    });
  }

  it("keeps the same keys and placeholders in every language", () => {
    const placeholders = (text = "") => (text.match(/\{\w+\}/g) ?? []).sort();
    assert.deepEqual(Object.keys(cs).sort(), Object.keys(en).sort());
    const appTexts = Object.entries(locales.en ?? {}).filter(([key]) => !key.startsWith("admin."));
    for (const [key, text] of appTexts) {
      assert.deepEqual(placeholders(locales.cs?.[key]), placeholders(text), key);
    }
  });
});

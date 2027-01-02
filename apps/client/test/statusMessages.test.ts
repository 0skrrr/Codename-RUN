import assert from "node:assert/strict";
import { describe, it } from "node:test";
import cs from "../../../locales/cs.json" with { type: "json" };
import en from "../../../locales/en.json" with { type: "json" };
import { serverMessage, updateMessage } from "../src/features/updates/statusMessages.ts";
import { pickLanguage, translate, type Messages } from "../src/shared/translate.ts";

const locales: Record<string, Messages> = { en, cs };
const versions = { minimumVersion: "0.2.0", serverVersion: "0.3.0" };
const update = { version: "0.4.0" };
const outdated = {
  step: "answered",
  compatibility: { status: "updateRequired", ...versions },
} as const;

function everyMessage(language: string) {
  return [
    serverMessage({ step: "checking" }),
    serverMessage({ step: "answered", compatibility: { status: "supported", ...versions } }),
    serverMessage(outdated),
    serverMessage({ step: "failed", error: "notConfigured" }),
    serverMessage({ step: "failed", error: "unreachable" }),
    updateMessage({ step: "checking" }, language),
    updateMessage({ step: "current" }, language),
    updateMessage({ step: "available", update }, language),
    updateMessage({ step: "downloading", update, percent: null }, language),
    updateMessage({ step: "downloading", update, percent: 42 }, language),
    updateMessage({ step: "confirming", update }, language),
    updateMessage({ step: "installFailed", update, error: "installFailed" }, language),
    updateMessage({ step: "installFailed", update, error: "unreachable" }, language),
    updateMessage({ step: "failed", error: "notConfigured" }, language),
    updateMessage({ step: "failed", error: "unreachable" }, language),
  ];
}

describe("status messages", () => {
  for (const [language, messages] of Object.entries(locales)) {
    it(`are translated and filled in for ${language}`, () => {
      for (const { key, values } of everyMessage(language)) {
        const text = translate(messages, key, values);

        assert.notEqual(text, key);
        assert.doesNotMatch(text, /[{}]/);
      }
    });
  }

  it("name the version the server requires", () => {
    const { key, values } = serverMessage(outdated);

    assert.match(translate(en, key, values), /0\.2\.0/);
  });

  it("treat an unknown error as unreachable", () => {
    assert.deepEqual(serverMessage({ step: "failed", error: new Error("boom") }), {
      key: "client.server.unreachable",
    });
  });
});

describe("language choice", () => {
  it("uses the first available language and otherwise the fallback", () => {
    assert.equal(pickLanguage(["de-DE", "cs-CZ", "en"], ["en", "cs"], "en"), "cs");
    assert.equal(pickLanguage(["de-DE"], ["en", "cs"], "en"), "en");
  });
});

import assert from "node:assert/strict";
import { describe, it } from "node:test";
import cs from "../../../locales/cs.json" with { type: "json" };
import en from "../../../locales/en.json" with { type: "json" };
import {
  errorMessage,
  serverMessage,
  updateMessage,
} from "../src/features/updates/statusMessages.ts";
import { pickLanguage, translate, type Messages } from "../src/shared/translate.ts";

const locales: Record<string, Messages> = { en, cs };
const versions = { minimumVersion: "0.2.0", serverVersion: "0.3.0" };
const everyMessage = [
  serverMessage({ status: "supported", ...versions }),
  serverMessage({ status: "updateRequired", ...versions }),
  updateMessage(null),
  updateMessage({ version: "0.4.0" }),
  errorMessage("server", "notConfigured"),
  errorMessage("server", "unreachable"),
  errorMessage("update", "notConfigured"),
  errorMessage("update", "unreachable"),
  errorMessage("update", "installFailed"),
];

describe("status messages", () => {
  for (const [language, messages] of Object.entries(locales)) {
    it(`are translated and filled in for ${language}`, () => {
      for (const { key, values } of everyMessage) {
        const text = translate(messages, key, values);

        assert.notEqual(text, key);
        assert.doesNotMatch(text, /[{}]/);
      }
    });
  }

  it("name the version the server requires", () => {
    const { key, values } = serverMessage({ status: "updateRequired", ...versions });

    assert.match(translate(en, key, values), /0\.2\.0/);
  });

  it("treat an unknown error as unreachable", () => {
    assert.deepEqual(errorMessage("server", new Error("boom")), {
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

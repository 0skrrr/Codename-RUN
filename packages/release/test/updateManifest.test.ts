import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { buildUpdateManifest } from "../src/updateManifest.ts";

const publishedAt = new Date("2027-01-02T03:04:05Z");

describe("update manifest", () => {
  it("points every desktop platform at its signed file", () => {
    const manifest = buildUpdateManifest("0.2.0", "owner/app", publishedAt, (file) => `${file}\n`);

    assert.equal(manifest.version, "0.2.0");
    assert.equal(manifest.pub_date, "2027-01-02T03:04:05.000Z");
    assert.deepEqual(Object.keys(manifest.platforms).sort(), [
      "darwin-aarch64",
      "darwin-x86_64",
      "linux-x86_64",
      "windows-x86_64",
    ]);
    assert.deepEqual(manifest.platforms["linux-x86_64"], {
      url: "https://github.com/owner/app/releases/download/v0.2.0/codename-run-linux.AppImage",
      signature: "codename-run-linux.AppImage.sig",
    });
  });

  it("refuses an empty signature", () => {
    assert.throws(
      () => buildUpdateManifest("0.2.0", "owner/app", publishedAt, () => "\n"),
      /Empty signature/,
    );
  });
});

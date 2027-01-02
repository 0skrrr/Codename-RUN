import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { readVersion, replaceVersion, sharedVersion, VERSION_FILES } from "../src/versionFiles.ts";

const [cargo, garmin] = VERSION_FILES;
const cargoToml = '[workspace.package]\nversion = "0.1.0"\n\n[workspace.dependencies]\nserde = { version = "1.0.0" }\n';
const garminManifest =
  '<iq:manifest version="3"><iq:application id="abc" type="watch-app" version="0.1.0"/></iq:manifest>';

describe("version files", () => {
  it("changes only the app version", () => {
    assert.equal(
      replaceVersion(cargoToml, cargo.pattern, "0.2.0"),
      cargoToml.replace("0.1.0", "0.2.0"),
    );
    assert.equal(
      replaceVersion(garminManifest, garmin.pattern, "0.2.0"),
      garminManifest.replace("0.1.0", "0.2.0"),
    );
  });

  it("rejects versions that stores and updaters cannot compare", () => {
    for (const version of ["v1.2.3", "1.2", "1.2.3-beta", "01.2.3", ""]) {
      assert.throws(() => replaceVersion(cargoToml, cargo.pattern, version));
    }
  });

  it("fails when a file has no version", () => {
    assert.throws(() => readVersion("[package]", cargo.pattern), /No version found/);
  });
});

describe("shared version", () => {
  const matching = new Map([["Cargo.toml", "0.2.0"], ["manifest.xml", "0.2.0"]]);

  it("accepts matching files and tag", () => {
    assert.equal(sharedVersion(matching), "0.2.0");
    assert.equal(sharedVersion(matching, "v0.2.0"), "0.2.0");
  });

  it("rejects a different tag", () => {
    assert.throws(() => sharedVersion(matching, "v0.3.0"), /does not match/);
  });

  it("rejects files that disagree", () => {
    const differing = new Map([...matching, ["manifest.xml", "0.1.0"]]);

    assert.throws(() => sharedVersion(differing), /Versions differ/);
  });
});

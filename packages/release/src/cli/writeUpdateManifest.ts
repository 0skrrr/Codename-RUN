import { readFileSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { buildUpdateManifest } from "../updateManifest.ts";
import { sharedVersion } from "../versionFiles.ts";
import { readVersions } from "./repository.ts";

const [assetDirectory, repository] = process.argv.slice(2);
if (!assetDirectory || !repository) {
  process.stderr.write("Usage: writeUpdateManifest.ts <asset-directory> <owner/repository>\n");
  process.exit(1);
}

const manifest = buildUpdateManifest(
  sharedVersion(await readVersions()),
  repository,
  new Date(),
  (file) => readFileSync(join(assetDirectory, file), "utf8"),
);
await writeFile(join(assetDirectory, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);

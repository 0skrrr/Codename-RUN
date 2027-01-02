import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { readVersion, VERSION_FILES } from "../versionFiles.ts";

const repositoryRoot = new URL("../../../../", import.meta.url);

export const repositoryDirectory = fileURLToPath(repositoryRoot);
export const inRepository = (path: string) => fileURLToPath(new URL(path, repositoryRoot));

export async function readVersions(): Promise<Map<string, string>> {
  const versions = new Map<string, string>();
  for (const { path, pattern } of VERSION_FILES) {
    versions.set(path, readVersion(await readFile(inRepository(path), "utf8"), pattern));
  }
  return versions;
}

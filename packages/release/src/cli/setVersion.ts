import { execFile } from "node:child_process";
import { readFile, writeFile } from "node:fs/promises";
import { promisify } from "node:util";
import { replaceVersion, VERSION_FILES } from "../versionFiles.ts";
import { inRepository, repositoryDirectory } from "./repository.ts";

const [version] = process.argv.slice(2);
if (!version) {
  process.stderr.write("Usage: pnpm release:version <major.minor.patch>\n");
  process.exit(1);
}

for (const { path, pattern } of VERSION_FILES) {
  const file = inRepository(path);
  await writeFile(file, replaceVersion(await readFile(file, "utf8"), pattern, version));
}
await promisify(execFile)("cargo", ["update", "--workspace"], { cwd: repositoryDirectory });
process.stdout.write(`Version set to ${version}\n`);

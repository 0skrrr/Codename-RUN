import { sharedVersion } from "../versionFiles.ts";
import { readVersions } from "./repository.ts";

const [tag] = process.argv.slice(2);
process.stdout.write(`${sharedVersion(await readVersions(), tag)}\n`);

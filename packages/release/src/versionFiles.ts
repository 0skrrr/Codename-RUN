const VERSION_PATTERN = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
const CARGO_VERSION = /(\[workspace\.package\]\nversion = ")([^"]*)(")/;
const GARMIN_MANIFEST_VERSION = /(<iq:application\b[^>]*\bversion=")([^"]*)(")/;
const GARMIN_TEXT_VERSION = /(<string id="AppVersion">)([^<]*)(<)/;

export const VERSION_FILES = [
  { path: "Cargo.toml", pattern: CARGO_VERSION },
  { path: "apps/garmin/manifest.xml", pattern: GARMIN_MANIFEST_VERSION },
  { path: "apps/garmin/resources/strings/strings.xml", pattern: GARMIN_TEXT_VERSION },
] as const;

export function assertVersion(version: string): void {
  if (!VERSION_PATTERN.test(version)) {
    throw new Error(`"${version}" is not a version like 1.2.3`);
  }
}

export function readVersion(content: string, pattern: RegExp): string {
  const version = pattern.exec(content)?.[2];
  if (version === undefined) throw new Error("No version found");
  return version;
}

export function replaceVersion(content: string, pattern: RegExp, version: string): string {
  assertVersion(version);
  readVersion(content, pattern);
  return content.replace(pattern, `$1${version}$3`);
}

export function sharedVersion(versions: ReadonlyMap<string, string>, tag?: string): string {
  const [version, ...others] = new Set(versions.values());
  if (version === undefined || others.length > 0) {
    const found = [...versions].map(([path, value]) => `${path}: ${value}`).join(", ");
    throw new Error(`Versions differ (${found})`);
  }
  assertVersion(version);
  if (tag !== undefined && tag !== `v${version}`) {
    throw new Error(`Tag ${tag} does not match version ${version}`);
  }
  return version;
}

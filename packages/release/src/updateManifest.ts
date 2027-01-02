export const DESKTOP_UPDATES = {
  "darwin-aarch64": "codename-run-macos.app.tar.gz",
  "darwin-x86_64": "codename-run-macos.app.tar.gz",
  "linux-x86_64": "codename-run-linux.AppImage",
  "windows-x86_64": "codename-run-windows-setup.exe",
} as const;

interface PlatformUpdate {
  readonly url: string;
  readonly signature: string;
}

export interface UpdateManifest {
  readonly version: string;
  readonly pub_date: string;
  readonly platforms: Readonly<Record<string, PlatformUpdate>>;
}

export function buildUpdateManifest(
  version: string,
  repository: string,
  publishedAt: Date,
  readSignature: (file: string) => string,
): UpdateManifest {
  const downloads = `https://github.com/${repository}/releases/download/v${version}`;
  const platforms: Record<string, PlatformUpdate> = {};
  for (const [platform, file] of Object.entries(DESKTOP_UPDATES)) {
    const signature = readSignature(`${file}.sig`).trim();
    if (signature === "") throw new Error(`Empty signature for ${file}`);
    platforms[platform] = { url: `${downloads}/${file}`, signature };
  }
  return { version, pub_date: publishedAt.toISOString(), platforms };
}

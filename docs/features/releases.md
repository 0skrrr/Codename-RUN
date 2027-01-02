# Versions, releases and updates

Status: groundwork. Decisions: [0005](../decisions/0005-rust-app-and-server.md), [0006](../decisions/0006-one-version-and-github-releases.md).

## How the app and the server agree
On start, the app asks the server whether its version is still supported:

```
GET /v1/compatibility?platform=android&version=0.0.1
→ {"status":"supported","minimumVersion":"0.0.1","serverVersion":"0.0.1"}
```

- `platform` is `android`, `macos`, `windows` or `linux`. Unknown values and extra fields get a 400.
- `status` is `supported` or `updateRequired`.
- The oldest supported version per platform is in `apps/api/minimum-client-versions.json`. Raise it only after the newer version is published, and then deploy the server. A test stops it from passing the current version.
- Both sides use the types in `packages/api-contract`, and a test runs the app's check against the real server code.
- **Changing the API:** adding response fields is safe, because older apps ignore them. Removing or renaming one needs a new path such as `/v2/…`, or a higher minimum version first.
- The check only informs the player so far. When the first game endpoints exist, the server must refuse outdated versions there too. Storing [runs](runs.md) is exempt, so that a finished run is never stuck on a phone with an old app.

## How apps update
| Platform | File | Update |
|---|---|---|
| Android | `codename-run-android.apk` | Downloads the new APK itself and opens Android's installer. The player confirms, then taps Open. |
| macOS | `codename-run-macos.dmg` | Updates itself. |
| Windows | `codename-run-windows-setup.exe` | Updates itself. |
| Linux | `codename-run-linux.AppImage` | Updates itself. |
| Garmin | `codename-run-garmin.iq` | Upload to the Connect IQ store by hand. The store updates the watches. |

`latest.json` in the newest published release lists the computer updates and their signatures. An app installs an update only if its signature matches the public key built into it. Test builds without signing keys say that they cannot update. The signature also names its version (`requireSignedVersion`), so nobody can pass off an old signed build as a new one.

The Android build is for 64-bit ARM, which covers current Samsung Galaxy phones.

- **When it checks:** at the start, every three hours, when the app comes back to the front after 15 minutes, and when the connection returns. After a failure it tries again after 5 seconds, 15 seconds, 1 minute and then every 5 minutes.
- **During a run** the update waits, because installing closes the app.
- **If the server no longer supports the version,** the app stays blocked until it is updated, even when the connection drops.
- **Android** checks that the new APK has the same signing key. The app also checks that it is the same app. A finished download is kept, so trying again does not download it twice.
- **On a Mac** the app must not run from a path with a symbolic link, or Tauri refuses to update it. That is why the update test resolves its temporary folder first.
- **Samsung's Auto Blocker** stops installs from outside the stores. The app says so after opening the installer.
- **Stores:** Google Play does not allow apps that update themselves. Leave out the plugin `app-installer` and its permission in a store build.
- The app needs Android's permission to install apps (`REQUEST_INSTALL_PACKAGES`). Android asks the player for it the first time.

## Make a release
1. Run `pnpm release:version 0.2.0`. It changes `Cargo.toml`, `Cargo.lock` and the Garmin app. Write what changed for players in `docs/releases/0.2.0.md`. Merge both through a pull request.
2. Tag the merged commit on `main` and push the tag: `git tag v0.2.0 && git push origin v0.2.0`.
3. GitHub builds everything and creates a draft release. Try the files, then press **Publish release**. Apps see the update only after that.

A release stops if the tag and the version differ, if the commit is not on `main`, or if a setting below is missing.

### Test releases
A `test-v0.0.1` tag, on any branch, publishes a pre-release straight away. If the signing keys are set, it is signed exactly like a real release, so testers can update from it. Without the keys, the apps cannot update themselves, and the Android app must be uninstalled before the next version. Apps never see a test release as an update. You can also create the tag by publishing a pre-release on GitHub's releases page. The build then adds the files to it.

## Deploy the server
The server runs on kopcil7 under `https://kopcil7.vps.creativniprojekty.cz/codename-run/`. A push to `main` that changes the server runs the checks, builds it, signs it with `DEPLOY_SSH_KEY` and publishes it in the release named `server`. kopcil7 looks there about every two minutes and installs it.

- `DEPLOY_SSH_KEY` works with or without its `BEGIN` and `END` lines, because the workflow adds them back. They are easy to miss when copying.
- GitHub does not connect to the server, because SSH on kopcil7 does not answer GitHub's machines.
- kopcil7 installs only versions with a valid signature, and never an older one. The server side lives in [kopcil7-server](https://github.com/0skrrr/kopcil7-server), in `projects/codename-run`.
- `/codename-run/health` answers with the commit that is running. The deploy waits up to ten minutes until it sees the new one, and fails otherwise.
- If the new version does not answer, kopcil7 goes back to the previous one and does not try that build again.
- Only `main` deploys. Other branches never change the live server.

## One-time setup
Set these in the repository under **Settings → Secrets and variables → Actions**.

| Name | Kind | What it is |
|---|---|---|
| `DEPLOY_SSH_KEY` | secret | Signs new server versions. Its public half is on kopcil7 |
| `UPDATER_PUBLIC_KEY` | variable | Checks computer updates |
| `UPDATER_PRIVATE_KEY`, `UPDATER_PRIVATE_KEY_PASSWORD` | secrets | Sign computer updates |
| `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD` | secrets | Sign the Android app |
| `GARMIN_AGREEMENT_HASH` | variable | Turns the Garmin build on |
| `GARMIN_USERNAME`, `GARMIN_PASSWORD`, `GARMIN_DEVELOPER_KEY_BASE64` | secrets | Download the watch files and sign the Garmin app |

Run this on a Mac. It creates the keys in `~/codename-run-keys` and saves everything in the table except `DEPLOY_SSH_KEY`:

```bash
cd "$(mktemp -d)"
git clone --depth 1 --branch claude/project-thread-g0ec2c https://github.com/0skrrr/Codename-RUN.git .
./scripts/create-release-keys.sh
```

- **Back up `~/codename-run-keys`** in a password manager or on a USB stick. If a key is lost, installed apps can no longer update.
- It never shows a key or password, and does not store the Garmin login on the Mac.
- It is safe to run again, for example to add Garmin later. It reuses the keys in the folder, and stops if GitHub already has a key that the folder lacks.
- It needs a GitHub account that can manage the repository's secrets. If `gh` or the Tauri command line tool is missing, it downloads the official build and checks its SHA-256.
- `release-keys.yml` tests it on a Mac with a stand-in for GitHub. It also checks that the keys saved on GitHub are complete and fit together, without showing them (`scripts/check-release-keys.sh`).

### Garmin
Building needs the watch files, which Garmin only gives to signed-in developers. The build uses [connect-iq-sdk-manager-cli](https://github.com/lindell/connect-iq-sdk-manager-cli), an open source tool that is not made by Garmin, pinned to one version. It receives the Garmin password, so use a separate Garmin account. `GARMIN_AGREEMENT_HASH` confirms that you accept Garmin's licence. If Garmin changes the licence, the build stops: read the new one, get its value with `connect-iq-sdk-manager-cli agreement view`, and update it in `scripts/create-release-keys.sh` and in GitHub.

## Known limits
- **macOS and Windows warn on first install**, because the app is not signed with a paid Apple or Windows certificate.
- **Android developer verification:** Google is starting to require verified developers for apps on certified phones, stores included. See [Google's guide](https://developer.android.com/developer-verification).
- **`cz.codenamerun.client` is a provisional app ID.** It cannot change after the first store release.
- **The Android project is generated during the build** and not committed. Commit it when the app gets its first Kotlin code.
- **Test APKs from pull requests** are signed with a throwaway key, so uninstall one before installing another.

## Workflows
| File | Runs on | Does |
|---|---|---|
| `checks.yml` | pull requests, `main` | Version check, types, tests, formatting, Clippy |
| `builds.yml` | pull requests that touch the apps | Unsigned test builds, attached to the run |
| `release.yml` | `v*` and `test-v*` tags | Checks and builds, then a signed draft or a test release |
| `update-tests.yml` | pull requests that change updates | Installs version 0.1.0, updates it to 0.2.0 and waits for the restart, on macOS, Windows, Linux and an Android emulator. Uses throwaway keys and a page that updates without a tap. The Android apps are release builds, so the test also finds plugins that the release's code shrinking breaks |
| `release-keys.yml` | pull requests that change `scripts/` | Tests the key script on a Mac |
| `deploy.yml` | `main`, when the server changes | Checks, build, signed `server` release, wait for kopcil7 |

The Android build downloads its tools from Maven, which sometimes answers "too many requests". `.github/scripts/retry-downloads.sh` then waits and tries again, up to three times. Other failures stop at once.

Actions are pinned to commits: checkout 7.0.1, cache 6.1.0, setup-node 7.2.0, pnpm/action-setup 6.1.1, rust-cache 2.9.3, upload-artifact 7.0.2, download-artifact 8.0.2.

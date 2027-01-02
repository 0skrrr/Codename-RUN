# 0006. One version number, released through GitHub

Status: proposed
Date: 2026-12-30

## Context
The app ships on several platforms, and players will not all update on the same day. The server must be able to refuse versions that no longer work, and releases must not depend on one person's computer.

## Decision
- **One version** (`major.minor.patch`) for the app, the server and the Garmin app.
- **A `v1.2.3` tag on `main`** builds everything on GitHub and creates a *draft* release. A person publishes it.
- **The server decides what is still supported**, the published GitHub release decides what is newest.
- **Computers update themselves** with signed updates. **Android** opens the new APK, because Tauri's updater does not support Android and only a store or the user can replace the app.

## Alternatives considered
- **A version per app:** more precise, but every bug report would need a table of which versions belong together.
- **Our own update server:** more control, such as gradual rollouts, but one more thing to run on a 3 GB server.
- **Stores only:** needs accounts, reviews and fees before the first tester can install anything.

## Consequences
- A platform can get a new version in which nothing changed for it.
- The signing keys are permanent. Losing one means installed apps can no longer update.
- Store releases (Galaxy Store, Google Play, Connect IQ) come on top of this and are not automated yet.

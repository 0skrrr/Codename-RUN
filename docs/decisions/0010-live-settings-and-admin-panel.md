# 0010. Live settings as data, changed in our own admin panel

Status: proposed
Date: 2027-01-02

## Context
Admins must be able to change game numbers, switch features and change how the app looks, and every installed app must follow. Released apps cannot be changed afterwards, and a bad value reaches every player.

## Decision
- One catalog in the repository lists every setting with its type, limits and default. The server, the app and the panel all use it.
- The server stores only what admins changed, as numbered versions that are never overwritten.
- Apps receive data only, never code or CSS, and replace each bad or missing value with the one built into them.
- The panel is our own small page inside the server program. Admins sign in with a password and a one-time code, apart from player accounts.

## Alternatives considered
- **A ready-made remote config service:** quick to start, but players' apps would depend on an outside company, and it would not cover held runs and players.
- **A ready-made admin tool over the database:** could change anything without the checks, the preview or the undo.
- **Admins as players with extra rights:** one sign-in less, but a stolen phone could then change the game.

## Consequences
- A new setting is one line in the catalog and a label. New kinds of changes, such as new screens, still need a release.
- `argon2`, `totp-rs` and `qrcodegen` are new server dependencies, all MIT or Apache licensed.

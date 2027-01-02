# Player app

Status: all screens of 0.1.0 work. Recording and locating have not been tried on a real Galaxy phone yet.

One TypeScript app without a framework (`apps/client/src`) runs in three places:

| Where | Talks to the server through | Records runs |
|---|---|---|
| Android | Rust commands (`apps/client/src-tauri`) | Yes |
| Mac, Windows, Linux | The same Rust commands | No |
| Browser, at `/play/` on the server | `src/shared/api/website` | No |

`src/shared/api/backend.ts` picks the way. Screens never know which one it is.

## Screens
The map is always there; the other screens open over it on a phone and next to it on a computer.

| Screen | Folder |
|---|---|
| [Map](map.md), hex details, building a base, reporting a player | `features/map/screen` |
| [Recording](runs.md), past runs and their results | `features/runs` |
| [Trade](trade-routes.md): goods, routes, shipments | `features/trade` |
| Ranking | `features/standings` |
| Profile, account, private zone, holiday, watch, appearance, language, updates | `features/you` |
| Sign-up, sign-in, recovery | `features/accounts` |

`app.ts` starts everything, `panels.ts` connects the screens with the map.

## What admins control
Everything in the [live settings](live-settings.md) with an effect on the app: colours, corner radius, text size, name, tagline, texts, switches, announcement and maintenance. The app asks every minute and when it is opened, and shows changes without a restart. Changed texts reload the page, but never during a run or while typing. The last settings are saved. The defaults are built in, so the first start also works offline.

If admins leave the appearance on automatic, players choose light or dark themselves.

## When something is missing
- **Offline:** the last known map, ranking, trade and runs stay visible with a note. Runs are recorded and wait for upload. The website needs a connection.
- **Too old version:** a cover with the update. The player can still look at the last known map.
- **Maintenance:** a cover with the admins' text. It never covers a running recording.
- **Signed out elsewhere**, for example by a password change: the sign-in opens. Runs on the phone are kept.

## Where the app keeps things
The Rust side keeps the token and the last answers in the app's private folder that Android does not back up. They are deleted on sign-out. The page itself only remembers the map position, language, appearance and, in a browser, that somebody is signed in.

## Website
`apps/api/build.rs` puts `apps/client/dist` into the server program, like the [admin panel](admin.md). A release build in CI fails without it. How the sign-in works: [Players](players.md#in-a-browser).

The content security policy allows only files from the server itself. Player names and server texts are always set as text, never as HTML, because the admin panel shares the address.

## Try it locally
```bash
pnpm --filter @codename-run/client build
API_LISTEN_ADDRESS=127.0.0.1:3002 API_BASE_PATH=/ DATABASE_URL=… cargo run -p codename-run-api
```
Open `http://localhost:3002/play/`. Browsers accept the secure cookie on `localhost` without HTTPS.

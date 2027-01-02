# Live settings and app look

Admins change these on the server and the apps follow, without a new release. The admin panel itself is described in [admin](admin.md).

## Where things are
| Part | Where |
|---|---|
| Every setting, its limits and default | `packages/live-settings/catalog/{theme,app,rules}.json` |
| Checks, types and the app's view | `packages/live-settings` (Rust), used by the server and the app |
| Storage, history and API | `apps/api/src/features/live_settings` |

The database keeps only what admins changed. Everything else comes from the catalog, so a new default in a release reaches everyone who did not change that value.

## Add a setting
1. Add a line to a group in the catalog. The key is the group's `id`, a dot, and the `name`. In a group with `{mode}` in its `id`, every setting exists for `light` and `dark`, with a default for each.
2. Add `admin.setting.<key>` to both locale files, without the mode. A test lists the missing ones.
3. Read it where it is needed. The panel shows it by itself.

Kinds: `toggle`, `integer`, `number`, `choice`, `color` (`#rrggbb`), `colorList`, `text`, `localizedText` (one text per language), `optionalTime` (Unix milliseconds or `null`).

Set `"isServerOnly": true` on a group that players must not see, such as anti-cheat limits. It is then left out of the public answers.

Never change the meaning of an existing key, because released apps use it. Add a new one.

## Read settings on the server
```rust
let rules: LoopRules = live_settings::current(pool).await?.section("rules.loops")?;
```
`section` turns everything under a path into a type of your own.

## Public answers
No sign-in. Both send an `ETag`; repeat it in `If-None-Match` and get an empty `304` when nothing changed.

`GET /v1/app-config`, as `AppConfig`:
```json
{
  "formatVersion": 1,
  "revision": 12,
  "theme": {
    "mode": "auto",
    "light": {
      "ui": { "background": "#fffdf6", "accent": "#c23a0c", "cornerRadius": 14, "fontScale": 1 },
      "map": { "ground": {}, "you": {}, "rivals": { "colors": ["#38b6e8"] }, "territory": {}, "trade": {} }
    },
    "dark": {}
  },
  "app": {
    "brand": { "name": "Codename RUN", "tagline": { "en": "…", "cs": "…" } },
    "switches": { "recordingEnabled": true },
    "announcement": { "isShown": false, "level": "info", "text": { "en": "", "cs": "" }, "untilMs": null },
    "maintenance": { "isOn": false, "text": { "en": "", "cs": "" } }
  },
  "rules": {},
  "texts": { "cs": { "client.version": "Verze {version}" } }
}
```
The example is shortened. Every public setting is always present. `texts` holds only the changed texts of the app, by language and locale key.

`GET /v1/app-config/watch`, as `WatchConfig`, at most 4 KB. The watch gets the dark colours:
```json
{
  "formatVersion": 1,
  "revision": 12,
  "colors": { "background": "#171a33", "surface": "…", "text": "…", "mutedText": "…", "accent": "…", "onAccent": "…", "success": "…", "warning": "…", "danger": "…" },
  "isWatchEnabled": true,
  "isRecordingEnabled": true,
  "isUploadingEnabled": true,
  "isMaintenanceOn": false,
  "maintenanceText": { "en": "", "cs": "" }
}
```

## What an app must do
- Start from `AppConfig::built_in`, then the last answer it saved, then the server's.
- Pass every answer through `with_unusable_values_replaced`. It ignores unknown fields and replaces each bad or missing value with the built-in one.
- Ignore an answer with a higher `formatVersion` than it knows, and keep the last good one.
- Treat everything as data. Nothing in it is code, CSS or HTML.
- Never lose a run because of a switch. With uploads off, runs wait on the phone.

## What the server refuses
Besides limits per setting: text colours below 4.5:1 contrast (WCAG AA) on `background`, `surface` and `surfaceRaised`, `onAccent` on `accent` below the same, a smallest size above its largest, a shown message without text in every language, and a changed app text with other `{placeholders}` than the original.

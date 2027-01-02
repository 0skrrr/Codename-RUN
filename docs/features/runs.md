# Runs

Status: recording, storing and scoring runs work, but recording has not been tried on a real Galaxy phone yet.

## From a run to the map
1. The player picks an activity (`run` or `ride`) and a kind: `territory` captures [hexes](territory.md), `tradeRoute` builds a [trade route](trade-routes.md) instead.
2. The phone records, also offline. If it is online at the start, it asks `POST /v1/run-starts` for a start code and sends it with the run.
3. After the upload the server [checks](anti-cheat.md) the run and changes the map in the same request, or within a minute when that fails.
4. `GET /v1/runs/{runId}/result` tells what the run earned. The run list has the same in `result`.

**The server decides everything.** It calculates the distance itself and ignores anything the app might claim.

| Result | Meaning |
|---|---|
| `processing` | Not scored yet |
| `counted` | The map changed |
| `held` | An admin decides. The map has not changed |
| `rejected` | Counts for nothing. `reason` says why |

Runs of the first release, stored before scoring existed, are scored when the server is updated. They count as runs, with the time they were uploaded.

## Recording on the phone
Only the Android app records. The computer apps hide the recording screen.

| Part | Where | Job |
|---|---|---|
| Recorder | `apps/client/plugins/run-recorder` (Kotlin) | Foreground service that writes GPS points to a file |
| Run logic | `packages/run-recorder` (Rust) | Reads the file: distance, time, pace, segments, `FinishedRun` |
| Screen | `apps/client/src-tauri/src/features/runs`, `apps/client/src/features/runs` | Buttons, live numbers and track, past runs, uploading |

**Steps.** The recorder adds the steps per minute of the last 20 seconds to each point, which the server uses against cheating. Android asks the player for the "physical activity" permission for it. Without the permission or a step sensor the run is recorded without steps.

**The start code** is fetched in the background, so a slow connection never delays the start. It is kept as `<runId>.start-code` next to the run.

**One file per run.** `<runId>.jsonl` in the app's private `no_backup/runs` folder, so runs are never part of a cloud backup. Every line is one event: `started`, `point`, `paused`, `resumed` or `finished`. Each point is written at once and forced to storage every 10 seconds. A crash can only damage the last line, which is then skipped.

**The recorder runs in its own process.** If the screen part crashes or is swiped away, recording goes on. The two sides share nothing but the file, and only the recorder writes to it while it runs.

**When the phone stops the recorder:** Android usually restarts it, and it then continues the same run. The emulator test showed this with the app open and with the screen off; Samsung may behave differently. If not, the app shows the run as interrupted, and the player continues or finishes it. The missing time becomes a gap between two segments and counts neither time nor distance.

**Time** comes from the phone's steady clock, set once when the recorder starts, so a clock change during a run doesn't matter.

**Finish is only offered in a pause,** so a pocket can't end a run with one touch.

### Distance and pace on screen
These rules only affect the numbers on the phone. The uploaded track stays raw. The values are starting guesses:
- Points with a reported accuracy worse than 25 m, or with none, are skipped.
- Distance grows only after 5 m of movement, so GPS drift while standing adds nothing.
- Movement faster than 12 m/s is treated as a GPS jump. After 3 points in a row that fit together at the new place, the phone measures from there and doesn't count the jump. Otherwise one wrong first position, which a phone can report right after Start, would keep the distance at zero for the whole run.
- Current pace covers the last 30 seconds.

### Samsung
- Samsung [says](https://developer.samsung.com/mobile/app-management.html) foreground services work as intended from One UI 6 on, for apps that target Android 14 or newer. This app does. Older phones have no such promise.
- The help text, shown when a recording was interrupted and under "You", opens Samsung's list of apps that never sleep, or the app's settings on other phones.
- GPS comes straight from the phone's receiver, without Google Play services.

### Uploading
Finishing a run opens the list of runs, which is redrawn once the upload is done and again 5 seconds later with the result. The app sends finished runs after a run, when it opens, and every 5 minutes while it is open. If the player skipped the sign-in while offline, it registers a player first. Admins can stop uploads with `app.switches.uploadsEnabled`; runs then wait on the phone. Empty files in `no_backup/runs/uploads` mark runs as uploaded, refused, or waiting to be deleted on the server. Uninstalling the app loses the token. Players with an account can sign in again.

### Testing
- `cargo test -p codename-run-recorder -p codename-run-client` covers the run logic, crashes and uploading.
- The `Android recording` workflow records a run on an Android emulator: two minutes with the screen off in deep sleep, a crash of the app, crashes of the recorder, a pause, and an upload to a real server. An emulator doesn't have Samsung's battery management.

Checklist for a real Galaxy phone, noting the model, One UI version, battery used and longest gap:
1. One hour with the screen off and normal settings.
2. One hour with the screen off and power saving on.
3. Swipe the app away during a run, then open it again.
4. Thirty minutes in airplane mode, then connect and check the upload.
5. Compare the distance with a watch or a measured route.

## Run format
The app and the server share `FinishedRun` in `packages/api-contract/src/runs.rs`. `FinishedRun::check()` holds the server's rules, so the app can test a run before uploading it.

```json
{
  "formatVersion": 1,
  "platform": "android",
  "appVersion": "0.0.1",
  "startedAtMs": 1798700000000,
  "finishedAtMs": 1798700010000,
  "activity": "run",
  "kind": "territory",
  "segments": [{
    "startedAtMs": 1798700000000,
    "endedAtMs": 1798700010000,
    "points": [{
      "recordedAtMs": 1798700001000,
      "gpsTimeMs": 1798700000900,
      "latitude": 49.2264,
      "longitude": 17.6671,
      "accuracyMeters": 4.5,
      "altitudeMeters": 230.0,
      "altitudeAccuracyMeters": 2.0,
      "speedMetersPerSecond": 3.1,
      "bearingDegrees": 90.5,
      "stepsPerMinute": 165,
      "isMock": false
    }]
  }]
}
```

- Times are Unix milliseconds. `recordedAtMs` is the phone's clock, `gpsTimeMs` the time in the GPS fix.
- A segment is a stretch without a pause or a gap. A pause or a crash starts a new one.
- Points are raw. Inaccurate and mocked points are sent too, because the server must see them.
- A value the phone does not know is left out. Only `recordedAtMs`, `latitude`, `longitude` and `isMock` are required in a point.
- `platform` and `appVersion` describe the app that recorded the run, not the one that uploads it.
- `activity`, `kind` and `startCode` of the run, and `stepsPerMinute` of a point, are optional. Without them a run counts as a territory run on foot with unknown steps.
- Distance is missing on purpose, because the server calculates it.
- **Changing the format:** the server rejects unknown fields, so deploy a server that knows a new optional field before an app sends it. Any other change needs a new `formatVersion`, and the server must keep reading the old ones.

## API
`POST /v1/players` gives the app a token, see [players](players.md). Every run request sends it as `Authorization: Bearer <token>`.

| Request | Answer |
|---|---|
| `PUT /v1/runs/{runId}` | `201` stored, `200` already stored |
| `GET /v1/runs` | 50 runs without their points, newest start first. `next` is the value for `?before=` on the next page, or `null` |
| `GET /v1/runs/{runId}` | The recording, byte for byte as it was uploaded |
| `DELETE /v1/runs/{runId}` | `204`, also when repeated. Captured hexes stay |
| `GET /v1/runs/{runId}/result` | What the run earned |
| `POST /v1/run-starts` | A start code |

Errors are `{"code": "…"}`:

| Status | Code | What the app does |
|---|---|---|
| 400 | `invalidRequest` | Keep the run on the phone, do not repeat |
| 401 | `unauthorized` | Keep the run, the token is not known |
| 403 | `playerStorageFull` | Keep the run; the player has 1 GiB of runs |
| 404 | `runNotFound` | The player has no such run |
| 409 | `runConflict` | A different run is stored under this ID; it is not replaced |
| 410 | `runDeleted` | The player deleted this run; do not repeat |
| 413 | `runTooLarge` | Over 32 MiB; keep the run |
| 503 | `unavailable` | Try again later |

nginx answers `429` or `502` without a code. Try again later for those too.

### Repeating an upload
The phone makes the run ID, a random UUID, when recording starts. After a lost connection it sends the same run to the same ID again. A repeat counts as the same run when its content is equal, even if the JSON is written differently. A deleted ID is remembered, so a late repeat cannot bring a deleted run back.

### Limits
A run has at most 100,000 points (about 27 hours at one per second) and 32 MiB. The server works on two recordings at a time, because reading a run of the maximum size takes roughly 100 to 200 MB of memory.

## Storage
- PostgreSQL, tables `players`, `runs` and `deleted_runs`. Migrations are in `apps/api/db/migrations`, each with a file that undoes it, and run when the server first reaches the database.
- `original_recording` is the uploaded file itself. The other columns are read from it for the list.
- Without `DATABASE_URL`, or while the database is down, the server still starts and answers the version and health checks. Run requests get a `503`.
- Scoring results are in `run_results`, one row per run.
- **Not decided:** how long recordings are kept. They show where a player lives. For now they stay until the player deletes them.

## Run it locally
```bash
docker run --rm --name codename-run-db -p 127.0.0.1:5432:5432 -e POSTGRES_HOST_AUTH_METHOD=trust postgres:17-alpine
export DATABASE_URL=postgres://postgres@127.0.0.1:5432/postgres
cargo test -p codename-run-api
API_LISTEN_ADDRESS=127.0.0.1:3002 API_BASE_PATH=/ cargo run -p codename-run-api
```

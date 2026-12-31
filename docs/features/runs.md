# Runs

Status: storing finished runs works. Everything the game does with them is an idea. Every game action starts with a real run (or ride).

## Behaviour
- Before starting, the player picks a run type: **Territory Run** (capture hexes) or **Trade Route Run** (build a trade route instead).
- The app records the GPS track, including offline.
- When the run ends, the track is uploaded and the server decides what it earned.

## Rules
- The server is authoritative. Tracks are checked for impossible speed, teleport jumps and mock-location flags before anything is awarded.
- Cycling vs running: open question whether they earn the same.

## Open questions
- Minimum run length to count?
- Separate rules or balance for cycling?

## Run format
The app and the server share `FinishedRun` in `packages/api-contract/src/runs.rs`. `FinishedRun::check()` holds the server's rules, so the app can test a run before uploading it.

```json
{
  "formatVersion": 1,
  "platform": "android",
  "appVersion": "0.0.1",
  "startedAtMs": 1798700000000,
  "finishedAtMs": 1798700010000,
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
- Activity, run type, steps and distance are missing on purpose. The first two depend on open rules, and the server will calculate distance itself.
- **Changing the format:** the server rejects unknown fields, so deploy a server that knows a new optional field before an app sends it. Any other change needs a new `formatVersion`, and the server must keep reading the old ones.

## API
`POST /v1/players` gives the app a token, see [players](players.md). Every run request sends it as `Authorization: Bearer <token>`.

| Request | Answer |
|---|---|
| `PUT /v1/runs/{runId}` | `201` stored, `200` already stored |
| `GET /v1/runs` | 50 runs without their points, newest start first. `next` is the value for `?before=` on the next page, or `null` |
| `GET /v1/runs/{runId}` | The recording, byte for byte as it was uploaded |
| `DELETE /v1/runs/{runId}` | `204`, also when repeated |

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
- No PostGIS column yet, because nothing asks a geographic question. It can be filled from the recordings later.
- **Not decided:** how long recordings are kept. They show where a player lives. For now they stay until the player deletes them.

## Run it locally
```bash
docker run --rm --name codename-run-db -p 127.0.0.1:5432:5432 -e POSTGRES_HOST_AUTH_METHOD=trust postgres:17-alpine
export DATABASE_URL=postgres://postgres@127.0.0.1:5432/postgres
cargo test -p codename-run-api
API_LISTEN_ADDRESS=127.0.0.1:3002 API_BASE_PATH=/ cargo run -p codename-run-api
```

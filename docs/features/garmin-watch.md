# Garmin watch app

Status: written and tested in our own simulator. **Never compiled by Garmin's tools and never run on a watch**, because Garmin gives the watch files only to signed-in developers. See [releases](releases.md#garmin).

The app is in `apps/garmin`, in Monkey C. Built for now: Forerunner 265 and 965, fēnix 7, Venu 3.

## What the player does
1. **Link:** the watch menu, Link watch. The watch shows a code, and the player types it in the phone app.
2. **Choose:** the menu switches between run and ride, and between territory and trade route. The watch remembers the choice.
3. **Record:** START begins, START pauses. Finish and Discard are only offered in a pause. A touch never stops a run. BACK does nothing while running.
4. **Result:** the watch sends the run by itself through the phone, then shows what it earned.

Recording works without a phone, and also before the watch is linked. Every run is also saved as a normal Garmin activity, so it appears in Garmin Connect.

## Recording
- One GPS point per second. When all waiting runs together pass 60 kB, one every 3 seconds, and from 90 kB one every 10 seconds. At 115 kB, or when the watch reports full storage, the track stops and the screen says so. The Garmin activity goes on. 60 kB is about 100 minutes.
- The track is saved every 30 points. After a crash or an empty battery, the next start keeps the run up to the last save.
- Time comes from the watch's steady timer, so a clock change during a run doesn't matter.
- Distance, time and pace on the screen are Garmin's own numbers. The server calculates distance itself.

## Sending
Watches can't send large JSON, so a run goes in small parts.

| Request | Answer |
|---|---|
| `PUT /v1/watch/runs/{runId}/parts/{index}` with `{"track": "<base64>"}` | `200` |
| `PUT /v1/watch/runs/{runId}` with the times, activity, kind and `partCount` | `200`, the run is stored and scored like any other |

Both can be repeated. Always `200` with a JSON body, because Garmin's library reports an empty JSON answer as an error.

| Status | What the watch does |
|---|---|
| 400, 413 | Keeps the run, marks it refused and sends the next one. The player can send again or delete it |
| 401 | Unlinks itself and keeps the runs |
| 409 | The server misses a part: sends all parts again, once |
| 426 | Only for linking and results: the screen asks for an update. Runs are still accepted from old versions |
| 410 | The player deleted the run, so the watch deletes it too |
| anything else | Tries again later |

The watch tries again every 30 seconds while the app is open. After closing it, Garmin wakes the app about every 15 minutes until all runs are sent.

The server keeps parts in `watch_run_parts` until the run is complete, and deletes abandoned ones after 7 days. `apps/api/src/features/watch_runs` turns them into a `FinishedRun`.

### One part
At most 240 points of one segment. Numbers are big-endian and signed unless noted.

| Header bytes | Meaning |
|---|---|
| 0 | Format version, 1 |
| 1 | Segment number, unsigned |
| 2–5 | Time of the first point, Unix seconds |
| 6–9, 10–13 | Latitude, longitude, millionths of a degree |
| 14–17 | GPS time of the first point, Unix seconds, 0 if unknown |

| Point bytes | Meaning |
|---|---|
| 0 | Seconds since the point before, unsigned |
| 1–2, 3–4 | Change of latitude, longitude |
| 5–6 | Altitude in quarter metres, -32768 if unknown |
| 7 | Speed in quarter metres per second, unsigned, 255 if unknown |
| 8 | Garmin's GPS quality, 0 to 4 |
| 9 | Cadence, unsigned, 255 if unknown |

A new part starts after 240 points, a pause, a gap over 255 seconds or a jump of more than about 0.03 degrees. A new format version needs a server that knows it first.

### What Garmin does not tell
- **Accuracy in metres:** the server writes 5 for good, 15 for usable and 50 for poor.
- **Fake locations:** there is no such flag, so `isMock` is always false.
- **Cadence:** some watches count both feet and [others only one](https://forums.garmin.com/developer/connect-iq/i/bug-reports/inconsistent-reporting-of-info-currentcadence-across-devices-steps-in-some-revolutions-with-half-the-value-in-others). The server doubles values below 110 for runs. For rides it leaves cadence out, because there it means pedalling.

Heart rate is never read or sent, because it is health data the game doesn't need.

## Look and switches
The app reads `GET /v1/app-config/watch` when it opens, see [live settings](live-settings.md). It keeps the last colours. If a colour is missing or a text would have less than 4.5:1 contrast, it ignores the whole set. Switching recording off never stops a run in progress, and with uploads off runs wait on the watch.

The link token is in the app's private storage on the watch. The server address is in `resources/settings/properties.xml`.

## Texts
Connect IQ only reads its own XML files, so the texts are in `apps/garmin/resources*/strings/strings.xml` and not in `locales/`. A test keeps both languages complete.

## Testing
`pnpm --filter @codename-run/garmin test` checks the formatting and runs the real watch code in `apps/garmin/test/simulator`. That is a small Monkey C interpreter with a fake watch: GPS, buttons, storage limit, phone connection, crashes and the background service, which may only use code marked `(:background)`. It knows only the parts of Monkey C and Garmin's library that the app uses. **It does not check types and does not know real screens, memory limits or button behaviour.**

`uploaded-run.json` holds what the watch really sent in a test, and the server tests read the same file. After a wanted change, run the tests with `UPDATE_FIXTURES=1`.

To do once the Garmin login exists:
1. Fix what the real compiler reports.
2. In Garmin's simulator: every screen on all four watches, in both languages, and the way back from each menu and question.
3. On a real watch: a one-hour run without the phone, then sending; a run over 2 hours; closing the app before sending.

## Libraries
`@markw65/prettier-plugin-monkeyc` (MIT, maintained) is the only formatter and parser for Monkey C outside Garmin's tools, and needs `prettier` (MIT). Both are only used for development.

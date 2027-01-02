# Anti-cheat

Status: built on the server. Every limit is a [live setting](live-settings.md) under `rules.antiCheat`, and players never see them. They are starting values to tune with real recordings. Builds on David's proposal in PR 3.

## Goal
Cheating can't be fully stopped. The goal is to make it more work than running, without punishing honest players. A false accusation is worse than a missed cheat, so the app always shows a neutral reason.

## What happens to a run
1. **The track is cleaned.** Inaccurate and mocked points, single outliers, and stretches over 25 km/h (65 km/h for rides) capture nothing. A gap over 30 s or a jump splits the track.
2. **Hard rules reject it** when it can't count at all.
3. **Signals add points.** At 100 points the run is held. Nothing changes on the map until an admin decides.
4. Otherwise it counts.

A run with too few steps, or a run without step data that is over 14 km/h or accelerates like a car, is not accused of anything. It counts like a ride.

### Hard rules
| Reason | When |
|---|---|
| `invalidTimes` | The times are in the future, or points lie outside the run |
| `tooLate` | Uploaded more than 48 hours after the end |
| `noUsablePoints` | Nothing is left after cleaning |
| `tooFast` | At least half of the distance is too fast |
| `tooShort` | Under 1 km counts |
| `duplicateTrack` | The player sent the same recording before, also with shifted times |
| `overlapsAnotherRun` | The player was already running at that time |

### Signals
| Signal | Points | When |
|---|---|---|
| `mockedLocation` | 100 | Android marked a point as coming from a fake location app |
| `fastStretches` | 100 | 20% of the distance or more is too fast |
| `impossibleTravel` | 100 | The previous or next run is too far away: over 200 km/h, or 1,000 km/h from 150 km on |
| `similarTrack` | 100 | Same path at the same pace as another run, within 10 m on average. An exact copy of someone else's run always counts here |
| `missingSteps` | 60 | Under 100 steps a minute while moving |
| `unlikelyPace` | 60 | Over 18 km/h for 3 km without running steps, or 35 km/h on a ride |
| `vehicleAcceleration` | 60 | Accelerates like a car three times |
| `tooRegular` | 100 | 80% of the run is within 3% of one speed, which GPS noise alone makes impossible |
| `repeatedRejections` | 50 | Three runs rejected for cheating in 30 days |
| `clockMismatch` | 40 | Phone clock and GPS time differ by over 2 minutes |
| `suddenImprovement` | 40 | 50% faster than the player's best of at least 5 runs |
| `movedTogether` | 0 | Like `similarTrack`, but at the same time. Friends run together, so admins only see it |
| `missingStartCode` | 0 | The app did not announce the start. That is normal without a connection |

Admins can raise the two at 0. Runs of a suspended player are always held. If scoring itself fails three times, the run is held too, so it is not lost.

## Choices
- **Comparing with earlier runs:** up to 200 runs that started within 1 km. Paths are compared every 5 s, shifted by up to 2 minutes, so a cut or noisy replay is still found. Running the same route again at another pace is not a replay: over 3 km, 4% difference is enough.
- **A copy of someone else's run is held, not rejected.** The thief may have uploaded first, so an admin approves the owner's run and revokes the other.
- **GPS time beats the phone's clock.** With a difference of over 2 minutes the whole run moves to GPS time before the rules look at it, so a changed clock can't fake a new day. A wrong clock alone is no proof of cheating.
- **A slow car looks like a bike.** Without steps it counts like a ride and is not held, because honest riders forget to switch the activity.
- **A deleted run can't be sent again.** `accepted_runs` keeps a fingerprint and the times, but no location.
- **Each run keeps the rules it was scored with**, in `run_results.rules`. Changing a limit never changes old results.
- An approved run is scored again with the current map, so it can't undo what happened while it waited.
- Revoking a counted run gives the land back, except hexes someone changed since. Visited points and route bandwidth stay.

## Known gaps
- **No Play Integrity check.** A changed app can send an invented recording with believable noise and steps.
- **E-bikes recorded as bikes** look the same.
- **Part run, part bus.** The steps of the running part hide the ride. Stretches over 25 km/h capture nothing, but slow ones count. Looking for fast stretches without steps would find them.
- A phone carried by someone else can't be told apart.
- Steps come from the phone or watch and can be forged.

## Privacy
Recordings show where someone lives. Only the player and, for a held run, an admin can read one. How long they are kept is not decided.

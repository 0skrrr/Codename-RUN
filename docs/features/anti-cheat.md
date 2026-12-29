# Anti-cheat

Status: proposed. Nothing here is built yet. All thresholds are starting values to tune with real recordings.

## Goal
Cheating can't be fully stopped. The goal is to make it more work than actually running, without punishing honest players. A false accusation is worse than an occasional missed cheat.

## Threats
| Cheat | Effort | Main signal | Expected detection |
|---|---|---|---|
| Car or public transport | none | speed, acceleration, no steps | high, lower in slow traffic |
| Bike or scooter recorded as a run | none | steps and cadence against speed | high with motion data, weak without |
| E-bike or e-scooter recorded as unpowered | none | constant speed, also uphill | low, the biggest gap |
| Mock-location app | low | system flag, no matching movement | high for common apps, low on rooted phones |
| Edited or downloaded GPX file | low | files are not accepted | high |
| Forged API request | medium | app attestation, one-time run code | medium to high |
| Replay of an old run | medium | similarity to earlier tracks, including other players' | high for exact copies, lower with added noise |
| Generated realistic track | high | noise too smooth, steps and altitude don't fit | medium |
| Hardware GPS spoofer | high | sensors and location disagree | low |
| One runner with several accounts or phones | low | same track at the same time | similarity is detectable, intent is not (friends run together) |
| Phone carried by someone else | low | differs from the player's usual pattern | almost impossible to prove |

## What the phone sends
Location, accuracy, speed, altitude, timestamps, the mock-location flag (Android `isMock`, iOS 15+ `isSimulatedBySoftware`), steps and the activity recognised by the system. The phone never decides the result, and everything it sends can be forged.

## Recognising activities
The player declares the activity and the server verifies it.

| Activity | Signal | Confidence |
|---|---|---|
| Running, walking | steps and cadence | high |
| Cycling | system recognition, smooth speed, no steps | good |
| Cross-country skiing | rhythm, snow, season, route | medium |
| Inline skates | regular side-to-side pushes | medium to low |
| Kick scooter, skateboard | one-legged pushes, vibration | low, easily confused |

- iOS and Android recognise only walking, running, cycling and vehicles. The rest must be derived from speed and motion.
- Where the phone is carried changes the signal.
- The more an activity earns, the stronger the evidence it needs.
- A speed limit alone is not enough: a bike at 12 km/h looks like a brisk runner.

## Teleports
**Within a run**
- A single outlying point is a GPS error and is dropped.
- A lasting jump splits the track. The gap captures nothing.

**Between runs**

Required speed = distance from the end of one run to the start of the next, divided by the time between them.

| Required speed | Result |
|---|---|
| up to 300 km/h | fine (car, train) |
| 300–1,000 km/h | possible flight, only if distance and time allow it |
| over 1,000 km/h | impossible, rewards are held |

Example: Zlín to India is roughly 6,000 km. An hour later it is impossible, the next day it is a holiday.

- Compare by recording time, not upload time, or offline runs create false teleports.
- Ignore short distances, where GPS error dominates.
- We can't know which of the two runs is fake, so both are reviewed.
- Slowly moved fake locations pass this check. Steps and the mock-location flag must catch those.

## Server pipeline
1. **Hard rules:** teleport, impossible speed, future timestamps, duplicate track. The affected part doesn't count.
2. **Suspicion score:** weak signals add up. One weak signal never decides alone.
3. **Checks over time:** sudden improvement, matching tracks between accounts, player reports.

## What happens to a suspicious run
- **Clearly impossible:** the part doesn't count and the player sees a generic reason.
- **Suspicious:** the run is saved, but no territory changes hands until it is reviewed.
- **Repeated:** the account is limited and reviewed by a person. No automatic bans.

Tunnels, forests and tall buildings break GPS, and running with a stroller can break step data. These must not look like cheating by default.

## Protection built into the game rules
- **Hexes:** H3 resolution 12 has about a 10 m edge, similar to GPS error in a city, so resolution 11 is safer. Points with poor accuracy capture nothing.
- **Strategic points:** one visit per run at most, and the cooldown applies to attackers too.
- **Trade routes:** a daily limit and a falling benefit for repeating the same segment.
- **Offline runs:** compare the phone clock with GPS time and a monotonic clock, run cooldowns on server time, limit how old an upload can be.

## Privacy
- Tracks reveal where a player lives. Recording needs consent, and the area around home must be hidden from others.
- Raw tracks need a retention limit. [architecture.md](../architecture.md) currently keeps them without one.

## Rollout
- **First version:** our own recorder only, mock-location flags, steps, hard rules, no reward for gaps, one-time run code, raw data stored for later re-validation.
- **Before public launch:** Play Integrity and App Attest.
- **Later:** comparing accounts, a score tuned on real data, smartwatch import.

## Open questions
- How long are raw tracks kept?
- Who reviews held runs, and how fast?
- Does a run started offline, without a one-time code, earn less or only get checked more strictly?

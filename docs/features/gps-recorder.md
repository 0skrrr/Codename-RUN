# GPS recorder prototype

Status: built, not yet tried on a real phone. Code lives in `prototypes/gps-recorder`.

## Goal
Find out whether Expo can record a run reliably with the screen off and without a connection, and collect labelled recordings for activity detection.

## What it does
- The tester picks an activity and presses start. E-bike, e-scooter and vehicle are included on purpose, as examples of what a cheat looks like.
- Location is written to SQLite on the phone as it arrives, so it needs no connection and survives the app closing.
- If the app was closed during a recording, opening it continues the same recording.
- Finished recordings can be shared as JSON or deleted. Nothing is ever uploaded by the app.

## What is recorded
| Data | Android, screen off | iOS, screen off |
|---|---|---|
| Location, accuracy, speed, altitude, heading | yes | yes |
| Phone time next to GPS time | yes | yes |
| Steps | total catches up when the app is opened | read afterwards, per minute |
| Movement type from the system | paused | paused |
| Mock-location flag | yes | not provided by Expo (`null`) |

This table comes from reading the source of expo-location 58.0.24 and expo-sensors 58.0.5. It still has to be confirmed on phones.

## Findings so far
- **Accelerometer data can't be collected with the screen off on Android**, because expo-sensors pauses when the app goes to the background. Telling inline skates, kick scooters and skateboards apart will probably need our own native module. The prototype therefore leaves the accelerometer out.
- Android steps taken after the system kills the app are lost until it is opened again.
- Recording started by the player doesn't need the "always" location permission. A visible notification (Android) or location indicator (iOS) is enough.
- iOS stops recording if the player force-closes the app.

## Decisions
- **Raw data is kept unfiltered,** including inaccurate points and wrong clocks, because cheating rules will be tuned on it. Only the distance on screen skips points with accuracy worse than 50 m.
- **Tracks are private:** Android cloud backup is off, only one export file exists at a time, and deleting a recording removes its points.
- **Metro watches the root `locales/` folder** so that the app uses the shared translation files.
- **Own pnpm workspace file and lockfile,** because the root workspace is still in the open map PR. Once that merges, delete both files here and install from the root.

## How to run it
Expo Go can't record in the background, so the app must be built. Use a release build for outdoor tests, because a debug build loads its code from the computer.

With Android Studio installed and a phone connected by USB:
```bash
cd prototypes/gps-recorder
pnpm install
pnpm android --variant release
```

Checks: `pnpm test` and `pnpm typecheck`.

## Phone test checklist
1. Ten minutes with the screen on.
2. Thirty minutes with the screen off, phone in a pocket.
3. Thirty minutes in airplane mode.
4. Close the app from the recent apps list during a recording, then reopen it.
5. The same route by bike and by car.

For each, write down the phone model, battery used, longest gap and whether the distance fits.

# 0005. Rust for the app and the server

Status: proposed (the app in Rust is accepted; the framework and the server language are not)
Date: 2026-12-30

Replaces [0004](0004-typescript-everywhere.md) once accepted.

## Context
Oskar decided that the real app is written in Rust, for speed. It must run on Android, with Samsung Galaxy phones first, and on macOS, Windows and Linux. Garmin watches need their own app. iPhone is out of scope for now.

## Decision
- **App (accepted):** Rust.
- **Framework (open):** `apps/client` is a thin Tauri 2 placeholder. One project builds all four platforms and can reuse the MapLibre map from the prototype. Nothing outside `apps/client` and the build jobs depends on it.
- **Server (proposed):** Rust with Axum in `apps/api`, so the app and the server share the types in `packages/api-contract` and, later, the game rules. It currently has a health check and a version check, so changing the language is still cheap.
- **Garmin:** a separate Connect IQ app in Monkey C in `apps/garmin`. Garmin watches do not run Rust apps from the store.
- **Tools stay in TypeScript:** the OSM pipeline, the map prototype and the release scripts.

## Alternatives considered
- **Rust core with a native Kotlin app and separate computer apps:** best access to Android features, but several interfaces to build and keep in step.
- **Node and TypeScript server:** faster to write for a team that knows it, but the shared types and rules would need a bridge from Rust.

## Consequences
- `apps/client` replaces `apps/mobile` if Tauri is chosen. The empty feature folders in `apps/mobile` stay until then.
- GPS recording with the screen off needs a Kotlin foreground service in either case.

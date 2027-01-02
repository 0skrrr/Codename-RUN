# Bases

Status: built on the server. Numbers are [live settings](live-settings.md) under `rules.bases`.

- A player with at least 100 hexes can put one base on a hex of their own.
- Hexes within 500 m of the base don't fade. Rivals can still take them, except the base hex itself.
- The base stores goods and is where [trade routes](trade-routes.md) start and end.
- It can move again after 7 days. Moving closes the routes that start or end there, and returns goods on the way.
- It can't stand in the player's private zone, because everyone sees bases.

`PUT /v1/base` with `{"hex": "…"}` places or moves it. Code: `apps/api/src/features/bases`.

## Not built
Upgrades, defence and attacks on a base.

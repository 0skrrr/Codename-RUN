# Strategic points

Status: built on the server. Numbers are [live settings](live-settings.md) under `rules.points`.

- A strategic point is a real place, such as a tower. Admins add, move and remove them in the [admin panel](admin.md). **A new server has none.**
- A run that passes within 30 m counts as one visit. A run visits each point once at most.
- The first visitor owns it at level 1. Each later visit adds a level, up to 3.
- A rival needs as many visits as the level to take it. Then it starts at level 1 again.
- A player's visits to the same point count once per 20 hours.
- Points don't fade. They add to the score, and a [trade route](trade-routes.md) can lead to one.

Code: `apps/api/src/features/strategic_points`.

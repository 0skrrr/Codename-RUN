# Territory

Status: built on the server. The numbers are starting values, every one is a [live setting](live-settings.md) under `rules.*`.

## Rules
- The map is H3 resolution 11: a hex is about 50 m across. Points less accurate than 25 m capture nothing.
- **Claim:** running through a free hex makes it yours with strength 1.
- **Strengthen:** running through your own hex adds 1, up to 3.
- **Wear down:** a rival's pass takes 1 away. The pass that reaches 0 takes the hex, with strength 1.
- **One change per day:** the same player changes the same hex again only after 20 hours. This counts from the end of the run, not from the upload.
- **Loops:** a closed loop claims the free hexes inside, up to 1,000 per run. It never touches a rival's hex. A gap of up to 50 m still closes the loop.
- **Fading:** a hex loses 1 strength after every 14 days without a visit, and is free again at 0. Hexes within 500 m of the player's [base](bases.md) don't fade, and nothing fades during a [holiday](players.md#holidays).
- **Cycling:** a ride counts 35% of a run. Three rides claim a free hex or wear down one strength.

## How it works
- The rules without input or output are in `packages/game-rules`, the database part in `apps/api/src/features/territory`.
- **Strength is stored in percent.** 100 is one step, so a ride can add 35 without rounding.
- **A loop is found by flooding the grid** from outside the run's hexes. What the flood can't reach is inside. This needs no polygon maths and handles loops that cross themselves. The limit fills from the path inwards, so a loop over the limit gets a band along its path.
- Only owned hexes are stored. `hexes` keeps the parent hex at resolutions 9 and 7, so a zoomed out map is a grouped count.
- `hex_changes` remembers what a run replaced. An admin who revokes a run gives back the hexes nobody has changed since.
- One lock (`game::lock`) makes runs count one after another. Two rivals who upload at once can't both take a hex.
- **The map answer has an `ETag`** made from a counter that grows with every change. An unchanged map costs an empty `304`.

## What others see
Who holds a hex and how strong it is, but never when it fades. That would show when the owner last ran there. A [private zone](players.md#private-zone) is left out completely.

## API
| Request | Answer |
|---|---|
| `GET /v1/territory?west&south&east&north&resolution` | Hexes in a box, grouped by owner. Resolution 11, 9 or 7, with boxes up to 0.25°, 3° or 20° |
| `GET /v1/hexes/{hex}` | One hex |
| `GET /v1/places?west&south&east&north` | Bases and strategic points |
| `GET /v1/standings` | Best players and your own place |

The types are in `packages/api-contract/src/territory.rs`.

## Not built
Clans, and standings for an area.

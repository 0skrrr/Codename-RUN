# Trade routes

Status: a small first form is built on the server. Numbers are [live settings](live-settings.md) under `rules.trade`.

## Rules
- **Goods:** every hex gives a player with a [base](bases.md) 1 unit a day, up to 5,000 in store.
- **Building a route:** a run of the kind `tradeRoute` from your base to someone else's base, or to a strategic point, in either direction. It may run on hexes that are already part of a route, from any player. Such a run claims no territory.
- **Bandwidth:** every hex of a route has its own. One run adds 200 units a day, up to 1,000. **The narrowest hex limits the route.** Other players can widen shared hexes, also with a run that doesn't connect anything.
- **Shipments:** at least 100 units, and no more in a day than the bandwidth. They move at 1 km/h.
- **Arrival:** the receiver gets the goods. The sender gets 50% on top, and 10% is shared by everyone who ran the route, by how often each did.
- A route's hexes lose 200 after 14 days without a run.
- A player has up to 5 routes. Closing one returns goods that are still on the way.

Only the player who built a route sees it as a route, with its shipments. Where someone runs regularly is private.

## How it works
- `trade_hexes` holds the bandwidth, shared by all routes that cross the hex. `trade_runners` counts who ran each hex.
- The game clock runs once a minute inside the API server. It fades hexes, makes goods and delivers shipments. Everything is calculated from stored times, so a server that was down catches up. `apps/worker` is not needed for this.

## API
| Request | Answer |
|---|---|
| `GET /v1/trade` | Goods, routes and shipments of the player |
| `POST /v1/trade/shipments` | Sends goods on a route |
| `DELETE /v1/trade/routes/{routeId}` | Closes a route |

The types are in `packages/api-contract/src/trade.rs`.

## Not built
Kinds of goods, prices, and routes across oceans.

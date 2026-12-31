# Players and clans

Status: the server can tell players apart. Everything else is an idea.

## Behaviour
- Each player has a colour on the map, a territory, possibly a base and strategic points.
- Players can join clans; clan territory is the sum of its members'.
- Competing and cooperating with people nearby is a core goal.

## Open questions
- Clan size limits, clan colours, leaving a clan with your territory.

## How the server knows a player
`POST /v1/players` creates a player and answers `{"playerId": "…", "token": "…"}`. The app calls it once, keeps the token in its private storage and sends it with every request. There is no name, e-mail or password. See [decision 0007](../decisions/0007-device-tokens-for-players.md).

- The server stores only a SHA-256 hash of the token. The token is 32 random bytes, so a slow password hash would add nothing.
- Runs are looked up by player and run ID together. Someone else's run looks the same as one that does not exist.
- nginx limits how fast one address can create players. The limit is in the kopcil7-server repository.
- **A lost token cannot be recovered.** After a reinstall the phone is a new player and cannot reach the old runs.

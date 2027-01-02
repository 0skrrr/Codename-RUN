# Players

Status: built on the server. Clans are an idea.

## Playing without an account
The app calls `POST /v1/players` once and gets a token. That is enough to play. Such a player has a number instead of a name, and loses everything with the phone. Admins can require an account with `rules.runs.isAccountRequired`.

## Accounts
An account is a name and a password. No e-mail is asked for, see [decision 0008](../decisions/0008-accounts-without-email.md).

- Creating one (`POST /v1/account`) keeps the player's runs and territory.
- Names have 3 to 20 letters, digits, spaces, `_`, `-` or `.`. `Žofie` and `žofie` are the same name.
- Passwords are hashed with Argon2id. Ten wrong tries for a name block signing in to it for 15 minutes.
- **The recovery code is shown once**, when the account is created. It sets a new password and is then replaced by a new code. An admin can make a new code for a player who lost it. Without either, the account is lost.
- Changing or recovering the password signs out every other device.
- Signing in on a phone that already played without an account switches to the account. The unnamed player's runs are not moved.
- `DELETE /v1/account` needs the password and deletes runs, territory and everything else at once.

## Tokens
- The server stores only a SHA-256 hash. The token is 32 random bytes, so a slow hash would add nothing.
- Tokens of a named account stop working after 180 days without use. Tokens without an account never do, because nothing could replace them.
- A watch gets its own kind of token, which can only send runs.
- Someone else's run looks the same as one that does not exist.

### In a browser
The [website](app.md#website) never sees its token. Its requests go to `/play/v1`, the same routes as `/v1`, behind a layer in `apps/api/src/features/website/session.rs`:
- The answers that carry a token (`/v1/players`, `/v1/sessions`, `/v1/account/recovery`) lose it, and the browser gets it as a cookie: `HttpOnly`, `Secure`, `SameSite=Strict` and only for `/play`.
- The cookie becomes the `Authorization` header that the routes read. An `Authorization` header sent by the page is ignored.
- Requests that change something are refused unless the browser says they come from the same address (`Sec-Fetch-Site`).
- The version check is skipped, because the website comes with the server. An open page reloads when the server was updated.

## Linking a watch
1. The watch asks for a link (`POST /v1/watch-links`) and shows the 7 character code for 10 minutes.
2. The player types it into the app (`POST /v1/watch-links/confirm`).
3. The watch collects its token once with its secret (`POST /v1/watch-links/claim`). Until the code is confirmed it gets `202`.

The app lists and removes watches under `/v1/watches`.

## Private zone
A circle of 200 m to 1 km around home where the player captures nothing and holds nothing. **The server moves the centre by a random distance before storing it**, so the middle of the empty circle on the map is not the address. Home always stays inside. Setting a zone releases the hexes in it. It can be set 3 times a day, because comparing many random circles would give the middle away.

## Holidays
Up to 30 days a year during which nothing fades. Ending one early gives the unused days back. Running during a holiday is fine.

## Reports
A player can report another for cheating or an offensive name. Admins see reports in the panel. A report never changes anything by itself.

## App versions
All requests except registering and the run storage of the first release need the header `x-codename-run-client: <platform>/<version>`. A missing or too old version gets `426`, and the app asks for an update.

## Limits in nginx
The server limits tries per name and per player. Limits per address belong in nginx, in the kopcil7-server repository: `/v1/players`, `/v1/sessions`, `/v1/account/recovery`, `/v1/watch-links` and `/v1/watch-links/claim`. The first three also exist under `/play/v1` and need the same limits.

## Not built
Clans, and choosing a colour.

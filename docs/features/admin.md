# Admin panel

A page on the server where admins run the game without a new release. It lives at `/admin/` under the server's path, for example `https://kopcil7.vps.creativniprojekty.cz/codename-run/admin/`.

| Page | What it does |
|---|---|
| Look, Messages and features, Texts, Game rules | Change [live settings](live-settings.md), with a preview for the look |
| Strategic points | Add, change and remove places |
| Runs to review, Reports, Players | Decide held runs, handle reports, suspend, rename, reset or delete players |
| Published versions | Every version of the settings, and a way back to each |
| Admins, Activity | Who has access, and who did what |

## Changing something
Edits stay in the browser tab until they are published, and the server checks them while they are made. **Review and publish** shows every difference first. A publish is refused when a value is not allowed, or when another admin published in the meantime; the edits are then kept and can be reviewed again.

Each publish is a new numbered version, never an overwrite. Undo and **Go back to this version** publish an old version again under a new number.

The preview of the look draws the app's own map (`apps/client/src/features/map`) with the app's own theme code, on the real town with made-up players. Around it are a few sample texts and buttons, not the whole app. The map is loaded only when the Look page opens, and one map is reused, because browsers allow only a few at a time.

## Access
There are two roles. Owners add and remove admins. Admins can do everything else.

### The first owner
On the server, with the same `DATABASE_URL` as the service:
```bash
codename-run-api invite-owner oskar https://kopcil7.vps.creativniprojekty.cz/codename-run/admin/
```
It prints a link that works once, for 24 hours. Whoever opens it chooses a password and connects an authenticator app. The command also helps an owner who lost the password or the phone, and cancels an earlier unused link.

Other admins get such a link from an owner, on the Admins page.

### How it is protected
- Passwords are stored as Argon2id hashes. Every sign-in also needs a six-digit code, and each code works once.
- After 10 wrong attempts in 15 minutes an admin's sign-in is blocked until the oldest is 15 minutes old. nginx also limits attempts per address.
- A session ends after 2 hours without use, and after 12 hours in any case. Its cookie is `HttpOnly`, `Secure`, `SameSite=Strict` and limited to `/v1/admin`.
- Every change must carry `Sec-Fetch-Site: same-origin`, which only the browser can set. That stops other sites from acting in an admin's name.
- Each change and its entry in the activity list are saved in one transaction. Looking at a held run is listed too, because tracks show where people live.
- Admin accounts are separate from player accounts.

### Deciding about runs and players
- The pages only call the functions of `apps/api/src/features/moderation`; the game owns the rules. What was decided and its entry in the activity list are saved together or not at all.
- A run that an admin counts can still be rejected, for example because it overlaps another run. The panel then says so and gives the reason.
- **Take back** undoes what a run changed on the map, except where someone has run since. Visits to strategic points and capacity added to trade routes stay.
- **Reset password** makes a new recovery code, never a password. The code is shown once and is not in the activity list.
- Deleting a player cannot be undone. The activity list keeps the player's name and number.

**Known limit:** the panel shares its address with the other projects on kopcil7. A security hole in one of them could act in the panel of a signed-in admin. An own subdomain would remove that risk.

## Code
- Server: `apps/api/src/features/admin`. Panel: `apps/admin`, TypeScript without a framework, like the player app.
- `apps/api/build.rs` puts the files of `apps/admin/dist` into the server program, so there is nothing else to deploy. Without them the server builds, but `/admin/` answers 404. A release build in CI fails instead.
- Texts are in `locales`, under `admin.`.

## Run it locally
```bash
pnpm --filter @codename-run/admin build
API_LISTEN_ADDRESS=127.0.0.1:3002 API_BASE_PATH=/ cargo run -p codename-run-api
cargo run -p codename-run-api invite-owner oskar http://127.0.0.1:3002/admin/
```
While changing the panel itself, `pnpm --filter @codename-run/admin dev` serves it at `http://localhost:5181` and reloads by itself.

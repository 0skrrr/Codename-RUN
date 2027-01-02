# 0007. Device tokens tell players apart

Status: proposed
Date: 2026-12-31

## Context
Runs show where people live, so nobody may read another player's runs. The sign-in method is not chosen, and it should not hold up storing runs.

## Decision
- The app registers itself once and gets a random token. The token is the only proof of who the player is.
- Tokens do not expire. The app has nothing else to prove itself with, so an expired token would lose the player's runs. This deviates from the short-lived tokens that `AGENTS.md` asks for.
- Only `features/players` knows about tokens. Everything else receives a player ID, so real accounts can replace tokens without changing runs.

## Alternatives considered
- **Google or Samsung sign-in:** works on several devices and survives a reinstall, but needs an outside account and a decision about which one.
- **E-mail and password:** needs e-mail sending, password resets and personal data.
- **A key pair on the phone:** the server would hold no secret at all, but every request must be signed. More work than this step needs.

## Consequences
- One player is one installed app. A second device or a reinstall is a new player until real accounts exist.
- Whoever gets the token can read and delete that player's runs. The app must keep it in private storage and send it only over HTTPS.
- Anyone can create players. nginx limits the rate and each player has a storage limit, but this does not stop a determined attacker from filling the disk. Real accounts are needed before a public launch.

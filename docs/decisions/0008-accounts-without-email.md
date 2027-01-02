# 0008. Accounts are a name and a password

Status: proposed
Date: 2027-01-02

Extends [0007](0007-device-tokens-for-players.md). Its tokens stay, but one player can now have several.

## Context
Without accounts, a lost phone means lost territory. The first public version needs a way to come back, on every platform including Linux and the web.

## Decision
- An account is a name and a password, hashed with Argon2id. It is optional and can be added to a player who already has territory.
- A recovery code replaces e-mail. It is shown once and works once.
- Every device gets its own token. Tokens of accounts expire after 180 days without use. Tokens of players without an account do not expire, as in 0007. This deviates from the short-lived tokens that `AGENTS.md` asks for: a phone must be able to upload a run after weeks without asking for a password.
- A watch token can only send runs.

## Alternatives considered
- **E-mail:** friendlier recovery, but needs a mail service and stores personal data.
- **Google or Samsung sign-in:** no password to remember, but needs an outside account, keys from Oskar and a browser step on computers. It can be added later next to the password.

## Consequences
- We store no contact data, so we also can't reach a player.
- A player who loses the phone, the password and the code needs an admin.
- People can make many accounts. Similar runs show up in [anti-cheat](../features/anti-cheat.md), and nginx limits how fast one address creates players.

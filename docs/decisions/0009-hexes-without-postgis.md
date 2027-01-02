# 0009. Hexes in plain PostgreSQL, without PostGIS

Status: proposed
Date: 2027-01-02

Replaces the PostGIS and Redis parts of [0002](0002-postgres-postgis-h3.md). PostgreSQL and H3 stay.

## Context
0002 expected PostGIS for most questions. With H3 computed in Rust, the questions left for the database are "which rows are in this box" and "how far apart are two points".

## Decision
- The `h3o` crate turns positions into hexes. The database stores the hex as a `bigint`.
- Positions are PostgreSQL's own `point` type with a GiST index, which answers box searches.
- Distances of a few kilometres use one small SQL function that treats the earth as flat.
- The server scores runs itself, one at a time, in one transaction each. There is no worker and no Redis.

## Alternatives considered
- **PostGIS:** more exact and more powerful, but an extension to install, update and back up for two simple questions.
- **h3-pg:** hex functions inside SQL. Another extension, and the rules are in Rust anyway.

## Consequences
- Any PostgreSQL works, also the one on a developer's computer.
- Boxes can't cross the date line, and distances get worse close to the poles.
- One run at a time is enough for thousands of runs a day. More would need a lock per area.

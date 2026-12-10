# Finding 05 - Database authentication pulls the `rsa` and `md-5` crates

| Field           | Value                                        |
| --------------- | -------------------------------------------- |
| Priority        | Low (author's proposal)                      |
| Type of fix     | Research first; then probably wait upstream  |
| Quantum-related | Partly (`rsa`)                               |
| Status          | Not started. No issue                        |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The `sqlx` drivers bring two crates for the database servers' password exchange methods:
`rsa` 0.9.10, which has an open advisory (the Marvin attack, a timing side channel), and
`md-5`. Nobody has checked which of these code paths the tracker reaches.

## Where

- `sqlx-mysql` pulls `rsa` 0.9.10. `sqlx-mysql` and `sqlx-postgres` pull `md-5` 0.10.6.
- `compose.qbittorrent-e2e.mysql.yaml:34` starts the MySQL server with
  `mysql_native_password`. Test use only.

## Risk

Unknown until the paths are known. The usual case is that RSA is used to send the password only
when the connection has no TLS, so [finding 01](01-database-tls-not-enforced.md) may remove
most of the exposure. This is the author's expectation, not a checked fact.

## Ideas for the fix

- Research: read the `sqlx` authentication code and say which method each supported server
  version uses, with and without TLS.
- Document which server configuration avoids the RSA and MD5 paths (for example SCRAM-SHA-256
  for PostgreSQL).
- Wait for `sqlx` to move to `rsa` 0.10 or later; the dependency updater then picks it up.
- Check whether the advisory needs an entry in `deny.toml`, which has no advisory policy today
  (see [finding 10](10-build-and-release-supply-chain.md)).

## Evidence

- S13: the advisory lists `rsa` `>=0.10.0` as patched; the lock file has 0.9.10.

## Not verified

- Which authentication paths use `rsa` and `md-5`.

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
`md-5`. The MySQL path is known (see [Where](#where)); the `md-5` paths were not checked.

## Where

- `sqlx-mysql` pulls `rsa` 0.9.10. `sqlx-mysql` and `sqlx-postgres` pull `md-5` 0.10.6.
- `sqlx-mysql` 0.8.6, `src/connection/auth.rs`: for the `sha256_password` plugin (line 29) and
  for the full authentication of `caching_sha2_password` (line 54), `encrypt_rsa` encrypts the
  password with the server's RSA public key. It does so only when the connection has no TLS
  (lines 140-143); inside TLS it sends the password as it is.
- `compose.qbittorrent-e2e.mysql.yaml:34` starts the MySQL server with
  `mysql_native_password`. Test use only.

## Risk

For MySQL without TLS, the password is protected only by RSA, which is quantum-vulnerable and
is the algorithm of the open advisory. This is a quantum-vulnerable path outside TLS. With TLS
the RSA path is not used, so [finding 01](01-database-tls-not-enforced.md) removes this
exposure for every operator who chooses a mode that requires TLS. The risk of the `md-5` paths
is unknown until they are read.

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

- Which authentication paths use `md-5`, in MySQL and in PostgreSQL.

---
semantic-links:
  related-artifacts:
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md
---

# Preliminary cryptography inventory

This is the list of every place where the tracker uses cryptography, as found in a first pass.
It is a snapshot, not a maintained document. The places that need a decision have their own
file in [findings/](findings/); the places that need no action are described here, so the audit
shows what was checked and found fine.

- Commit: `5664eb176` (`develop`, 2026-12-09).
- Method: a text search of first-party code by a subagent (Claude Haiku 5.5), the dependency tree
  from `cargo tree --offline --locked`, and the `rustls` 0.23.46 and `sqlx` 0.8.6 sources in the
  local cargo registry.
- Later change: on 2026-12-10 the lock file of `develop` has `rustls` 0.23.47. The three files
  this audit cites (`src/crypto/aws_lc_rs/mod.rs`, `src/crypto/aws_lc_rs/sign.rs` and
  `src/server/hs.rs`) are identical in 0.23.46 and 0.23.47, compared with `diff` in the local
  cargo registry. The feature list in `Cargo.toml` is also the same.
- The versions in this document are those of the commit above. On 2026-12-10 the lock file of
  `develop` also has `rand` 0.10.5 where this document says 0.10.4; the `rand` source was not
  compared.
- Checked by hand by the author (Claude Fable 5.2): the TLS provider and key exchange groups, the
  cookie cipher, the database URL, and how the `Containerfile` builds the shipped binary.
- Not done: no handshake against a running tracker, no build. Line numbers are those of the
  commit above.

"Quantum-vulnerable" below means: breakable by a quantum computer that runs Shor's algorithm,
which is the case for RSA and elliptic-curve algorithms and not for symmetric ciphers and hashes
of 128 bits or more.

## Inventory

Row 7 describes the tracker after the audit. It selects the explicit-tick
MAC in the [ID package](../../../../packages/udp-connection-id/README.md).
The OS supplies one random 256-bit key per process. Restart resets the clock
and key. The longest lifetime and shared quantum fix the tick width
and leave 48 to 63 tag bits with the default minimum. The configured
minimum can move the lower boundary.
Verification evaluates one HMAC and compares in constant time. The package
also provides the LRW and bucketed MAC constructions for other callers.

| #   | Where                            | Algorithm and library, at the commit above                               | Quantum-vulnerable         | Finding                                                                                                          |
| --- | -------------------------------- | ------------------------------------------------------------------------ | -------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| 1   | HTTPS: HTTP tracker and REST API | `rustls` 0.23.46, `aws-lc-rs` 1.19.0, TLS 1.2 and 1.3, default settings   | Yes, key exchange          | [02](findings/02-tls-provider-implicit-and-hybrid-not-preferred.md), [03](findings/03-minimum-tls-version-not-decided.md) |
| 2   | Health check API                 | No TLS option                                                            | Nothing to migrate         | [11](findings/11-health-check-api-has-no-tls.md)                                                                 |
| 3   | TLS certificates                 | Supplied by the operator; docs and fixtures use RSA-2048                  | Yes, signatures            | [06](findings/06-documentation-recommends-rsa-2048-certificates.md)                                              |
| 4   | Outbound HTTP clients            | `reqwest` 0.13.5 on `rustls` and `aws-lc-rs`                              | Yes, key exchange          | [02](findings/02-tls-provider-implicit-and-hybrid-not-preferred.md)                                              |
| 5   | MySQL and PostgreSQL connections | `sqlx` 0.8.6 on `native-tls` 0.2.18 and OpenSSL; no TLS mode set          | Yes; also weak classically | [01](findings/01-database-tls-not-enforced.md), [04](findings/04-database-driver-uses-openssl.md)               |
| 6   | Database authentication          | `rsa` 0.9.10 and `md-5` 0.10.6, pulled by `sqlx`                          | Partly (`rsa`)             | [05](findings/05-database-authentication-pulls-rsa-and-md5.md)                                                   |
| 7   | UDP connection ID | TMAC with HMAC-SHA-256 over the endpoint and full tick (default quantum 1 s) | No | [09](findings/09-udp-connection-cookie-construction.md) |
| 8   | HTTP tracker authentication keys | 32 random alphanumeric characters, stored in plain text                   | No                         | [08](findings/08-http-tracker-keys-stored-in-plain-text.md)                                                      |
| 9   | REST API access tokens           | Chosen by the operator, compared in constant time with `subtle` 2.6.1     | No                         | [07](findings/07-rest-api-token-recommendations.md) (documentation, and the token leaves the URL)                |
| 10  | Releases and CI                  | No signatures or attestations; images and actions referenced by tag       | Nothing to migrate         | [10](findings/10-build-and-release-supply-chain.md)                                                              |
| 11  | Info-hash                        | SHA-1, 20 bytes, received from clients                                    | No                         | None. No action                                                                                                  |
| 12  | Random numbers                   | `rand` 0.10.4 thread generator                                            | No                         | None. No action                                                                                                  |
| 13  | CI-only tools                    | PBKDF2-HMAC-SHA512 and SHA-1 in the qBittorrent end-to-end tool           | No                         | None. No action                                                                                                  |

First-party code has no signatures, no JWT, no AEAD encryption, no password hashing for the
tracker itself, and no direct use of RSA, ECDSA, Ed25519 or X25519.

## Checked, no action needed

Sources are cited by their ID in the [EPIC sources list](EPIC.md#sources).

### REST API token comparison

- Tokens are defined by the operator in `[http_api.access_tokens]` and kept as `SecretString`.
- They are compared in constant time over all configured tokens:
  `packages/axum-rest-api-server/src/v1/middlewares/auth.rs:160-168`. The token length is
  observable.
- The comparison is fine. What the documentation recommends, and the removal of the token from
  the URL, are [finding 07](findings/07-rest-api-token-recommendations.md).

### Info-hash

- A 20-byte SHA-1 value that clients send (`packages/udp-protocol/src/common.rs:27`). The tracker
  does not compute it and uses it as an identifier.
- SHA-1 is fixed by BitTorrent v1: the info-hash is the 20-byte SHA-1 hash of the info value
  (S15). Version 2 uses SHA-256, is still a draft, and truncates the hash to 20 bytes for
  trackers (S16).
- No BitTorrent v2 support was found. Supporting it is a feature, not a cryptography fix.

### Random numbers

- Security-sensitive values (the cookie key and the authentication keys) come from
  `rand::rng()` in `rand` 0.10.4, which the `rand` documentation describes as a
  cryptographically secure generator seeded from the operating system. The `rand` source was not
  read.
- UUID version 4 is used for request identifiers, which are not secrets.

### Symmetric ciphers and hashes in general

- They need no post-quantum change. NIST symmetric primitives with at least 128 bits of
  classical strength are believed to meet at least post-quantum category 1 (S1, section 4.1.3).

### CI-only tools

- `src/console/ci/qbittorrent_e2e/qbittorrent/config_builder.rs:119-128` builds the qBittorrent
  WebUI password hash with PBKDF2-HMAC-SHA512, 100,000 iterations, in the format qBittorrent
  requires.
- `src/console/ci/qbittorrent_e2e/torrent_artifacts.rs` computes SHA-1 piece hashes and
  info-hashes for test torrents.

## Not confirmed

- The TLS version and key exchange group a running tracker negotiates.
- Which database authentication paths use `rsa` and `md-5`.
- That no other code hashes keys or supports SHA-256 info-hashes under a name the search missed.
- The behaviour of the `cargo-binstall` installer's own integrity checks.

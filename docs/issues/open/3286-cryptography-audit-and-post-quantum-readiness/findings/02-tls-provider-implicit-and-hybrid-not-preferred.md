# Finding 02 - The TLS crypto provider is chosen by accident and the hybrid key exchange is not preferred

| Field           | Value                                              |
| --------------- | -------------------------------------------------- |
| Priority        | Medium (author's proposal)                         |
| Type of fix     | Our change: a feature flag and a few lines of code |
| Quantum-related | Yes. This is the main post-quantum item            |
| Status          | Not started. No issue                              |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Update of 2026-12-22 (issue #3326)

Issue #3326 updates `rustls` from 0.23.47 to 0.23.49 and moves the tests from `ring` to
`aws-lc-rs`. The sections below describe `rustls` 0.23.46 and were not rewritten. With 0.23.49:

- **Problem 2 changes.** `X25519MLKEM768` is the first default group of the `aws-lc-rs` provider,
  no longer the last, and the server ranks the groups instead of following the client's order:
  post-quantum groups, then `secp384r1`, then the others. The spec of issue #3326 describes the
  ranking and records the handshakes observed on a running tracker.
- **Idea 2 no longer works.** The `prefer-post-quantum` feature "is now obsolete and has no effect"
  (`rustls` 0.23.49, `src/lib.rs`), so enabling it pins nothing.
- **The test part of idea 3 is done.** The tests of the four Axum server crates install
  `aws-lc-rs`. The statement in "Where" that test code installs `ring` is out of date.

Still open:

- Selecting the provider in production code (problem 1).
- Pinning the group preference in first-party code. It is now a default of the `rustls` version in
  `Cargo.lock`, so a later dependency change could undo it unnoticed.
- A test that fails when the provider or the preferred group changes (idea 4).

## Problem

Two things, in the HTTP tracker, the REST API and the outbound HTTP clients:

1. No production code selects the TLS crypto provider. The shipped binary uses `aws-lc-rs` only
   because `reqwest` enables that feature of `rustls`. A dependency change could switch it to
   `ring`, which has no ML-KEM, without anyone noticing.
2. The binary supports the post-quantum hybrid group `X25519MLKEM768` but lists it last. A
   client that prefers it should get it; a client that has no preference gets a classical group.
   Our own outbound clients offer it last.

## Where

- `packages/axum-server/src/tls.rs:30-44`: `RustlsConfig::from_pem_file(cert, key)`, with no
  versions, cipher suites or groups set.
- Every workspace package declares `axum-server` with `tls-rustls-no-provider`. No production
  code calls `install_default()`.
- `Containerfile:180`: `cargo build --release --package torrust-tracker --bins`. In that build
  `rustls` has the features `aws-lc-rs`, `std` and `tls12`. `prefer-post-quantum` is off.
- Test code installs `ring`: `packages/axum-rest-api-server/src/server.rs:620` and
  `packages/axum-http-server/src/server.rs:722`, because test builds enable both providers.
- Outbound clients: `reqwest` with default features (`rustls`, `__rustls-aws-lc-rs`) in the root
  package, `packages/tracker-client`, `packages/rest-api-client`, `console/tracker-client` and
  the server packages. No client disables certificate verification.
- `rustls` 0.23.46, `src/crypto/aws_lc_rs/mod.rs`: without `prefer-post-quantum` the default
  groups are X25519, P-256, P-384 and then `X25519MLKEM768`. `src/server/hs.rs` (about line
  564): the server walks the client's group list in the client's order.

## Risk

Traffic recorded today with a classical key exchange can be decrypted later by a quantum
computer ("harvest now, decrypt later"). For a tracker this exposes announce traffic, HTTP
tracker authentication keys (they travel in the URL path) and REST API tokens.

## Ideas for the fix

1. First, record a runtime baseline: a handshake against a running tracker (for example
   `openssl s_client`, OpenSSL 3.5 or later) that shows the negotiated protocol version and
   group. Everything above was read from source and **not tested at runtime**.
2. Enable the `prefer-post-quantum` feature of `rustls` in the workspace.
3. Call `CryptoProvider::install_default` with `aws-lc-rs` once, at startup, in first-party
   code. Do the same in tests, so tests and the shipped binary use the same provider.
4. Add a test that fails if the provider or the first group changes. Open point: could the
   baseline itself become that test, so a dependency update that drops the hybrid group fails
   CI?
5. Keep the classical groups enabled as a fallback. Only the preference changes.
6. Open point: the NSA advisory (S3) also asks to remove weaker elliptic curves and deprecated
   Diffie-Hellman groups from the key exchange preferences, and to leave no classical defaults
   in place. The current classical defaults are X25519, P-256 and P-384. The specification
   decides which of them stay, against idea 5; the maintainer has not decided it.

## Evidence

- S1: key establishment in interactive protocols such as TLS has priority, because recorded
  traffic can be decrypted later.
- S4 defines `X25519MLKEM768` for TLS 1.3. S5 standardizes ML-KEM. S1 allows hybrid
  constructions.
- S7, crate features: `prefer-post-quantum` makes the `aws-lc-rs` provider prioritise
  `X25519MLKEM768`. It is on by default in `rustls` and off in our build, because default
  features are off.
- S8: `install_default` sets the provider for the process. `rustls` 0.23.46 `src/crypto/mod.rs`,
  `from_crate_features`: no provider is chosen when two providers are enabled.

## Not verified

- The TLS version and group a running tracker negotiates.
- The size of the hybrid handshake and its effect on old network equipment. It is larger than a
  classical one because it carries an ML-KEM key and ciphertext next to the X25519 share.
- A flaw in ML-KEM would not expose traffic that used the hybrid group, because X25519 still
  protects it. This is why the idea is the hybrid group and never a pure post-quantum group.

# Finding 04 - The database driver uses a second TLS library (OpenSSL)

| Field           | Value                                   |
| --------------- | --------------------------------------- |
| Priority        | Low (author's proposal)                 |
| Type of fix     | Switch a crate feature                  |
| Quantum-related | Yes, indirectly                         |
| Status          | Not started. No issue                   |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The HTTP servers and clients use `rustls` with `aws-lc-rs`. The database driver uses
`native-tls`, which is OpenSSL on Linux. The tracker therefore has two TLS libraries with
separate settings, and whatever is decided for `rustls` (provider, hybrid group, minimum
version) does not apply to database connections.

## Where

- `packages/tracker-core/Cargo.toml:35` and four other packages: `sqlx` with
  `runtime-tokio-native-tls`.
- `sqlx-core` pulls `native-tls` 0.2.18 and `openssl` 0.10.82.
- `Containerfile:24` installs `libssl-dev`.

## Risk

Low by itself. It is a maintenance and consistency problem: the post-quantum behaviour of
database connections depends on the OpenSSL version of the container image, not on our code.

## Ideas for the fix

- Change the `sqlx` features to `runtime-tokio` plus `tls-rustls-aws-lc-rs`. Do not use
  `runtime-tokio-rustls`, which enables `ring`.
- Check whether anything else needs OpenSSL. If not, remove `libssl-dev` from the
  `Containerfile`.
- Do [finding 01](01-database-tls-not-enforced.md) first, so the trust settings are explicit
  before the library changes.

## Evidence

- S11: the features `tls-rustls-aws-lc-rs` and `runtime-tokio` exist in `sqlx` 0.8.6.

## Not verified

- Whether the current OpenSSL path already negotiates a hybrid group. With OpenSSL 3.5 or later
  it might, which would make this finding only about consistency.
- Whether `sqlx` on `rustls` trusts certificates the same way as on OpenSSL.

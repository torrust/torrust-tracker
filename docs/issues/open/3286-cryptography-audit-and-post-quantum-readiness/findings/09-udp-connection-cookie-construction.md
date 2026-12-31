# Finding 09 - The UDP connection cookie uses a 64-bit block cipher with no integrity check

| Field           | Value                                     |
| --------------- | ----------------------------------------- |
| Priority        | Low (author's proposal)                   |
| Type of fix     | Research first; maybe no change           |
| Quantum-related | No                                        |
| Status | Addressed by the [explicit-tick HMAC service](../../../../../packages/udp-connection-id/README.md) |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Resolution

The tracker implements the [lifetime and clock decision](../../../../adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md).
Section 8.4 TMAC authenticates the canonical client IP address, port and full
tick with HMAC-SHA-256 under a random process key. A 64-bit ID exposes the
low tick bits and carries a truncated tag. With the default one-second quantum, a 120-second window
uses seven tick bits and a 57-bit tag. All listeners share the width fixed
by the longest startup window in ticks, with a configurable tag minimum
that defaults to 48 bits. Assuming HMAC behaves
as a pseudorandom function, a fresh guess with the correct tick has ideal
success probability at most `1 / 2^tag_bits`.
Verification checks one candidate with one MAC. The historical analysis
and references below describe the audited revision. Current code is in the
connection ID package and the UDP core services.

## Problem

The UDP connection ID is one Blowfish block that encrypts the issue time plus a fingerprint of
the client address. Three points deserve a review:

- There is no integrity check (MAC). The tracker decrypts and accepts any value whose time is
  inside the validity window.
- The address fingerprint comes from `DefaultHasher::new()`, which has no secret key.
- Blowfish is an old cipher. With one 64-bit block per cookie its known weakness (many blocks
  under one key) may not apply, but nobody has written that down.

The 64-bit size is not a finding. BEP 15 fixes it.

## Where

- `packages/udp-core/src/crypto/cookie_cipher.rs`: `BlowfishLE` from `blowfish` 0.10.0, one
  8-byte block, 32-byte key from `rand::rng()`, wiped with `zeroize`.
- `packages/udp-core/src/container.rs:192`: one key per process. Not stored, not rotated. A
  restart invalidates all cookies.
- `packages/udp-core/src/connection_cookie.rs`: `gen_remote_fingerprint` with
  `DefaultHasher::new()`, combined with `wrapping_add`. The module documentation says there is
  no MAC and gives the authors' estimate of the forgery probability.
- Lifetime: 120 seconds by default (`packages/configuration/src/v3_0_0/udp_tracker.rs:59`).
- `connection_id_validation = "disabled"` turns the check off
  (`packages/configuration/src/v3_0_0/udp_tracker_server.rs:25-39`).

## Risk

The cookie exists to stop address spoofing, which would let someone use the tracker to send
traffic to a victim. A forged cookie defeats that. How likely a forgery is with this
construction was not calculated; the existing module documentation has an estimate that should
be reviewed.

## Ideas for the fix

- Research: write the threat model and check the forgery estimate.
- If a change is justified, the usual construction for a fixed 64-bit token is a keyed MAC over
  the address and a time window, truncated to 64 bits (for example SipHash or HMAC-SHA-256).
  It needs no decryption and no separate fingerprint.
- Decide whether the option that disables validation should stay.

## Evidence

- S14: the connection ID is a 64-bit integer, and it exists so that a client with a spoofed
  address does not receive it.
- S17: `DefaultHasher::new()` gives every instance the same state, so it has no secret key.

## Not verified

- The forgery probability. The proposed MAC construction has **no source yet**; it is the
  author's suggestion.

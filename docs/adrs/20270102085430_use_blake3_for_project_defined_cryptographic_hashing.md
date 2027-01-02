---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - .claude/skills/create-adr/SKILL.md
    - docs/issues/open/3286-cryptography-audit-and-post-quantum-readiness/cryptography-inventory.md
    - packages/udp-core/src/connection_cookie.rs
    - src/console/ci/qbittorrent_e2e/torrent_artifacts.rs
    - src/console/ci/qbittorrent_e2e/qbittorrent/config_builder.rs
    - "issue #3286"
    - contrib/dev-tools/containers/tests/test-mounted-no-persistence-configuration.sh
    - contrib/dev-tools/git/github-merge.py
---

<!-- skill-link: create-adr -->

# Use BLAKE3 for Project-Defined Cryptographic Hashing

## Scope

This is a root ADR. It sets the default for new cryptographic hashes across packages
where the project chooses the algorithm. The first planned use is the UDP tracker.
The same choice applies to other packages and to tools whose output format we control.

## Description

The [cryptography inventory](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/cryptography-inventory.md) lists SHA-1
and SHA-2 in the tracker workspace. A list of algorithms alone cannot tell us which ones
we can change. For example, the tracker receives a torrent's info-hash from a client, while
our end-to-end tests have to compute one when they create a torrent.

The UDP connection ID gives us a choice. The client returns the eight bytes the tracker
issued. The tracker chooses how to bind them to the client and the time of issue.
When this decision was made, the tracker on `develop` used `DefaultHasher` to fingerprint
the socket address and Blowfish to encrypt the combined fingerprint and issue time.

Two proposals under review when this decision was made show where the choice matters.
PR #3462 proposed the UDP connection ID design in
`20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md`.
It left the pseudorandom function (PRF) open.

The draft in PR #3464 used HMAC-SHA-256 for two jobs. The explicit-tick
(TMAC) and bucket (BMAC) variants authenticated the endpoint and the full tick. The LRW
variant computed a tweak from the endpoint alone. The tracker in that draft selected TMAC.

## Agreement

The maintainer made this decision on 2027-01-02 in a working session on the UDP connection ID.

Use **BLAKE3** for new cryptographic hashes whose algorithm the project chooses.
Use plain hashing for an unkeyed digest and **keyed BLAKE3** for a message authentication
code (MAC) or a PRF. Keyed mode takes a uniformly random 32-byte key.

On `develop` at the time of this decision, the UDP cookie used no HMAC-SHA-256.
The default applies immediately to new uses, including the proposed hashing of random
tracker keys if that work goes ahead. When the UDP connection ID package lands, use
keyed BLAKE3 in place of HMAC-SHA-256 for both the endpoint-and-tick MAC and the
endpoint tweak.

BLAKE3 is not a NIST or IETF standard. The project follows NIST and IETF guidance
where it fits. For a digest that only the project reads, we can choose the primitive
without coordinating a format change with clients.
[EPIC #3286](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/EPIC.md) plans a separate ADR
on choosing and replacing cryptographic algorithms. This decision settles the hash
and leaves that broader work open.

BLAKE3 combines hashing, keyed hashing and key derivation with a context string in one
primitive. It produces 256 bits by default and supports extendable output. For hashes we
choose, one family of operations simplifies review and testing across packages.

Speed matters because the tracker checks IDs on announce and scrape requests. BLAKE3
was designed for high throughput. When implementing the UDP change, report issuance and
verification times before and after the change for short inputs. Use the IPv4 TMAC
benchmark proposed in PR #3464 once available, measuring both functions with the same
inputs and settings. The decision stands regardless of the result.

### Existing and proposed uses

An existing digest stays until its owner has a reason to change it.

- The [container test](../../contrib/dev-tools/containers/tests/test-mounted-no-persistence-configuration.sh) uses SHA-256 to check database files across
  restarts and configuration changes.
- The [merge tool](../../contrib/dev-tools/git/github-merge.py) records the tree digest
  in the `Tree-SHA512` trailer.
- The [external snapshot rule](../external-snapshots/README.md) requires SHA-256 for copied files.
- [Finding 08](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/08-http-tracker-keys-stored-in-plain-text.md) proposes hashing
  HTTP tracker keys for storage. If adopted, hashing a long random tracker-generated key
  is a new use covered by this decision. The finding leaves the treatment of keys supplied
  by operators or of unknown origin open.

### Exceptions

- BitTorrent v1 fixes SHA-1 for piece hashes and the hash of the encoded info dictionary.
  BitTorrent v2 specifies SHA-256 for the info-hash.
- Passwords and other guessable secrets are outside this decision. Where one has to be
  stored, it needs a password hash.
- The end-to-end test writes a password verifier that qBittorrent reads. Its Web UI
  expects PBKDF2-HMAC-SHA-512. This use of `sha2` stays for compatibility.
- When checking a published archive or a pinned container image, use the digest the
  publisher supplies. Database authentication and TLS likewise follow their protocols.
- [Migration checksums](../../packages/tracker-core/migrations/README.md) must match the values
  that `sqlx` records and checks at startup.

### Alternatives Considered

**Keep HMAC-SHA-256 for UDP.** This would preserve the implementation and test vectors
proposed in PR #3464. BLAKE3 has its own keyed mode, so we can use it directly without
building a MAC around the hash.

**SipHash-2-4.** PR #3462 proposed this option for the LRW tweak. Its 128-bit key falls
short of the 256-bit key proposed for the tracker MAC. Using it for the tweak alone
would mean two keyed functions.

**Choose per package.** Each package could select a function for its own workload.
That would make each new package revisit the same choice, even when two packages need
the same operation. We prefer a shared default with a clear boundary at external formats.

### Consequences

- The UDP implementation needs test vectors for the new tags and tweaks. A restart
  already invalidates every issued ID, so the change needs no migration.
- For the constructions proposed in PR #3462, take the leading bits in big-endian order
  as Section 8.4 specifies for the two MAC variants. Use the leading 64 bits for the
  LRW tweak. This decision selects the keyed function and leaves the lifetime, clock
  quantum and ID layout to the UDP design.
- The UDP design and its index entry should cite this decision when they land.
  The implementation must update any documentation and startup messages that still
  describe the HMAC-SHA-256 draft.
- BLAKE3 adds a cryptographic dependency alongside SHA-1 and SHA-2, which the tests
  still need. The implementation records which audit the chosen crate has. If there is none,
  the maintainer decides before it is added.
- The implementation must choose the crate and features, wipe the key on drop and
  reassess the [deviation from the secrecy ADR](20261007085634_inject_the_udp_connection_cookie_cipher.md#deviation-from-the-secrecy-adr)
  when considering how to hold the new key.

### Affected Code

- [UDP connection cookies](../../packages/udp-core/src/connection_cookie.rs)
- [Torrent creation](../../src/console/ci/qbittorrent_e2e/torrent_artifacts.rs)
- [qBittorrent configuration](../../src/console/ci/qbittorrent_e2e/qbittorrent/config_builder.rs)

## Date

2027-01-02

## References

- [Cryptography audit, finding 09](../issues/open/3286-cryptography-audit-and-post-quantum-readiness/findings/09-udp-connection-cookie-construction.md)
- [PR #3462, UDP connection ID decision](https://github.com/torrust/torrust-tracker/pull/3462)
- [PR #3464, UDP connection ID implementation](https://github.com/torrust/torrust-tracker/pull/3464)
- [BLAKE3 specification](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf)
- [BLAKE3 reference implementation](https://github.com/BLAKE3-team/BLAKE3/tree/master/reference_impl) for reading the algorithm
  and checking test vectors. The choice of crate remains open.

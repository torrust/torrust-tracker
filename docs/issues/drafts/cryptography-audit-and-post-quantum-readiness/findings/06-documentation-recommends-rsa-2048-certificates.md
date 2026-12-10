# Finding 06 - The documentation shows RSA-2048 certificates, and post-quantum certificates are not usable everywhere yet

| Field           | Value                                              |
| --------------- | -------------------------------------------------- |
| Priority        | Low (author's proposal)                            |
| Type of fix     | Documentation now; wait for third parties later    |
| Quantum-related | Yes, signatures                                    |
| Status          | Not started. No issue                              |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The tracker loads whatever certificate the operator supplies, so the certificate algorithm is
not ours to choose. But our documentation example creates an RSA-2048 certificate with no note
about its lifetime, and RSA is on the deprecation schedule. There is also nothing the tracker
can do today about post-quantum signatures in certificates.

## Where

- `packages/configuration/src/v3_0_0/mod.rs:174`: the example creates an RSA-2048 self-signed
  certificate with an unencrypted key.
- Test fixtures: one self-signed RSA-2048 pair, copied in four packages under
  `tests/fixtures/https-health-check-{cert,key}.pem`. Valid until 2036. Test use only.

## Risk

Low today. A forged certificate needs a quantum computer at the time of the connection, unlike
recorded traffic, which can be decrypted later. This is why key exchange
([finding 02](02-tls-provider-implicit-and-hybrid-not-preferred.md)) goes before certificates.

## Ideas for the fix

- Documentation: keep the example, add a note that the key type is the operator's choice and
  that RSA and elliptic-curve certificates are deprecated after 2030.
- Do not recommend a specific replacement key type until there is a source for it.
- Private certificate hierarchies can already use post-quantum signatures:
  [AWS Private CA issues ML-DSA certificates](https://aws.amazon.com/about-aws/whats-new/2025/11/aws-private-ca-post-quantum-digital-certificates/)
  (announced 2025-11-10), and `rustls` 0.23.46 has ML-DSA signing keys in its `aws-lc-rs`
  provider (`src/crypto/aws_lc_rs/sign.rs`). Before recommending it, test that the tracker's
  build loads an ML-DSA certificate and key, and that clients can verify it.
- Public certificates are the part to watch: certificate authorities trusted by browsers and
  BitTorrent clients that issue ML-DSA certificates.
- The test fixtures need no change.

## Evidence

- S1, tables 2 and 4: RSA and ECDSA are deprecated after 2030 and disallowed after 2035. ML-DSA
  is the standard post-quantum signature.

## Not verified

- Which key type to recommend instead of RSA-2048. **No source yet.**
- Whether any public certificate authority issues post-quantum certificates.
- Whether the tracker's build of `rustls` loads and serves an ML-DSA certificate, and which
  clients verify one. Only the presence of the code in the `rustls` source was checked.

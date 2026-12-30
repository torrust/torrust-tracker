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
about its lifetime, and RSA is on the deprecation schedule. Whether the tracker can load and
serve a certificate with a post-quantum signature has not been tested.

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
- The NSA advisory (S3) names key types for root certificates: RSA 3072 or P-384, with RSA 2048
  only where legacy support needs it. The documentation example is not a root of a certificate
  hierarchy: it is a self-signed certificate for local testing. So the advisory is a source for
  the key types, not a rule for this example. The specification decides whether the note
  recommends them.
- Private certificate hierarchies can already use post-quantum signatures:
  [AWS Private CA issues ML-DSA certificates](https://aws.amazon.com/about-aws/whats-new/2025/11/aws-private-ca-post-quantum-digital-certificates/)
  (announced 2025-11-10), and `rustls` 0.23.47 has ML-DSA signing keys in its `aws-lc-rs`
  provider (`src/crypto/aws_lc_rs/sign.rs`). Before recommending it, test that the tracker's
  build loads an ML-DSA certificate and key, and that clients can verify it.
- Public certificates are the part to watch: certificate authorities trusted by browsers and
  BitTorrent clients that issue ML-DSA certificates.
- The test fixtures need no change.

## Evidence

- S1 (the October 2026 edition), table 2: ECDSA and RSA with at least 112 bits of classical
  security strength, and EdDSA with at least 128 bits, all carry the same transition:
  "Deprecated after 2030", "Disallowed after 2035". Table 4 gives the same two dates for
  finite-field and elliptic-curve Diffie-Hellman and for RSA key establishment. The text under
  table 2 says NIST will deprecate all quantum-vulnerable digital signature algorithms after
  2030. The dates do not differ by security strength in this edition.
- S1, table 3 lists ML-DSA and SLH-DSA as the post-quantum signature algorithms.
- S3, action 3 and its footnote: root certificates of RSA 3072 bits or P-384; 2048 bits may be
  needed for legacy support. Its appendix lists CNSA 1.0, where RSA needs at least 3072 bits and
  ECDSA uses P-384.

## Not verified

- Which key type to recommend instead of RSA-2048. S3 names RSA 3072 and P-384 for root
  certificates; whether that advice fits a self-signed test certificate is not settled.
- Whether any public certificate authority issues post-quantum certificates.
- Whether the tracker's build of `rustls` loads and serves an ML-DSA certificate, and which
  clients verify one. Only the presence of the code in the `rustls` source was checked.

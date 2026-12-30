# Finding 03 - The minimum TLS version is not a decision

| Field           | Value                                        |
| --------------- | -------------------------------------------- |
| Priority        | Medium (author's proposal)                   |
| Type of fix     | Our change: a default and an optional field  |
| Quantum-related | Yes                                          |
| Status          | Fix merged in pull request #3396 (issue #3357) |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

Issue: #3357. Its specification is
[`ISSUE.md`](../../../closed/3357-3286-tls-1-3-default-minimum-version/ISSUE.md). It settles the policy points this file
leaves open: where the setting lives, its name and how it is applied. It also holds the evidence about clients
and proxies, which leaves some clients unknown.

## Problem

The tracker accepts TLS 1.2 and TLS 1.3 because those are the `rustls` defaults, not because
anyone decided it. TLS 1.2 cannot carry the post-quantum hybrid key exchange, so every TLS 1.2
connection stays classical.

## Where

- `packages/axum-server/src/tls.rs:30-44`: no protocol version is set.
- `rustls` features in the shipped build include `tls12`.

## Risk

A client that negotiates TLS 1.2 gets no post-quantum protection, and nothing tells the
operator. Refusing TLS 1.2 has its own risk: old BitTorrent clients and monitoring tools that
only speak 1.2 stop working.

## Decided

- **TLS 1.3 is the minimum by default, with an optional setting that allows TLS 1.2 again**
  (maintainer, 2026-12-10).
- **It is done before the next tracker release.** If the release shipped accepting TLS 1.2,
  moving to 1.3 later would break operators' clients with no configuration change on their
  side. A major version is the right place for it.

## Ideas for the fix

- An optional field in the TLS configuration, for example `min_tls_version = "1.2"`, with 1.3
  as the default. It is additive, so the configuration schema does not break.
- Build the `rustls` server configuration in first-party code instead of using the one-line
  PEM loader, so the protocol versions can be set. It applies to the HTTP tracker and the REST
  API.
- Tests: a TLS 1.2 client is refused by default and accepted when the option allows it.
- Log a warning at startup when TLS 1.2 is allowed.
- Documentation and upgrade notes: say that TLS 1.2 clients stop working by default and how to
  allow them.
- Record the decision in an ADR.
- Later, a metric for the negotiated TLS version would show how many clients still use 1.2.

Why keep the option: TLS 1.2 is not broken today (`rustls` implements only its secure cipher
suites), and nobody has checked which BitTorrent clients lack TLS 1.3. Allowing 1.2 is then a
compatibility choice the operator makes knowingly.

Behind a reverse proxy there are two connections. The one from the client to the proxy uses
the proxy's TLS version and is not affected. The one from the proxy to the tracker is affected
only if the tracker listener has a `tls_config`: a proxy that connects to it with TLS 1.2 is
then refused by default. A proxy that forwards plain HTTP to the tracker is not affected.

## Evidence

- S4 defines the hybrid groups for TLS 1.3 only.
- S1 records that United States federal agencies must support TLS 1.3 by 2030-01-02.

## Not verified

- Which BitTorrent clients in use today lack TLS 1.3. The author expects clients on a recent
  OpenSSL or Java 11 or later to be fine, and clients that use the Windows system TLS on
  Windows 10 to be the risk. This is from memory, with no source.
- That `rustls` implements only secure TLS 1.2 cipher suites was not re-read in its
  documentation for this draft.

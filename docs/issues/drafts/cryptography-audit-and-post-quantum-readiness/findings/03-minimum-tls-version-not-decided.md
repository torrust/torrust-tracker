# Finding 03 - The minimum TLS version is not a decision

| Field           | Value                                        |
| --------------- | -------------------------------------------- |
| Priority        | Medium (author's proposal)                   |
| Type of fix     | Our change, after a decision (ADR)           |
| Quantum-related | Yes                                          |
| Status          | Not started. No issue                        |

Sources are cited by their ID in the [EPIC sources list](../EPIC.md#sources).

## Problem

The tracker accepts TLS 1.2 and TLS 1.3 because those are the `rustls` defaults, not because
anyone decided it. TLS 1.2 cannot carry the post-quantum hybrid key exchange, so every TLS 1.2
connection stays classical.

## Where

- `packages/axum-server/src/tls.rs:30-44`: no protocol version is set.
- `rustls` features in the shipped build include `tls12`.

## Risk

A client that negotiates TLS 1.2 gets no post-quantum protection, and nothing tells the
operator. Removing TLS 1.2 has its own risk: old BitTorrent clients and monitoring tools that
only speak 1.2 stop working.

## Ideas for the fix

- Option A: TLS 1.3 only. Simple, and removes the `tls12` feature.
- Option B: a configuration option for the minimum version, with 1.3 as the default.
- Either way, record the decision in an ADR.
- Before deciding, it would help to know how many real clients still use TLS 1.2. The tracker
  has no metric for the negotiated TLS version today; adding one is a possible first step.

The author has no recommendation yet. It depends on which clients operators must support.

## Evidence

- S4 defines the hybrid groups for TLS 1.3 only.
- S1 records that United States federal agencies must support TLS 1.3 by 2030-01-02.

## Not verified

- Which BitTorrent clients in use today lack TLS 1.3.

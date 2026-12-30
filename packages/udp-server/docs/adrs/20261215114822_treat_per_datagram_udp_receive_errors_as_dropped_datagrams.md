---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - packages/udp-server/src/server/launcher.rs
    - packages/udp-server/tests/server/platform_windows.rs
    - .github/workflows/platform-behaviour.yaml
    - docs/issues/closed/3366-udp-receive-loop-windows-recv-error/ISSUE.md
    - docs/issues/closed/3413-udp-receive-loop-windows-icmp-receive-errors/ISSUE.md
---

<!-- skill-link: create-adr -->

# Treat Per-Datagram UDP Receive Errors as Dropped Datagrams

> Amended: see [Amendments](#amendments).

## Scope

This is a package-local decision in `packages/udp-server/docs/adrs/`. It owns which errors of the
UDP socket's receive call end the receive loop and which do not. It does not define restarting a
listener that stopped.

## Description

The receive loop used to stop on any error returned by the socket's receive call. That is harmless
where an error means the socket is broken. It is not harmless where an error describes one
datagram. On Windows, receiving a datagram larger than the receive buffer
(`MAX_PACKET_SIZE`, 1496 bytes) fails with `WSAEMSGSIZE` (raw OS error 10040) instead of cutting the
datagram as Linux and macOS do. One such datagram from any sender stopped the UDP listener, and
nothing restarted it. The same holds for `WSAECONNRESET`, which Windows reports on a receive when an
earlier send met an ICMP "port unreachable".

## Agreement

The loop classifies each receive outcome as one of three cases:

- **Admit**: a datagram was received; process it.
- **Drop**: an error tied to one datagram; log it at debug level and receive the next datagram.
- **Stop**: any other error, and the end of the stream; end the loop and report the failure, as before.

The drop set is `WSAEMSGSIZE` (matched by raw OS error 10040, because the standard library gives it
no `ErrorKind`), the recoverable Windows ICMP-derived codes `WSAENETRESET` (10052),
`WSAENETUNREACH` (10051) and `WSAEHOSTUNREACH` (10065) (also matched by raw OS code, for the same
reason), `ConnectionReset` and `Interrupted`. A new member must satisfy one rule: after the error
the next receive blocks until a new datagram arrives. An error that can repeat without a new
datagram would make the loop spin at full CPU, so unknown errors stay fatal.

The codes 10040, 10052, 10051 and 10065 are compared on every platform, so unit tests on Linux
cover their classification. The `platform_windows` tests, run by the platform-behaviour workflow,
cover the real Windows behaviour of `WSAEMSGSIZE` only. The three added ICMP-derived codes have
classifier unit tests, not Windows integration tests, because the condition cannot be provoked on
demand; the reproduction limit is recorded in issue #3413's manual-verification evidence.

A dropped oversized datagram is lost, not cut and parsed as on Linux. This is accepted: the
datagram is larger than any valid request.

## Alternatives Considered

- **Enlarge the receive buffer.** Moves the limit without removing it; a larger datagram still
  stops the listener.
- **Drop every receive error.** Would spin at full CPU on a broken socket and hide the failure.
- **Restart the listener when the loop stops.** Useful for fatal errors, but it does not fix the
  cause here: the error is not fatal. It remains a separate question.

## Consequences

- One datagram cannot stop the listener on Windows.
- A Windows host drops a request larger than 1496 bytes that a Linux host would parse the first
  1496 bytes of.
- Dropped datagrams are logged at debug level only and are not counted. A counter would make the
  condition observable; it is not part of this decision.

## Date

2026-12-15

## Amendments

- 2026-12-28, [issue #3366](https://github.com/torrust/torrust-tracker/issues/3366): the related artifact that names the
  issue spec now gives its path under `docs/issues/closed/`, because the spec moved there when the issue got its number.
  The decision is unchanged.
- 2026-12-29, [issue #3413](https://github.com/torrust/torrust-tracker/issues/3413): the drop set gains three recoverable
  Windows ICMP-derived receive errors, each matched by raw OS code and each satisfying the membership rule above (ICMP
  feedback for one earlier outbound datagram, cleared by the receive call that reports it, so the next receive blocks for a
  genuine datagram and the loop cannot busy-spin): `WSAENETRESET` (10052, ICMP "time exceeded" for an earlier reply whose
  time-to-live expired in transit), `WSAENETUNREACH` (10051, ICMP "network unreachable") and `WSAEHOSTUNREACH` (10065, ICMP
  "host unreachable"). They are the same ICMP-derived family as the already-dropped `WSAECONNRESET`. The three-way
  classification and the membership rule are unchanged; only the set of per-datagram codes widens.
- 2026-12-30, [issue #3413](https://github.com/torrust/torrust-tracker/issues/3413): the related artifact that names the
  issue spec now gives its path under `docs/issues/closed/`, because the spec was archived there when the issue was closed
  (implementation PR #3433 merged). The decision is unchanged.

## References

- Rust issue [rust-lang/rust#55794](https://github.com/rust-lang/rust/issues/55794): Unix cuts the
  datagram, Windows returns an error.
- Tokio issue [tokio-rs/tokio#2017](https://github.com/tokio-rs/tokio/issues/2017): `WSAECONNRESET`
  from `recv_from`.
- ADR [Bound UDP request concurrency with a task-per-request ring](20260929181216_bound_udp_request_concurrency_with_task_per_request_ring.md).

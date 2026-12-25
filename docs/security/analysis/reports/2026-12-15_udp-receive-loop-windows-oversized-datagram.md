---
report-id: 2026-12-15_udp-receive-loop-windows-oversized-datagram
date-received: 2026-12-11
date-disclosed: 2026-12-15
status: fixed
severity: high
weakness: CWE-755 (improper handling of exceptional conditions)
component: packages/udp-server/src/server/launcher.rs
fix-commit: 536ec033724a258ab29c5f1d54e1c078a56d3e6d
fix-pr: 3294
issue-spec: docs/issues/closed/3366-udp-receive-loop-windows-recv-error/ISSUE.md
reported-by: da2ce7
review-cadence: on-recheck-condition
requires-recheck-when: the UDP receive loop changes how it handles receive errors, the receive buffer size changes, or the server is ported to a platform whose recv_from reports per-datagram errors not listed in is_per_datagram_receive_error
---

<!-- cspell:ignore rqfq pxmg -->

# UDP tracker on Windows stops serving after one oversized datagram

Advisory: [GHSA-rqfq-cwr6-pxmg](https://github.com/torrust/torrust-tracker/security/advisories/GHSA-rqfq-cwr6-pxmg).

## Finding

A review comment on pull request #3230 noted that the UDP size limit is not a cut on every
platform. Following it up showed that on Windows `recv_from` into the 1496-byte receive buffer
fails with `WSAEMSGSIZE` (os error 10040) for a longer datagram, where Linux and macOS truncate it.
The UDP receive loop treated every receive error as fatal, so one datagram larger than 1496 bytes,
sent by any remote host without authentication, stopped the UDP tracker listener until a restart.

## Maintainer assessment

- **Reproduced** on GitHub's `windows-latest` runner, at the socket level and with a real listener:
  before the fix the listener logged the receive error and stopped answering; after the fix it kept
  answering. Linux and macOS are not affected by the oversized datagram.
- **Severity assigned: high** (CVSS 7.5 on the advisory): remote, unauthenticated, low complexity,
  full loss of the UDP tracker's availability on Windows hosts. HTTP trackers and the REST API are
  not affected.
- **Affected:** every release up to and including `v3.0.0`, on Windows. No release contains the fix
  yet; the advisory names the fixing commit on `develop`.
- Full evidence: the [issue spec](../../../issues/closed/3366-udp-receive-loop-windows-recv-error/ISSUE.md)
  and its `manual-verification-evidence.md`.

## Action taken

The receive loop now sorts each receive outcome into admit, drop or stop. Receive errors that belong
to one datagram (`WSAEMSGSIZE`, `ConnectionReset`, `Interrupted`) drop that datagram, logged at
debug level, and the loop keeps receiving. Every other error, and the end of the stream, still stop
the loop, so a persistent error cannot make it spin. A Windows-only integration test and a new
`platform-behaviour` workflow check it on `windows-latest`. Decision record:
`packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md`.
Fixed by [#3294](https://github.com/torrust/torrust-tracker/pull/3294), merge commit
`536ec033724a258ab29c5f1d54e1c078a56d3e6d`.

## Recheck conditions

Reopen this report when the UDP receive loop changes how it handles receive errors, when the receive
buffer size changes, or when the server runs on a platform whose `recv_from` reports per-datagram
errors that `is_per_datagram_receive_error` does not list.

## Credit

The hypothesis came from a public review comment by `da2ce7` on pull request #3230
([comment](https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892738530)).

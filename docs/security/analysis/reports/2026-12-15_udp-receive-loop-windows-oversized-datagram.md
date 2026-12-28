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

A comment on pull request #3230 pointed out, from reading the code, that an oversized datagram might
stop the UDP listener on Windows. Following it up showed that on Windows `recv_from` into the
1496-byte receive buffer fails with `WSAEMSGSIZE` (os error 10040) for a longer datagram, where Linux
and macOS truncate it.
The UDP receive loop treated every receive error as fatal, so one datagram larger than 1496 bytes,
sent by any remote host without authentication, stopped the UDP tracker listener until a restart.

A second error reached the same code: `WSAECONNRESET`, which Windows can report on a receive after an
earlier send met an ICMP "port unreachable". It does not depend on the size of a datagram. The same
comment named it. It was read in the source and not reproduced on Windows.

## Maintainer assessment

- **Reproduced** on GitHub's `windows-latest` runner, at the socket level and with a real listener:
  before the fix the listener logged the receive error and stopped answering; after the fix it kept
  answering. Linux and macOS are not affected by the oversized datagram.
- **Severity assigned: high** (CVSS 7.5 on the advisory): remote, unauthenticated, low complexity,
  full loss of the UDP tracker's availability on Windows hosts. HTTP trackers and the REST API are
  not affected.
- **Affected, on Windows only.** Read in the tagged sources; no release was run. The advisory gives one
  range, `<= 3.0.0`, which is wider than this table.

  | Releases | Oversized datagram | `WSAECONNRESET` |
  | -------- | ------------------ | --------------- |
  | `v3.0.0-alpha.12` to `v3.0.0` | The receive loop ends, as described above | The same |
  | `v2.2.0` to `v2.3.1`, `v0.7.0`, `v3.0.0-alpha.1` to `v3.0.0-alpha.11` | The error disables the receive branch of a `select!`, which then waits only for shutdown: the listener stalls | The same |
  | `2.1.1`, `2.1.2` | Not affected: 65535-byte receive buffer | Not affected: the loop ignores a receive error |
  | `v0.9-alpha` to `2.1.0` | Not affected: 65535-byte receive buffer | The receive loop ends |

- **Fixed:** builds of `develop` that contain `536ec033724a258ab29c5f1d54e1c078a56d3e6d`. Earlier builds
  of `develop` are affected. No release contains the fix yet. The version string does not tell the two
  apart: it is `3.0.0-develop` before and after the fix, and semantic versioning orders that below
  `3.0.0`, so a scanner reports a fixed build as inside `<= 3.0.0`.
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

## What an operator should do

On Windows, build the tracker from `develop` at the fixing commit or later, or run the UDP tracker on
Linux or macOS until a release contains the fix. Dropping datagrams larger than 1496 bytes on a
firewall stops only the first error, not `WSAECONNRESET`. Linux and macOS hosts need no action.

## Recheck conditions

Reopen this report when the UDP receive loop changes how it handles receive errors, when the receive
buffer size changes, or when the server runs on a platform whose `recv_from` reports per-datagram
errors that `is_per_datagram_receive_error` does not list.

## Credit

The hypothesis came from a public comment by `da2ce7` on pull request #3230
([comment](https://github.com/torrust/torrust-tracker/pull/3230#issuecomment-7629912820)), and a review
comment there asked for the documented size limit to be scoped to a platform
([review comment](https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892738530)).

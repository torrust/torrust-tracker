---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3413-udp-receive-loop-windows-icmp-receive-errors/ISSUE.md
last-updated-utc: "2026-12-29 09:38"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification for issue #3413 (widen the UDP receive-error drop set to recoverable Windows ICMP-derived receive errors). This file is created with the spec, before review, to record the reproduction attempt and its classified outcome, as the `fix-bug` skill's "Reproduce Before Review" requires. The classifier red/green scenarios (V1, V2) are executed during implementation and recorded here then; the reproduction-infeasibility record (V3) is complete now.

## Preserving Verification Artifacts

Large artifacts live in this issue folder or are linked from the already-merged #3366 close-out, which owns the Windows probe. No `.tmp/` path is the only copy of any evidence here.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-29 09:38 (V3 record); V1 and V2 to be stamped when executed.
- Artifact under test: the classifier change described by the Conventional Commit subject `fix(udp-server): drop recoverable Windows ICMP receive errors` (to be created in the implementation PR). The spec itself is `docs(issues): add spec for #3413 UDP receive-error classifier Windows ICMP hardening`.
- Operating system / environment: V1 and V2 run on Linux CI (the raw OS codes are compared on every platform). V3 reproduction was attempted on `windows-latest` by the #3366 probe.
- Prerequisites and setup performed: none beyond a checkout of this branch; V1 and V2 need only `cargo`.

## Verification Processes

### V1 - Red classifier test before the fix

- Goal: show that, before the drop-set extension, `classify_received` classifies `WSAENETRESET` (10052), `WSAENETUNREACH` (10051) and `WSAEHOSTUNREACH` (10065) as `Stop`.
- Initial state: `is_per_datagram_receive_error` drops only `WSAEMSGSIZE`, `ConnectionReset` and `Interrupted`.
- Status: `TODO` (executed in the implementation PR, before the production change).

#### Steps Performed

1. Add the three cross-platform classifier unit tests asserting `Drop` for each raw code.
2. `cargo test -p torrust-tracker-udp-server` with the production classifier unchanged.

#### Observed Result

```text
To be recorded in the implementation PR.
```

#### Conclusion

To be recorded: the three new tests fail (each code classifies as `Stop`) before the fix.

### V2 - Green classifier tests after the fix

- Goal: show the three codes classify as `Drop` after the drop-set extension, and no existing drop/stop behaviour regresses.
- Initial state: V1 tests present and failing.
- Status: `TODO` (executed in the implementation PR, after the production change).

#### Steps Performed

1. Extend `is_per_datagram_receive_error` with the three raw codes.
2. `cargo test -p torrust-tracker-udp-server`.

#### Observed Result

```text
To be recorded in the implementation PR.
```

#### Conclusion

To be recorded: the three new tests pass and the existing classifier tests still pass.

### V3 - Reproduction-infeasibility record

- Goal: record whether the fatal `WSAENETRESET` path can be reproduced on demand, and the strongest substitute evidence when it cannot.
- Initial state: issue #3366's close-out added a standalone Windows receive-error probe that exercises `recv_from` on a server-style (unconnected) socket and prints the verdict the tracker's classifier (`is_per_datagram_receive_error`, commit `536ec0337`) would reach.
- Status: `DONE`.

#### Steps Performed

1. The #3366 probe was run on `windows-latest` with the stable toolchain, from `docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/` with `cargo run`. It attempted to provoke `WSAENETRESET` (10052) on both an unconnected (server-style) socket and a connected socket, sending with TTL=1 to a far host so the ICMP time-exceeded would surface on receive.
2. Its recorded output is kept at `docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/windows-run-receive-errors-probe.txt` (reviewed here as the substitute evidence; this session did not re-run the probe, which needs a Windows host).

#### Observed Result

```text
WSAEMSGSIZE  (oversized datagram)      => Err(kind=Uncategorized, os_error=Some(10040))  => DROP (loop keeps serving)
WSAECONNRESET (reply to closed port)   => Err(kind=ConnectionReset, os_error=Some(10054))  => DROP (loop keeps serving)
WSAENETRESET (unconnected, ttl=1)      => timed out (no error was delivered to recv)
WSAENETRESET (connected, ttl=1)        => timed out (no error was delivered to recv)

Summary:
  WSAENETRESET (10052) did NOT reach recv_from on the unconnected socket (the one
  the tracker uses) in this environment. This does not prove it cannot: CI may
  drop the ICMP time-exceeded, or the OS may not associate it with an unconnected
  socket. Result: inconclusive for the tracker; the other rows stand as observed.
```

#### Conclusion

Real-artifact reproduction of the fatal `WSAENETRESET` path is **infeasible on demand**: the error arrives only through asynchronous ICMP time-exceeded feedback, which the probe could not force on `windows-latest` on either socket mode, while the same probe did confirm the already-handled `WSAEMSGSIZE` (10040) and `WSAECONNRESET` (10054) reach `recv_from` and are dropped. The strongest substitute evidence is (1) Microsoft's documented datagram-socket semantics for `WSAENETRESET` (TTL expired in transit) and the sibling ICMP-unreachable codes, and (2) the direct analogy to `WSAECONNRESET`, whose per-datagram DROP the probe did observe and which shares the same ICMP-feedback character. Because the condition cannot be provoked, the deterministic proof of the fix is the cross-platform classifier unit test (V1, V2) at the `classify_received` seam, not a Windows integration test.

## Failures and Follow-up

No failed or blocked process. V1 and V2 are pending implementation and will be stamped and filled in the implementation PR; V3 is complete.

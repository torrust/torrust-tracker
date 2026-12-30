---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3366-udp-receive-loop-windows-recv-error/ISSUE.md
last-updated-utc: "2026-12-28 17:35"
---

# Manual Verification Evidence

> Recorded before disclosure. The runs below are in the private repository
> `josecelano-bot/windows-udp-probe`; their URLs need access to it. The extracts in `evidence/`
> hold the relevant log lines.

## Environment and Prerequisites

- Date (UTC): 2026-12-15.
- Artifact under test: the tracker at three code states, run by the new platform-behaviour
  workflow (job `windows`, `windows-latest`, stable toolchain):
  - **unfixed**: after the commits `test(udp-server): add a Windows test for the listener surviving an oversized datagram` and `ci: add a workflow for platform-specific behaviour, starting with Windows`;
  - **fix, first attempt**: after `docs(udp-server): record which UDP receive errors are dropped, and scope truncation to Linux and macOS`;
  - **fix, final**: after `test(udp-server): fix an unused import on Windows in the scrape contract test`.
- Setup: each state was pushed as a branch of the private repository by the bot account
  (`private-run-red`, `private-run-green`). The other workflows that the push also triggers
  were cancelled to save Windows minutes. Nothing was pushed to a public remote.
- Command run by the job: `cargo test -p torrust-tracker-udp-server --test integration platform_windows -- --nocapture`

## Verification Processes

### V1 - Reproduce the stopped listener (before the fix)

- Goal: show that one datagram larger than the 1496-byte receive buffer stops a real UDP listener on Windows.
- Initial state: unfixed code, plus the new Windows test.
- Status: `DONE`

#### Steps Performed

1. Pushed the unfixed state to `private-run-red`; the Platform Behaviour workflow ran on `windows-latest`.
   Run: https://github.com/josecelano-bot/windows-udp-probe/actions/runs/49533369749
2. The test starts an ephemeral UDP tracker, sends a 1497-byte datagram from one client, then a
   `Connect` request from a second client.

#### Observed Result

Key lines, kept in [`evidence/windows-run-red-49533369749.txt`](evidence/windows-run-red-49533369749.txt):

```text
ERROR UDP TRACKER: Udp::run_udp_server::loop break: (got error) local_addr="udp://127.0.0.1:58226" err=A message sent on a datagram socket was larger than the internal message buffer ... (os error 10040)
Timeout while waiting for the socket to become readable.
test server::platform_windows::should_keep_answering_after_receiving_a_datagram_larger_than_the_receive_buffer ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 19 filtered out; finished in 5.02s
```

#### Conclusion

**Reproduced.** The loop stopped with os error 10040 (WSAEMSGSIZE) and the next `Connect` was never
answered. The regression test is red against the unfixed code.

### V2 - Recheck after the fix

- Goal: the same test passes after the fix.
- Initial state: the fix, the ADR and the documentation.
- Status: `DONE`

#### Steps Performed

1. First attempt, run https://github.com/josecelano-bot/windows-udp-probe/actions/runs/49537307205:
   the build failed (see Failures). No test ran.
2. After the import fix, pushed again to `private-run-green`.
   Run: https://github.com/josecelano-bot/windows-udp-probe/actions/runs/49540925059

#### Observed Result

[`evidence/windows-run-green-49540925059.txt`](evidence/windows-run-green-49540925059.txt):

```text
Finished `test` profile [optimized + debuginfo] target(s) in 3m 47s
test server::platform_windows::should_keep_answering_after_receiving_a_datagram_larger_than_the_receive_buffer ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 18 filtered out; finished in 0.01s
```

Recheck after the rebase: the branch was rebased onto the current upstream `develop` (one
conflict, in the `MAX_PACKET_SIZE` doc comment), the rebased head was pushed to
`private-run-rebased`, and the job ran again.
Run: https://github.com/josecelano-bot/windows-udp-probe/actions/runs/49552590475

[`evidence/windows-run-green-rebased-49552590475.txt`](evidence/windows-run-green-rebased-49552590475.txt):

```text
Finished `test` profile [optimized + debuginfo] target(s) in 13m 48s
test server::platform_windows::should_keep_answering_after_receiving_a_datagram_larger_than_the_receive_buffer ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.01s
```

#### Conclusion

The listener keeps answering after the oversized datagram, before and after the rebase. The
rebased run is on the last production change, on the head of the branch that was pushed to the
advisory's private fork (the later commits only touch the specification and this file).

### V3 - Which Windows receive errors reach recv_from, and the loop's verdict

- Goal: on real Windows, find which Winsock receive errors reach `recv_from` on a server-style
  (unconnected) socket like the tracker's, and the verdict the classifier
  (`is_per_datagram_receive_error`, commit 536ec0337) reaches for each — drop and keep serving, or
  stop the loop. This covers what the Linux unit tests cannot (that Windows really delivers these
  errors) and answers the review's open question of whether the loop meets receive errors beyond
  the oversized datagram.
- Initial state: the fixed code (the classifier merged in #3294).
- Status: `DONE`

#### Steps Performed

1. The probe in [`evidence/receive-error-probe/`](evidence/receive-error-probe/) was run on
   `windows-latest` with the stable toolchain (`cargo run`). On a server-style (unconnected) UDP
   socket it provokes each error and prints the raw OS error and the verdict of a hand-kept copy of
   the classifier (it does not run the tracker's listener). The
   recorded run is in the private repository `josecelano-bot/windows-udp-probe`:
   `https://github.com/josecelano-bot/windows-udp-probe/actions/runs/52269594046/job/161642984144`
   (the URL needs access to that repository). The probe source is committed here, so the check can
   be repeated from this repository alone.

#### Observed Result

Full output, kept in [`evidence/windows-run-receive-errors-probe.txt`](evidence/windows-run-receive-errors-probe.txt):

```text
WSAEMSGSIZE  (oversized datagram)      => Err(kind=Uncategorized, os_error=Some(10040))  => DROP (loop keeps serving)
WSAECONNRESET (reply to closed port)   => Err(kind=ConnectionReset, os_error=Some(10054))  => DROP (loop keeps serving)
WSAENETRESET (unconnected, ttl=1)      => timed out (no error was delivered to recv)
WSAENETRESET (connected, ttl=1)        => timed out (no error was delivered to recv)
Observed OS errors: [10040, 10054]
```

#### Conclusion

`WSAEMSGSIZE` (10040) and `WSAECONNRESET` (10054) reach `recv_from` on real Windows, and the
probe's hand-kept copy of `is_per_datagram_receive_error` maps both to a dropped datagram. This is
two separate checks — a socket-level check, that Windows delivers these errors to `recv_from`, and
a check of the copied classifier's verdict — not a run of the tracker's listener. That the listener
itself keeps answering after such an error is shown end-to-end only by the `platform_windows`
integration test (V1 and V2), and only for the oversized datagram; what this probe adds is that
Windows really delivers `WSAECONNRESET` to `recv_from`, the first time that is checked on Windows
rather than asserted by the Linux unit tests (`WSAEMSGSIZE` by its raw code, `WSAECONNRESET` by its
`ConnectionReset` kind).

`WSAENETRESET` (10052), which is **not** in the drop set, could not be provoked in this
environment: neither the unconnected nor the connected probe delivered it to `recv_from`. This is
inconclusive, not proof that it cannot occur — CI may drop the ICMP time-exceeded, or Windows may
not associate it with an unconnected socket. Extending the classifier to also drop `WSAENETRESET`
and other recoverable receive errors is a separate hardening follow-up; it does not change this
issue's fix or evidence.

## Regression-Test Boundary

- Windows listener test (`platform_windows`): the smallest test that shows the symptom, because
  only Windows reports the error. Red in V1, green in V2.
- Classifier unit tests (`receive_loop_admission`, Linux): they pin the drop set and the fatal set
  on every platform. They were not run against the old code: the old function had no `Drop`
  outcome and its tests asserted that `ConnectionReset` and `Interrupted` stop the loop, so the
  change replaced those assertions. The proof that the defect is real is V1.

## Failures and Follow-up

- **V2 first attempt failed to compile on Windows.** My `#[cfg(not(windows))]` on the scrape
  contract test left the `Response` import unused on Windows, and the workspace denies unused
  imports. Only a Windows build can show this. Fixed by importing `Response` inside the test; the
  rerun is V2.
- **Build time.** The first run built with a cold cache and took 17m 27s; the second took 3m 47s
  (sccache hit rate 97%); the rebased run took 13m 48s, as the rebase changed many crates. The job timeout of 30 minutes holds in all three.
- **Log retention.** The runs live in a private repository that the maintainer may delete; the key
  lines are kept in `evidence/`.

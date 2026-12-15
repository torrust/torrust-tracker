---
schema-version: 1
doc-type: issue
issue-type: bug
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/udp-receive-loop-windows-recv-error/ISSUE.md
branch: "draft-spec-udp-receive-loop-errors"
related-pr: null
last-updated-utc: "2026-12-15 08:50"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->
<!-- cspell:ignore rqfq pxmg -->
<!-- The two words above are fragments of the confidential advisory id; kept inline, not in the shared dictionary. -->

> **CONFIDENTIAL — coordinated disclosure in progress.**
> This specification describes a confirmed, not-yet-disclosed security defect. Keep it on a
> local, unpushed remediation branch. Do not open a public GitHub issue, pull request, or
> discussion, and do not push this branch to any public remote until the maintainer authorizes
> disclosure. Private case record: draft advisory **GHSA-rqfq-cwr6-pxmg**. See
> `SECURITY.md` and `docs/security/vulnerability-remediation.md`.

# Issue #[To be assigned] - UDP receive loop stops on a single per-datagram receive error (remote DoS on Windows)

## Goal

Make the UDP tracker's receive loop survive a single per-datagram receive error — treating such an
error as a dropped datagram and continuing to serve — so that one packet from a remote sender
cannot stop the listener. Confirmed today on Windows, where an oversized datagram makes `recv_from`
return `WSAEMSGSIZE` and ends the loop.

## Background

The UDP receive loop ends on **any** receive error:

- `packages/udp-server/src/server/receiver.rs` — `Receiver::poll_next` receives into a
  `MAX_PACKET_SIZE` (1496-byte) buffer and passes any socket error through unchanged as
  `Some(Err(e))`.
- `packages/udp-server/src/server/launcher.rs` — `admit_received` returns `ControlFlow::Break` for
  every `Err` (and for the end of the stream).
- `src/bootstrap/jobs/udp_tracker.rs` — `supervise_receive_loop` turns the loop's error into a
  component failure. Nothing restarts the listener; the process keeps running without its UDP
  listener until it is restarted.

On Linux and macOS an oversized datagram is silently truncated to the buffer and no error occurs,
so the loop keeps running. On Windows, `recv_from` into a buffer smaller than the datagram returns
an error instead of truncating.

### Confirmed behaviour (reproduction)

Reproduced 2026-12-15 on a GitHub `windows-latest` runner (tokio 1.54.2, mio 1.2.6, socket2 0.6.7)
with a minimal `tokio::net::UdpSocket::recv_from` into a 1496-byte buffer:

| datagram bytes | result |
| --- | --- |
| 1000 | `Ok(1000)` |
| 1496 | `Ok(1496)` |
| 1497 | `Err(kind=Uncategorized, raw_os_error=Some(10040))` (WSAEMSGSIZE) |
| 1600 | `Err(... 10040)` |
| 3000 | `Err(... 10040)` |

The same probe on Linux returns `Ok` for every size (truncated, no error). The probe source is kept
at `.tmp/windows-udp-probe/` (git-ignored) and is **not** part of this change.

Combined with the code chain above, one UDP datagram larger than 1496 bytes from any sender stops
the UDP listener on a Windows host. The sender needs no connection and no handshake, and the UDP
source address is spoofable: a remote, unauthenticated denial of service of the UDP tracker on
Windows deployments.

The existing unit test `it_should_stop_with_the_receive_error_when_receiving_fails` in
`launcher.rs` documents the current (defective) behaviour: a `ConnectionReset` breaks the loop.

## Scope

### In Scope

- Classify UDP receive outcomes into three cases: admit a datagram, drop a datagram and keep
  receiving, or stop the loop with a fatal error.
- Treat a defined, small set of per-datagram errors as "drop and continue": at least
  `WSAEMSGSIZE` (raw OS error 10040, Windows), `ConnectionReset` (WSAECONNRESET / ICMP port
  unreachable), and `Interrupted` (EINTR).
- Keep unrecognized errors and the end-of-stream case fatal, so a persistent error cannot turn the
  loop into a busy-spin.
- Update the UDP documentation so the "is cut to it" / truncation statement is scoped to the
  platforms where it holds (Linux/macOS), and the Windows behaviour is described.
- A cross-platform, deterministic regression test at the classification seam, and a manual
  Windows reproduction before and after the fix.

### Out of Scope

- Restarting or supervising a listener that stops for a genuinely fatal reason (a separate design
  question: today a fatal receive error leaves the process running without the listener).
- Enlarging the receive buffer or otherwise making Windows deliver the truncated bytes and sender
  the way Linux does; this change makes Windows **drop** the oversized datagram like a lost packet,
  it does not make the two platforms behave identically.
- The HTTP scrape parsing-cost precision point from the same PR #3230 review (unrelated; not a
  defect).
- Any change to CI matrices beyond what the verification plan requires (see Risks).

## Architectural Decisions

- Related ADRs: none directly; the receive loop's concurrency model is in
  `packages/udp-server/docs/adrs/20260929181216_bound_udp_request_concurrency_with_task_per_request_ring.md`
  (issue #2370).
- ADRs to create: a short ADR recording **which UDP receive errors are fatal and which are treated
  as a dropped datagram**, and why unknown errors stay fatal (busy-loop safety). This is a
  deliberate choice among alternatives with consequences for future contributors, so it warrants an
  ADR.

## Design and Ownership Review

Applies (asynchronous network I/O).

- **Interface.** Replace the two-way `admit_received` (`ControlFlow<Error, RawRequest>`) with a
  three-way classification of `Option<io::Result<RawRequest>>`:
  - `Admit(RawRequest)` — a datagram was received; process it.
  - `Drop` — a per-datagram receive error; log and continue the loop (the next poll waits for the
    next datagram).
  - `Stop(io::Error)` — fatal; end the loop and report the failure as today.
  `Receiver::poll_next` is unchanged: it keeps surfacing the socket error; the classification lives
  in the loop layer.
- **Ownership / lifetime.** Unchanged. `Drop` adds no new resource; it simply continues the
  existing loop, which already owns its request processors and drains them on `Stop`/cancellation.
- **Deadlines.** Unchanged. The loop still `select!`s the cancellation token against the next
  receive; `Drop` re-enters the same `select!`.
- **Busy-loop invariant.** Every error in the `Drop` set must be one that is tied to a specific
  datagram, so that after dropping it the next `receiver.next()` blocks until the next datagram.
  Errors that could recur immediately and without a new datagram must stay in `Stop`. This is the
  reason unknown errors remain fatal.
- Post-vertical-slice design review after the classifier and its unit test are in place, before the
  documentation and ADR work.

## Bug-Fix Process

Uses `.claude/skills/fix-bug/SKILL.md`.

- **Defect + hypothesis:** every receive `Err` ends the loop; on Windows an oversized datagram is
  an `Err` (WSAEMSGSIZE), so one packet stops the listener. Confirmed (see Background).
- **Reproduction:** OS-level reproduction done on `windows-latest` (probe, os error 10040). The
  listener-level reproduction (send an oversized datagram to a running UDP tracker on Windows and
  observe the listener stop) must be recorded in `manual-verification-evidence.md`; it needs a
  Windows host (local or a private `windows-latest` run, kept off public CI during disclosure).
- **Regression-test boundary:** the new classification function (see Regression Test Strategy).
- **Red evidence:** a unit test asserting that a `WSAEMSGSIZE`/`ConnectionReset`/`Interrupted`
  error is classified as `Drop` fails against the current code (which has no `Drop`).
- **Production fix:** the three-way classifier and the loop change.
- **Green + recheck:** unit tests pass on Linux CI; manual Windows recheck shows the listener
  keeps serving after an oversized datagram.

## Regression Test Strategy

- **Primary (deterministic, cross-platform):** a unit test on the new classifier. An
  `io::Error::from_raw_os_error(10040)` can be constructed on any platform, so the test asserts the
  classification of WSAEMSGSIZE (`raw_os_error() == Some(10040)`), `ConnectionReset`, `Interrupted`
  (→ `Drop`), a normal datagram (→ `Admit`), end of stream and an unknown error (→ `Stop`) — all on
  the Linux CI runner, with no Windows dependency. This is the smallest seam that fails for the
  defect and passes for the fix. The existing
  `it_should_stop_with_the_receive_error_when_receiving_fails` test is updated to the new
  classification (ConnectionReset now drops, not stops).
- **Secondary (manual, Windows):** send a >1496-byte datagram to a running UDP tracker on Windows
  and confirm (before) the listener stops and (after) it keeps answering a subsequent `Connect`.
  Recorded in `manual-verification-evidence.md`. If a Windows host is unavailable, record the
  attempted commands and the strongest substitute evidence (the OS-level probe result).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1 | TODO | Add the three-way receive classifier and its unit tests | `Admit`/`Drop`/`Stop`; red-then-green at the classifier seam |
| T2 | TODO | Change the receive loop to continue on `Drop` | `run_udp_server_main` drops and re-enters `select!`; fatal path unchanged |
| T3 | TODO | Update `launcher.rs` tests, including the inverted ConnectionReset case | Existing tests reflect the new behaviour |
| T4 | TODO | Record the fatal-vs-recoverable decision as an ADR | Short ADR; linked here and in the loop code |
| T5 | TODO | Scope the UDP docs' truncation statement to Linux/macOS; describe Windows | Docs no longer claim universal "cut to it" |
| T6 | TODO | Manual Windows reproduction before/after | `manual-verification-evidence.md` |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Classifier + unit tests | Commit after focused validation and test-design review. |
| T2 | Loop continues on `Drop` | Commit after unit/integration validation. |
| T3 | Updated launcher tests | Commit with or right after T2. |
| T4 | ADR | Its own `docs(adr)` commit. |
| T5 | UDP documentation | Its own `docs` commit. |
| T6 | Evidence only | No code; evidence recorded, no empty commit. |

Sign every commit with GPG; Conventional Commit scope `udp-server` (code) / `docs` (docs/ADR).

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/udp-receive-loop-windows-recv-error/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec (confidential: via the advisory, not a public issue, until disclosure)
- [ ] (Optional) Spec-only PR — N/A while confidential; the remediation branch stays private
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved to `docs/issues/closed/`

### Progress Log

- 2026-12-15 08:50 UTC - AI agent (Claude Opus 4.8) - Drafted spec after confirming the defect on `windows-latest` (os error 10040). Private case record: draft advisory GHSA-rqfq-cwr6-pxmg. - Evidence: `.tmp/windows-udp-probe/`, side-session confidential note.

## Acceptance Criteria

- [ ] AC1: A single UDP datagram larger than 1496 bytes does not stop the receive loop; the
  listener keeps serving subsequent requests. (Manual, Windows.)
- [ ] AC2: `WSAEMSGSIZE` (raw 10040), `ConnectionReset` and `Interrupted` are classified as a
  dropped datagram; unknown errors and end-of-stream remain fatal. (Unit, cross-platform.)
- [ ] AC3: The UDP documentation no longer claims universal truncation; the Windows drop behaviour
  is described.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios executed and documented in `manual-verification-evidence.md`
- [ ] Acceptance criteria re-reviewed after implementation and reflect actual behavior
- [ ] Documentation updated

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-udp-server` (classifier + launcher tests)
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Reproduce (before fix), Windows | Start the UDP tracker on Windows; send one >1496-byte UDP datagram to its port; then send a normal `Connect` | Listener is gone: no response to the `Connect` | TODO | `manual-verification-evidence.md` V1 |
| M2 | Recheck (after fix), Windows | Same steps as M1 against the patched build | Oversized datagram is dropped; `Connect` is answered normally | TODO | `manual-verification-evidence.md` V2 |

Notes: record the toolchain for each command. A Windows run during disclosure uses a local host or
a private `windows-latest` run — not the public CI.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | M1/M2 evidence |
| AC2 | TODO | classifier unit tests |
| AC3 | TODO | docs diff |

## Risks and Trade-offs

- **Busy-loop on a persistent error.** If an error that recurs immediately (without a new datagram)
  were put in the `Drop` set, the loop would spin at full CPU. Mitigation: only per-datagram errors
  are dropped; unknown errors stay fatal.
- **Masking a genuinely fatal socket error.** Treating an error as a dropped datagram could hide a
  real problem. Mitigation: a small, explicit allowlist; everything else stays fatal and visible;
  dropped datagrams are logged (at a rate-aware level) and should be counted so the condition is
  observable.
- **Windows ≠ Linux semantics.** On Windows the oversized datagram is lost entirely (not truncated
  and parsed). This matches "a datagram we could not read" and is acceptable for a tracker, but it
  means a Windows host silently drops an over-1496-byte request that a Linux host would parse the
  first 1496 bytes of. Documented, not hidden.
- **No Windows test in CI.** The deterministic regression lives at the classifier seam (runs on
  Linux). Whether to add `cargo test` for `udp-server` to the `os-compatibility` Windows matrix is
  a separate, optional decision for the maintainer; it is not required to land the fix and is not
  done while the issue is confidential (public CI).

## Implementation Completion Review

- Retrospective: `Not yet assessed`.
- Create `implementation-retrospective.md` if implementation reveals material design changes (for
  example, the `Drop` allowlist needing more members than the three identified), otherwise record
  in the progress log why none was needed.

## References

- Private case record: draft advisory GHSA-rqfq-cwr6-pxmg (confidential).
- Origin: review comment by `da2ce7` on pull request #3230 (public, hypothesis only).
- Upstream behaviour: rust-lang/rust#55794 (open; Unix truncates, Windows errors),
  tokio-rs/tokio#2017 (closed; WSAECONNRESET from `recv_from`).
- Related ADR: `packages/udp-server/docs/adrs/20260929181216_bound_udp_request_concurrency_with_task_per_request_ring.md`.

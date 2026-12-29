---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3366
spec-path: docs/issues/closed/3366-udp-receive-loop-windows-recv-error/ISSUE.md
branch: "fix/udp-receive-loop-per-datagram-errors"
related-pr: 3294
last-updated-utc: "2026-12-28 17:35"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->
<!-- cspell:ignore rqfq pxmg -->
<!-- The two words above are fragments of the advisory id; kept inline, not in the shared dictionary. -->

> **Disclosure.** This specification was written and implemented confidentially, under
> `docs/security/vulnerability-remediation.md`, and disclosed on 2026-12-15 through pull request
> #3294. Advisory **GHSA-rqfq-cwr6-pxmg** was published on 2026-12-25. Text below that speaks of
> confidentiality describes that earlier phase. Sanitized record:
> `docs/security/analysis/reports/2026-12-15_udp-receive-loop-windows-oversized-datagram.md`.

# Issue #3366 - UDP receive loop stops on a single per-datagram receive error (remote DoS on Windows)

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

### Affected versions

Established by reading the tagged source, not by running each version:

| Version | Receive path | Status |
| --- | --- | --- |
| `develop` | `packages/udp-server` — `admit_received` breaks on every `Err` | Affected (code chain verified; OS behaviour reproduced) |
| `v3.0.0` (latest release) | `src/servers/udp/server/launcher.rs` — `break` on every receive `Err` | Affected (same pattern, by code reading) |
| `v3.0.0` pre-releases | Same receiver/launcher from `v3.0.0-alpha.12`; `v3.0.0-alpha.1` to `v3.0.0-alpha.11` still have the `v2` shape | Treat as affected |
| `v2.2.0` to `v2.3.1`, `v0.7.0` | `select!` with an `Ok(..) = socket.recv_from(..)` pattern: an `Err` disables the branch and the loop waits only for shutdown | Likely affected by a different mechanism (listener stalls); **not verified** |
| Before `v2.2.0` | 65535-byte receive buffer | Not affected by an oversized datagram (by code reading); the security report covers the connection-reset error there |

For the advisory, the affected range is "every release up to and including `v3.0.0`", which is wider
than the table: it also takes in the releases before `v2.2.0`. No patched
release is cut for this fix: the advisory leaves the patched version empty and names the commit on
`develop` that fixes it (known only after the merge), so users can build from that commit or later.
The range is entered on the advisory when it is published.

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
- A cross-platform, deterministic regression test at the classification seam.
- A Windows-only test that sends an oversized datagram to a real UDP listener and checks that the
  listener still answers afterwards.
- A new CI workflow for platform-specific behaviour, with a Windows job that runs that test (see
  "Platform-specific behaviour workflow").

### Out of Scope

- Restarting or supervising a listener that stops for a genuinely fatal reason (a separate design
  question: today a fatal receive error leaves the process running without the listener).
- Enlarging the receive buffer or otherwise making Windows deliver the truncated bytes and sender
  the way Linux does; this change makes Windows **drop** the oversized datagram like a lost packet,
  it does not make the two platforms behave identically.
- The HTTP scrape parsing-cost precision point from the same PR #3230 review (unrelated; not a
  defect).
- Platform-specific tests for other platforms (macOS, Linux). The new workflow gets a job for a
  platform when the first test for that platform exists.
- Running the whole test suite on Windows. `os-compatibility` keeps doing `cargo build` only; the
  new workflow runs only the tests marked as Windows-specific.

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

## Platform-specific behaviour workflow

Decided by the maintainer on 2026-12-15: behaviour that differs by platform gets its own CI
workflow, starting with Windows; other platforms are added when they are needed.

- **Why a new workflow and not `os-compatibility`.** `os-compatibility` answers "does it build on
  each OS and toolchain" (a 3 x 2 build matrix). This workflow answers "does behaviour that is
  specific to one platform still hold". Keeping them apart keeps the build matrix fast and lets
  each platform job run only the tests written for it.
- **File and shape (proposal).** `.github/workflows/platform-behaviour.yaml`, one job per platform,
  no matrix. First job: `windows` on `windows-latest`, stable toolchain, same sccache setup as
  `os-compatibility`, same docs-only path policy and concurrency rule. Follow
  `.github/workflows/AGENTS.md` and the `update-github-workflow-actions` skill.
- **Test selection (proposal).** Windows-specific tests are gated with `#[cfg(windows)]` and live
  in a module named `platform_windows`, so the job runs
  `cargo test -p torrust-tracker-udp-server platform_windows` and nothing else. On other platforms
  the module compiles to nothing. Confirm the convention during implementation and document it in
  `docs/testing/`.
- **First test.** Bind a real UDP listener (the launcher with a real socket), send one datagram of
  `MAX_PACKET_SIZE + 1` bytes, then send a valid `Connect` and assert that it is answered. Against
  the unfixed code this test fails on Windows (the listener is gone): that is the listener-level
  reproduction. Against the fix it passes.
- **Confidentiality.** The workflow file and the Windows test name the weakness, so they are part
  of the remediation branch and become public only with the fix. Before disclosure the workflow
  runs in a restricted-access repository: the private repository
  `josecelano-bot/windows-udp-probe`, which already ran the OS-level probe. The remediation branch
  is pushed there (never to a public remote) and the workflow runs on its `windows-latest` runner.
  The advisory's temporary private fork cannot run GitHub Actions, so it cannot replace this.
  `docs/security/vulnerability-remediation.md` step 5 allows a restricted-access repository.

## Bug-Fix Process

Uses `.claude/skills/fix-bug/SKILL.md`.

- **Defect + hypothesis:** every receive `Err` ends the loop; on Windows an oversized datagram is
  an `Err` (WSAEMSGSIZE), so one packet stops the listener. Confirmed (see Background).
- **Reproduction:** OS-level reproduction done on `windows-latest` (probe, os error 10040). The
  listener-level reproduction is the new Windows test run against the unfixed code in the private
  repository (it must fail there). Record the run in `manual-verification-evidence.md`.
- **Regression-test boundary:** the new classification function (see Regression Test Strategy).
- **Red evidence:** a unit test asserting that a `WSAEMSGSIZE`/`ConnectionReset`/`Interrupted`
  error is classified as `Drop` fails against the current code (which has no `Drop`).
- **Production fix:** the three-way classifier and the loop change.
- **Green + recheck:** unit tests pass on Linux; the Windows test passes on `windows-latest` in the
  private repository, showing the listener keeps serving after an oversized datagram.

## Regression Test Strategy

- **Primary (deterministic, cross-platform):** a unit test on the new classifier. An
  `io::Error::from_raw_os_error(10040)` can be constructed on any platform, so the test asserts the
  classification of WSAEMSGSIZE (`raw_os_error() == Some(10040)`), `ConnectionReset`, `Interrupted`
  (→ `Drop`), a normal datagram (→ `Admit`), end of stream and an unknown error (→ `Stop`) — all on
  the Linux CI runner, with no Windows dependency. This is the smallest seam that fails for the
  defect and passes for the fix. The existing
  `it_should_stop_with_the_receive_error_when_receiving_fails` test is updated to the new
  classification (ConnectionReset now drops, not stops).
- **Secondary (automated, Windows only):** the `platform_windows` test described in
  "Platform-specific behaviour workflow". It covers what the classifier test cannot: that Windows
  really reports the oversized datagram as the error the classifier drops, and that the listener
  keeps answering. It runs in the new workflow's `windows` job; before disclosure, in the private
  repository. It must be seen failing against the unfixed code before the fix is applied.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1 | DONE | Add the three-way receive classifier and its unit tests | `Admit`/`Drop`/`Stop`; red-then-green at the classifier seam |
| T2 | DONE | Change the receive loop to continue on `Drop` | `run_udp_server_main` drops and re-enters `select!`; fatal path unchanged |
| T3 | DONE | Update `launcher.rs` tests, including the inverted ConnectionReset case | Existing tests reflect the new behaviour |
| T4 | DONE | Record the fatal-vs-recoverable decision as an ADR | Short ADR; linked here and in the loop code |
| T5 | DONE | Scope the UDP docs' truncation statement to Linux/macOS; describe Windows | Docs no longer claim universal "cut to it" |
| T6 | DONE | Add the `platform_windows` listener test | `#[cfg(windows)]`; oversized datagram, then `Connect` is answered |
| T7 | DONE | Add the platform-behaviour workflow with the `windows` job | `.github/workflows/platform-behaviour.yaml`; runs only `platform_windows` tests |
| T8 | DONE | Run the workflow in the private repository before and after the fix | Red run (unfixed) and green run (fixed) recorded in `manual-verification-evidence.md` |

Order for the bug-fix evidence: T6 and T7 are written first and run in the private repository
against the unfixed code (red), then T1 to T3 are applied and the run is repeated (green).

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Classifier + unit tests | Commit after focused validation and test-design review. |
| T2 | Loop continues on `Drop` | Commit after unit/integration validation. |
| T3 | Updated launcher tests | Commit with or right after T2. |
| T4 | ADR | Its own `docs(adr)` commit. |
| T5 | UDP documentation | Its own `docs` commit. |
| T6 | Windows listener test | Commit after the red run in the private repository. |
| T7 | Platform-behaviour workflow | Its own `ci` commit. |
| T8 | Evidence only | No code; evidence recorded, no empty commit. |

Sign every commit with GPG; Conventional Commit scope `udp-server` (code) / `docs` (docs/ADR) /
`ci` (workflow).

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/udp-receive-loop-windows-recv-error/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec (confidential: via the advisory, not a public issue, until disclosure; public issue #3366 created after disclosure)
- [x] (Optional) Spec-only PR — N/A while confidential; the remediation branch stays private
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved to `docs/issues/closed/` (the close-out pull request closes #3366)

### Progress Log

- 2026-12-15 08:50 UTC - AI agent (Claude Opus 4.8) - Drafted spec after confirming the defect on `windows-latest` (os error 10040). Private case record: draft advisory GHSA-rqfq-cwr6-pxmg. - Evidence: `.tmp/windows-udp-probe/`, side-session confidential note.
- 2026-12-15 - Maintainer - Approved the draft ("Looks good"). Decided: keep the private repository `josecelano-bot/windows-udp-probe` to test the patch, and add a new CI workflow for platform-specific behaviour, starting with Windows.
- 2026-12-15 11:21 UTC - AI agent (Claude Fable 5.2) - Added the platform-behaviour workflow, the Windows listener test and the private-repository runs to the spec; replaced the manual Windows scenarios with them. Added the affected-versions table from the tagged source. - Evidence: `git show v3.0.0:src/servers/udp/server/launcher.rs`, `git show v2.3.1:src/udp/server.rs`.
- 2026-12-15 12:38 UTC - AI agent (Claude Sonnet 5.5) - Implemented T1-T8. Red on `windows-latest` (os error 10040, listener stopped), then green after the fix; a first green attempt failed to compile on Windows (unused import under a `cfg(not(windows))` test) and was fixed. Debug-level logging, no counter. - Evidence: `manual-verification-evidence.md`, `evidence/`.
- 2026-12-15 13:03 UTC - Maintainer - Disclosure path decided: the fix goes through the advisory's temporary private fork, to practice that process, although a public PR would be acceptable here. The agent pushes as the bot account with a plain `git push`. `da2ce7` is invited as a reviewer; his review is optional and the merge does not wait for it. Local branch renamed to `fix/udp-receive-loop-per-datagram-errors`.
- 2026-12-15 13:50 UTC - AI agent (Claude Opus 5.5) - Rebased onto upstream `develop` (one doc-comment conflict), tests and linters green, Windows recheck of the rebased head green (run 49552590475). The maintainer pushed the branch to the private fork and opened PR #1 there. - Evidence: `manual-verification-evidence.md` V2, recheck after the rebase.
- 2026-12-15 15:31 UTC - Maintainer - Decided in the session: no new release for this fix. The advisory names the fixing commit on `develop` instead of a patched version.
- 2026-12-15 16:10 UTC - Maintainer - Decided in the session: disclose through a normal public pull request, merged with the usual merge tool, and publish the advisory after the merge. Reason: the advisory page offered no merge for the private fork's pull request (open, mergeable, required fields filled); it warned "This advisory may be blocked by repository rules". The maintainer disabled the ruleset with the creation, pull-request and deletion rules for a few minutes as a test; the warning then listed only the force-push and signed-commits rules, still with no merge, and he re-enabled it (all five `develop` rules read back at 16:02 UTC). The cause is not established; the maintainer will open an EPIC to investigate it and to document the security-advisory process.
- 2026-12-15 16:52 UTC - AI agent (Claude Fable 5.2) - Opened public pull request #3294 as the contributor account. All checks passed on its head, including the new `platform-behaviour` workflow's Windows job; no review findings. - Evidence: PR #3294 checks.
- 2026-12-15 19:13 UTC - Maintainer - Merged #3294 with the merge tool after `ACK` on the head: merge commit `536ec033724a258ab29c5f1d54e1c078a56d3e6d` on `develop`.
- 2026-12-15 19:17 UTC - AI agent (Claude Opus 5.5) - Close-out: added the sanitized security report and its code pointer, linked #3294 here. - Evidence: `docs/security/analysis/reports/2026-12-15_udp-receive-loop-windows-oversized-datagram.md`.
- 2026-12-25 13:14 UTC - Maintainer - Asked the agent in the session to publish the advisory with his account. The agent closed the private fork's pull request #1 without merging it, set the advisory's final text, CWE-755 and a finder credit for `da2ce7`, and published it (CVSS 7.5, affected `<= 3.0.0`, no patched version).
- 2026-12-25 13:15 UTC - AI agent (Claude Opus 5.5) - Created public issue #3366 for the close-out and moved this spec to `docs/issues/closed/`. Acceptance criteria review: AC1 to AC4 hold, with the evidence in the table below and all checks of #3294 passing, the `platform-behaviour` Windows job included; the generic criteria are ticked on that evidence. Implementation completion review: no retrospective needed. The `Drop` allowlist stayed at the three planned errors and the design did not change; the one deviation from the plan, merging through a public pull request instead of the advisory's private fork, is recorded above and is investigated in #3321. - Evidence: PR #3294 checks, advisory GHSA-rqfq-cwr6-pxmg.
- 2026-12-28 08:30 UTC - AI agent (Claude Opus 5.6) - AC3 did not fully hold when the entry above said so: a review of the close-out pull request found UDP documentation that still described the cut on every platform. Scoped it to Linux and macOS and described the Windows drop; AC3 holds now, with the added evidence in the table below.
- 2026-12-28 13:41 UTC - AI agent (Claude Opus 4.8) - Confirmed on real Windows, with a standalone probe (committed under `evidence/receive-error-probe/`), that the two Winsock receive errors the classifier drops (WSAEMSGSIZE and WSAECONNRESET) reach recv_from and are mapped to a dropped datagram by a hand-kept copy of the classifier (a socket-level plus copied-classifier check, not a run of the listener; the listener-keeps-serving behaviour itself is shown by the platform_windows test). The probe also checked WSAENETRESET (10052), which is not in the drop set: it could not be provoked in that environment (inconclusive), so extending the classifier to drop it and other recoverable receive errors is left as a separate hardening follow-up. Added manual-verification V3 and the M3 scenario, and strengthened AC2's evidence. - Evidence: manual-verification-evidence.md V3.

## Acceptance Criteria

- [x] AC1: A single UDP datagram larger than 1496 bytes does not stop the receive loop; the
  listener keeps serving subsequent requests. (Automated, Windows: the `platform_windows` test.)
- [x] AC2: `WSAEMSGSIZE` (raw 10040), `ConnectionReset` and `Interrupted` are classified as a
  dropped datagram; unknown errors and end-of-stream remain fatal. (Unit, cross-platform.)
- [x] AC3: The UDP documentation no longer claims universal truncation; the Windows drop behaviour
  is described.
- [x] AC4: A platform-behaviour workflow exists with a `windows` job that runs the
  `platform_windows` tests, and it passes on the fixed code.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios executed and documented in `manual-verification-evidence.md`
- [x] Acceptance criteria re-reviewed after implementation and reflect actual behavior
- [x] Documentation updated

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-udp-server` (classifier + launcher tests)
- Pre-push checks
- On `windows-latest`: `cargo test -p torrust-tracker-udp-server platform_windows` (the new
  workflow's `windows` job)

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Reproduce (before fix), Windows | Push the branch with T6 and T7 but without the fix to the private repository; run the platform-behaviour workflow | The `windows` job fails: the `Connect` after the oversized datagram is not answered | DONE | `manual-verification-evidence.md` V1 |
| M2 | Recheck (after fix), Windows | Push the fixed branch to the private repository; run the same workflow | The `windows` job passes | DONE | `manual-verification-evidence.md` V2 |
| M3 | Which receive errors reach recv_from, Windows | Run the receive-error probe (committed under `evidence/receive-error-probe/`) on `windows-latest` | `WSAEMSGSIZE` and `WSAECONNRESET` reach `recv_from` and are classified as drops; `WSAENETRESET` could not be provoked | DONE | `manual-verification-evidence.md` V3 |

Notes: record the toolchain and the run URL for each run. Before disclosure the workflow runs only
in the private repository, never on the public CI.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | DONE | M1/M2: red run 49533369749, green run 49540925059 (private repository) |
| AC2 | DONE | `receive_loop_admission` unit tests (6 pass on Linux); `WSAEMSGSIZE` and `WSAECONNRESET` confirmed reaching `recv_from` and classified as drops on real Windows (manual-verification-evidence V3) |
| AC3 | DONE | `MAX_PACKET_SIZE` doc, contract-test comment and ADR (#3294); `MAX_SCRAPE_INFO_HASHES` doc, crate doc of `udp-server`, `handle_packet` test comment, register row of the inbound tolerance ADR and amendment of the scrape-cap ADR (close-out pull request) |
| AC4 | DONE | `.github/workflows/platform-behaviour.yaml`; green run 49540925059 |

## Risks and Trade-offs

- **Busy-loop on a persistent error.** If an error that recurs immediately (without a new datagram)
  were put in the `Drop` set, the loop would spin at full CPU. Mitigation: only per-datagram errors
  are dropped; unknown errors stay fatal.
- **Masking a genuinely fatal socket error.** Treating an error as a dropped datagram could hide a
  real problem. Mitigation: a small, explicit allowlist; everything else stays fatal and visible;
  dropped datagrams are logged at debug level (a remote sender can trigger the line at will, so a
  higher level would let anyone flood the log). They are not counted; a counter is a possible
  follow-up that makes the condition observable (decided during implementation, see the ADR).
- **Windows ≠ Linux semantics.** On Windows the oversized datagram is lost entirely (not truncated
  and parsed). This matches "a datagram we could not read" and is acceptable for a tracker, but it
  means a Windows host silently drops an over-1496-byte request that a Linux host would parse the
  first 1496 bytes of. Documented, not hidden.
- **Test targets may not build on Windows.** Today CI only runs `cargo build` on Windows; the
  test targets of `udp-server` (dev-dependencies, test helpers) have never been compiled there. If
  they do not build, fix what is small and record the rest; the fallback is a Windows test in its
  own small test target with few dependencies.
- **Extra CI cost.** One more Windows job per code push. It builds one package's tests and runs
  one filter, with sccache; measure the first runs and record the time.
- **Private repository runs.** Windows minutes count double on a private repository and the bot
  account has a monthly limit. A few runs fit; do not iterate there on unrelated failures.

## Implementation Completion Review

- Retrospective: not needed (assessed 2026-12-25, see the progress log).
- Create `implementation-retrospective.md` if implementation reveals material design changes (for
  example, the `Drop` allowlist needing more members than the three identified), otherwise record
  in the progress log why none was needed.

## References

- Advisory: [GHSA-rqfq-cwr6-pxmg](https://github.com/torrust/torrust-tracker/security/advisories/GHSA-rqfq-cwr6-pxmg) (published 2026-12-25).
- Origin: review comment by `da2ce7` on pull request #3230 (public, hypothesis only).
- Upstream behaviour: rust-lang/rust#55794 (open; Unix truncates, Windows errors),
  tokio-rs/tokio#2017 (closed; WSAECONNRESET from `recv_from`).
- Related ADR: `packages/udp-server/docs/adrs/20260929181216_bound_udp_request_concurrency_with_task_per_request_ring.md`.

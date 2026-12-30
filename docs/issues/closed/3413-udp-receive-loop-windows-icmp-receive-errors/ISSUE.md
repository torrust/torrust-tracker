---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3413
spec-path: docs/issues/closed/3413-udp-receive-loop-windows-icmp-receive-errors/ISSUE.md
branch: "3413-udp-receive-loop-windows-icmp-receive-errors"
related-pr: 3433
last-updated-utc: "2026-12-30 13:37"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/closed/3413-udp-receive-loop-windows-icmp-receive-errors/manual-verification-evidence.md
    - packages/udp-server/src/server/launcher.rs
    - packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md
---

<!-- skill-link: create-issue -->

# Issue #3413 - Harden the UDP receive-error classifier against recoverable Windows ICMP receive errors

## Goal

Extend the UDP receive loop's per-datagram error classifier so that the recoverable Windows ICMP-derived receive errors `WSAENETRESET` (10052), `WSAENETUNREACH` (10051) and `WSAEHOSTUNREACH` (10065) drop a single datagram and keep the listener serving, instead of stopping the whole UDP listener as they do today.

## Background

The UDP receive loop classifies each receive outcome in `classify_received` / `is_per_datagram_receive_error` in [`packages/udp-server/src/server/launcher.rs`](../../../../packages/udp-server/src/server/launcher.rs) as one of three cases: **Admit** (process the datagram), **Drop** (log at debug and receive the next datagram), or **Stop** (end the loop and report the failure). This three-way shape and the rule for the drop set were established by ADR [`20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams`](../../../../packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md) and the fix merged in PR #3294: a receive error may only drop (rather than stop) when, after it, the next receive blocks until a new datagram arrives; an error that can repeat without a new datagram would turn the loop into a busy spin, so every other error stays fatal.

The current drop set is exactly three members: `WSAEMSGSIZE` (raw OS code 10040, matched by raw code because the standard library gives it no `ErrorKind`), `ConnectionReset` (covers `WSAECONNRESET` 10054) and `Interrupted`. Every other receive error stops the listener, and nothing restarts it.

On Windows, `recv_from` on an unconnected (server-style) UDP socket surfaces several ICMP-derived errors that belong to a single prior datagram rather than to the listening socket. The most relevant is `WSAENETRESET` (10052): for a datagram socket Windows reports this when a packet's time-to-live expired in transit (an ICMP "time exceeded" for an earlier outbound reply, delivered asynchronously and consumed by the next receive call). This is the same family as `WSAECONNRESET` (already dropped), which Windows reports on a receive after an earlier send met an ICMP "port unreachable". Two siblings behave the same way: `WSAENETUNREACH` (10051, ICMP "network unreachable") and `WSAEHOSTUNREACH` (10065, ICMP "host unreachable"). None of these indicate that the listening socket is broken; each is tied to one earlier datagram and is cleared by the receive call that reports it, after which the next receive blocks for a genuine datagram.

Because these codes are **not** in the drop set, a single such datagram path would classify as **Stop** and tear down the entire UDP listener. That is the same availability / remote-DoS defect class as the originally reported receive-error bug that PR #3294 fixed for `WSAEMSGSIZE` and `WSAECONNRESET`.

The follow-up exists because the gap is latent rather than observed. The close-out of issue #3366 added a Windows receive-error probe that confirmed `WSAEMSGSIZE` (10040) and `WSAECONNRESET` (10054) do reach `recv_from` and are dropped, but it could **not** provoke `WSAENETRESET` (10052) on the test host (both the unconnected and the connected attempts timed out). "Could not provoke in CI" is not "cannot happen in production": the path is unverified, not disproven. The classifier should close it defensively rather than leave a per-datagram error that stops the listener.

## Scope

### In Scope

- Extend `is_per_datagram_receive_error` in [`packages/udp-server/src/server/launcher.rs`](../../../../packages/udp-server/src/server/launcher.rs) to classify `WSAENETRESET` (10052), `WSAENETUNREACH` (10051) and `WSAEHOSTUNREACH` (10065) as per-datagram errors, so they produce `ReceiveOutcome::Drop`.
- Match each new code by its raw OS error value (named constants, like the existing `WSAEMSGSIZE`), so the classification is deterministic and testable on every platform and does not depend on the standard library's Windows `ErrorKind` mapping, which varies by Rust version.
- Add cross-platform classifier unit tests pinning each new code to `Drop`, mirroring the existing `WSAEMSGSIZE` unit test.
- Update ADR `20261215114822_...` (amend in place) to record the widened drop set and the justification for each added member.

### Out of Scope

- Restarting or re-binding a listener that has already stopped on a genuinely fatal error. The ADR already records this as a separate question.
- Counting or metering dropped datagrams. The drop path stays debug-logged and uncounted, as decided in the original ADR.
- Enlarging `MAX_PACKET_SIZE` or changing truncation behaviour.
- Any change to the connected-socket semantics of these codes. The tracker's listener is an unconnected server socket; this issue reasons only about that mode.
- Adding `WSAENETRESET` (or siblings) to the Windows integration probe as a reproduced scenario: the #3366 probe showed it cannot be provoked on demand, so the deterministic proof is the classifier unit test, not a flaky integration test.

## Architectural Decisions

The governing decision already exists: ADR [`20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams`](../../../../packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md). This issue widens its drop set under the ADR's own membership rule, so it amends that ADR in place (per ADR `20261211161701_maintain_adrs_by_amending_in_place_or_superseding`) rather than creating a new one.

- Related ADRs: `packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md`
- ADRs to create: None known (amend the existing per-datagram ADR in place).

The classification rule is the ADR's existing test for drop-set membership: after the error, the next receive blocks until a new datagram arrives. Each added code is ICMP-derived feedback for one earlier outbound datagram, consumed by the receive call that reports it; it cannot repeat without a new datagram, so it cannot busy-spin. Codes that do not satisfy this rule stay fatal (`Stop`).

## Design and Ownership Review

The change is confined to two free functions in `launcher.rs` (`is_per_datagram_receive_error` and its constants) plus their unit tests; it adds no new types, async I/O, child processes, readiness waits, or fixtures. The receive loop's ownership, lifetimes and deadlines are unchanged: a new drop-set member only turns one `Stop` into one `Drop` at the existing classification seam.

Not applicable beyond the above.

## Bug-Fix Process

This work is a bug in the semantic sense (an incorrect `Stop` outcome for a recoverable per-datagram error, the same defect class as the receive-error bug PR #3294 fixed), handled with [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md). The planned sequence:

- **Analysis / hypothesis**: the drop set omits recoverable Windows ICMP-derived receive errors; `WSAENETRESET` (10052) and its siblings would therefore classify as `Stop` and tear down the listener. (Documented above.)
- **Real-artifact reproduction**: **infeasible**. The #3366 Windows probe could not make Windows deliver 10052 to `recv_from` (unconnected and connected attempts both timed out); the error arrives only through asynchronous ICMP feedback that cannot be forced on demand. The probe's inability to provoke it, plus the Microsoft-documented datagram-socket semantics and the direct analogy to the already-dropped `WSAECONNRESET`, are the strongest substitute evidence. Recorded in issue-local `manual-verification-evidence.md`.
- **Regression-test boundary**: the classifier seam. A cross-platform unit test on `classify_received` asserting `Drop` for each new raw code, matching how 10040 is pinned.
- **Red evidence**: before the fix, a unit test asserting `classify_received(Err(from_raw_os_error(10052))) == Drop` fails (today it is `Stop`). Captured in `manual-verification-evidence.md`.
- **Production fix**: extend `is_per_datagram_receive_error` with the three raw codes.
- **Green evidence + recheck**: the same unit tests pass; `cargo test -p torrust-tracker-udp-server` green; final like-for-like recheck recorded.

## Regression Test Strategy

The smallest deterministic maintained boundary is a **classifier unit test** in `launcher.rs`: `classify_received(Some(Err(Error::from_raw_os_error(WSAENETRESET))), ...)` must be `ReceiveOutcome::Drop`, and likewise for `WSAENETUNREACH` and `WSAEHOSTUNREACH`. This boundary is chosen over an integration/end-to-end test because the raw OS codes are compared on every platform, so the unit test runs and fails meaningfully on Linux CI, whereas the real Windows condition cannot be provoked (the #3366 probe proved this) and any integration attempt would be non-deterministic. Red/green output and the final recheck are recorded in issue-local `manual-verification-evidence.md`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                                        | Notes / Expected Output                                                                                                   |
| --- | ------ | ----------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Add failing classifier unit tests for 10052, 10051, 10065  | Three cross-platform tests asserting `Drop`; red before the fix (3 failed, 22 passed). Follows `write-unit-test`.         |
| T2  | DONE   | Extend `is_per_datagram_receive_error` with the three codes | Named `WSAENETRESET`/`WSAENETUNREACH`/`WSAEHOSTUNREACH` constants matched by raw OS code; T1 tests green (25 passed).    |
| T3  | DONE   | Amend the per-datagram ADR to record the widened drop set   | ADR Agreement and Amendments now list the three added codes with the one-line justification for each.                   |
| T4  | DONE   | Record manual-verification evidence                         | `manual-verification-evidence.md` V1/V2 filled with the red/green and full-package runs; V3 (reproduction-infeasible) already complete. |

## Commit Points

| Task | Coherent change set                                             | Commit policy                                                       |
| ---- | -------------------------------------------------------------- | ------------------------------------------------------------------ |
| T1   | Failing classifier unit tests for the three new codes          | Commit after focused validation and the mandatory test-design review. |
| T2   | Drop-set extension (constants + `is_per_datagram_receive_error`) | Commit after T1 tests turn green and `linter all` passes.          |
| T3   | ADR amendment recording the widened drop set                   | Commit with (or just after) T2, as the decision record for the code change. |
| T4   | Manual-verification evidence                                   | Commit with the completion evidence; keep separate from the code commit for reviewability. |

Use Conventional Commit messages scoped to `udp-server`, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3413-udp-receive-loop-windows-icmp-receive-errors/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation, or the progress log records that the maintainer agreed that the task is really simple
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

The log is append-only: never change or delete an entry.

- 2026-12-29 09:11 UTC - Contributor (Claude Opus 4.8) - Drafted the folder-style bug specification for the recoverable-Windows-ICMP-receive-errors hardening follow-up to PR #3294 / issue #3366. Classified as a bug with reproduction documented as infeasible (the #3366 probe could not provoke `WSAENETRESET`). Awaiting maintainer review of the draft and the GitHub issue text. - this spec
- 2026-12-29 09:22 UTC - Contributor (Claude Opus 4.8) - Maintainer approved the draft as-is (Bug, p2, all three codes). Created public GitHub issue #3413, moved the spec from `drafts/` to `open/3413-udp-receive-loop-windows-icmp-receive-errors/`, and set frontmatter `github-issue`, `spec-path`, `status: planned` and the `-spec` branch. GitHub stored the issue type as `none` (the contributor account has no triage access); the maintainer sets the `Bug` type by hand. - https://github.com/torrust/torrust-tracker/issues/3413
- 2026-12-29 09:38 UTC - Contributor (Claude Opus 4.8) - Opened spec-only PR #3414 against `develop`. Addressed a CodeRabbit minor finding by creating the issue-local `manual-verification-evidence.md` that the Bug-Fix Process referenced: it records the reproduction attempt as infeasible (the #3366 Windows probe could not provoke `WSAENETRESET` on either socket mode) with the probe output as substitute evidence (V3 `DONE`; V1/V2 pending implementation). Greptile reviewed 5/5 with no findings. - https://github.com/torrust/torrust-tracker/pull/3414
- 2026-12-29 14:05 UTC - Contributor (Claude Opus 4.8) - Spec-only PR #3414 merged into `develop` (maintainer ACKed head `0a40215`). Implemented the fix on branch `3413-udp-receive-loop-windows-icmp-receive-errors` cut from the merged `develop`: T1 added three red classifier unit tests (3 failed, 22 passed), T2 extended `is_per_datagram_receive_error` with named `WSAENETRESET`/`WSAENETUNREACH`/`WSAEHOSTUNREACH` constants matched by raw OS code and turned them green (25 passed; full package lib suite 246 passed), T3 amended ADR `20261215114822_...` in place (Agreement + Amendments), T4 filled V1/V2 in `manual-verification-evidence.md`. Maintainer set issue #3413's GitHub type to `Bug`. - this spec
- 2026-12-29 14:25 UTC - Contributor (Claude Opus 4.8) - Pushed the four implementation commits to the fork and opened implementation PR #3433 against `develop` (`Closes #3413`). The pre-push full test suite passed (107s). Starting the review loop. - https://github.com/torrust/torrust-tracker/pull/3433
- 2026-12-30 13:37 UTC - Contributor (Claude Opus 4.8) - Implementation PR #3433 merged into `develop` (merge commit `c0ba34038`). The review loop addressed five findings F1-F5 (all threads resolved); the production code and tests were stable from the first push, F1/F2 corrected the ADR's Windows coverage claim, and F3-F5 concerned only the PR-review audit record. Archived this spec from `docs/issues/open/` to `docs/issues/closed/` and set `status: done`, the closed `spec-path`, and the moved `related-artifacts` path. - https://github.com/torrust/torrust-tracker/pull/3433

## Acceptance Criteria

A reviewer ticks a criterion once it is verified; the author leaves them unticked.

- [ ] AC1: `classify_received` returns `ReceiveOutcome::Drop` for a receive error whose raw OS code is `WSAENETRESET` (10052).
- [ ] AC2: `classify_received` returns `ReceiveOutcome::Drop` for a receive error whose raw OS code is `WSAENETUNREACH` (10051).
- [ ] AC3: `classify_received` returns `ReceiveOutcome::Drop` for a receive error whose raw OS code is `WSAEHOSTUNREACH` (10065).
- [ ] AC4: An unrelated error that is not tied to one datagram (for example `PermissionDenied`) still returns `ReceiveOutcome::Stop`, and the end of the stream still stops the loop. No existing drop/stop behaviour regresses.
- [ ] AC5: The per-datagram ADR records the widened drop set and the one-line justification for each added code.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-udp-server` (covers the classifier unit tests)
- Pre-push checks (when applicable)

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                             | Human-oriented command/steps                                                                                 | Expected Result                                                                 | Status | Evidence                                     |
| --- | ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Red classifier test before the fix                   | Add the 10052/10051/10065 `Drop` unit tests, run `cargo test -p torrust-tracker-udp-server` before T2       | The three new tests fail (today the codes classify as `Stop`)                   | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Green classifier tests after the fix                 | Run `cargo test -p torrust-tracker-udp-server` after T2                                                      | All classifier tests pass; no existing test regresses                           | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | Reproduction-infeasibility record                    | Summarize the #3366 probe outcome for 10052 and why on-demand provocation is infeasible                      | Documented infeasibility with the strongest substitute evidence                 | DONE   | `manual-verification-evidence.md` section V3 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Record the Rust toolchain used for each command result (stable unless a command needs nightly, for example `cargo +nightly fmt --all -- --check`, recorded as `nightly Rust toolchain`).
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing these scenarios.

### Disposable Verification Scripts

None planned. The classifier unit tests are maintained Rust automatic tests and need no disposable script.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence                                                                                                        |
| ----- | ---------------------- | --------------------------------------------------------------------------------------------------------------- |
| AC1   | DONE                   | `it_should_drop_the_network_reset_reported_for_an_expired_datagram_ttl_on_windows` passes (V2)                   |
| AC2   | DONE                   | `it_should_drop_the_network_unreachable_reported_for_an_earlier_send_on_windows` passes (V2)                     |
| AC3   | DONE                   | `it_should_drop_the_host_unreachable_reported_for_an_earlier_send_on_windows` passes (V2)                        |
| AC4   | DONE                   | `it_should_stop_...not_tied_to_one_datagram` (PermissionDenied) and `..._receive_stream_ends` still pass (V2)    |
| AC5   | DONE                   | ADR `20261215114822_...` Agreement + Amendments list the three codes with per-code justification                |

## Risks and Trade-offs

- **Widening the drop set too far.** Mitigation: each added code is justified individually against the ADR's membership rule (ICMP feedback for one earlier datagram, cleared by the reporting receive, cannot busy-spin). Codes that do not satisfy the rule stay fatal. The change adds exactly three codes, all of the same ICMP-derived family as the already-dropped `WSAECONNRESET`.
- **Masking a genuinely broken socket.** On an unconnected server socket none of these codes indicate the listening socket is broken; they are per-prior-datagram feedback. A truly fatal condition surfaces as a different code and still stops the loop. Residual risk is low and is the same trade-off the ADR already accepted for `WSAECONNRESET`.
- **Unverifiable on real Windows.** The condition cannot be provoked on demand, so correctness rests on the deterministic classifier unit test plus documented Windows semantics, not on an integration reproduction. Accepted and recorded as reproduction-infeasible.
- **`ErrorKind` drift.** Matching by raw OS code (not by the standard library's Windows `ErrorKind` mapping) keeps the classification stable across Rust versions and testable on Linux. Trade-off: the codes are Windows-only magic numbers, named as constants with doc comments, exactly as `WSAEMSGSIZE` already is.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.

## References

- Related issues: #3366 (Windows receive-error probe whose inconclusive `WSAENETRESET` result motivates this follow-up)
- Related PRs: #3294 (original per-datagram receive-error fix that established the classifier and drop set)
- Related ADRs: `packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md`
- Microsoft Winsock documentation of the `recvfrom` error codes `WSAENETRESET`, `WSAENETUNREACH` and `WSAEHOSTUNREACH`

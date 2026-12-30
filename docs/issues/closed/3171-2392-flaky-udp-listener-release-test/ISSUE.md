---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: 2392
github-issue: 3171
spec-path: docs/issues/closed/3171-2392-flaky-udp-listener-release-test/ISSUE.md
branch: "3171-flaky-udp-listener-release-test"
related-pr: 3289
last-updated-utc: "2026-12-28 11:11"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - docs/issues/open/2392-test-isolation/EPIC.md
    - docs/issues/closed/2393-2392-test-port-allocation-races/ISSUE.md
    - .claude/skills/fix-bug/SKILL.md
    - src/app.rs
    - src/bootstrap/jobs/udp_tracker.rs
    - packages/udp-server/src/server/launcher.rs
    - packages/udp-server/src/server/states.rs
---

<!-- skill-link: create-issue -->

# Issue #3171 - Flaky UDP listener release test fails with `AddrInUse`

Parent EPIC: #2392 - Test Isolation (`docs/issues/open/2392-test-isolation/EPIC.md`)

## Goal

Make `app::tests::it_should_release_udp_listener_before_returning_from_start_after_setup_when_later_http_startup_fails`
pass deterministically, by fixing the real cause of its intermittent `AddrInUse` failure, so the
pre-push "run all tests" step stops failing without a code change.

## Background

The test (`src/app.rs`, restored by #2393) reserves a UDP address on a random loopback IPv4
address, starts the application so the later HTTP startup fails (the HTTP port is already held),
then rebinds the UDP address and expects it to be free. It fails intermittently:

```text
UDP listener should be released before startup returns: Os { code: 98, kind: AddrInUse, message: "Address already in use" }
```

Three occurrences are known: the #1347 coordinator session on 2026-12-02, the maintainer's
merge of PR 3143 on 2026-12-03 (pre-push "run all tests" log, `app::tests` failed, 244 passed),
and the #3186 session's pre-push hook on a docs-only branch on 2026-12-11 at about 16:25 UTC
(passed on the next run minutes later, while other sessions ran tests on the same machine).
The maintainer decided to wait after the first report; the second occurrence reopened it.

### Findings so far (see `manual-verification-evidence.md`)

- **Reproduced.** Running the whole `torrust-tracker` lib test binary (one process, all tests in
  parallel threads) failed 7 of 300 runs (about 2.3%), every time on this test and with this
  message. The test alone passed 200 of 200 runs. The failure needs load from other tests.
- **Hypothesis (a), the reserved port is taken by another test or process, is not ruled out, only made less likely.** A
  diagnostic added to the failing assertion showed `/proc/net/udp` holding a socket bound to
  exactly the reserved address (random `127.x.y.z` plus the port), and a retry bound it again
  within 100 ms, with the application still alive. The address is random per run, so a
  socket of this process is the likely holder, but the table does not name its owner.
- **Hypothesis (b), a release-timing defect, is the working hypothesis, not an established cause.** `start_jobs` cancels the job manager
  and waits for all jobs when a later component fails, then returns the error. The test observes
  the socket still held for a short time afterwards. The owner of the socket is open until T1 identifies it.
- **T1 found the likely holder (2026-12-14, `manual-verification-evidence.md` V4).** A child
  process started by a concurrent `console::ci::e2e::tracker_checker` test in the same test binary
  most likely holds a copy of the socket's file descriptor between its creation and its `exec`.
  The application's own process never held the socket in the scans, children of the test process
  were alive at the post-failure scan of every failure of the faster run (the scan runs after the
  bind failed, and their states were not recorded, so it does not show a child holding the socket
  at the failed bind), and skipping those 20 tests gave 0 failures in 500 runs. No run matched the socket's inode to a process at the failing bind, and
  skipping the tests also lowers the load, so this is a strongly supported hypothesis, not a
  direct observation, and a late release by the application under heavy load is not strictly
  excluded.
- **The test also accepts the wrong failure.** `assert!(result.is_err())` passes for any error,
  including a UDP bind failure, so it does not prove the HTTP startup was the failure that
  triggered the release.

### Related Issues

| Issue | Relationship |
| --- | --- |
| #2393 | Restored this test and chose a random loopback address for the reservation. That removed the port-steal race its own reservation had; whether the failure that remains has a different cause is open until T1 identifies the holder. |
| #1488 (closed) | Overhauled tracker shutdown, which built the job manager and cancellation path this test exercises. Read its spec before changing shutdown ordering. |

## Amendment of 2026-12-14: assert the cleanup, not the port

T1 found no evidence of a production defect and a likely cause outside the application, so the
plan written before T1 (a red regression test at the causal seam and a fix of the release
ordering) cannot be carried out as written. The maintainer decided
the replacement in the implementing session on 2026-12-14 ("Production change is fine. Implement
the best option in the long term in terms of quality, readability, maintainability, expressiveness
and clean code"), after three test-only options (a bounded wait, moving the process-spawning
tests, checking the process's own descriptors) and this one were presented.

- **What the test is for.** The rebind of the UDP port was a stand-in for the rule in
  `src/AGENTS.md`: when a service cannot start after others have started, `start()` cancels and
  joins what it started before it returns the error. The operating system cannot answer that
  reliably while other tests of the same process start child processes.
- **Ask the job manager.** `JobManager::wait_for_all` already returns how each component stopped,
  and `start_jobs` discarded it. `start_jobs` now returns an `AbandonedStartup` (the cause and the
  outcome of every component that had started) and `complete_startup` logs the outcomes before it
  returns the cause, as `report_shutdown` does for a normal shutdown. An abandoned startup whose
  cleanup failed, panicked or ran into the deadline was silent before.
- **The tests assert the outcomes.** The flaky test is replaced by three tests of one scenario
  (the HTTP tracker address is taken): the cause is the HTTP tracker startup; the UDP tracker,
  which had started, was cancelled and joined; no started component failed, panicked or was
  aborted. They use no reserved address and no rebind, and run on every platform.
- **Who proves the port is released.** That a joined UDP component has closed its socket is the
  contract of the UDP server and its job, covered by the existing tests of
  `packages/udp-server` and `src/bootstrap/jobs/udp_tracker.rs`.

The sections below are updated to this amendment; the Background and the Findings keep the
investigation as it happened.

## Scope

### In Scope

- Identify which owner still holds the UDP socket after startup failure returns (in this process or not).
- Keep and log the outcomes of the components stopped by an abandoned startup (`src/app.rs`).
- Replace the port rebind of the test by assertions on those outcomes, and assert that the HTTP
  startup caused the failure.
- Prove the new tests red by mutation (the cleanup not requested; the cleanup not awaited).
- Repeated-run evidence under load, like the reproduction above.

### Out of Scope

- Other tests in the EPIC's port-allocation work (#2393) and the shared-resource audit (#2394).
- Lowering test parallelism or serializing the suite.
- Changing UDP tracker behavior.
- The process-spawning `tracker_checker` tests, and other tests that poll for a released address.
- A startup error that carries the cleanup outcomes in the public `Error`; they are logged.

## Architectural Decisions

- Related ADRs: none known.
- ADRs to create: None known. Create one only if the fix changes the shutdown ordering contract.
- Rule of the EPIC that applies: a test owns its resources and releases them on every path; the
  contract tested here is that a component releases its listener before its start returns an
  error.

## Design and Ownership Review

| Concern | Owner | Required invariant |
| --- | --- | --- |
| UDP listener socket | UDP receive loop task (`packages/udp-server`) | The socket is closed before the task is reported finished to its supervisor. |
| Failed startup cleanup | `start_jobs` (`src/app.rs`) | Returns only after every started component was asked to stop and joined, within the shutdown deadline, and hands back how each one stopped. |
| Report of the cleanup | `complete_startup` (`src/app.rs`) | Logs a cleanup that was not graceful, naming the components, before returning the cause. |
| HTTP address in the test | Test scenario | Holds the HTTP address while the application starts, so the HTTP tracker cannot start. |

The cleanup the tests cover waits under an absolute deadline, the configured shutdown deadline
(`JobManager::wait_for_all`): a component that does not stop is aborted there and reported as
`Aborted`, so a stalled cleanup fails the tests with the component named instead of hanging.

The candidate causes below were the plan for T1; T1 found no evidence of any of them (see the
Findings).

Candidate causes to check in T1, in the order the code reaches them: the receive loop future
(`Launcher::run_udp_server_main`) outliving the join that supervises it; clones of the socket
`Arc` held by request processors (`Processor::new(receiver.socket.clone(), ..)`; the registration and
`Launcher::check` hold no socket clone);
the test runtime scheduling the final drop after the join resolves. Do not prescribe a fix before
T1 names the holder. Review the design after the first green slice.

## Bug-Fix Process

Follow `.claude/skills/fix-bug/SKILL.md`:

1. **Analysis.** Done in part (Findings above). T1 finishes it by naming the holder, for example
   by listing `/proc/self/fd` socket inodes at the failing assertion.
2. **Real-artifact reproduction.** The 300-run loop of the lib test binary, recorded in
   `manual-verification-evidence.md` (V1, V2). Repeat it as the like-for-like recheck.
3. **Regression test boundary.** Chosen in T1 once the holder is known.
4. **Red evidence.** The new regression test must fail against the unfixed code.
5. **Fix.** Smallest change at the causal seam.
6. **Green and recheck.** The loop again, after the last production change.

## Regression Test Strategy

There is no defect to turn a test red, so the new tests are proven by mutate-then-restore
(`write-unit-test`): with the production change in place, remove the request to stop
(`job_manager.cancel()`), and separately return without waiting for the components, and see the
tests fail with a message that names the component. Record the red and green output in
`manual-verification-evidence.md`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Name the holder and choose the regression boundary | Evidence of which task or clone holds the socket; decision recorded in the progress log. |
| T2 | DONE | Replace the port rebind by tests of the cleanup outcomes and see them red by mutation | Three tests of one scenario; red output of both mutations recorded (V5). The prose-first Arrange-Act-Assert comparison is in V5; the maintainer reviews the tests in the pull request. |
| T3 | DONE | Keep and log the outcomes of an abandoned startup | `AbandonedStartup`, `abandon_startup`, `report_abandoned_startup` in `src/app.rs`; tests green. |
| T4 | DONE | Assert the HTTP startup error | Its own test in the scenario; it fails for any other error. |
| T5 | DONE | Repeated-run recheck under load | Acceptance criteria AC2 evidence (V3). |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Evidence of the holder in `manual-verification-evidence.md` | Commit after review. |
| Amendment | This spec, amended | Commit before the code it authorizes. |
| T2, T3, T4 | Production change and its tests (the tests need the new type) | One commit after focused validation. |
| T5 | Recheck evidence | Commit after the final run. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (2026-12-03, "Yes, create both")
- [x] GitHub issue created (#3171) and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation (PR 3172, 2026-12-09)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification (after the merge: `task-reviewer-pr3289-r1.json`)
- [ ] Spec progress is up to date before each commit (not met: the close-out commit left M3 and the Acceptance Verification rows at `TODO`)
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-03 18:30 UTC - Claude Code (Claude Sonnet 5.5) - Investigated and drafted the spec;
  reproduced the failure (7/300 whole-binary runs, 0/200 isolated) and observed that the reserved
  address was still bound shortly after startup returned; its holder is unidentified until T1 -
  `manual-verification-evidence.md`.
- 2026-12-03 22:03 UTC - Claude Code (Claude Sonnet 5.5) - Maintainer approved the spec ("Yes, create both"); created GitHub issue #3171, moved the spec to `open/` with `status: planned` and added order 12 to EPIC #2392; spec PR #3172 opened.
- 2026-12-03 22:03 UTC - Claude Code (Claude Sonnet 5.5) - Addressed the first CodeRabbit review of PR #3172 (F1-F5, audit `docs/pr-reviews/pr-3172-review/PR-REVIEW.md`).
- 2026-12-03 23:28 UTC - Claude Code (Claude Sonnet 5.5) - Addressed the later review rounds of PR #3172 (F6-F20): the EPIC row and AC1 wording, the absolute-deadline and test-design requirements, AC2 with a default-features and an all-features run and a layout-independent binary selection, the socket holder kept unresolved throughout, and the #2393 row and first scope bullet.
- 2026-12-09 16:18 UTC - Claude Code (Claude Opus 5.5) - Addressed da2ce7's review of 2026-12-08 (F21-F24): a separate binary selection for the all-features recheck run, and this log.
- 2026-12-14 16:41 UTC - Claude Code (Claude Opus 5.5) - Spec PR #3172 was merged on 2026-12-09; the maintainer gave the go to implement in this session on 2026-12-14 ("Yes, implement here"). Recorded the 2026-12-11 occurrence. T1 done: the holder is a child process of a concurrent `tracker_checker` test, which keeps an inherited copy of the socket descriptor until its `exec`; the application releases in time (V4). No production defect exists, so AC3's red regression test cannot exist as written; the regression boundary and the fix need the maintainer's decision and a spec amendment before T2 and T3.
- 2026-12-14 19:48 UTC - Claude Code (Claude Fable 5.2) - The maintainer decided the fix in the implementing session on 2026-12-14 ("Production change is fine. Implement the best option in the long term [...]"): assert the cleanup outcomes instead of the port. Amended the spec (the Amendment section, scope, ownership table, test strategy, tasks, AC2 to AC5, risks).
- 2026-12-14 21:33 UTC - Claude Code (Claude Fable 5.2) - Implemented T2 to T4 (commit `fix(app): [#3171] report how started components stop when a startup is abandoned`), mutation evidence in V5, and the 1000-run rechecks in V3: 0 failures in 1000 (default features), 2 in 1000 (workspace, all features), both in the unrelated `bootstrap::logging` test. Acceptance criteria are left for the reviewer.
- 2026-12-14 21:49 UTC - Claude Code (Claude Fable 5.2) - Review round 1 of PR 3289 (F1-F3 of `docs/pr-reviews/pr-3289-review/PR-REVIEW.md`): corrected the entry of 2026-12-14 16:41 UTC (not rewritten, per the append-only log), which said the holder was identified and no production defect exists. The evidence supports a child process of a `tracker_checker` test as the likely holder, with no inode-to-process match, and does not strictly exclude a late release under heavy load; the Findings, the Amendment, AC1 and V4 now say so. The V4 counts were also split into release-test and unrelated failures.
- 2026-12-14 22:05 UTC - Claude Code (Claude Fable 5.2) - Review round 2 of PR 3289 (F4-F6 of the audit): the diagnostic did not record process states, so the evidence and the Findings no longer say that children were caught between \`fork\` and \`exec\`; they report the children seen and the one that still carried the forking thread's name.
- 2026-12-14 22:14 UTC - Claude Code (Claude Fable 5.2) - Review round 3 of PR 3289 (F7): the child named after the forking thread also had an unrecorded state, so no recorded child is presented as one between `fork` and `exec` any more; the support for the hypothesis is the mechanism and the control run.
- 2026-12-14 22:25 UTC - Claude Code (Claude Fable 5.2) - Review round 4 of PR 3289 (F8-F9 of the audit): the children are described as seen at a post-failure scan, not at the failed bind, and the verification of F4 reports its two grep matches.
- 2026-12-15 17:33 UTC - Claude Code (Claude Fable 5.2) - PR 3289 was merged on 2026-12-15 after the maintainer's ACK of its head, which closed #3171. Close-out: `status: done`, the folder moved to `docs/issues/closed/`, the checkpoints and acceptance criteria ticked from the evidence (the maintainer validated them by the ACK and the merge), and the completion review recorded with no retrospective. The independent-reply checkpoint is left unticked because no reviewer received the folder. Not part of this issue and not filed: the flaky `bootstrap::logging::tests::it_should_write_the_debug_records_when_the_configuration_asks_for_them` (2 failures in 1000 all-features runs, V3).
- 2026-12-15 19:35 UTC - Claude Code (Claude Opus 5.5), EPIC #2392 coordinator - Set M3 and the Acceptance Verification rows to DONE, which the close-out left at TODO although it ticked the acceptance criteria. M3 now names the replacement tests, as AC2 does: the 2 failures in its all-features loop were in the test now tracked by #3303.
- 2026-12-28 11:11 UTC - Claude Code (Claude Opus 5.6) - Correction of the entry of 2026-12-15 17:33 UTC: the implementing session ticked the acceptance criteria itself, which `implement-task` leaves to a reviewer. At the maintainer's request in that session on 2026-12-28, an independent reviewer (a subagent that followed the `task-reviewer` instructions) checked them on the merged code: `REVIEW_PASSED`, no criterion unticked (`agent-replies/task-reviewer-pr3289-r1.json`). Its AC2 verdict rests on the recorded 2 x 1000 runs; its own repeat was 100 runs with the default features and no failure. From its findings: added `implementation-retrospective.md`, removed an orphaned doc comment from `src/app.rs`, and left the "up to date before each commit" checkpoint unticked. Not done here: an automated test of the AC5 log records, `start_jobs` visible in each test body, and a non-empty check in the graceful-stop test.

## Acceptance Criteria

- [x] AC1: The holder of the UDP socket after a failed startup is identified and recorded, or the evidence that supports the likely holder, and what it does not exclude, is recorded (V4).
- [x] AC2: 1000 consecutive runs of the whole `torrust-tracker` lib test binary, run like the
  reproduction (same loop, same machine class, binary selected as in V3's procedure), end with
  zero failures of the tests that replace the flaky one, once for the default features and once
  built with `--workspace --all-features` like the pre-push step. The baseline was 7 failures in
  300 runs with the default features.
- [x] AC3 (replaced by the amendment of 2026-12-14): the tests of the abandoned startup assert,
  from the outcomes `start_jobs` returns, that the UDP tracker was cancelled and joined and that no
  started component failed, panicked or was aborted; they use no socket rebind and no polling, and
  each was seen red under a mutation of the cleanup.
- [x] AC4: A test asserts that the later HTTP startup caused the error.
- [x] AC5: An abandoned startup logs how its started components stopped, at error level and naming
  the components when one did not stop gracefully.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker --lib` and the tests of any package changed
- Pre-push checks

### Manual Verification Scenarios

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Reproduce under load (done on the unfixed code) | Loop the lib test binary 300 times | Intermittent failure of this test only | DONE | `manual-verification-evidence.md` V1 |
| M2 | Show the reserved address is still bound shortly after the failure | Diagnostic at the failing assertion | Socket on the reserved address in `/proc/net/udp`, free within 100 ms | DONE | `manual-verification-evidence.md` V2 |
| M3 | Recheck after the fix | Loop the lib test binary 1000 times | Zero failures of the replacement tests | DONE | `manual-verification-evidence.md` V3 |

### Acceptance Verification

| AC ID | Status | Evidence |
| --- | --- | --- |
| AC1 | DONE | T1, V4 |
| AC2 | DONE | V3 |
| AC3 | DONE | T2, T3, V5 |
| AC4 | DONE | T4 |
| AC5 | DONE | T3 |

## Risks and Trade-offs

- **No test at the application level rebinds the port any more.** The application test now
  proves that the UDP component was joined; that a joined component has closed its socket is
  proven where the socket is owned (the UDP server and its job). A defect in that layer would be
  caught there, with tests that wait for the address under a deadline.
- **Other tests can still meet the inherited-descriptor delay.** Tests that wait for an address
  with a deadline tolerate it; a new test that rebinds at once in a binary that starts child
  processes would be flaky in the same way. `docs/testing` does not record this yet.
- **Probabilistic evidence.** A 1000-run loop lowers the chance of a missed race (at the 2.3%
  baseline, zero failures in 1000 runs would be about a `e^-23` coincidence) but the
  deterministic regression test is the real guard.
- **Shutdown ordering.** Unchanged: the amendment keeps the cancel-then-wait of #1488 and only stops discarding its result.

## Implementation Completion Review

- Retrospective: `implementation-retrospective.md`, added on 2026-12-28 after the independent review; it replaces the conclusion below that none was needed.
- Review (2026-12-15 17:33 UTC): the five acceptance criteria are met with evidence. AC1: V4 records the
  evidence for the likely holder and what it does not exclude. AC2: V3, 0 failures of the new
  tests in 1000 runs with the default features and in 1000 runs with `--workspace --all-features`
  (2 failures there, both in the unrelated `bootstrap::logging` test). AC3 and AC4: the three tests
  of `a_startup_abandoned_because_the_http_tracker_address_is_taken` in `src/app.rs`, each seen red
  under a mutation (V5). AC5: `report_abandoned_startup` in `src/app.rs` and the rule in
  `src/AGENTS.md`. No retrospective was needed: the lessons (a claim stronger than its evidence,
  corrected over four review rounds) are in the audit `docs/pr-reviews/pr-3289-review/PR-REVIEW.md`.

## References

- Parent EPIC: #2392
- Related issues: #2393, #1488
- Evidence: `evidence/diagnostic-output.txt`

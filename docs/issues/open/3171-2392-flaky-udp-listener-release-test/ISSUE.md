---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: 2392
github-issue: 3171
spec-path: docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md
branch: "2392-flaky-udp-release-test-spec"
related-pr: 3172
last-updated-utc: "2026-12-09 16:18"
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
- **T1 named the holder (2026-12-14, `manual-verification-evidence.md` V4).** A child process
  started by a concurrent `console::ci::e2e::tracker_checker` test in the same test binary holds a
  copy of the socket's file descriptor between its creation and its `exec`. The application's own
  process never held the socket at the failure, and skipping those 20 tests gave 0 failures in 500
  runs. Hypothesis (b) is ruled out; there is no release-timing defect in production code.
- **The test also accepts the wrong failure.** `assert!(result.is_err())` passes for any error,
  including a UDP bind failure, so it does not prove the HTTP startup was the failure that
  triggered the release.

### Related Issues

| Issue | Relationship |
| --- | --- |
| #2393 | Restored this test and chose a random loopback address for the reservation. That removed the port-steal race its own reservation had; whether the failure that remains has a different cause is open until T1 identifies the holder. |
| #1488 (closed) | Overhauled tracker shutdown, which built the job manager and cancellation path this test exercises. Read its spec before changing shutdown ordering. |

## Scope

### In Scope

- Identify which owner still holds the UDP socket after startup failure returns (in this process or not).
- Fix that cause in production code, or, if the delay is unavoidable runtime behavior, document
  why and change the contract the test asserts, with the maintainer's agreement.
- Make the test assert that the HTTP startup caused the failure.
- A deterministic regression test at the causal seam, proven red against the defect.
- Repeated-run evidence under load, like the reproduction above.

### Out of Scope

- Other tests in the EPIC's port-allocation work (#2393) and the shared-resource audit (#2394).
- Lowering test parallelism or serializing the suite.
- Changing UDP tracker behavior other than the release timing of a stopped listener.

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
| Failed startup cleanup | `start_jobs` (`src/app.rs`) | Returns only after every started listener has released its address, within the shutdown deadline. |
| Reservation in the test | Test | Holds the HTTP port until the application is started; asserts the cause of the failure. |

Every awaited operation in the regression test and in the cleanup it covers (the wait for the
UDP receive loop task, `start_jobs`' wait for all jobs, and any readiness wait) runs under an
absolute deadline, so a stalled release fails the test with the address named instead of hanging.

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

The existing test is the artifact-level check, but it only fails under load, so it cannot be the
red test. Select in T1 a deterministic test at the causal seam, for example a `packages/udp-server`
or `src/bootstrap/jobs/udp_tracker.rs` test that cancels a started listener, awaits the supervised
task, and asserts the address is bindable immediately (no polling), failing for the defect. The
existing launcher tests poll with `wait_until_bindable`; a test for this contract must not poll.
Record red and green output in `manual-verification-evidence.md`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Name the holder and choose the regression boundary | Evidence of which task or clone holds the socket; decision recorded in the progress log. |
| T2 | TODO | Add the deterministic regression test and see it red | Red output recorded. Follows the `write-unit-test` progressive loop and its prose-first Arrange-Act-Assert design review before the maintainer reviews it; stop for that review before final verification and commit. |
| T3 | TODO | Fix the release ordering (or document the unavoidable delay) | Smallest production change; green regression test. |
| T4 | TODO | Tighten the app test to assert the HTTP startup error | The test fails for any other error. Same loop and prose-first review as T2, completed before T5 starts, with the maintainer-review stop before final verification and commit. |
| T5 | TODO | Repeated-run recheck under load | Acceptance criteria AC2 evidence. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Evidence of the holder in `manual-verification-evidence.md` | Commit after review. |
| T2 | Regression test, red | Commit after focused validation and review. |
| T3 | Production fix, test green | Commit after focused validation and review. |
| T4 | Tightened app test | Commit after focused validation and review. |
| T5 | Recheck evidence | Commit after the final run. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (2026-12-03, "Yes, create both")
- [x] GitHub issue created (#3171) and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation (PR 3172, 2026-12-09)
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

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

## Acceptance Criteria

- [ ] AC1: The holder of the UDP socket after a failed startup is identified and recorded.
- [ ] AC2: 1000 consecutive runs of the whole `torrust-tracker` lib test binary, run like the
  reproduction (same loop, same machine class, binary selected as in V3's procedure), end with
  zero failures of this test, once for the default features and once built with `--all-features`
  like the pre-push step. The baseline was 7 failures in 300 runs with the default features.
- [ ] AC3: A deterministic regression test, seen red against the defect, covers the release
  contract without polling. If T1 shows that immediate release cannot be guaranteed and the
  maintainer approves a bounded wait instead, this spec is amended and re-approved before T3,
  and AC3 is replaced by that approved contract: the test waits for the release under an absolute
  deadline and fails, naming the address, when the deadline passes.
- [ ] AC4: The app test asserts that the later HTTP startup caused the error.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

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
| M3 | Recheck after the fix | Loop the lib test binary 1000 times | Zero failures | TODO | `manual-verification-evidence.md` V3 |

### Acceptance Verification

| AC ID | Status | Evidence |
| --- | --- | --- |
| AC1 | TODO | T1 |
| AC2 | TODO | V3 |
| AC3 | TODO | T2, T3 |
| AC4 | TODO | T4 |

## Risks and Trade-offs

- **The delay may be runtime behavior, not a bug.** If the final socket drop is deferred by the
  async runtime in a way production code cannot control, the contract "released before start
  returns" cannot hold exactly. Then the test should wait for the release with a bounded wait and
  the spec records that decision; the maintainer decides.
- **Probabilistic evidence.** A 1000-run loop lowers the chance of a missed race (at the 2.3%
  baseline, zero failures in 1000 runs would be about a `e^-23` coincidence) but the
  deterministic regression test is the real guard.
- **Shutdown ordering.** The fix may touch the job manager's stop order built by #1488; keep the change to the UDP listener's release unless the evidence requires more.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If no retrospective is needed, add a progress-log entry saying why.

## References

- Parent EPIC: #2392
- Related issues: #2393, #1488
- Evidence: `evidence/diagnostic-output.txt`

---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: 2392
github-issue: 2906
spec-path: docs/issues/closed/2906-2392-fixed-port-metrics-test-concurrent-runs/ISSUE.md
branch: "2906-fixed-port-metrics-test-concurrent-runs"
related-pr: 3376
last-updated-utc: "2026-12-28 19:04"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/open/2392-test-isolation/EPIC.md
    - docs/issues/closed/2394-2392-audit-shared-test-resources/inventory.md
    - docs/issues/closed/2393-2392-test-port-allocation-races/ISSUE.md
    - tests/metrics/fixed_ports.rs
    - tests/AGENTS.md
    - packages/test-helpers/src/random.rs
---

<!-- skill-link: create-issue -->

# Issue #2906 - Let Two Runs of the Fixed-Port Metrics Test Share a Machine

Parent EPIC: #2392 - Test Isolation (`docs/issues/open/2392-test-isolation/EPIC.md`)

## Goal

Two concurrent runs of the `metrics-fixed-ports` integration test on one machine both pass. The
test keeps covering tracker listeners on fixed ports.

## Background

The shared-resource audit (#2394, finding P2 in its `inventory.md`) found that
`tests/metrics/fixed_ports.rs` starts the tracker with four listeners on fixed ports:
`0.0.0.0:17091` and `17092` (HTTP), `17093` and `17094` (UDP). Within one suite run nothing else
uses them, and they are below the ephemeral range (EPIC rule 6). But a second run of the same test
binary on the same machine binds the same addresses:

1. Run A (an agent's `cargo test`, or its pre-push hook, which runs `cargo test --workspace`)
   starts the tracker on `0.0.0.0:17091`-`17094`.
2. Run B, from another checkout on the same machine, starts the same test while A still holds the
   ports.
3. Run B's tracker fails to start: `ServiceStartup { service: "HTTP tracker", ... AddrInUse }`.

Reproduced on 2026-11-16 at `b009b6425` (Linux 7.0.0): with `0.0.0.0:17091` held by another
process the test fails at once, and running the built test binary twice at the same time, 20
times, failed one of the two runs in all 20 pairs (20 failures in 40 runs).

Where it can happen:

- **Development machines.** Several AI agents run the suite on one machine, directly on the host
  network. This is where the collision happens today.
- **The self-hosted runner.** The `Containerfile` `test` stage runs the whole suite with
  `cargo nextest run` (line 231), and the `release` stage copies from it, so `container.yaml` job
  `test` and `testing.yaml` job `docker-e2e` run this test on the self-hosted runner. They run it
  inside `docker build`, and each `RUN` step of a BuildKit build gets its own network namespace
  unless the build asks for `--network=host`; neither the `Containerfile` nor the workflows do.
  Two concurrent image builds on one runner therefore bind `0.0.0.0:17091` in two different
  namespaces and do not collide. A future job that runs `cargo test` on the runner's host network
  would.
- **GitHub-hosted runners.** One job per virtual machine; no collision.

## Scope

### In Scope

- Make concurrent runs of `metrics-fixed-ports` not collide, keeping listeners on configured
  non-zero ports. Approach, decided by the maintainer on 2026-12-25 (see Architectural
  Decisions): bind the four fixed ports on a random loopback address from
  `torrust_tracker_test_helpers::random::loopback_ipv4()` (#2393) instead of `0.0.0.0`, so two
  runs use different addresses with the same ports. It is Linux only, like the #2393 tests that
  use the helper, so the test is ignored off Linux.
- Update the sentence of `tests/AGENTS.md` that says fixed-port binaries must not run
  concurrently, so that it describes the loopback address (maintainer's answer of 2026-12-25).
- Document in the test why the ports are fixed and how concurrent runs avoid each other.

### Out of Scope

- Other tests (the audit found no other fixed-port listener in Rust tests).
- A new shared port helper (EPIC decision of 2026-11-14).
- Fixed E2E host ports (#2395).

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: none expected.
- Using `loopback_ipv4()` here extends the helper beyond the #2393 tests (nine at first, eight
  since PR #3289). Approving the draft did not approve the extension. The maintainer approved it on
  2026-12-25, in a Claude Code session, with the words "OK, use the loopback helper": the test
  binds its four fixed ports on a random loopback address and is ignored off Linux. Deleting the
  test was the other option considered and is rejected, so `tests/AGENTS.md` keeps naming
  `tests/metrics/fixed_ports.rs` as the canonical pattern for a new integration-test binary.
- The wildcard bind is not part of this test's contract: it covers listeners on configured
  non-zero ports and the aggregate metrics (maintainer's answer of 2026-12-25).

## Design and Ownership Review

The test binary owns one tracker application instance (`tests/AGENTS.md`). The loopback address
is chosen once per run, substituted into the configuration before the tracker starts, and the
listeners are released by the existing fixture shutdown on success, failure and drop paths. No new
fixture type is expected.

- Deadline: the change adds no awaited readiness operation; the fixture's existing startup
  deadline still bounds the tracker start.
- Design-review checkpoint: after T2's first passing run, review the test design (see Test
  Development Loop) before the T3 recheck.

### Test Development Loop

T2 changes a test, so it follows the progressive test-development loop of the `write-unit-test`
skill (`.claude/skills/write-unit-test/SKILL.md`):

- Work in the smallest behavior-focused increment that passes focused validation.
- After each passing increment, and before the next one starts, review its design with the
  mandatory prose-first Arrange-Act-Assert comparison: write temporary prose for each section,
  refactor until the code expresses it, and remove the redundant prose. Confirm that the test
  exposes the one causal initial-state difference, that its fixture owns only incidental mechanics
  (judged by named actions and abstraction level, not caller count), and that the production Act
  and the independently specified expected result stay visible.
- Record each review in `manual-verification-evidence.md` and commit the reviewed increment before
  starting the next one.

## Bug-Fix Process

The defect is in the test, not in tracker behavior. Follow
`.claude/skills/fix-bug/SKILL.md`:

1. Real-artifact reproduction: done while drafting and recorded in this folder's
   `manual-verification-evidence.md` (V1); T1 repeats it on the `develop` the work starts from.
2. Regression boundary: the existing test binary run twice concurrently; a unit test cannot show
   a cross-process collision.
3. Red: the paired-run reproduction before the change. Green: the same paired runs after it.

## Regression Test Strategy

No new test at first: the guard was the paired-run recheck (before the change one run fails in
every pair, so 20 green pairs after the change is strong evidence), recorded in
`manual-verification-evidence.md`.

Changed by the maintainer on 2026-12-28, after the review of PR #3376 (progress log): the test
itself also guards the fix. Before the tracker starts, the test holds the same four ports on a
second loopback address, which plays the part of another run; the tracker then starts only if its
listeners are on an address of their own, so a return to `0.0.0.0` fails a single run. The test
also asserts that the listeners are on the run's address at ports `17091`-`17094`, so it no longer
passes with port `0`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Reproduce on the current `develop` | Held-port and paired-run failures recorded (V1 rerun at `bd8aebd13`: 20 of 20 pairs had one failure). |
| T2 | DONE | Isolate the fixed-port listeners per run | Bind on a random loopback address (decided 2026-12-25, Architectural Decisions); test documents why the ports are fixed. |
| T3 | DONE | Recheck | 20 paired runs, all green (V2: 40 of 40 passed); `linter all` passes. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Reproduction evidence | Documentation-only commit. |
| T2-T3 | Test change and recheck evidence | Commit after the recheck and maintainer review. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2392-fixed-port-metrics-test-concurrent-runs/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-16 17:30 UTC - Claude Code (Claude Opus 5.5), #2394 session - Drafted from audit finding
  P2 after the maintainer classified it as a new problem; reproduced the collision at `b009b6425`.
- 2026-11-17 12:35 UTC - Claude Code (Claude Opus 5.5), EPIC #2392 coordinator - The
  maintainer approved the draft in the review of PR #2891. Created GitHub issue #2906 and
  moved the spec from `docs/issues/drafts/` to `docs/issues/open/`.
- 2026-11-17 15:22 UTC - Claude Code (Claude Opus 5.5), EPIC #2392 coordinator - Made explicit that the
  draft's approval left the loopback-helper extension undecided: the maintainer decides it before
  T2 (da2ce7's review of PR #2910, F1).
- 2026-11-17 15:52 UTC - Claude Code (Claude Opus 5.5), EPIC #2392 coordinator - Scope now
  describes the candidate approach in the conditional (Copilot's review of PR #2910).
- 2026-12-15 19:35 UTC - Claude Code (Claude Opus 5.5), EPIC #2392 coordinator - Checked the spec against `develop`: the problem and the line references still hold. Updated the count of #2393 tests that use the loopback helper (PR #3289 replaced one) and recorded that deleting the test would also change `tests/AGENTS.md`.
- 2026-12-25 19:42 UTC - Claude Code (Claude Opus 5.5) - The maintainer decided the approach on
  2026-12-25 in a Claude Code session, with the words "OK, use the loopback helper": bind the four
  fixed ports on a random address from `loopback_ipv4()` instead of `0.0.0.0`, and ignore the test
  off Linux. That is also his approval to use the helper beyond the #2393 tests; deleting the test
  is rejected. Asked about the remaining points the same day, he chose to update the sentence of
  `tests/AGENTS.md` on concurrent fixed-port binaries and confirmed that the wildcard bind is not
  part of the test's contract. Checked the spec against `develop` at `bd8aebd13`: the test and the
  helper are unchanged. Scope, Architectural Decisions, Risks and T2 updated.
- 2026-12-25 19:44 UTC - Claude Code (Claude Opus 5.5) - T1 done: reproduced at `bd8aebd13`, the
  held port fails the test and 20 of 20 paired runs had one failure (V1 rerun in
  `manual-verification-evidence.md`).
- 2026-12-25 19:50 UTC - Claude Code (Claude Opus 5.5) - T2 and T3 done. The test binds its four
  fixed ports on a random loopback address, is ignored off Linux, and says why in its module
  comment; `tests/AGENTS.md` describes the pattern. The prose-first review and V2 (40 of 40 runs
  passed in 20 pairs) are in `manual-verification-evidence.md`; `linter all` passes. Completion
  review: AC1-AC3 are met with the evidence in Acceptance Verification. No retrospective is needed:
  the work followed the decided approach and changed no assumption of the spec; the one point
  learned, that a process holding a port on `0.0.0.0` still blocks the test, is already in the
  helper's documentation. The maintainer reviewed the change in a Claude Code session on
  2026-12-25 and approved the commit, as the Commit Points table asks.
- 2026-12-25 20:14 UTC - Claude Code (Claude Opus 5.5) - Opened the implementation PR #3376 against
  `develop`.
- 2026-12-28 10:57 UTC - Claude Code (Claude Fable 5.2) - da2ce7 reviewed PR #3376
  (<https://github.com/torrust/torrust-tracker/pull/3376#pullrequestreview-6514341749>). The
  maintainer decided three of its findings on 2026-12-28 in a Claude Code session, with the words
  "Apply all three" in answer to these recommendations: add to the test a guard that holds the
  four ports on a second loopback address before the tracker starts; assert that the listeners are
  on the run's address at ports `17091`-`17094`; and clear the ticks of AC1-AC3 and of the `linter all` line,
  which the author of the work had ticked against the repository's rule. Regression Test Strategy
  updated; the other changes follow in their own commits.
- 2026-12-28 11:06 UTC - Claude Code (Claude Fable 5.2) - Added the two test changes the maintainer decided, each in its own commit: the test holds the four ports on a second loopback address before the tracker starts, and a new scenario asserts the listeners' address and ports. The design reviews, four mutation checks (M1-M4) and a repeat of the 20 paired runs (40 of 40 passed) are in `manual-verification-evidence.md`.
- 2026-12-28 11:07 UTC - Claude Code (Claude Fable 5.2) - Cleared the ticks of AC1-AC3 and of the `linter all` line (da2ce7's review of PR #3376, maintainer's decision of 2026-12-28): the author of the work ticked them in the T2-T3 commit, which the repository's rule forbids; a reviewer ticks a criterion once it is verified. That review found AC2 and AC3 to hold at the head it reviewed, before the test changes of 2026-12-28, and says that AC1 rests on the recorded runs. The Acceptance Verification table keeps the author's evidence for the reviewer.
- 2026-12-28 11:08 UTC - Claude Code (Claude Fable 5.2) - Risks: "CI runs no tests off Linux" was out of date, `platform-behaviour.yaml` runs UDP server tests on Windows (da2ce7's review of PR #3376). Corrected here and in the same sentence of the EPIC's risks.
- 2026-12-28 11:08 UTC - Claude Code (Claude Fable 5.2) - Evidence file, V2 artifact line: names the commit by its subject and says that no command showed the committed file to be the tested one (da2ce7's review of PR #3376).
- 2026-12-28 19:04 UTC - Claude Code (Claude Sonnet 5.6) - PR #3376 merged on 2026-12-28, which closed GitHub issue #2906. The maintainer waived the second-maintainer `ACK` for its head (<https://github.com/torrust/torrust-tracker/pull/3376#issuecomment-8160823593>). Moved the spec to `docs/issues/closed/`. The acceptance-criteria boxes stay unticked: no reviewer has ticked them.

## Acceptance Criteria

- [ ] AC1: Two runs of `metrics-fixed-ports` started at the same time on one Linux machine both
  pass (20 paired runs).
- [ ] AC2: The test still starts listeners on configured non-zero ports and checks the same
  aggregate metrics.
- [ ] AC3: The test documents why its ports are fixed and how concurrent runs avoid each other.
- [ ] `linter all` exits with code `0`

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test --test metrics-fixed-ports`

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| V1 | Reproduce | Hold `0.0.0.0:17091`, run the test; run the built binary twice at once, 20 times | Fails with `AddrInUse` | DONE | `manual-verification-evidence.md` |
| V2 | Recheck | Run the built binary twice at once, 20 times | 40 of 40 pass | DONE | `manual-verification-evidence.md` |

Evidence policy: every recorded command result names the toolchain that produced it (for example
`cargo +stable test`), and the evidence file is created from
`docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | DONE | V2 in `manual-verification-evidence.md`: 20 paired runs, 40 of 40 passed, none with `AddrInUse`; repeated on 2026-12-28 with the guard in place, and M1 and M2 show that a single run fails on `0.0.0.0`. |
| AC2 | DONE | Diff review: the four listeners keep ports `17091`-`17094` and their metrics settings; only the address changes, from `0.0.0.0` to a random `127.a.b.c`. The scenario functions and their assertions are unchanged; since 2026-12-28 a new scenario asserts the four ports (M3 and M4 in the evidence). |
| AC3 | DONE | Diff review: the module comment of `tests/metrics/fixed_ports.rs` says why the ports are fixed and how concurrent runs avoid each other; `tests/AGENTS.md` describes the same pattern. |

## Risks and Trade-offs

- **Linux only.** The loopback range trick does not work on macOS or the BSDs; the test would be
  ignored there. Windows answers on the whole range and is skipped conservatively. Off Linux, CI
  runs only the Windows-specific UDP server tests of `platform-behaviour.yaml`, not this test.
- **Coverage of `0.0.0.0`.** The test stops binding the wildcard address. The maintainer confirmed
  on 2026-12-25 that binding `0.0.0.0` is not part of this test's contract.

## Implementation Completion Review

- Retrospective: not needed (progress-log entry of 2026-12-25 19:50 UTC)
- If the work invalidates an assumption of this spec, changes its design materially, or finds
  something reusable, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this folder; otherwise add a progress-log
  entry that says why none was needed.
- An independent reviewer that receives this folder-style specification records its result in
  `agent-review-reports.md` (`docs/templates/AGENT-REVIEW-REPORTS.md`).

## References

- Parent EPIC: #2392
- Audit: #2394, `docs/issues/closed/2394-2392-audit-shared-test-resources/inventory.md` (P2)
- Loopback helper: #2393, `packages/test-helpers/src/random.rs`

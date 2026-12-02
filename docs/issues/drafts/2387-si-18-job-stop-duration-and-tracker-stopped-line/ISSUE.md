---
schema-version: 1
doc-type: issue
issue-type: feature
status: draft
priority: p2
epic: 2387
github-issue: null
spec-path: docs/issues/drafts/2387-si-18-job-stop-duration-and-tracker-stopped-line/ISSUE.md
branch: "{issue-number}-2387-si-18-job-stop-duration-and-tracker-stopped-line-spec"
related-pr: null
last-updated-utc: "2026-12-02 17:50"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
    - docs/issues/open/2387-review-tracker-lifecycle-logs/decisions.md
    - .claude/skills/create-issue/SKILL.md
    - src/app.rs
    - src/bootstrap/jobs/manager.rs
    - tests/lifecycle/signals.rs
    - tests/lifecycle/shutdown_policy.rs
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Log how long each job took to stop and one final `Tracker stopped` line

**Parent EPIC:** #2387 - Make Tracker Startup and Shutdown Logs Coherent for Operators. Sub-issue SI-18 of 23.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: D10, in [decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md).
- Depends on: SI-9, SI-14.
- Working order and rules common to all sub-issues: [EPIC.md](../../open/2387-review-tracker-lifecycle-logs/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: [baseline-lifecycle-logs.md](../../open/2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md) and the two captures beside it.

## Goal

Each job outcome line says how long the job took to stop, and the last line of a run says how the run ended: `APPLICATION: Tracker stopped outcome=graceful signal=SIGTERM jobs_completed=<n> jobs_failed=<n> jobs_aborted=<n> elapsed_in_ms=<n> exit_code=0`.

## Background

The job manager logs an outcome for each job, without a duration, so an operator who tunes the shutdown deadline cannot see which job is slow. The last line is `Torrust tracker successfully shutdown.` on success. On failure one `ERROR` summary exists, `Torrust tracker shutdown was incomplete…` with `incomplete_components` (`src/app.rs:176-180`, asserted by `tests/lifecycle/shutdown_policy.rs:29`), and the per-job facts are in `WARN` lines. Nothing states the exit code. The signal that started the stop is only inside a message: `Torrust tracker shutting down (SIGTERM) ...` (`src/app.rs:158`).

## Scope

### In Scope

- `elapsed_in_ms` on every job outcome line (completed, cancelled, failed, panicked, aborted), measured from the moment that job was asked to stop. A job that ended before it was asked to stop logs what the specification pull request decides (for example the time since the shutdown began).
- The final line. On a clean stop it is `INFO` with `outcome=graceful`. Otherwise it is `ERROR` with `outcome=incomplete`, the counts, and the names of the jobs that failed or were aborted.
- `signal` is the signal that started the stop. A stop for another reason (a failed start that joins its jobs) uses a value the specification defines.
- `exit_code` is the code the process returns. The line is logged where that code is known.
- Replace `Torrust tracker successfully shutdown.` and `report_shutdown`'s messages with the final line; update `tests/lifecycle/signals.rs` and `tests/lifecycle/shutdown_policy.rs`.
- Move the signal name out of the message of `Torrust tracker shutting down ({signal}) ...` into a `signal` field, and make the line a plain sentence (maintainer, 2026-11-24). Update its readers: `tests/lifecycle/signals.rs:41,72,76` and `packages/hung-component-tracker/tests/hung_component_abort.rs:51`.
- Log the final line from the library, not from `src/main.rs`, so the test-only executable `packages/hung-component-tracker` prints it too (maintainer, 2026-11-24).
- Update the catalogue of lifecycle lines and the section "Changes in 4.0.0" in `docs/logging.md` for every line this issue changes.

### Out of Scope

- Changing shutdown behavior, ordering or deadlines.
- `run_id` on the final line: SI-22 adds it.

## Findings of the coordinator's check (2026-11-24)

The EPIC coordinator compared this draft with the code at `develop` `6a058dd4d` on 2026-11-24. Nothing changed since the draft was written; these are cases the draft did not name. The session that completes the draft checks each one and decides how its specification uses it.

- A failed start cancels and waits for the jobs already started, then discards their outcomes (`src/app.rs:297-303`). The exit code is decided by `Error::exit_code` (`src/app.rs:102`) and used in `src/main.rs:41-47`, so the line spans two files and two binaries.
- Jobs aborted at the deadline without ever being asked to stop (`src/bootstrap/jobs/manager.rs:733,836`) have no "asked to stop" instant. The per-job instants are in `request_shutdown` and `mark_finished` (`manager.rs:469-512`), under the registry lock.
- The five outcomes match `JobStatus` (`manager.rs:72-78`); the exit code comes from `shutdown_exit_code` (`manager.rs:104`). Signals: `SIGINT` and `SIGTERM` (`src/app.rs:197-228`); on other platforms only Ctrl-C.
- The tests of `packages/hung-component-tracker` read the message `Job was aborted after the shutdown deadline`, the `job` and `incomplete_components` fields of the JSON records and the signal name (`tests/hung_component_abort.rs`).

The bullets below come from the recheck of 2026-12-01 against `develop` `c5d7f8017`, after the JSON logs of #2766 (PRs 3083, 3103 and 3114).

- The JSON record owns the keys `timestamp`, `level`, `kind` and `target`, and writes an event field with one of those names as `field_<name>` (and a name that an earlier field took, repeated until it is free); the event's own `message` field is the record's `message` and is not renamed (`src/bootstrap/logging/record.rs`). A field name of this issue must not be one of them.

The bullets below come from the recheck of 2026-12-02 against `develop` `7db78c6a5`, after #2766 closed (PR 3136; the JSON logs landed in PRs 3083, 3103, 3114 and 3127). Line numbers in this draft are as of the commit named in the paragraph that introduced them; the session that takes this sub-issue rechecks the draft at its start (see the EPIC, Progress Log of 2026-12-02).

- The exit code is not decided at `src/main.rs:34`: it is `Error::exit_code` (`src/app.rs:102`) and `src/bootstrap/exit_code.rs`, used at `src/main.rs:41-47`; the codes are `0`, `1` and `2` only. The shutdown line is `src/app.rs:180`, the success line `:196` and the error line `:198` (EPIC decision 4 of 2026-11-24 cites `:158`).
- A panic ends the application task: `exit_code_after` returns `1` and the process writes a `panic` record, with no shutdown sequence, so `Tracker stopped` can never appear there.
- A failed start already ends with a `startup_failure` record that carries `exit_code` (`src/bootstrap/logging/report.rs:33`): "a failed start joins its jobs" must not duplicate that outcome. `exit_code` and `signal` are not reserved record keys.
- More readers of the old lines: `tests/lifecycle/signals.rs:46,142,148` and `tests/lifecycle/shutdown_policy.rs:27,29` read `successfully shutdown` and `shutdown was incomplete`. `src/console/profiling.rs:67,229` and `docs/profiling.md:62` print their own `Torrust successfully shutdown.` with `println!` on stdout, which conflicts with the ADR's empty stdout; they are outside this draft and are worth a note to the coordinator.

## Architectural Decisions

- Related decisions: D10 of the EPIC. After SI-2 is merged, the logging ADR it creates governs this work.
- ADRs to create: none.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Record when each job is asked to stop | The job manager keeps the instant; unit tests |
| T2 | TODO | `elapsed_in_ms` on outcome lines | With tests |
| T3 | TODO | Final line on a clean stop | With tests; old success message removed |
| T4 | TODO | Final line on an incomplete stop | With tests for failed and aborted jobs |
| T5 | TODO | Recapture | A clean stop and an incomplete stop |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Record when each job is asked to stop | Commit after focused validation and review. |
| T2 | `elapsed_in_ms` on outcome lines | Commit after focused validation and review. |
| T3 | Final line on a clean stop | Commit after focused validation and review. |
| T4 | Final line on an incomplete stop | Commit after focused validation and review. |
| T5 | Recapture | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2387-si-18-job-stop-duration-and-tracker-stopped-line/ISSUE.md`
- [ ] Draft completed by the sub-issue session and approved by the maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer reports recorded in issue-local `agent-review-reports.md` when reviewers received this folder-style specification
- [ ] Committer verified spec progress is up to date before commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the agent.

- 2026-11-23 16:16 UTC - Claude Code (Fable 5.2) - Drafted with EPIC #2387 from the maintainer's decisions of 2026-11-21 and 2026-11-23. Not approved as a final specification; no GitHub issue created.
- 2026-11-23 16:53 UTC - Claude Code (Fable 5.2) - Renumbered the sub-issues by working order after review round 1 of PR 3010 (finding F4); this draft's number and its references to other sub-issues follow the new numbers.
- 2026-11-23 17:29 UTC - Claude Code (Fable 5.2) - Corrected after the CodeRabbit review of PR 3010 (audit findings F15 to F22): this draft now names the maintainer's approval before the GitHub issue is created; the drafts of SI-4, SI-8, SI-9, SI-13 and SI-23 have one more correction each.
- 2026-11-24 12:46 UTC - Claude Code (Opus 5.5), EPIC coordinator - Compared with the code at `develop` `6a058dd4d`: corrected the claims the code contradicts, recorded the maintainer's answers of 2026-11-24 that concern this draft, and added "Findings of the coordinator's check" (order B′ of D1 places #2766 after SI-1 and before SI-2).
- 2026-12-01 17:51 UTC - Claude Code (Sonnet 5.5), EPIC coordinator - Rechecked against `develop` `26fffbcfe` after the JSON logs of #2766 (PRs 3083 and 3103) and recorded what changes for this draft.
- 2026-12-01 19:49 UTC - Claude Code (Sonnet 5.5), EPIC coordinator - Review round 2 of PR 3115 (da2ce7): said that `message` is not renamed and that the tests read JSON fields.
- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5), spec sync session - Rechecked against `develop` `7db78c6a5` after #2766 closed: corrected the facts the code contradicts and added the missing cases (recheck bullets of 2026-12-02).

## Acceptance Criteria

- [ ] AC1: Every job outcome line has `elapsed_in_ms`.
- [ ] AC2: The last line of every run that reached the job manager is `Tracker stopped` with the fields above.
- [ ] AC3: `exit_code` equals the process exit code.
- [ ] AC4: On an incomplete stop the line is `ERROR` and names the jobs.
- [ ] AC5: "Changes in 4.0.0" lists the removed success message and the new line.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- Relevant tests for changed components, including tests that assert log output
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Clean stop | Start the release tracker and send `SIGTERM`; compare `exit_code` with the shell's `$?` | `outcome=graceful exit_code=0`, and `$?` is `0` | TODO | `manual-verification-evidence.md` section V1 |
| M2 | `Ctrl-C` | Stop it with `Ctrl-C` | `signal` names the interrupt signal | TODO | `manual-verification-evidence.md` section V2 |
| M3 | Incomplete stop | Use the lifecycle test scenario with a job that outlives the deadline | `ERROR … outcome=incomplete … exit_code=1` with the job's name | TODO | `manual-verification-evidence.md` section V3 |

Notes:

- Manual verification is mandatory even when automated tests pass. Record the actual commands, output and relevant tracker logs in `manual-verification-evidence.md`, created from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- Every recorded command result names the toolchain or runtime that produced it when one can affect behavior.
- The capture steps are the ones of the baseline: start the release binary, poll the health check, wait one second, send `SIGTERM`, strip ANSI codes.

### Disposable Verification Scripts

None planned. If one is needed, record its path, purpose and removal owner here before creating it.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | {test/log/PR link} |
| AC2 | TODO | {test/log/PR link} |
| AC3 | TODO | {test/log/PR link} |
| AC4 | TODO | {test/log/PR link} |
| AC5 | TODO | {test/log/PR link} |

## Risks and Trade-offs

- Tests and scripts wait for the old success message. Mitigation: updated here and listed in "Changes in 4.0.0".
- The final line is not logged when the process is killed. Mitigation: documented; that is what its absence means.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- Send a short final report to the EPIC coordinator: the pull request links and anything that affects another sub-issue.

## References

- Parent EPIC: #2387, [EPIC.md](../../open/2387-review-tracker-lifecycle-logs/EPIC.md)
- Decisions: [decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md) (D10)
- Baseline: [baseline-lifecycle-logs.md](../../open/2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md)

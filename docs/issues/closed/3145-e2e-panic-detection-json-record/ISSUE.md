---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: null
github-issue: 3145
spec-path: docs/issues/closed/3145-e2e-panic-detection-json-record/ISSUE.md
branch: "3145-e2e-panic-detection-json-record"
related-pr: 3153
last-updated-utc: "2026-12-03 11:41"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/logging.md
---

<!-- skill-link: create-issue -->

# Issue #3145 - The E2E runner cannot detect a tracker panic since the logs are JSON records

## Goal

The E2E runner fails a run when the tracker container logs hold a `panic` record, whatever the order of the fields in the record.

## Background

Since #2766 the tracker writes flat JSON records on stderr, and the panic hook writes a panic as one record with `"kind":"panic"` (`src/bootstrap/logging/report.rs`, `src/bootstrap/logging/record.rs`, `docs/logging.md`). The text of the Rust runtime (`thread 'x' panicked at ...`, `note: run with RUST_BACKTRACE=1 ...`) is no longer written.

`TrackerContainer::assert_there_are_no_panics_in_logs` (`src/console/ci/e2e/tracker_container.rs`) still decides that there was no panic with `!(logs.contains(" panicked at ") || logs.contains("RUST_BACKTRACE=1"))`. Neither text appears any more, so the check always passes and cannot detect a panic. Found by the verification of EPIC #2387.

A search of `src`, `packages`, `tests`, `contrib`, `share`, `.github/workflows` and `docs/logging.md` found no other reader that detects a panic from text. The other E2E log reader, `RunningServices::parse_from_logs`, already reads JSON records.

## Scope

### In Scope

- Extract the log-text decision into a small function and make it read the logs as JSON records: a line that is a JSON object with `kind == "panic"` is a panic, whatever the position of the field. Lines that are not JSON objects are ignored.
- Keep the failure message that prints the logs.
- A unit test that fails before the fix and passes after.

### Out of Scope

- Any other change of the E2E runners or of the log format.
- The specs of EPIC #2387.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`
- ADRs to create: None known

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- analysis: the check reads text that the tracker no longer writes;
- reproduction: write a real `panic` record with the tracker's panic hook and show the old check passes it (M1);
- regression test: a unit test with a panic record (fields in two orders), a clean log and a non-JSON line, red before the fix;
- production fix: parse the lines as JSON records;
- green evidence and like-for-like recheck (M2).

## Regression Test Strategy

A unit test of the extracted function in `tracker_container.rs`: it is the causal seam (a pure function from log text to a verdict), deterministic and needs no Docker. Red/green output goes to `manual-verification-evidence.md`.

## Implementation Plan

| ID  | Status | Task                                                         | Notes / Expected Output                              |
| --- | ------ | ------------------------------------------------------------ | ---------------------------------------------------- |
| T1  | DONE   | Reproduce with a real panic record                           | Old check passes a panic record (evidence)           |
| T2  | DONE   | Extract the decision and add the failing unit test           | Test red against the old text check                  |
| T3  | DONE   | Match `kind == "panic"` in the JSON records                  | Test green, order of fields irrelevant               |
| T4  | DONE   | Manual verification and evidence                             | Panic record caught, clean run passes                |

## Commit Points

| Task   | Coherent change set                          | Commit policy                                        |
| ------ | -------------------------------------------- | ---------------------------------------------------- |
| T2, T3 | The extracted function, its test and the fix | Commit after focused validation and required review. |
| T4     | Evidence file                                | Commit after the manual verification.                |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/closed/3145-e2e-panic-detection-json-record/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5) - Drafted the specification.
- 2026-12-02 18:03 UTC - Claude Code (Sonnet 5.5) - Spec approved by the maintainer; issue #3145 created.
- 2026-12-02 18:09 UTC - Claude Code (Sonnet 5.5) - Fix, tests and manual verification done in the commit `fix(e2e): [#3145] detect the JSON panic record in the tracker logs`; no retrospective needed: the plan held, with no design change or surprise.
- 2026-12-03 09:22 UTC - Claude Code (Sonnet 5.5) - Review round 1 of PR 3153: M2 repeated with a real recorded run, the acceptance criteria unticked until a reviewer confirms them, Arrange-Act-Assert comments added to the tests.
- 2026-12-03 09:32 UTC - Claude Code (Sonnet 5.5) - Review round 2 of PR 3153: the captured clean-run log is kept in `evidence/clean-run.log`.
- 2026-12-03 09:51 UTC - Claude Code (Sonnet 5.5) - Review round 3 of PR 3153: the CI sentence and the setup line of the evidence file corrected.
- 2026-12-03 11:41 UTC - Claude Code (Sonnet 5.5) - PR 3153 merged, issue closed; spec archived to `docs/issues/closed/`. `da2ce7` approved the final head of the pull request, and the acceptance criteria were ticked on that basis; the review audit is in `docs/pr-reviews/pr-3153-review/PR-REVIEW.md`.

## Acceptance Criteria

- [x] AC1: A log with a `{"kind":"panic",...}` record makes the check fail, with the fields in any order.
- [x] AC2: A log with only `log` records, or with text that merely mentions a panic, passes the check.
- [x] AC3: The unit test fails with the old check and passes with the fix.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test` of the touched module

### Manual Verification Scenarios

| ID  | Scenario                  | Human-oriented command/steps                                            | Expected Result            | Status | Evidence                                     |
| --- | ------------------------- | ----------------------------------------------------------------------- | -------------------------- | ------ | -------------------------------------------- |
| M1  | Real panic record caught  | Capture a record from the panic hook and feed it to the check           | The check reports a panic  | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Clean run passes          | Feed the logs of a clean tracker run to the check                       | The check passes           | DONE   | `manual-verification-evidence.md` section V2 |

### Acceptance Verification

| AC ID | Status | Evidence           |
| ----- | ------ | ------------------ |
| AC1   | DONE   | Reviewed with the pull request and approved by `da2ce7` at the final head. Evidence: `manual-verification-evidence.md`, unit tests in `tracker_container.rs` |
| AC2   | DONE   | Reviewed with the pull request and approved by `da2ce7` at the final head. Evidence: `manual-verification-evidence.md`, unit tests in `tracker_container.rs` |
| AC3   | DONE   | Reviewed with the pull request and approved by `da2ce7` at the final head. Evidence: `manual-verification-evidence.md`, unit tests in `tracker_container.rs` |

## Risks and Trade-offs

- A log collector may prefix a line (`docker compose logs` writes `service  | {...}`); the reader of `RunningServices` starts at the first `{`, and this check does the same.

## Implementation Completion Review

- Retrospective: not needed; see the progress log.

## References

- Related issues: #2387, #2766
- Related ADRs: `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`

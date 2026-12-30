---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p3
epic: null
github-issue: 3419
spec-path: docs/issues/closed/3419-ignore-udp-receive-error-probe-lock-file/ISSUE.md
branch: "3419-ignore-udp-receive-error-probe-lock-file"
related-pr: 3423
last-updated-utc: "2026-12-30 12:24"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - contrib/dev-tools/git/hooks/pre-commit.sh
    - docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/Cargo.toml
---

<!-- skill-link: create-issue -->

# Issue #3419 - Ignore the lock file of the UDP receive-error probe

## Goal

Running the pre-commit checks leaves no untracked file in the working tree.

## Background

The UDP receive-error probe kept as evidence for issue #3366 is a standalone Cargo workspace with no committed `Cargo.lock` and no ignore rule for it. The pre-commit step `cargo machete --with-metadata` (`contrib/dev-tools/git/hooks/pre-commit.sh`) runs `cargo metadata` on every manifest it finds, which writes the lock file. The file comes back after every commit, including the commits the merge script amends, however often it is deleted.

Classification: bug, because a routine check leaves an unexpected untracked file in every checkout.

## Scope

### In Scope

- A `.gitignore` with a `Cargo.lock` line in `docs/issues/closed/3366-udp-receive-loop-windows-recv-error/evidence/receive-error-probe/`, as `docs/issues/closed/1348-1347-add-tests-udp-core/manual-verification/invalid-connection-id/.gitignore` already does.

### Out of Scope

- Changing the pre-commit hook, the `cargo machete` flags or the merge script.
- A general rule for future standalone crates under `docs/`.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: none known.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Follow `.claude/skills/fix-bug/SKILL.md`.

- Analysis: `cargo metadata` writes a lock file next to a manifest that is its own workspace root and has none.
- Reproduction: done, see `manual-verification-evidence.md` V1.
- Regression test: none practical, see below.
- Fix and recheck: add the ignore file, then repeat V1.

## Regression Test Strategy

No maintained automatic test: the fix is an ignore rule for one evidence folder, and a test for it would only restate the rule. The substitute evidence is the like-for-like recheck (M1) and `git check-ignore -v`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                             | Notes / Expected Output                                                   |
| --- | ------ | -------------------------------- | ------------------------------------------------------------------------- |
| T1  | DONE   | Add `.gitignore` to probe folder | `git check-ignore -v` names the new rule for the probe's `Cargo.lock` |

## Commit Points

| Task | Coherent change set         | Commit policy                  |
| ---- | --------------------------- | ------------------------------ |
| T1   | The new `.gitignore` file   | Commit after the recheck (M1). |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Committer verified spec progress is up to date before commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-29 10:15 UTC - Agent (Claude Sonnet 5.6) - Drafted the spec after reproducing the bug - `manual-verification-evidence.md` V1
- 2026-12-29 10:45 UTC - Agent (Claude Sonnet 5.6) - Maintainer approved the draft; issue #3419 created and the spec moved to `docs/issues/open/`; spec-only PR first (default)
- 2026-12-29 10:49 UTC - Agent (Claude Sonnet 5.6) - Opened the spec-only pull request #3420
- 2026-12-29 11:55 UTC - Agent (Claude Sonnet 5.6) - Added the ignore rule and rechecked (V2); no retrospective: nothing deviated from the plan
- 2026-12-29 12:02 UTC - Agent (Claude Sonnet 5.6) - Pre-push checks passed and the fix pull request #3423 was opened
- 2026-12-29 12:21 UTC - Agent (Claude Opus 5.6) - Repeated the AC1 check with the `.gitignore` committed, after a review finding on #3423: `git status --short` prints nothing - `manual-verification-evidence.md` V3
- 2026-12-30 12:24 UTC - Agent (Claude Opus 5.6) - Pull request #3423 was merged (2026-12-30 12:23 UTC, merge commit `33d0c9049`) and issue #3419 closed; spec archived to `docs/issues/closed/`

## Acceptance Criteria

- [x] AC1: after `cargo machete --with-metadata`, `git status --short` shows no file in the probe folder
- [x] `linter all` exits with code `0`
- [x] Manual verification scenarios are executed and documented in `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps                                                                                 | Expected Result                        | Status | Evidence                                 |
| --- | -------- | ------------------------------------------------------------------------------------------------------------ | -------------------------------------- | ------ | ---------------------------------------- |
| M1  | Recheck  | Delete the probe's `Cargo.lock`, run `cargo machete --with-metadata`, then `git status --short` | The lock file exists and is not listed | DONE   | `manual-verification-evidence.md` sections V2 and V3 |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | Reviewer recheck 2026-12-29 11:56 UTC: lock file written by `cargo machete --with-metadata`, not listed by `git status --short`; `git check-ignore -v` names the new rule. Repeated 2026-12-29 12:21 UTC with the `.gitignore` committed: `git status --short` prints nothing (`manual-verification-evidence.md` V3) |

## Risks and Trade-offs

- The lock file is still written on disk; it is only hidden from git. Acceptable for a throwaway probe with no dependencies.

## Implementation Completion Review

- Retrospective: none needed; the fix is the planned one-line ignore rule and nothing deviated from the plan.

## References

- Related issues: #3366

---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: 3194
github-issue: 3399
spec-path: docs/issues/closed/3399-3194-specs-docker-security-overhaul/ISSUE.md
branch: "3399-batch-5-docker-security-specs"
related-pr: 3402
last-updated-utc: "2026-12-29 13:08"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3399 - Specs for the Docker Security Overhaul (#1457, #1458, #1461)

**Parent EPIC:** #3194 (batch 5 of 7, row 5 of its Subissues table).

## Goal

Give the legacy issues #1457 (an EPIC), #1458 and #1461 their spec in `docs/issues/open/`, in one spec-only pull
request, so the repository holds the record of each.

## Background

EPIC #3194 makes the repository the source of truth for maintainer issues. These three issues were filed by josecelano
in April 2025, before that rule, so (EPIC decisions 1 and 4) their specs are copies of the GitHub issue body, marked as
not reviewed against the code.

The maintainer approved starting this batch on 2026-12-28, in the coordinator session of EPIC #3194. When the batch
started (2026-12-28) the three issues were open, had no comments and had no folder in `docs/issues/`. #1457 has five
sub-issues on GitHub: #1458 and #1461 (open) and #1459, #1460 and #1463 (closed, with specs already in
`docs/issues/closed/`).

## Scope

### In Scope

| Issue | State on GitHub | Folder in `docs/issues/open/` | Notes |
| ----- | --------------- | ------------------------------ | ----- |
| #1457 | open, label `EPIC` | `1457-docker-security-overhaul/EPIC.md` | Its Subissues table lists the five children GitHub links |
| #1458 | open | `1458-1457-create-secure-credentials-guide/ISSUE.md` | `epic: 1457` (explicit parent) |
| #1461 | open | `1461-1457-implement-image-signing/ISSUE.md` | `epic: 1457` (explicit parent) |

- Each spec is a copy of the issue body (none of the three issues has comments), with a visible note that it was copied
  when the repository record was created and not reviewed against the code. Formatting changes needed by `linter all`
  are listed in `manual-verification-evidence.md`.
- No owner is assigned (EPIC #3194, decision 3).
- This sub-issue's `manual-verification-evidence.md`.
- The spec-only pull request, saying `Related to #<n>` for each issue and this sub-issue.

### Out of Scope

- Reviewing the issues against the code, changing their scope, or implementing anything.
- The specs of #1459, #1460 and #1463, which already exist and are not edited.
- Any edit or comment on GitHub issues #3194, #1457, #1458 and #1461.
- Editing the EPIC #3194 spec (its coordinator updates the Subissues table). Linking this sub-issue to #3194 and
  setting its issue type are maintainer actions: the bot account cannot do either.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: None known.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable (documentation only).

## Implementation Plan

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | DONE | Write the copied specs of #1457, #1458 and #1461 | One folder each; frontmatter agrees with the issue; body copied |
| T2 | DONE | Record the manual verification | `manual-verification-evidence.md` of this folder |
| T3 | DONE | Open the spec-only pull request | Body has `Related to #<n>` for the three issues and this sub-issue, no closing keyword |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1, T2 | The three copied specs and this spec | One signed commit after `linter all`, the frontmatter validator and the pre-commit gate pass |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted
- [x] GitHub issue created (#3399) and issue number added to this spec
- [x] Implementation completed (three copied specs written)
- [x] Automatic verification completed
- [x] Manual verification executed and recorded in `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Reviewer validated acceptance criteria (the maintainer reviewed the diff of PR #3402 and posted the [ACK of its head](https://github.com/torrust/torrust-tracker/pull/3402#issuecomment-8181307675))

### Progress Log

- 2026-12-28 12:10 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - The maintainer approved starting batch 5 (2026-12-28, coordinator session of EPIC #3194). Created issue #3399 as josecelano-bot (the issue type stayed unset: the bot has no permission to set it) and wrote the three copied specs.
- 2026-12-28 12:30 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Opened PR #3402; scanned its title, body and commit messages for closing keywords: no match.
- 2026-12-28 20:19 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Review round of PR #3402: left the acceptance criteria unticked for the reviewer, as the template says (the evidence stays in the Acceptance Verification table), and set `last-updated-utc` from the clock.
- 2026-12-28 20:27 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Correction of the times of the first two entries above, which were written without reading a clock and are kept as they were written (the log is append-only; the first version of the 20:19 entry replaced them in place, which review 6536043435 found): #3399 was created at 18:00:38 UTC, the three copied specs were committed at 18:07:12 UTC and PR #3402 was created at 18:11:21 UTC (GitHub and `git log`). The same wrong time 12:00 UTC was in the entry of each of the specs of #1457, #1458 and #1461 and in `last-updated-utc` of the four specs and of the evidence file; the frontmatter values were corrected, and each entry is corrected by a new entry in its own log.
- 2026-12-28 20:35 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Review rounds of PR #3402: set `last-updated-utc` of the three copied specs from the clock at this edit (it had kept the time of the copy), and repeated the ordered comparison of V2 without `diff -B`, so that blank-line changes show.
- 2026-12-28 20:43 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - `last-updated-utc` of this spec, of the three copied specs and of the evidence file is the time of the last edit of each file, from the clock; the entry of 20:27 UTC above said the copied specs were corrected to 18:07, the time of the copy, which was not the rule.
- 2026-12-29 13:08 UTC - AI assistant (Claude Code, Claude Opus 5.6) - PR #3402 merged by the maintainer at 2026-12-29 13:01 UTC (merge `4e92cc03c`), after they said in the session of this sub-issue that they had reviewed the diff, and posted the `ACK` of its head (2026-12-29 09:42 UTC). On their word in the same session, #3399 was linked under #3194 and its type set to Task with the maintainer's account (2026-12-29). Checked the merged `develop` (V4 of the evidence file), ticked the acceptance criteria on the basis of the maintainer's review, set the status to `done` and moved the folder to `docs/issues/closed/`. No retrospective file: see the Implementation Completion Review.

## Acceptance Criteria

- [x] AC1: `docs/issues/open/` has `1457-docker-security-overhaul/EPIC.md`, `1458-1457-create-secure-credentials-guide/ISSUE.md`
  and `1461-1457-implement-image-signing/ISSUE.md`; the EPIC lists all five children of #1457.
- [x] AC2: Each spec's `github-issue` and `spec-path` agree with its folder and the GitHub issue; `epic: 1457` in the two
  children.
- [x] AC3: Each spec is a copy of the issue body, without changes of scope, with a visible "copied, not reviewed" note.
- [x] AC4: The pull request body says `Related to #<n>` for each issue and this sub-issue, and has no closing keyword.
- [x] `linter all` exits with code `0`
- [x] Manual verification is executed and documented in `manual-verification-evidence.md`

## Verification Plan

### Automatic Checks

- `linter all`
- The frontmatter validator
- The pre-commit gate

### Manual Verification Scenarios

The default completion policy of the template applies with the adaptation of the EPIC's Delivery Strategy. The scenario
runs on the pull request branch before the merge. No exception to the template's manual verification rule is claimed.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Open each spec by its path | `ls` and `grep` of the three specs | Folder name, `github-issue`, `spec-path`, `epic` agree with the issue | DONE | `manual-verification-evidence.md` |
| M2 | Compare bodies with the issues | `gh-bot` issue bodies against the spec text | Body matches the issue text | DONE | `manual-verification-evidence.md` |
| M3 | Check the pull request body | `gh-bot` PR body scan | `Related to #<n>` lines, no closing keyword | DONE | `manual-verification-evidence.md` |

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | DONE | `manual-verification-evidence.md` V1 and V4 |
| AC2 | DONE | `manual-verification-evidence.md` V1 and V4 |
| AC3 | DONE | `manual-verification-evidence.md` V2 and V4 |
| AC4 | DONE | `manual-verification-evidence.md` V3 |

## Risks and Trade-offs

- A copied spec may describe code that no longer exists. Accepted: each spec says it was not reviewed (EPIC decision 4).
- The copy of #1461 includes an untested guide generated by an AI model, as the issue says; it is kept as written.

## Implementation Completion Review

- The merged specs match the issues (V4 of the evidence file). The only deviation from an exact copy is the three
  formatting lines of #1461 that `linter markdown` required.
- No `implementation-retrospective.md`: the design and the plan did not change. The review of PR #3402 found mistakes in
  the records of this batch (log times written without reading a clock, a copy check that could not see added lines), and
  its [audit](../../../pr-reviews/pr-3402-review/PR-REVIEW.md) holds each one with its correction.

## References

- Parent EPIC: #3194
- Related issues: #1457, #1458, #1461, #1459, #1460, #1463
- Related PRs: #3402 (merged 2026-12-29 13:01 UTC)

---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: 3194
github-issue: 3201
spec-path: docs/issues/closed/3201-3194-specs-closed-legacy-issues/ISSUE.md
branch: "3194-batch-1-closed-specs"
related-pr: 3204
last-updated-utc: "2026-12-09 20:23"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3201 - Closed specs for #1775 and #601

**Parent EPIC:** #3194 (batch 1 of 7, row 1 of its Subissues table).

## Goal

Give the two legacy issues #1775 and #601 their spec in `docs/issues/closed/`, in one spec-only pull request whose
body says `Closes #1775` and `Closes #601`, so merging it closes both issues and the repository keeps the record.

## Background

EPIC #3194 makes the repository the source of truth for maintainer issues. #1775 and #601 were filed by
josecelano before that rule and are done or settled, so (EPIC decisions 1, 4 and 5) their specs are copies of the
GitHub issues, written in `docs/issues/closed/`, marked as not reviewed against the code.

## Scope

### In Scope

- `docs/issues/closed/1775-remove-legacy-tracker-client-binaries/ISSUE.md`: copy of #1775 (body only; the issue has no
  comments). #1775 was done by #2765 (PR #2901). It sets `epic: 669`, the parent named in its body.
- `docs/issues/closed/601-live-demo-status/ISSUE.md`: copy of #601 (body and three comments). The issue is closed with
  its spec. A link to the tracker demo repository can be added to the README if the demo is enabled again; it was
  disabled some months ago until some policies are defined. No `epic` (the issue names none).
- A visible note in each spec: copied when the repository record was created, not reviewed against the code.
- The spec-only pull request with the closing keywords, and this sub-issue's `manual-verification-evidence.md`.

### Out of Scope

- Reviewing the issues against the code, changing their scope, or editing the README.
- Any edit or comment on GitHub issues #3194, #1775 or #601, and any owner assignment.
- Editing the EPIC #3194 spec (its coordinator updates the Subissues table).

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: None known.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | DONE | Write the closed spec of #1775 | Folder `1775-…`, frontmatter agrees with the issue, body copied |
| T2 | DONE | Write the closed spec of #601 | Folder `601-…`, frontmatter agrees with the issue, body and comments copied |
| T3 | DONE | Record the manual verification | `manual-verification-evidence.md` of this folder |
| T4 | DONE | Open the spec-only pull request | Body has `Closes #1775`, `Closes #601` and links this sub-issue |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1, T2 | The two closed specs | One signed commit after `linter all` and the frontmatter validator pass |
| T3 | Verification evidence and progress log | Same commit, or a second signed commit if review fixes follow |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted
- [x] Spec reviewed and approved by the maintainer
- [x] GitHub issue created (#3201) and issue number added to this spec
- [x] Implementation completed (both closed specs written)
- [x] Automatic verification completed (`linter all`, frontmatter validator, pre-commit gate)
- [x] Manual verification executed and recorded in `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Reviewer validated acceptance criteria (maintainer ACK on PR #3204, head `43af5c06b`)

### Progress Log

- 2026-12-09 16:44 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Drafted the sub-issue spec of batch 1 of EPIC #3194.
- 2026-12-09 19:00 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Maintainer approved the spec; created issue #3201 as josecelano-bot and moved the spec to open/.
- 2026-12-09 19:05 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Wrote the closed specs of #1775 and #601; `linter all` and the frontmatter validator pass; manual verification V1 to V3 recorded in `manual-verification-evidence.md`.
- 2026-12-09 20:12 UTC - Maintainer - Merged PR #3204 (ACK on head `43af5c06b`); #1775 and #601 closed by its closing keywords.
- 2026-12-09 20:23 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Closed out this spec: acceptance criteria checked against PR #3204 and `manual-verification-evidence.md`, status set to `done`, folder moved to `docs/issues/closed/`. The scan of the opened PR's title, body and commits matched only the two intended `Closes` lines.

## Acceptance Criteria

- [x] AC1: `docs/issues/closed/` has a folder-style `ISSUE.md` for #1775 and one for #601, each with the issue number
  first in the folder name.
- [x] AC2: Each spec's `github-issue`, `spec-path` and (for #1775) `epic` agree with its folder and the GitHub issue.
- [x] AC3: Each spec is a copy of the issue body and comments, without changes of scope, with a visible
  "copied, not reviewed" note.
- [x] AC4: The pull request body carries `Closes #1775` and `Closes #601`.
- [x] `linter all` exits with code `0`
- [x] Manual verification is executed and documented in `manual-verification-evidence.md`

## Verification Plan

### Automatic Checks

- `linter all`
- The frontmatter validator
- The pre-commit gate

### Manual Verification Scenarios

For these sub-issues the default completion policy of the template applies with the adaptation of the EPIC's
Delivery Strategy: automatic checks pass and each issue of the batch has a spec whose frontmatter matches its folder.
The scenario runs on the pull request branch before the merge. No exception to the template's manual verification rule
is claimed.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Open each spec by its path | `ls` and `head` of both `ISSUE.md` files | Folder name, `github-issue`, `spec-path`, `epic` agree with the issue | DONE | `manual-verification-evidence.md` V1 |
| M2 | Compare bodies with the issues | `gh-bot issue view` against the spec text | Body and comments match the issue text | DONE | `manual-verification-evidence.md` V2 |
| M3 | Check the pull request body | `gh-bot pr view --json body` | Contains `Closes #1775` and `Closes #601` | DONE | `manual-verification-evidence.md` V3 |

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | DONE | PR #3204 diff: `docs/issues/closed/1775-*` and `601-*` |
| AC2 | DONE | M1, `manual-verification-evidence.md` V1 |
| AC3 | DONE | M2, `manual-verification-evidence.md` V2 |
| AC4 | DONE | M3, `manual-verification-evidence.md` V3; merged PR #3204 closed #1775 and #601 |

## Risks and Trade-offs

- A copied spec may describe code that no longer exists. Accepted: each spec says it was not reviewed (EPIC decision 4).
- Merging closes #1775 and #601 through the closing keywords; if the pull request is closed unmerged, they stay open.

## Implementation Completion Review

- Retrospective: not needed. The work found nothing that invalidated the spec; the only deviations were formatting changes in the copied text and dropping `branch` and the EPIC link from the frontmatter so the validator passes (recorded in `manual-verification-evidence.md`).

## References

- Parent EPIC: #3194
- Related issues: #1775, #601, #2765, #669
- Related PRs: #2901, #3204 (merged 2026-12-09 20:12 UTC), #3204 (merged 2026-12-09 20:12 UTC)

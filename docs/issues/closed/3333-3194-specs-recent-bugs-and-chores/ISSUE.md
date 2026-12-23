---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: 3194
github-issue: 3333
spec-path: docs/issues/closed/3333-3194-specs-recent-bugs-and-chores/ISSUE.md
branch: "3333-batch-2-recent-specs"
related-pr: 3334
last-updated-utc: "2026-12-23 18:20"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3333 - Specs for recent bugs and chores (#3124, #3069, #3085, #2941, #3058, #2332)

**Parent EPIC:** #3194 (batch 2 of 7, row 2 of its Subissues table).

## Goal

Give the legacy issues #3124, #3069, #3085, #2941, #3058 and #2332 their spec in `docs/issues/open/`, in one spec-only
pull request, so the repository holds the record of each.

## Background

EPIC #3194 makes the repository the source of truth for maintainer issues. These six issues were filed by
josecelano-bot or da2ce7 before that rule, so (EPIC decisions 1 and 4) their specs are copies of the GitHub issue body,
written as open specs whatever the state of the issue, and marked as not reviewed against the code.

The EPIC lists eight issues for this batch. #2986 and #3095 gained a folder in `docs/issues/closed/` after the EPIC base
(`2986-2392-replace-testenv-listener-start-sleep` and `3095-peerkey-expiry-by-construction`), so they are skipped and no
duplicate is written; their content is not reviewed here.

**Maintainer decision on #2941 (2026-12-22, given in the coordinator session of EPIC #3194 and relayed by it to this
session):** #2941 is included in this batch and not deferred, on condition that its
spec is only a copy of the issue body. His words: "I think we can include that issue in the batch and not defer the batch
2, as long as the issue spec for 2941 is only copying from the issue body? We can then modify the text to say the issue
specs has already been included." Its issue body says the specification is written with the implementation pull
request; that sentence is stale once this batch merges. The AC1 exception of the EPIC for a deferred #2941 does not
apply to this batch.

## Scope

### In Scope

Each spec is a copy of the GitHub issue body (none of the six issues has comments), with a visible note that it was
copied when the repository record was created and not reviewed against the code. No `epic` is set (no issue names an
explicit parent EPIC, other than the follow-up link of #3124 to #2766 and EPIC #2758, which is part of its copied text),
and no owner.

| Issue | State on GitHub | Folder in `docs/issues/open/` | Notes |
| ----- | --------------- | ------------------------------ | ----- |
| #3124 | open | `3124-shared-cli-output-contract-crate/` | Task |
| #3069 | closed (finished by PR #3251) | `3069-ci-pr-coverage-upload-not-running/` | Written as an open spec by decision 4 of the EPIC ("whatever the state of the issue") and the coordinator's brief for this batch; decision 1 and batch 1 would put a finished issue in `closed/`, so the maintainer may move the folder (see Risks) |
| #3085 | open, `Bug` | `3085-fix-project-dictionary-formatter-test-root/` | Bug; the issue body carries the bug-fix sections |
| #2941 | open | `2941-remove-uncommon-codepoints-allow-udp-protocol/` | Included by the maintainer decision above |
| #3058 | closed (finished by PR #3190) | `3058-ci-verify-sccache-fallback-docker-e2e-coverage/` | Written as an open spec, as #3069 |
| #2332 | open, `Bug` | `2332-docs-index-omits-existing-areas-and-templates/` | Bug |

- This sub-issue's `manual-verification-evidence.md`.
- The spec-only pull request, saying `Related to #<n>` for each issue and this sub-issue.

### Out of Scope

- Reviewing the issues against the code, changing their scope, or adding anything to #2941 beyond the issue body.
- The specs of #2986 and #3095 (they exist).
- Any edit or comment on GitHub issues #3194 or the six issues, and any owner assignment. After this batch merges the
  maintainer may replace the stale sentence of #2941 (see Notes); that edit is not part of this pull request.
- Editing the EPIC #3194 spec (its coordinator updates the Subissues table).

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: None known.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable to this sub-issue itself. #3085 and #2332 are bugs on GitHub, but this batch only copies their specs; the
fix follows the `fix-bug` skill when their implementation starts.

## Regression Test Strategy

Not applicable (documentation only).

## Implementation Plan

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | DONE | Write the copied specs of #3124, #3069, #3085, #3058 and #2332 | One folder each, frontmatter agrees with the issue, body copied |
| T2 | DONE | Write the copied spec of #2941 | Body copied only, with the note |
| T3 | DONE | Record the manual verification | `manual-verification-evidence.md` of this folder |
| T4 | DONE | Open the spec-only pull request | Body has `Related to #<n>` for the six issues and this sub-issue, no closing keyword |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1, T2 | The six copied specs and this spec | One signed commit after `linter all`, the frontmatter validator and the pre-commit gate pass |
| T3 | Verification evidence and progress log | Same commit, or a second signed commit if review fixes follow |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted
- [x] Spec reviewed and approved by the maintainer
- [x] GitHub issue created (#3333) and issue number added to this spec
- [x] Implementation completed (six copied specs written)
- [x] Automatic verification completed
- [x] Manual verification executed and recorded in `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Reviewer validated acceptance criteria (da2ce7's [review of PR #3346](https://github.com/torrust/torrust-tracker/pull/3346#pullrequestreview-6484238280): AC1 to AC4 hold)

### Progress Log

- 2026-12-22 18:50 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Drafted the sub-issue spec of batch 2 of EPIC #3194, with #2941 included by the maintainer decision of 2026-12-22 and #2986 and #3095 skipped because they already have specs.
- 2026-12-22 18:52 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Maintainer approved the spec; created issue #3333 as josecelano-bot; wrote the six copied specs.
- 2026-12-22 19:02 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Opened PR #3334 (head `05aa2ff01`).
- 2026-12-22 20:21 UTC - AI assistant (Claude Code, Claude Sonnet 5.5) - Scanned the opened PR #3334 with the `open-pull-request` closing-keyword pattern: no match in its title, body or commit messages, and the body has seven `Related to #` lines (M3).
- 2026-12-23 16:32 UTC - AI assistant (Claude Code, Claude Sonnet 5.6) - PR #3334 merged by josecelano at 2026-12-23 16:31 UTC (merge `e2691317e`), with their `ACK bdbe4a635` of 16:26 UTC and da2ce7's approval of that head. Reviewed the acceptance criteria on the merged `develop` (V4), set the status to `done` and moved the folder to `docs/issues/closed/`.

## Acceptance Criteria

- [x] AC1: `docs/issues/open/` has a folder-style `ISSUE.md` for each of #3124, #3069, #3085, #2941, #3058 and #2332,
  with the issue number first in the folder name, and none for #2986 or #3095.
- [x] AC2: Each spec's `github-issue` and `spec-path` agree with its folder and the GitHub issue.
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
| M1 | Open each spec by its path | `ls` and `head` of the six `ISSUE.md` files | Folder name, `github-issue`, `spec-path` agree with the issue | DONE | `manual-verification-evidence.md` |
| M2 | Compare bodies with the issues | `gh-bot issue view` against the spec text | Body matches the issue text | DONE | `manual-verification-evidence.md` |
| M3 | Check the pull request body | `gh-bot pr view --json body` | `Related to #<n>` lines, no closing keyword | DONE | `manual-verification-evidence.md` |

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | DONE | PR #3334 diff; `manual-verification-evidence.md` V4 |
| AC2 | DONE | M1, `manual-verification-evidence.md` V1 |
| AC3 | DONE | M2, `manual-verification-evidence.md` V2 and V4 |
| AC4 | DONE | M3, `manual-verification-evidence.md` V3 |

## Risks and Trade-offs

- A copied spec may describe code that no longer exists. Accepted: each spec says it was not reviewed (EPIC decision 4).
- Two of the copied issues (#3069, #3058) are finished and closed on GitHub, yet get an open spec with status `planned`.
  Decision 4 of the EPIC says "written as an open spec whatever the state of the issue" and the coordinator's brief for
  this batch repeats it, but decision 1, the `create-issue` skill, the README of `docs/issues/open/` and batch 1 point to
  `closed/` with status `done` for a finished issue. The two decisions conflict for these two issues; this batch follows
  decision 4 and leaves the choice to the maintainer. Moving the two folders later loses nothing.

## Notes

- Stale sentence in #2941: the issue says "The specification for this issue is written with the implementation pull
  request, as for #2931." After this batch merges, the maintainer may replace it (the bot authored #2941, but the
  EPIC's rule is that a batch does not edit or comment on a GitHub issue, so this batch does not edit it and posts no
  spec-link comment).

## Implementation Completion Review

- Retrospective: nothing invalidated the spec. Two points stay with the maintainer: the pre-commit validator requires a `branch` in every spec under `docs/issues/open/`, so each copied spec names a branch that does not exist yet; and EPIC decisions 1 and 4 conflict on where the specs of the finished #3069 and #3058 belong (see Risks). PR #3334 merged them in `open/`.

## References

- Parent EPIC: #3194
- Related issues: #3124, #3069, #3085, #2941, #3058, #2332, #2986, #3095
- Related PRs: #3334 (merged 2026-12-23 16:31 UTC)

---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3358
spec-path: docs/issues/open/3358-label-workflow-trigger-and-missing-labels/ISSUE.md
branch: "3358-label-workflow-trigger-and-missing-labels-spec"
related-pr: 3359
last-updated-utc: "2026-12-29 09:32"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - update-github-workflow-actions
  related-artifacts:
    - .github/labels.json
    - .github/workflows/labels.yaml
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/open/2495-set-explicit-ci-workflow-permissions/ISSUE.md
    - docs/issues/closed/3312-2003-record-working-rules-in-guidance/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3358 - Make the label workflow safe to run

## Goal

A run of the "Labels" workflow does not delete a label that the project uses, and a change to `.github/labels.json` on `develop` starts a run.

## Background

`.github/workflows/labels.yaml` applies `.github/labels.json` to the repository. It has two defects, and the first one hides the second.

1. **The push trigger probably never matches.** The path filter is `/.github/labels.json`. GitHub matches path filters from the repository root, without a leading slash. The history agrees: `922a46d7c` (2023-12-26) changed the description of `good first issue` in the file, and GitHub still shows another one. This was not tested with a real push, and GitHub no longer keeps the runs of 2023.
2. **A run deletes labels in use.** The workflow sets `delete-other-labels: true`. On 2026-12-25 GitHub has 21 labels that the file does not list:
   - `ADR`, `API`, `Automation`, `Breaking Change`, `EPIC`, `UX`, `backup`
   - `ci-cd`, `database`, `enhancement`, `epic-1669`, `feature`, `p1`, `packages`
   - `performance`, `refactor`, `research`, `rust`, `task`, `tracker-client`, `tracker:core`

Deleting a label also removes it from every issue and pull request. `EPIC` alone is on 43 of them. The workflow exports the labels before the sync, but not which issues have them. Anyone who starts the workflow by hand, or corrects only the path filter, triggers the deletion.

Smaller differences: the descriptions of `Blocked`, `Help Wanted` and `good first issue` are not the same in both places, and `First Time Contribution` is only in the file.

Found during the review of #3349 (issue #3312), which was going to add `EPIC` to the file and leaves the change to this specification.

## Scope

### In Scope

- `.github/labels.json`: add the missing labels that the project keeps, and settle the differences above.
- `.github/workflows/labels.yaml`: the path filter, and whether a run may delete labels.

### Out of Scope

- The permissions of the workflow (#2495).
- Replacing labels such as `task`, `feature` and `enhancement` on existing issues with issue types.

## Decisions

The maintainer approved this specification with the three decisions in the session chat on 2026-12-25.

- **D1, may a run delete labels?** No: set `delete-other-labels: false`. A label that someone creates by hand then survives, and an unwanted label is deleted by hand. With `true`, the same defect returns with the next label that is created outside the file.
- **D2, which of the 21 labels stay?** All: add the 21 with their present color and description. Removing one is a separate choice. The entry `Build | Project System` has the alias `Rust`, and the sync renames a label whose name is an alias. The dry run must show that it leaves `rust` alone; otherwise the alias goes.
- **D3, which text wins for the differences?** The present text on GitHub. `First Time Contribution` leaves the file, because no issue uses it.

## Architectural Decisions

- Related ADRs: None known.
- ADRs to create: None known.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Follow `.claude/skills/fix-bug/SKILL.md`. The deletion must not be reproduced on this repository. Reproduce it with `dry-run: true`, an input of `EndBug/label-sync` that only shows the changes, or on a disposable repository.

## Regression Test Strategy

Manual only, because no maintained automatic test is practical:

- **Trigger:** GitHub evaluates the path filter. A test in this repository could only compare the text in `labels.yaml` with a copy of the text that we expect, so it would not show that a push starts a run. A workflow linter that knows the filter rules of GitHub would make it testable. The repository has none today.
- **Deletion:** a test of `delete-other-labels: false` would also only repeat the setting. A check that compares the file with the labels on GitHub would need network access, and its result would change with each label that someone creates. With D1, such a difference does no harm. A dry run of the sync in CI would make it testable, if the setting ever goes back to `true`.

M1 to M3 are the evidence instead.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | TODO | Reproduce both defects without changing the labels | A dry run lists the labels that would be deleted, and a push on a disposable repository shows whether the filter matches |
| T2 | TODO | Stop the deletion | As decided in D1 |
| T3 | TODO | Complete the label file | As decided in D2 and D3 |
| T4 | TODO | Correct the path filter | `.github/labels.json`, without the leading slash. It is the last commit, and it is never merged without T2 and T3 |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The evidence of the reproduction | `docs(issues)` commit |
| T2 | `delete-other-labels` in `labels.yaml` | `ci` commit |
| T3 | `.github/labels.json` | `ci` commit |
| T4 | The path filter in `labels.yaml` | `ci` commit |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/label-workflow-trigger-and-missing-labels/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation, or the progress log records that the maintainer agreed that the task is really simple
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-25 12:12 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Drafted the specification.
- 2026-12-25 12:58 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The maintainer approved the specification with D1, D2 and D3 as recommended, in the session chat on 2026-12-25. Created issue #3358 and moved the specification to `docs/issues/open/`. The issue has no type yet: the account that created it cannot set one.
- 2026-12-25 13:03 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Opened pull request #3359 for the specification.
- 2026-12-25 13:14 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Changed M2, M3 and the completion review after the reviews of #3359 by Greptile and CodeRabbit.
- 2026-12-25 13:24 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The regression test strategy says why no automatic test is practical and what would make one possible, after Greptile's second review of #3359. The maintainer has set the type of the issue to `Bug` since the entry about its creation.

## Acceptance Criteria

- [ ] AC1: A dry run of the workflow's sync step with the final file and settings deletes no label.
- [ ] AC2: The path filter matches a push that changes `.github/labels.json`.
- [ ] AC3: Each label that GitHub had before the merge exists after the first run, except a label that the maintainer chose to remove.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Dry run before and after the fix | Run the sync with `dry-run: true` against the labels of this repository | Before: 21 labels to delete. After: none | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Trigger | In a disposable repository, push a change of the file to `develop`, the branch that the workflow names, once with each filter | Only the corrected filter starts a run | TODO | `manual-verification-evidence.md` section V2 |
| M3 | First real run | List all the labels with `gh label list --limit 500` right before the merge. Wait until the run that the merge starts has succeeded, then list them again | The run succeeds, and no label is lost | TODO | `manual-verification-evidence.md` section V3 |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |

## Risks and Trade-offs

- **The merge starts the first run.** When T4 lands, the workflow runs with the final file. T2 and T3 must be in the same merge, and the maintainer keeps a list of the labels from right before it.
- **The sync uses the secret `UPDATE_LABELS`.** Only a maintainer can check that it still works. If it does not, the first run fails and changes nothing.

## Implementation Completion Review

After implementation, compare the result with this specification and record invalidated assumptions, material design changes, unexpected validation findings and reusable lessons.

- Retrospective: `Not yet assessed`
- If there is a reusable lesson, a material design change or a meaningful deviation from the plan, create `implementation-retrospective.md` in this folder from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`.
- Otherwise, add a progress-log entry that says why none was needed.

## References

- Related issues: #2495, #3312
- Related pull requests: #3349

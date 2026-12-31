---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p3
epic: null
github-issue: 3416
spec-path: docs/issues/closed/3416-document-pull-request-merge-state/ISSUE.md
branch: 3416-document-pull-request-merge-state
related-pr: 3438
last-updated-utc: "2026-12-30 16:45"
semantic-links:
  skill-links:
    - create-issue
    - merge-pull-request
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/merge-pull-request/SKILL.md
    - docs/github-rulesets.md
---

<!-- skill-link: create-issue -->

# Issue #3416 - Document how to read a pull request's merge state

## Goal

Document what GitHub's merge state (`mergeStateStatus`, `mergeable_state`) means in this repository,
so that a contributor or an agent that reads `BLOCKED` on a pull request with passing checks does not
conclude that a ruleset will refuse the maintainer's merge.

## Background

On 2026-12-28 and 2026-12-29 pull request #3367 had every check passing, every commit signed and
every review thread resolved. The GitHub API still reported `mergeable: MERGEABLE` and
`mergeStateStatus: BLOCKED` to the token of the pull request's author. The author's session blamed
the `require_extra_approval_for_unattributed_changes` parameter of ruleset 87085 and the
`Co-Authored-By` trailer of the commits. It predicted that one approval would clear the state and
that, without it, the merge tool would be refused. Both predictions were wrong: the maintainer's
approval did not change the state, and the merge tool merged the pull request with no error
(`58c7f75a2`, 2026-12-29 09:19 UTC). The wrong diagnosis cost the maintainer a dismissed review, an
approval and time.

The investigation of 2026-12-29 found:

- **The merge state depends on the token that asks.** At the same moment pull request #3394 read
  `blocked` to the contributor token (`gh-bot api repos/torrust/torrust-tracker/pulls/3394`),
  `unstable` to an anonymous read of the same endpoint, and `UNSTABLE` to the maintainer's account
  (`gh pr view 3394 --repo torrust/torrust-tracker --json mergeable,mergeStateStatus`).
- **It follows workflow files, not commit trailers.** Of the 25 open pull requests of that
  contributor account, two read `BLOCKED` (#3393 and #3394), and they are the only two that change a
  file under `.github/workflows/`. Pull request #3367 changed
  `.github/workflows/platform-behaviour.yaml`. The head commit of all 25 carries the same
  `Co-Authored-By` trailer, and most of them read `CLEAN`.
- **The likely reason is a missing token scope.** The contributor token has the `public_repo` scope
  and not the `workflow` scope. GitHub refuses a merge that updates a workflow file to a token
  without that scope. GitHub does not document that the merge state then reads `BLOCKED`; other
  projects report it. One observation is not explained: Dependabot pull requests #3411, #3408 and
  #3314 change workflow files and read `unstable` to the same token. Their branches are in the
  upstream repository and their checks fail.
- **The same pull requests get an automatic review request for the maintainers team.**
  `.github/CODEOWNERS` assigns `/.github/**/*` to `@torrust/maintainers`, so GitHub requests that
  team's review on every pull request that changes a file under `.github/`, and the page shows
  "Review requested" for "Maintainers". The request does not gate the merge: the `pull_request` rule
  of ruleset 87085 has `require_code_owner_review` set to `false`. Among the contributor's open pull
  requests, the two with this request are the two that read `BLOCKED`, because both conditions come
  from the same changed files. The observations do not separate them: no open pull request of that
  account changes a file under `.github/` outside `.github/workflows/`. Three Dependabot pull
  requests have the same request and do not read `blocked` to the contributor token.
- **The unattributed-changes parameter is not the cause.** GitHub's documentation of the rule says
  that it adds one approval when Copilot opens a pull request under its own identity, that it is on
  by default for new and existing rulesets, and that it has no effect when the ruleset requires zero
  approvals, which is the case of ruleset 87085.
- **The merge tool does not use the merge API.** It pushes a signed merge commit, and ruleset 87085
  accepts the push because it merges an open pull request whose recorded base is the branch tip.
  `docs/github-rulesets.md` already records this. The ruleset has no bypass actor.

`docs/github-rulesets.md` is the version-controlled record of the rulesets. Its table does not
record that the `pull_request` rule of ruleset 87085 has
`require_extra_approval_for_unattributed_changes` set to `true`, so a comparison with the live
ruleset shows a difference that the document does not explain.

## Scope

### In Scope

- A section in `docs/github-rulesets.md` that says what the merge state means, that it depends on
  the token, what a contributor token reads on a pull request that changes a workflow file, why
  GitHub requests the maintainers team's review on a pull request that changes a file under
  `.github/` and that the request does not gate the merge, and what the unattributed-changes
  parameter does.
- The `require_extra_approval_for_unattributed_changes` parameter recorded in the row of ruleset
  87085 in the same document.
- A short pointer from the "Merge Readiness" section of the `merge-pull-request` skill to the new
  section, saying that the merge state is not a readiness check.

### Out of Scope

- Any change to a ruleset or to another repository setting.
- Any change to the `Co-Authored-By` trailer of commits.
- A new scope for a contributor token.
- Any change to `.github/CODEOWNERS`.
- Any change to the merge tool or to its wrapper.
- Finding out why the Dependabot pull requests read `unstable` and not `blocked`.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261013161419_stop_requiring_pull_request_rebases.md`,
  `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`
- ADRs to create: None known

Placement follows engineering policy 6 of `AGENTS.md` (documentation single source of truth): the
facts about rulesets and GitHub's behaviour go in the canonical ruleset record, and the skill, which
holds the procedure, links to them instead of repeating them.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable. The work adds documentation that did not exist; no documented statement is wrong.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                     | Notes / Expected Output                                                                                                                      |
| --- | ------ | ---------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Document the merge state                 | `docs/github-rulesets.md` has the new section and the ruleset 87085 row records the parameter; the token scope is given as the likely reason |
| T2  | DONE   | Point the merge skill to the new section | "Merge Readiness" of `merge-pull-request` links to the section; the skill's `metadata.version` is raised                                     |
| T3  | DONE   | Verify and record the evidence           | Manual scenarios M1 and M2 recorded in `manual-verification-evidence.md`; `linter all` passes                                                |

## Commit Points

| Task | Coherent change set                                             | Commit policy                           |
| ---- | --------------------------------------------------------------- | --------------------------------------- |
| T1   | The new section and the table row in `docs/github-rulesets.md`  | Commit after `linter all` passes.       |
| T2   | The pointer in `.claude/skills/merge-pull-request/SKILL.md`     | Commit after `linter all` passes.       |
| T3   | `manual-verification-evidence.md` and the specification updates | Commit after the scenarios are executed |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/document-pull-request-merge-state/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation, or the progress log records that the maintainer agreed that the task is really simple
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification (the independent reviewers are
      named in [Agents and Artifacts](../../../agents/orchestration.md#agents-and-artifacts))
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-29 09:30 UTC - Claude Code (Claude Fable 5.2) - Specification drafted after a read-only investigation of pull requests #3367, #3393 and #3394. The maintainer approved in the session, on the same day, placing the text in `docs/github-rulesets.md` with a pointer in the `merge-pull-request` skill.
- 2026-12-29 09:42 UTC - Claude Code (Claude Opus 5.6) - The maintainer reviewed the draft in the session, asked for a spec-only pull request first so that other contributors can comment, and pointed out the automatic review request for the maintainers team on #3393. The specification now covers that request. Issue #3416 created and the specification moved to `docs/issues/open/`. GitHub did not store the issue type `Task`, because the account that created the issue has no push access; a maintainer has to set it.
- 2026-12-29 09:48 UTC - Claude Code (Claude Opus 5.6) - Spec-only pull request #3417 opened.
- 2026-12-30 11:57 UTC - Claude Code (Claude Opus 5.6) - Spec-only pull request #3417 merged on 2026-12-30 at 11:56 UTC (`6b78a033b`). Implementation started on branch `3416-document-pull-request-merge-state`.
- 2026-12-30 12:00 UTC - Claude Code (Claude Opus 5.6) - Tasks T1 to T3 done. Scenario M1 could not be repeated, because #3393 and #3394 had merged and the only other open pull request that changes a workflow file has conflicts; as "Risks and Trade-offs" foresaw, the reads of 2026-12-29 are the evidence. No retrospective: the implementation followed the plan, and the lesson of the wrong diagnosis is the content of the new section.
- 2026-12-30 12:08 UTC - Claude Code (Claude Opus 5.6) - The independent task review passed with three minor findings and one suggestion, recorded in `agent-replies/task-reviewer-t3-r1.json`; all four are fixed. Its read of #3408 led to a likely explanation of the Dependabot observation of the Background: GitHub accepts a workflow file from a token without the `workflow` scope when the same contents are on another branch of the repository. #3408 read `unstable` while its branch existed and reads `blocked` since the branch was deleted (evidence section V1). The new section says so.
- 2026-12-30 12:16 UTC - Claude Code (Claude Opus 5.6) - The second round of the task review passed with one minor finding and one suggestion, recorded in `agent-replies/task-reviewer-t3-r2.json`; both are addressed. It read 18 closed pull requests: 13 fit the explanation of the previous entry and 5 do not, so the section no longer gives the Dependabot explanation; it keeps the scope as the likely reason and says that some pull requests do not fit. Why the Dependabot pull requests read `unstable` stays out of scope and unexplained.
- 2026-12-30 12:21 UTC - Claude Code (Claude Opus 5.6) - Implementation pull request #3438 opened, after the pre-push checks passed.
- 2026-12-30 16:45 UTC - Claude Code (Claude Opus 5.6) - Implementation pull request #3438 merged on 2026-12-30 at 16:44 UTC (`47b0f5817`) and issue #3416 closed. Specification archived to `docs/issues/closed/`.

## Acceptance Criteria

A reviewer ticks a criterion once it is verified, for example the task reviewer of the
`review-task` skill; the author of the work leaves the criteria unticked.

- [x] AC1: `docs/github-rulesets.md` says that the merge state depends on the token that asks, and that `BLOCKED` alone does not predict that the merge tool is refused.
- [x] AC2: The document says what a contributor token reads on a pull request that changes a workflow file, and presents the missing `workflow` scope as the likely reason, not as a fact.
- [x] AC3: The document says what `require_extra_approval_for_unattributed_changes` does, and the row of ruleset 87085 records it.
- [x] AC4: The document says when GitHub requests the review of the maintainers team by itself, and that the request does not gate the merge.
- [x] AC5: The "Merge Readiness" section of the `merge-pull-request` skill links to the new section and does not repeat its content.
- [x] `linter all` exits with code `0`
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `./contrib/dev-tools/git/hooks/pre-commit.sh`
- Pre-push checks

No test covers the changed files: they are Markdown documents.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                         | Human-oriented command/steps                                                                                                                                                                           | Expected Result                                                                               | Status | Evidence                                     |
| --- | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | The merge state depends on the token             | Read `mergeable_state` of an open pull request that changes a workflow file with a contributor token without the `workflow` scope, and with no token (`curl` on the same REST endpoint)                | The two reads differ, and the contributor token reads `blocked`                               | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | The live ruleset matches the document after T1   | `gh api repos/torrust/torrust-tracker/rules/branches/develop` and compare the `pull_request` parameters with the row of ruleset 87085                                                                  | Every parameter that differs from GitHub's "off" value is in the row                          | DONE   | `manual-verification-evidence.md` section V2 |

The maintainer's read of pull request #3394 on 2026-12-29 (`UNSTABLE`) is recorded in section V1 as
given in the session; an agent does not repeat it with the maintainer's account.

### Disposable Verification Scripts

None.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence                                                                                                                                |
| ----- | ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| AC1   | DONE                   | `docs/github-rulesets.md`, "Reading a Pull Request's Merge State", paragraphs 1 and 4; evidence section V1                              |
| AC2   | DONE                   | Same section, paragraphs 2 and 3: `blocked` on #3394, the scope as "the likely reason", the effect on the merge state as not documented |
| AC3   | DONE                   | Same section, last bullet; row of ruleset 87085; evidence section V2, read again by the reviewer                                        |
| AC4   | DONE                   | Same section, first bullet; `.github/CODEOWNERS`; live `require_code_owner_review` is `false`                                           |
| AC5   | DONE                   | "Merge Readiness" of `merge-pull-request`: one sentence and the link; `linter lychee` passes                                            |

## Risks and Trade-offs

- The cause is partly inferred. GitHub does not document the relation between the `workflow` scope
  and the merge state, and the Dependabot pull requests do not fit. Mitigation: the document states
  the observation as fact and the scope as the likely reason.
- GitHub can change this behaviour, and the unattributed-changes rule is in public preview.
  Mitigation: the section names the date of the observation and the pull request, so a reader can
  tell when it is stale.
- Pull requests #3393 and #3394 may be merged before scenario M1 runs. Mitigation: use any open pull
  request that changes a workflow file, or record that none exists and keep the 2026-12-29 reads as
  the evidence.

## Implementation Completion Review

- Retrospective: not needed; the progress log says why.

## References

- Related issues: #3366
- Related PRs: #3367, #3393, #3394
- Related ADRs: `docs/adrs/20261013161419_stop_requiring_pull_request_rebases.md`
- GitHub documentation: <https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets>

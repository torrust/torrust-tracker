---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3277 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3277.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`. `OPEN` applies prospectively
  to audits created or updated for approved follow-up work; historical audits remain valid without
  bulk migration.
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`; append `(inferred)` when derived
  from free prose.
- Reviewer: the author's GitHub login, for example `da2ce7` or `coderabbitai[bot]`; `unknown`
  when GitHub shows no author
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`,
  `documentation`, `maintainability`, `security`, `other`
- An outdated thread whose concern was fixed is `FIXED`/`RESOLVED`, even when GitHub marks the
  original thread outdated after the push. For in-PR feedback, use `NO_ACTION`/`SUPERSEDED` only
  for a duplicate, superseded, or no-change concern. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work.
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

F1 to F3 are the three inline findings of CodeRabbit's review 6337619096 (`COMMENTED`), in the order of its body. The review gives no finding IDs, so they are assigned here.

F4 to F7 are the four findings of CodeRabbit's review 6337885853 (`COMMENTED`), in the order of its body. They come as three inline comments; comment 4918807341 holds two findings (F5 and F6) and gets one reply for both. The review gives no finding IDs.

F8 to F10 are the three inline findings of CodeRabbit's review 6338135991 (`COMMENTED`), in the order of its body. The review gives no finding IDs.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3277-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3277-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3277-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3277-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3277-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3277-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3277-f7 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3277-f8 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3277-f9 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3277-f10 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Keep the legacy-issue exemption from the task review

- PR number: 3277
- Source review ID: 6337619096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918589283
- Concern: T4 requires a recorded task review before every pull request with a closing keyword. The spec-only `Closes #N` pull request of a legacy issue that is already done has no task review, as D6 itself says.
- Solution: T4 now keeps that exception and points to D7. D7 now names the legacy case: the check reads such a specification like any other `done` one, its author ticks or marks the boxes, and no task review is required.
- Current-tree verification: The T4 row of the Implementation Plan and the second paragraph of D7 in `docs/issues/drafts/2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`.
- Resolution reference: docs(issues): [#2003] keep the legacy-issue exemption in the acceptance-criteria guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918705958

### F2 - Match AC5 to the advisory checks policy

- PR number: 3277
- Source review ID: 6337619096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918589305
- Concern: AC5 asks for a CI job that is required for pull requests. No status check is required in this repository (`docs/github-rulesets.md`, decision of #2525), and the draft has no decision or task for a ruleset change, so T3 could not meet AC5.
- Solution: AC5 now names the `Docs Lint` job, which runs on every pull request, and says that no ruleset change is part of the issue. Risks and Trade-offs gains an entry on the advisory job.
- Current-tree verification: AC5 and the first entry of Risks and Trade-offs in the same file.
- Resolution reference: docs(issues): [#2003] match ac5 of the acceptance-criteria guard draft to the advisory checks policy
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918706388

### F3 - Give M1 a baseline with the specification still open

- PR number: 3277
- Source review ID: 6337619096
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918589319
- Concern: M1 stages the #3175 specification as a rename out of `docs/issues/open/`, taken from commit `acfbd7d72`. At that commit the specification is already under `docs/issues/closed/`, so there is nothing to rename.
- Solution: M1 now restores the folder under `docs/issues/open/` from `6fc66f364`, the parent of the archive commit, commits it, and then moves it and gives it the content of `acfbd7d72`.
- Current-tree verification: The M1 row of Manual Verification Scenarios in the same file.
- Resolution reference: docs(issues): [#2003] give m1 of the acceptance-criteria guard draft a baseline with the spec still open
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918706836

### F4 - Keep a tick as verified for a legacy copy

- PR number: 3277
- Source review ID: 6337885853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918807318
- Concern: D7 tells the author of a legacy specification to tick what the copied issue shows as done. D3 (a) says a tick means verified, and the legacy procedure says the copy is not reviewed against the code.
- Solution: D7 now says the author ticks nothing: each box stays unticked and ends with a second marker, `(not verified: <reason>)`, which the check accepts only in a legacy copy. AC3 names both markers. The task-review exemption stays.
- Current-tree verification: The second paragraph of D7 and AC3 in `docs/issues/drafts/2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`.
- Resolution reference: docs(issues): [#2003] keep a tick as verified for legacy copies in the acceptance-criteria guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918919600

### F5 - Send a specification closed without being done to the rule of D7

- PR number: 3277
- Source review ID: 6337885853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918807341
- Concern: T4 tells the archiver to run a task review whenever acceptance criteria are unticked. D6 says a specification closed as obsolete has no task review.
- Solution: The `cleanup-completed-issues` sentence of T4 now applies to a `done` specification; one closed without being done follows the rule of D7 and needs no task review.
- Current-tree verification: The T4 row of the Implementation Plan in the same file.
- Resolution reference: docs(issues): [#2003] send non-done specs to the rule of d7 in the archive step of the guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918920038

### F6 - Treat a marked criterion as settled in the archive step

- PR number: 3277
- Source review ID: 6337885853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918807341
- Concern: With D3 (a) a criterion marked not applicable stays unticked and passes AC3, but T4 still tells the archiver to stop and run a task review for it.
- Solution: T4 now says the archiver stops on unsettled boxes, and that a box with a valid marker is settled and is left as it is.
- Current-tree verification: The T4 row of the Implementation Plan in the same file.
- Resolution reference: docs(issues): [#2003] treat marked criteria as settled in the archive step of the guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918920038

### F7 - Remove the closed copy before the move of M1

- PR number: 3277
- Source review ID: 6337885853
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918807369
- Concern: The implementation branch already has the #3175 folder under `docs/issues/closed/`. Restoring the open copy does not remove it, so `git mv` fails or nests the folder.
- Solution: The baseline of M1 now removes the closed folder and restores the open one in one commit, and M1 confirms with `git status` that the renames go into the original closed path.
- Current-tree verification: The M1 row of Manual Verification Scenarios in the same file.
- Resolution reference: docs(issues): [#2003] remove the closed copy first in the baseline of m1 of the guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4918920512

### F8 - Define how a legacy copy settles its verification-table rows

- PR number: 3277
- Source review ID: 6338135991
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4919015991
- Concern: D7 marks the unverified boxes of a legacy copy, but D2 still refuses every `TODO` row of its `Acceptance Verification` table, and the author cannot honestly write `DONE`.
- Solution: D2 now accepts a `TODO` row whose Evidence cell carries a valid marker, so `DONE` keeps the meaning verified. D7 says the rows of a legacy copy are treated that way.
- Current-tree verification: The last paragraph of D2 and the second paragraph of D7 in `docs/issues/drafts/2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`.
- Resolution reference: docs(issues): [#2003] define how a marked criterion settles its verification-table row in the guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4919141588

### F9 - Settle the verification table in M2

- PR number: 3277
- Source review ID: 6338135991
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4919016014
- Concern: M2 changes only boxes. The restored #3175 specification has `TODO` in its verification-table rows, so the table check of D2 would still fail.
- Solution: M2 now also settles every row of the table before the gate runs.
- Current-tree verification: The M2 row of Manual Verification Scenarios in the same file.
- Resolution reference: docs(issues): [#2003] settle the verification table in m2 of the guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4919142151

### F10 - Stage the changes of M2 and M3 before the gate

- PR number: 3277
- Source review ID: 6338135991
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4919016028
- Concern: M2 and M3 edit files without staging them, so a check of staged content sees the version of M1 or no change at all.
- Solution: M2 and M3 now stage their changes with `git add`, and M3 starts from a tree without the changes of M1 and M2.
- Current-tree verification: The M2 and M3 rows of Manual Verification Scenarios in the same file.
- Resolution reference: docs(issues): [#2003] stage the changes of m2 and m3 before the gate in the guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4919142706

## Processing Log

- 2026-12-14 19:07 UTC - Started audit. Review 6337619096 (coderabbitai[bot], `COMMENTED`, submitted 2026-12-14 19:03 UTC on the head commit `docs(issues): [#2003] draft the spec of a check for acceptance criteria before a spec is archived`) has three inline findings, recorded as F1 to F3. Each is fixed in its own commit, not yet pushed; the threads are open and have no reply yet, so the rows say `OPEN` and the reply URLs say `N/A`. Review 6337493313 by `claude[bot]` (18:56 UTC) carries no finding: its body only says that automated review is disabled for a pull request from a fork. Comment 7710360591 by `coderabbitai[bot]` (18:56 UTC) is its summary and carries no finding.
- 2026-12-14 19:12 UTC - Round 1 pushed at 19:10 UTC (head `docs(pr-reviews): [#2003] record round 1 in the review audit of PR #3277`): the three fix commits, a timestamp commit and this record. Replied on the three threads of F1 to F3 after the push and resolved them; the rows now say `RESOLVED` and carry the reply URLs.
- 2026-12-14 19:24 UTC - Round 2. Review 6337885853 (coderabbitai[bot], `COMMENTED`, submitted 19:19 UTC on the head commit `docs(pr-reviews): [#2003] record the replies of round 1 in the review audit of PR #3277`, pushed at 19:14 UTC) has four findings in three inline comments, recorded as F4 to F7. Each is fixed in its own commit, and AC3 is aligned with F4 in the timestamp commit; nothing is pushed yet, the threads are open and have no reply, so the rows say `OPEN` and the reply URLs say `N/A`. Reviews 6337761115, 6337761625 and 6337762189 by `josecelano-bot` are the round 1 replies.
- 2026-12-14 19:28 UTC - Round 2 pushed (head `docs(pr-reviews): [#2003] record round 2 in the review audit of PR #3277`): the four fix commits, the AC3 commit and this record. Replied on the three threads after the push, one reply for F5 and F6, and resolved them; the rows now say `RESOLVED` and carry the reply URLs.
- 2026-12-14 19:39 UTC - Addition to the round 2 entries: review 6337977756 (coderabbitai[bot], `COMMENTED`, submitted 19:25 UTC on the round 1 head) was not listed there. It is one reply (comment 4918884327) in the resolved thread of F3 and says that the closed #3175 folder must be removed before the move of M1. That is the concern of F7, which the round 2 commit `docs(issues): [#2003] remove the closed copy first in the baseline of m1 of the guard draft` fixes; it gets no row of its own and is answered in that thread with the round 3 replies.
- 2026-12-14 19:39 UTC - Round 3. Review 6338135991 (coderabbitai[bot], `COMMENTED`, submitted 19:35 UTC on the head commit `docs(pr-reviews): [#2003] record the replies of round 2 in the review audit of PR #3277`, pushed at 19:30 UTC) has three inline findings, recorded as F8 to F10. Each is fixed in its own commit, not yet pushed; the threads are open and have no reply, so the rows say `OPEN` and the reply URLs say `N/A`.
- 2026-12-14 19:45 UTC - Round 3 pushed at 19:45 UTC (head `docs(pr-reviews): [#2003] record round 3 in the review audit of PR #3277`): the three fix commits, a timestamp commit and this record. A first push attempt at 19:41 UTC did not update the branch; its output was not kept, and the second attempt succeeded with no change. Replied on the three threads of F8 to F10 after the push and resolved them; the rows now say `RESOLVED` and carry the reply URLs. Answered comment 4918884327 in the thread of F3 with https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4919143157; that thread stays resolved.

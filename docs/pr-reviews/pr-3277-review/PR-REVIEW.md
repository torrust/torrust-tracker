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

F21 to F29 are the nine inline findings of da2ce7's review 6466380341 (`APPROVED`), in their order; its body gives no further finding. F11 to F20 are the ten findings of da2ce7's review 6388631927 (`APPROVED`): nine inline comments in their order (F11 to F19), then the one finding its body gives outside the diff (F20), which has no thread and is answered in one PR conversation comment. The review gives no finding IDs.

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
| F11 | review-finding:pr-3277-f11 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3277-f12 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3277-f13 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3277-f14 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3277-f15 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3277-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3277-f17 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3277-f18 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3277-f19 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3277-f20 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F21 | review-finding:pr-3277-f21 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3277-f22 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3277-f23 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3277-f24 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3277-f25 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3277-f26 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3277-f27 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F28 | review-finding:pr-3277-f28 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3277-f29 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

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

### F11 - Ask whether the work may go ahead of the EPIC's architecture decision

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091825
- Concern: The EPIC entry says the draft is not a Scope exception, and the EPIC keeps new checks out of scope until its design decision is approved. None of D1 to D7 asks whether the work may go ahead of that decision, so an implementer would start T2 once they are answered.
- Solution: A new decision D8 asks it, with the options to go ahead as an approved exception or to wait. T1, AC1, the ADR line and the EPIC entry name D1 to D8.
- Current-tree verification: The section `D8` and the T1 row in `docs/issues/drafts/2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`; the draft's entry under Drafts Awaiting Issues in `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`.
- Resolution reference: docs(issues): [#2003] ask whether the acceptance-criteria guard may go ahead of the epic's architecture decision
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021831482

### F12 - Base the rule of D7 on something a specification can carry today

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091847
- Concern: D7 recommends exempting any closed status other than `done`. No such status exists: the validator accepts six values and reports a closed specification that is not `done`, and every archive sets `done`, also for a specification closed as not planned such as #2846.
- Solution: D7 now states that and offers two options: check every archived specification and mark the unmet criteria with the marker of D3 (recommended, no schema change), or a new frontmatter field or value. AC2 and T4 no longer limit the check to a `done` specification.
- Current-tree verification: The first paragraph and the two options of `D7`, AC2 and the T4 row in the same file.
- Resolution reference: docs(issues): [#2003] base the closed-without-done rule of d7 on something a spec can carry today
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021831912

### F13 - Name the verification-table rows in AC2 and AC3

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091859
- Concern: D2 also refuses a `TODO` row of the `Acceptance Verification` table, but AC2 and AC3 speak only of boxes, so a specification with every box ticked and a `TODO` row passes under AC3 and fails under D2.
- Solution: AC2 and AC3 now name the table rows.
- Current-tree verification: AC2 and AC3 in the same file.
- Resolution reference: docs(issues): [#2003] name the verification-table rows in ac2 and ac3 of the guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021832354

### F14 - Put the marker at the end of the list item when a criterion wraps

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091870
- Concern: D3 and D7 say the line ends with the marker. Most criteria wrap over several lines, so a check that reads only the line with the box would refuse a marker at the end of the criterion.
- Solution: D3 and D7 now say the marker ends the list item, whatever line that is, and the rule table of T1 lists the wrapped case.
- Current-tree verification: D3 option (a), the second paragraph of D7 and the T1 row in the same file.
- Resolution reference: docs(issues): [#2003] put the marker at the end of the list item, also when a criterion wraps
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021832809

### F15 - Keep the closed folder in the baseline of M1 and give M3 its own branch

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091882
- Concern: The baseline of M1 removes the closed #3175 folder, which the Background links to, so the link check would fail and the baseline commit would be refused. The first option of M3 returns to that state.
- Solution: M1 now uses a copy of the folder under another name and leaves the real closed folder in place. M3 uses a second scratch branch.
- Current-tree verification: The M1 and M3 rows of Manual Verification Scenarios in the same file.
- Resolution reference: docs(issues): [#2003] keep the closed folder in the baseline of m1 and give m3 its own branch
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021833210

### F16 - Date the state of the #3175 folder

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091891
- Concern: The paragraph about the missing task review is not dated, and it is no longer true on `develop`: PR #3271 ticked the criteria and added the reply file. The first Out of Scope item still calls the repair pending.
- Solution: The paragraph is dated to the measured commit and says that PR #3271 made the repair. The Out of Scope item says the same.
- Current-tree verification: The paragraph after the list of unticked boxes in Background and the first Out of Scope item in the same file.
- Resolution reference: docs(issues): [#2003] date the state of the 3175 folder and say that its repair has landed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021833570

### F17 - Name the two documents that already place the review before the pull request

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091905
- Concern: The `review-task` row of the table reads as if no document required the review before the pull request. The `create-issue` skill and the `orchestrator` agent do.
- Solution: The row names both, and T4 says the new text stays in step with them.
- Current-tree verification: The `review-task` row of the table under Why Nothing Caught It and the T4 row in the same file.
- Resolution reference: docs(issues): [#2003] name the two documents that already place the review before the pull request
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021833937

### F18 - Say what the CI step compares on a push

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091918
- Concern: `docs-lint.yaml` also runs on `push` and its checkout fetches one commit, so a diff against the base needs history and has no base on a push.
- Solution: T3 now says what the step compares on a pull request and on a push, and that it does not fall back to `develop`.
- Current-tree verification: The T3 row of the Implementation Plan in the same file.
- Resolution reference: docs(issues): [#2003] say what the ci step of the guard compares on a pull request and on a push
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021834362

### F19 - Say whether an archived EPIC specification is checked

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4960091927
- Concern: A primary specification can be an `EPIC.md`, which has both checked sections and the table, but the task review covers one task and not an EPIC.
- Solution: The rule table of T1 lists the archived EPIC case, with who ticks its criteria.
- Current-tree verification: The T1 row of the Implementation Plan in the same file.
- Resolution reference: docs(issues): [#2003] add the archived epic case to the rule table of t1 of the guard draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5021834723

### F20 - Add the validation section and the audit record to the pull request description

- PR number: 3277
- Source review ID: 6388631927
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#pullrequestreview-6388631927
- Concern: The description has no validation section and does not list the audit record, and its summary of the check predates the legacy marker and the verification-table rule. The merge tool copies the description into the merge commit.
- Solution: The description is rewritten with the current summary of the check, the eight decisions, the files touched including this record, and the validation performed.
- Current-tree verification: The description of the pull request on GitHub, updated with the round 4 push.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3277#issuecomment-7962333314
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#issuecomment-7962333314

### F21 - Accept only DONE or a marker as the status of a table row

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211599
- Concern: D2 refuses only a row with the status `TODO`, and AC3 accepts only `DONE` or a marker. A row that says `PASS` passes under D2 and fails under AC3, and a `FAIL` row passes under D2. Closed specifications hold many such words.
- Solution: D2, AC2 and AC3 now use one rule: the status is exactly `DONE`, or the row carries a marker. T4 tells the task reviewer to write `DONE` in the table.
- Current-tree verification: The last paragraph of `D2`, AC2, AC3 and the T4 row.
- Resolution reference: docs(issues): [#2003] accept only done or a marker as the status of a verification-table row
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022510141

### F22 - Point the related artifact of the M1 copy at the copy

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211619
- Concern: With the folder copied under another name, one `related-artifacts` path of the copied specification does not exist, and the frontmatter validator refuses a missing artifact of an open specification, so the baseline commit of M1 fails.
- Solution: M1 now says that this entry is pointed at the copy, together with `spec-path`.
- Current-tree verification: The M1 row of Manual Verification Scenarios.
- Resolution reference: docs(issues): [#2003] point the related artifact of the m1 copy at the copy
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022510568

### F23 - Name what the CI step compares on a push

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211631
- Concern: "The commits of the push" names no two commits: a first push has no previous commit, a forced push compares against a commit that is not an ancestor, and the previous commit needs history too.
- Solution: The CI step runs on `pull_request` only, as the review suggests, and T3 gives the reasons. AC5 says the same.
- Current-tree verification: The T3 row of the Implementation Plan and AC5.
- Resolution reference: docs(issues): [#2003] run the ci step of the guard on pull requests only
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022510978

### F24 - Name the CI step in the exception of D8

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211637
- Concern: The EPIC's Scope allows the frontmatter validator only the pre-commit tier and forbids CI integration, so the reason given for option (a) covers only the hook half of T3.
- Solution: Option (a) now names both halves, the pre-commit step and the step in `docs-lint.yaml`, and says the recorded exception covers the CI step. The EPIC entry of the draft says the same.
- Current-tree verification: Option (a) of `D8`; the draft's entry under Drafts Awaiting Issues in `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`.
- Resolution reference: docs(issues): [#2003] name the ci step in the exception that d8 asks for
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022511403

### F25 - Say where the maintainer gave the request and the approval

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211644
- Concern: After the rewording of round 4, the header and the Background give only the date of the maintainer's words, so a reader cannot tell a session from a comment. The approval to push in the audit log has the same gap.
- Solution: The header and the Background now say that both were given in working sessions with AI assistants, not in a GitHub comment, and in which. The round 5 entry of this log says the same for the two approvals to push.
- Current-tree verification: The Parent EPIC paragraph and the paragraph before the quotation in Background; the round 5 entry of the Processing Log of this record.
- Resolution reference: docs(issues): [#2003] say where the maintainer gave the request and the approval
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022511729

### F26 - List every case T1 has to decide

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211651
- Concern: T2 tests each case of the T1 table, but the table does not list cases the text leaves to T1 or that open specifications show. Who ticks an EPIC's criteria cannot be read from the file and belongs in T4.
- Solution: The T1 row lists the legacy copy, the accepted headings, a missing `Acceptance Criteria` section, a verification section without a table and a criterion with a nested list. Who ticks an EPIC's criteria moved to T4.
- Current-tree verification: The T1 and T4 rows of the Implementation Plan.
- Resolution reference: docs(issues): [#2003] list every case t1 decides and move who ticks an epic's criteria to t4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022512085

### F27 - Say that no field records a specification closed as not planned

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211661
- Concern: #2846 does say in words that it was not planned; what is missing is a field a check can read. Two sentences still use the former condition of a `done` specification.
- Solution: D7 says that no frontmatter field says so and that #2846 says it only in words. The legacy paragraph and the section-names risk no longer mention `done`.
- Current-tree verification: The first two paragraphs of `D7` and the section-names item of Risks and Trade-offs.
- Resolution reference: docs(issues): [#2003] say that no field records a spec closed as not planned and drop the old done condition
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022512478

### F28 - Log the changes of the review rounds in the progress logs

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211673
- Concern: The progress log of the draft stops at the first version, although a new decision and a new recommendation are meaningful updates. The EPIC's log has the same gap.
- Solution: Both logs have a new line for the changes of rounds 4 and 5.
- Current-tree verification: The last line of the Progress Log of the draft; the entry after the one of 2026-12-14 18:50 UTC in the EPIC's log.
- Resolution reference: docs(issues): [#2003] log the changes of rounds 4 and 5 in the guard draft and the epic
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022512874

### F29 - Use the comment URL as the reference of the description fix

- PR number: 3277
- Source review ID: 6466380341
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022211683
- Concern: The resolution reference of F20 cites a commit that records the finding but does not contain the fix. For a fix outside the repository tree the skill asks for the URL of the conversation response that states it.
- Solution: The resolution reference of F20 is now the URL of the PR conversation comment that states the description change.
- Current-tree verification: The detail of F20 in this record.
- Resolution reference: docs(pr-reviews): [#2003] record round 5 in the review audit of PR #3277
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3277#discussion_r5022513309

## Processing Log

- 2026-12-14 19:07 UTC - Started audit. Review 6337619096 (coderabbitai[bot], `COMMENTED`, submitted 2026-12-14 19:03 UTC on the head commit `docs(issues): [#2003] draft the spec of a check for acceptance criteria before a spec is archived`) has three inline findings, recorded as F1 to F3. Each is fixed in its own commit, not yet pushed; the threads are open and have no reply yet, so the rows say `OPEN` and the reply URLs say `N/A`. Review 6337493313 by `claude[bot]` (18:56 UTC) carries no finding: its body only says that automated review is disabled for a pull request from a fork. Comment 7710360591 by `coderabbitai[bot]` (18:56 UTC) is its summary and carries no finding.
- 2026-12-14 19:12 UTC - Round 1 pushed at 19:10 UTC (head `docs(pr-reviews): [#2003] record round 1 in the review audit of PR #3277`): the three fix commits, a timestamp commit and this record. Replied on the three threads of F1 to F3 after the push and resolved them; the rows now say `RESOLVED` and carry the reply URLs.
- 2026-12-14 19:24 UTC - Round 2. Review 6337885853 (coderabbitai[bot], `COMMENTED`, submitted 19:19 UTC on the head commit `docs(pr-reviews): [#2003] record the replies of round 1 in the review audit of PR #3277`, pushed at 19:14 UTC) has four findings in three inline comments, recorded as F4 to F7. Each is fixed in its own commit, and AC3 is aligned with F4 in the timestamp commit; nothing is pushed yet, the threads are open and have no reply, so the rows say `OPEN` and the reply URLs say `N/A`. Reviews 6337761115, 6337761625 and 6337762189 by `josecelano-bot` are the round 1 replies.
- 2026-12-14 19:28 UTC - Round 2 pushed (head `docs(pr-reviews): [#2003] record round 2 in the review audit of PR #3277`): the four fix commits, the AC3 commit and this record. Replied on the three threads after the push, one reply for F5 and F6, and resolved them; the rows now say `RESOLVED` and carry the reply URLs.
- 2026-12-14 19:39 UTC - Addition to the round 2 entries: review 6337977756 (coderabbitai[bot], `COMMENTED`, submitted 19:25 UTC on the round 1 head) was not listed there. It is one reply (comment 4918884327) in the resolved thread of F3 and says that the closed #3175 folder must be removed before the move of M1. That is the concern of F7, which the round 2 commit `docs(issues): [#2003] remove the closed copy first in the baseline of m1 of the guard draft` fixes; it gets no row of its own and is answered in that thread with the round 3 replies.
- 2026-12-14 19:39 UTC - Round 3. Review 6338135991 (coderabbitai[bot], `COMMENTED`, submitted 19:35 UTC on the head commit `docs(pr-reviews): [#2003] record the replies of round 2 in the review audit of PR #3277`, pushed at 19:30 UTC) has three inline findings, recorded as F8 to F10. Each is fixed in its own commit, not yet pushed; the threads are open and have no reply, so the rows say `OPEN` and the reply URLs say `N/A`.
- 2026-12-14 19:45 UTC - Round 3 pushed at 19:45 UTC (head `docs(pr-reviews): [#2003] record round 3 in the review audit of PR #3277`): the three fix commits, a timestamp commit and this record. A first push attempt at 19:41 UTC did not update the branch; its output was not kept, and the second attempt succeeded with no change. Replied on the three threads of F8 to F10 after the push and resolved them; the rows now say `RESOLVED` and carry the reply URLs. Answered comment 4918884327 in the thread of F3 with https://github.com/torrust/torrust-tracker/pull/3277#discussion_r4919143157; that thread stays resolved.
- 2026-12-22 17:43 UTC - Round 4. Review 6388631927 (da2ce7, `APPROVED`, submitted 2026-12-17 09:41 UTC on the head commit `docs(pr-reviews): [#2003] record the replies of round 3 in the review audit of PR #3277`) has ten findings, recorded as F11 to F20. It arrived after the watch on this pull request had ended on 2026-12-16 and was first read on 2026-12-22, when the maintainer pointed at it. Each of F11 to F19 is fixed in its own commit, not yet pushed; a further commit rewords two sentences about who asked for the guard and updates the timestamps. The threads are open and have no reply, so the rows say `OPEN` and the reply URLs say `N/A`; the description change of F20 is made with the push. `ACK` comments for the round 3 head exist from josecelano (2026-12-15 and 2026-12-17) and da2ce7 (2026-12-17); the push makes them stale.
- 2026-12-22 18:15 UTC - Round 4 pushed at 18:13 UTC (head `docs(pr-reviews): [#2003] record round 4 in the review audit of PR #3277`), with the maintainer's word of the same day to push although it makes the `ACK` comments stale. The description was rewritten after the push (F20). Replied on the nine threads of F11 to F19 and resolved them, and answered F20 in a PR conversation comment; the rows now say `RESOLVED` (F20 `NON_RESOLVABLE`) and carry the reply URLs. The resolution reference of F20 now names the commit that records the description change, because the change itself is not in the repository.
- 2026-12-22 19:05 UTC - Round 5. Review 6466380341 (da2ce7, `APPROVED`, submitted 2026-12-22 18:45 UTC on the head commit `docs(pr-reviews): [#2003] record the replies of round 4 in the review audit of PR #3277`) has nine inline findings, recorded as F21 to F29. F21 to F28 are each fixed in their own commit; F29 is fixed in this record (the resolution reference of F20 is now the comment URL). Not yet pushed: the threads are open and have no reply, so the rows say `OPEN` and the reply URLs say `N/A`. `ACK` comments for the round 4 head exist from josecelano (18:22 UTC) and da2ce7 (18:45 UTC); the push makes them stale. The maintainer chose to fix these findings in this pull request before the merge; he said so on 2026-12-22 in a working session with the AI assistant that wrote this pull request, not in a GitHub comment. Addition to the entry of 18:15 UTC, for F25: the maintainer's word to push round 4 was given the same way, in that session on 2026-12-22.
- 2026-12-22 19:10 UTC - Round 5 pushed (head `docs(pr-reviews): [#2003] record round 5 in the review audit of PR #3277`). The description was updated after the push for the changed rule (table rows, pull requests only, the two halves of D8) and the count of findings. Replied on the nine threads of F21 to F29 and resolved them; the rows now say `RESOLVED` and carry the reply URLs. This is the fifth round of fixes on this pull request.

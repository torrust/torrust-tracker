---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3162 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3162.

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

F1 to F7 are the seven inline comments of da2ce7's review 6171476729 (`APPROVED`), in source order. Its body lists the same findings in four lines (three Minor, and one Nit line that covers F4 to F7) and makes no further request. The review gives no finding IDs, so they are assigned here.

F8 to F28 are the 21 findings of CodeRabbit's review 6171804042 (`COMMENTED`), in the order of its body: three Major findings with inline threads (F8 to F10), then 18 Minor findings that exist only in the review body and have no thread (F11 to F28). The review gives no finding IDs. The 18 are answered in one PR conversation response.

F29 to F33 are the five findings of da2ce7's review 6172743509 (`APPROVED`), in the order of its inline comments. The review gives no finding IDs.

F34 to F43 are the ten findings of CodeRabbit's review 6173080815 (`COMMENTED`), in the order of its body: two Major, then eight Minor. They come as nine inline comments; comment 4787198692 holds two findings (F38 and F39) and has one reply for both. The review gives no finding IDs.

F44 is the one finding of CodeRabbit's review 6173412847 (`COMMENTED`). The review gives no finding ID.

F45 and F46 are the two findings of da2ce7's review 6173872152 (`APPROVED`), in the order of its inline comments. The review gives no finding IDs.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3162-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3162-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3162-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3162-f4 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3162-f5 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3162-f6 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3162-f7 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3162-f8 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3162-f9 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3162-f10 | coderabbitai[bot] | Major | security | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3162-f11 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3162-f12 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3162-f13 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3162-f14 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3162-f15 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3162-f16 | coderabbitai[bot] | Minor | metadata | ORIGINAL | NO_ACTION | NON_RESOLVABLE |
| F17 | review-finding:pr-3162-f17 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F18 | review-finding:pr-3162-f18 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F19 | review-finding:pr-3162-f19 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F20 | review-finding:pr-3162-f20 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F21 | review-finding:pr-3162-f21 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F22 | review-finding:pr-3162-f22 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F23 | review-finding:pr-3162-f23 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F24 | review-finding:pr-3162-f24 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F25 | review-finding:pr-3162-f25 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F26 | review-finding:pr-3162-f26 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F27 | review-finding:pr-3162-f27 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F28 | review-finding:pr-3162-f28 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F29 | review-finding:pr-3162-f29 | da2ce7 | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3162-f30 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3162-f31 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F32 | review-finding:pr-3162-f32 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F33 | review-finding:pr-3162-f33 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F34 | review-finding:pr-3162-f34 | coderabbitai[bot] | Major | testing | ORIGINAL | FIXED | RESOLVED |
| F35 | review-finding:pr-3162-f35 | coderabbitai[bot] | Major | security | ORIGINAL | FIXED | RESOLVED |
| F36 | review-finding:pr-3162-f36 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F37 | review-finding:pr-3162-f37 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F38 | review-finding:pr-3162-f38 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F39 | review-finding:pr-3162-f39 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F40 | review-finding:pr-3162-f40 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F41 | review-finding:pr-3162-f41 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F42 | review-finding:pr-3162-f42 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F43 | review-finding:pr-3162-f43 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F44 | review-finding:pr-3162-f44 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F45 | review-finding:pr-3162-f45 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F46 | review-finding:pr-3162-f46 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Say that rows 27 to 36 are listed but not yet approved

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975702
- Concern: The Subissues preamble of the EPIC 2003 specification says every row is approved and meets the Scope exception. Row 36 says it does not meet it, and the paragraph after the table says the maintainer has not reviewed rows 27 to 36.
- Solution: The preamble now says rows 1 to 26 are the approved subissues and rows 27 to 36 are listed but not yet approved, and where row 36 waits. The Delivery Strategy sentence about the early-implementation subissues points to the preamble.
- Current-tree verification: The first two paragraphs of `## Subissues` and the last sentence of the first Delivery Strategy status paragraph in `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`.
- Resolution reference: docs(issues): [#2003] say that rows 27 to 36 are listed but not yet approved
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786134518

### F2 - Record the decisions on the order of work

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975722
- Concern: The paragraph after the Subissues table cites a maintainer decision of 2026-11-19 that no order is fixed ahead and that a bug goes first. No file records it, and it is not under Decisions Recorded on This EPIC.
- Solution: Decisions Recorded on This EPIC has a new entry, "No order of work is fixed ahead, and bugs go first", which names both decisions, their dates (2026-11-13 and 2026-11-23) and their source. The date 2026-11-19 was wrong and the entry says so; the paragraph after the table now points to the entry.
- Current-tree verification: `grep -n "No order of work is fixed ahead" docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md` prints two lines: the paragraph after the table and the decision entry.
- Resolution reference: docs(issues): [#2003] record the decisions on the order of work
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786135145

### F3 - Name the seven places that pin the linter version

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975734
- Concern: The 2974 specification says four places pin `torrust-linting@0.2.0`; the tree has seven, so a version bump made from the list would leave three stale pins. T5 repeats "the four places".
- Solution: Background names the seven places and the search that finds them. Option B of D1 and task T5 no longer say four.
- Current-tree verification: `git grep -n 'torrust-linting@' -- . ':!docs/issues' ':!docs/pr-reviews'` prints seven lines, in the seven files the specification names.
- Resolution reference: docs(issues): [#2974] name the seven places that pin the linter version
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786135736

### F4 - Count four other places that assert the gh_identity record

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975740
- Concern: The 2972 specification says five other places assert the `gh_identity` record and then lists four.
- Solution: The sentence says four.
- Current-tree verification: The paragraph "F3 is not identified" in the 2972 specification.
- Resolution reference: docs(issues): [#2972] count four other places that assert the gh_identity record
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786136247

### F5 - Quote the evidence of issue 2822 in its own words

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975753
- Concern: The 2972 specification puts "a fake script that fails to start" in quotation marks twice. The evidence of issue 2822 does not contain those words.
- Solution: Both places now quote the evidence: "one run had one failing scenario (a new one, whose fake command failed to start)" and "whose fake command failed to start".
- Current-tree verification: `grep -n "failed to start" docs/issues/closed/2822-2003-wait-for-pr-review-gh-option/manual-verification-evidence.md` shows the source words on lines 49 and 50; `grep -c "fails to start"` on the 2972 specification prints 0.
- Resolution reference: docs(issues): [#2972] quote the evidence of issue 2822 in its own words
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786136772

### F6 - Correct the counts of NO_ACTION audit rows

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975763
- Concern: The 2980 specification counts 265 rows `NO_ACTION` with `SUPERSEDED` and 37 with `RESOLVED` (302). The reviewer recomputed 271 and 39 (310).
- Solution: Recomputed over the Findings rows of the 490 `PR-REVIEW.md` files under `docs/pr-reviews/`: 271 and 39. Both places in the specification use these figures and the first names the scope of the count.
- Current-tree verification: A script that reads every table row whose last two cells are a disposition and a thread state counted 271 `NO_ACTION`/`SUPERSEDED`, 39 `NO_ACTION`/`RESOLVED` and 1 `SUPERSEDED`/`SUPERSEDED` in the 490 `PR-REVIEW.md` files of the base commit `939c3dd79`. The current tree has 491 such files: the extra one is this record, which the count does not include.
- Resolution reference: docs(issues): [#2980] correct the counts of NO_ACTION audit rows
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786137283

### F7 - Count this issue among the orders of the 2278 table

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975777
- Concern: The 2982 specification says the 2278 table has 11 orders; the last commit of this pull request adds order 12.
- Solution: The sentence says 12 orders, including this issue as order 12.
- Current-tree verification: The first sentence of the overlap section in the 2982 specification; the 2278 table has rows 1 to 12.
- Resolution reference: docs(issues): [#2982] count this issue among the orders of the 2278 table
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786137820

### F8 - Define the reply form for decisions that need no fix commit

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786236814
- Concern: In the 2982 specification, `check` accepts an item with a recorded decision and no commit, but the acceptance criterion requires every reply to cite a commit subject.
- Solution: D5 says such an item gets a reply that cites no commit, and names the exact `Superseded by <FindingId>: <reason>.` reply of `process-pr-review` for a duplicate, superseded or no-change thread. AC5 separates replies with and without a fix commit.
- Current-tree verification: D5 and AC5 of `docs/issues/open/2982-2278-review-round-tool/ISSUE.md`.
- Resolution reference: docs(issues): [#2982] define the reply form for decisions that need no fix commit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786551860

### F9 - Require that checks_unblocked is reported once per head commit

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786236770
- Concern: In the 2976 specification, a caller that passes the known head to suppress a second approval-wait report gets `checks_unblocked` again from each restarted poller.
- Solution: D4 states the requirement (at most once per head commit; the caller must be able to record that it read the result) and leaves the design to D3 and D4. AC8 is new, and the expected result of M3 checks the restart.
- Current-tree verification: D4, AC8 and M3 of the 2976 specification.
- Resolution reference: docs(issues): [#2976] require that checks_unblocked is reported once per head commit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786552488

### F10 - Require that the agent environment cannot reach a maintainer credential

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786236795
- Concern: In the 2981 specification, D7 says the account's permissions are the boundary. That holds only if an agent process cannot use the maintainer's login; no requirement said so, and M8 tests only the contributor account.
- Solution: New hard requirement R6, stated as a precondition this repository cannot enforce and that is not met where agents run as the maintainer's user. D7 lists it as an open point for the maintainer. AC12 and scenario M9 are new.
- Current-tree verification: R6, D7, AC12 and M9 of the 2981 specification.
- Resolution reference: docs(issues): [#2981] require that the agent environment cannot reach a maintainer credential
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786553190

### F11 - Require explicit approval of a specification before a row starts

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: The Subissues preamble of the EPIC 2003 specification marked a row approved when the maintainer reviews its specification, even if he asks for changes.
- Solution: A row is approved only when the maintainer explicitly approves its specification; a review that asks for changes is not an approval. The gate of row 36 is kept.
- Current-tree verification: The second paragraph of `## Subissues` in the EPIC 2003 specification.
- Resolution reference: docs(issues): [#2003] require explicit approval of a specification before a row starts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F12 - Describe the hold of #2360 as a deferral

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: The decision entry "#2360 stays in this EPIC" said its tasks wait for upstream, while row 13 says the hold is a deferral and not an upstream dependency.
- Solution: The entry says the tasks wait for the maintainer's next review, which checks the upstream status again, and that the hold is a deferral.
- Current-tree verification: The entry "#2360 stays in this EPIC" under Decisions Recorded on This EPIC.
- Resolution reference: docs(issues): [#2003] describe the hold of #2360 as a deferral, as row 13 does
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F13 - Limit the may-proceed statement to the approved rows

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: Delivery Strategy said the subissues in the Subissues table may proceed now, which includes the unapproved rows 27 to 36.
- Solution: The sentence names the approved rows 1 to 26 and says rows 27 to 36 may proceed once approved.
- Current-tree verification: The second paragraph of `## Delivery Strategy` in the EPIC 2003 specification.
- Resolution reference: docs(issues): [#2003] limit the may-proceed statement to the approved rows
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F14 - Compare the two link-check configurations on the same tree

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2974 specification, T2 commits an evidence file before M3, so the file-list comparison against `develop` contains a new file outside `.claude/` even when the fix is correct.
- Solution: M3 runs the command twice on the implementation branch, with the old and the new configuration, and compares the lists; a note under the table explains it.
- Current-tree verification: M3 and the note under the manual scenarios table of the 2974 specification.
- Resolution reference: docs(issues): [#2974] compare the two link-check configurations on the same tree in m3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F15 - Add paths for failures that are not reproduced

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2972 specification, D2 option A allows closing an item that cannot be reproduced, but M1 requires a failure before the fix, and M3 requires a test name although AC1 lets F3 stay unidentified.
- Solution: A paragraph after the task table gives the task path for "not reproduced" under each option of D2 and for "F3 not identified"; a paragraph before the scenarios table gives the expected result and status for both outcomes.
- Current-tree verification: The paragraphs after the Implementation Plan table and before the Manual Verification Scenarios table of the 2972 specification.
- Resolution reference: docs(issues): [#2972] add task paths and expected results for failures that are not reproduced
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F16 - Keep the issue type enhancement

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: The 2973 specification uses `issue-type: enhancement`; the `create-issue` skill says to classify an issue as `task`, `bug` or `feature`.
- Solution: No change. `enhancement` is an allowed value: the schema, the issue template and the frontmatter convention list it, and 36 specifications use it. The skill is the source that disagrees; this pull request changes no skill.
- Current-tree verification: `grep -n enhancement docs/schemas/frontmatter-v1.schema.json docs/templates/ISSUE.md` finds the value in both; `grep -rh "^issue-type:" docs/issues | sort | uniq -c` counts the specifications that use it.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F17 - Exempt the intended changes from the unchanged-behaviour criterion

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2973 specification, AC3 needs a login lookup and AC6 changes a failure exit, but AC4 requires unchanged GitHub calls.
- Solution: AC4 lists the intended exceptions, and the Out of Scope bullet names the same ones.
- Current-tree verification: AC4 and Out of Scope of the 2973 specification.
- Resolution reference: docs(issues): [#2973] exempt the login lookup and the listing failure from the unchanged-behaviour criterion
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F18 - Make the push count follow D6

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2982 specification, D6 permits two pushes while T8 and a scenario require one.
- Solution: The Goal, the `publish` scope bullet, T8 and the expected result of M1 say the number of pushes is what D6 decides.
- Current-tree verification: Goal, In Scope, T8 and M1 of the 2982 specification.
- Resolution reference: docs(issues): [#2982] make the push count of publish follow d6
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F19 - Keep build output while another process uses the worktree

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2979 specification, AC3 required cleaning `target/` even when a process uses the worktree, which can break a running build.
- Solution: AC3 says the step keeps `target/` until the other process ends and reports the cleanup as pending.
- Current-tree verification: AC3, scope item 2 and M4 of the 2979 specification.
- Resolution reference: docs(issues): [#2979] keep build output while another process uses the worktree
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F20 - Make the AGENTS.md rule depend on D1

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2979 specification, T5 and AC6 require a rule in `AGENTS.md` even when D1 selects option B.
- Solution: T5 applies only with option A of D1, and AC6 has both branches.
- Current-tree verification: T5 and AC6 of the 2979 specification.
- Resolution reference: docs(issues): [#2979] make the agents rule task and criterion depend on d1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F21 - Make the plan support D1 option C

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2978 specification, T2, T4 and AC4 assume an approved first sentence even when D1 selects option C.
- Solution: T4 has a branch for option C, and T2, T6, AC4, M1 and M3 speak of the approved text.
- Current-tree verification: T2, T4 and AC4 of the 2978 specification.
- Resolution reference: docs(issues): [#2978] make the plan support d1 option c with no new sentence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F22 - Let the periodic cleanup lines stay with D4 option C

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2979 specification, T6 requires replacing the four lines even when D4 selects option C, which AC7 permits.
- Solution: T6 says that with option C the lines stay and no skill changes.
- Current-tree verification: T6 of the 2979 specification.
- Resolution reference: docs(issues): [#2979] let the periodic cleanup lines stay when d4 selects option c
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F23 - Restate W9b as a wording gap

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: The 2980 specification called `Thread state=OPEN` and the rule "no unresolved actionable thread remains" a disagreement; a thread can stay open without being actionable, so the rule can still pass.
- Solution: W9b says the two passages do not contradict each other and that the gap is that no text says what "actionable" covers.
- Current-tree verification: W9b of the 2980 specification.
- Resolution reference: docs(issues): [#2980] restate w9b as a wording gap about actionable threads
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F24 - Account for D2 option B in the commit plan

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2980 specification, with option B of D2 both T5 and T6 change `open-pull-request`, against the one-commit-per-skill rule of AC6.
- Solution: T6 and the commit-point rows say that with that option T5 and T6 share one commit.
- Current-tree verification: T6 and Commit Points of the 2980 specification.
- Resolution reference: docs(issues): [#2980] account for d2 option b in the commit plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F25 - Plan the bug-fix evidence for W9

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2980 specification, W9 under option A of D5 fixes misleading text, which is bug work, but the plan had no before and after evidence and no link to `fix-bug`.
- Solution: Bug-Fix Process and Regression Test Strategy link `fix-bug` and list the steps with before and after evidence; scenario M5 is new.
- Current-tree verification: Bug-Fix Process, Regression Test Strategy and M5 of the 2980 specification.
- Resolution reference: docs(issues): [#2980] plan the bug-fix evidence for w9 under d5 option a
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F26 - Make the verification follow the tool shape

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2981 specification, D3 permits shell scripts, but the mandatory check is a `cargo test` of a crate and AC9 assumes a crate.
- Solution: Automatic Checks and AC9 depend on D3: the crate checks apply only with a crate, and for shell scripts T3 must name the test command before T6.
- Current-tree verification: Automatic Checks and AC9 of the 2981 specification.
- Resolution reference: docs(issues): [#2981] make the verification follow the tool shape that d3 selects
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F27 - Add the test-design review rows

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: In the 2981 specification, T6, T8 and T11 add tests, but the plan had no design review for each test-producing increment and no final stop for maintainer review, which `create-issue` requires.
- Solution: Task rows T6a, T8a and T11a add the prose-first Arrange-Act-Assert review, and T13 the stop for maintainer review.
- Current-tree verification: The Implementation Plan and Commit Points of the 2981 specification.
- Resolution reference: docs(issues): [#2981] add the test-design review rows and the maintainer stop for the tests
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F28 - Apply the recorded language decision to order 12

- PR number: 3162
- Source review ID: 6171804042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#pullrequestreview-6171804042
- Concern: Order 12 of the EPIC 2278 table said the language of the tool is open, while the language decision of 2026-09-23 in the same file already settles it.
- Solution: The row says that decision applies (a Rust workspace crate under `contrib/dev-tools/`) and that only the placement inside it is open.
- Current-tree verification: Order 12 of the Subissues table of the EPIC 2278 specification.
- Resolution reference: docs(issues): [#2278] apply the recorded language decision to order 12
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#issuecomment-7382264144

### F29 - Make no approve call in M9 when the login can approve runs

- PR number: 3162
- Source review ID: 6172743509
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786922266
- Concern: In the 2981 specification, where R6 is not met the approve call of M9 succeeds and starts a waiting run on the self-hosted runner, without the full-diff review that control 1 of the runner ADR requires.
- Solution: M9 makes the approve call only when the login shown by the first call is one that must be refused. If the login can approve runs, the maintainer stops, makes no approve call and records `FAILED`.
- Current-tree verification: Row M9 of the manual scenarios table of the 2981 specification.
- Resolution reference: docs(issues): [#2981] make no approve call in m9 when the login can approve runs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787017446

### F30 - Count one disagreement and one wording gap in row 35

- PR number: 3162
- Source review ID: 6172743509
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786922281
- Concern: Row 35 of the EPIC 2003 table and the line for 2980 in the pull request description still said "two disagreements" after W9b became a wording gap.
- Solution: Row 35 says one disagreement and one wording gap. The description was edited to say the same.
- Current-tree verification: `grep -n "two disagreements" docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md` finds nothing.
- Resolution reference: docs(issues): [#2003] count one disagreement and one wording gap in row 35
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787018100

### F31 - Say that the EPIC decision settles the language in D1

- PR number: 3162
- Source review ID: 6172743509
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786922290
- Concern: D1 of the 2982 specification still offered shell as an alternative and left the language to the maintainer, while order 12 of the 2278 table says the language decision of 2026-09-23 applies.
- Solution: D1 says the EPIC decision settles the language, that it is not a decision for the maintainer, and that only D2 is open.
- Current-tree verification: Section "D1: Language" of the 2982 specification.
- Resolution reference: docs(issues): [#2982] say that the epic decision settles the language in d1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787018734

### F32 - Name the existing bash test of a shell script

- PR number: 3162
- Source review ID: 6172743509
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786922302
- Concern: The 2981 specification said the repository has no test runner for shell scripts; `contrib/dev-tools/checks/tests/test-format-project-words.sh` tests a script with `bash`.
- Solution: The text says there is no test framework and names that test as a precedent for T3, run by hand and by neither the pre-commit hook nor CI.
- Current-tree verification: `ls contrib/dev-tools/checks/tests/` lists the test; Automatic Checks of the 2981 specification names it.
- Resolution reference: docs(issues): [#2981] name the existing bash test of a shell script as a precedent for t3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787019412

### F33 - Give the skill's reason for the review without a row

- PR number: 3162
- Source review ID: 6172743509
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786922311
- Concern: The 14:22 UTC log entry skips review 6171082328 as "not a listed reviewer"; `process-pr-review` processes every author and has no list of reviewers.
- Solution: An appended log entry corrects the reason: the review carries no finding, so it needs no row, reply or fix. The earlier entry is not rewritten.
- Current-tree verification: The correction entry in the Processing Log of this record.
- Resolution reference: docs(pr-reviews): [#2003] correct the reason for the review without findings in the audit of PR #3162
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787020116

### F34 - Run the whole test binary in the reproduction loops

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198631
- Concern: In the 2972 specification, M1 to M3 selected one test by name, so the sibling tests that hypothesis H1 needs did not run, and an item could close under option A of D2 with no relevant reproduction attempt.
- Solution: M1 to M3 repeat the whole `cli` test binary with no filter and count the rounds in which the named test fails. A paragraph gives the reason.
- Current-tree verification: The paragraph before the Manual Verification Scenarios table and rows M1 to M3 of the 2972 specification.
- Resolution reference: docs(issues): [#2972] run the whole test binary in the loops of m1 to m3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787410556

### F35 - Check every credential in reach in M9

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198729
- Concern: In the 2981 specification, R6 covers every login, token or key in reach, but M9 checked only the default login of the GitHub CLI.
- Solution: M9 first lists every GitHub credential in reach and records its place, account and rights, never its value. Any credential that can approve runs or request reviewers means `FAILED`, and no approve call is made.
- Current-tree verification: Row M9 of the 2981 specification.
- Resolution reference: docs(issues): [#2981] check every credential in reach in m9, not only the default login
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787411110

### F36 - Take the old link-check configuration from the base commit

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198647
- Concern: In the 2974 specification, the note under M3 read the old configuration from `develop`, a branch that moves.
- Solution: The note takes it from the merge base, whose hash is recorded in the evidence.
- Current-tree verification: The note under the manual scenarios table of the 2974 specification.
- Resolution reference: docs(issues): [#2974] take the old link-check configuration from the recorded base commit in m3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787411701

### F37 - Compare the diff of AGENTS.md with the approved text

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198678
- Concern: In the 2978 specification, M3 used line and byte counts, which cannot show that only the approved text changed.
- Solution: M3 compares every added and removed line of the diff with the text approved in T2; the counts stay as supporting evidence.
- Current-tree verification: Row M3 of the 2978 specification.
- Resolution reference: docs(issues): [#2978] compare the diff of agents.md with the approved text in m3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787412309

### F38 - Put the conditional checker change into a commit point

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198692
- Concern: In the 2980 specification, T9 may add a check to the report-contract checker, but no commit point named the checker files.
- Solution: The T9 commit point includes the checker files when T9 adds the check, in the same commit as the text it guards.
- Current-tree verification: Commit Points, row T9, of the 2980 specification.
- Resolution reference: docs(issues): [#2980] put the conditional checker change of t9 into its commit point
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787412961

### F39 - Name what the test-design review of the conditional check confirms

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198692
- Concern: In the 2980 specification, the test-design review named only the prose-first comparison, not the points that `create-issue` requires it to confirm.
- Solution: The paragraph lists those points; it applies only when T9 adds the check.
- Current-tree verification: The paragraph after the Commit Points table of the 2980 specification.
- Resolution reference: docs(issues): [#2980] name what the test-design review of the conditional check confirms
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787412961

### F40 - Name what the test-design reviews T6a, T8a and T11a confirm

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198714
- Concern: In the 2981 specification, the test-design review rows named only the prose-first comparison.
- Solution: T6a lists the points that `create-issue` requires; T8a and T11a refer to T6a.
- Current-tree verification: Row T6a of the Implementation Plan of the 2981 specification.
- Resolution reference: docs(issues): [#2981] name what the test-design reviews t6a, t8a and t11a confirm
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787413562

### F41 - Say that the count of F6 is of the base commit

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198754
- Concern: In this record, the verification line of F6 says "in 490 files", while a log entry says the tree has 491 audit files.
- Solution: The line says the figures are of the 490 files of the base commit and that the current tree has 491 because of this record. The log is unchanged.
- Current-tree verification: The `Current-tree verification` line of F6 in this record.
- Resolution reference: docs(pr-reviews): [#2003] say that the count of f6 is of the base commit in the audit of PR #3162
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787414640

### F42 - Define the audit-commit hand-over for D6 option B

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198737
- Concern: In the 2982 specification, option B of D6 needs an audit commit between two pushes, but the tool never commits and no step told the author to.
- Solution: D6 sets the limits for option B: where `publish` stops, who commits, `check` again before the second push, and the result when the commit is missing. AC4, AC5 and M1 have matching conditions. D6 stays open.
- Current-tree verification: D6, AC4, AC5 and M1 of the 2982 specification.
- Resolution reference: docs(issues): [#2982] define the audit-commit hand-over of publish for d6 option b
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787414122

### F43 - Limit the manual scenarios to D1 option A

- PR number: 3162
- Source review ID: 6173080815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787198665
- Concern: In the 2976 specification, the acceptance criteria were conditional on D1, but M1 to M4 and two checklist items were not, so they could not pass under option B.
- Solution: The scope sentence covers M1 to M4 and the two checklist items; under option B they are not applicable and the not-planned decision is recorded.
- Current-tree verification: The first sentence of Acceptance Criteria and the sentence before the scenarios table of the 2976 specification.
- Resolution reference: docs(issues): [#2976] limit the manual scenarios and two checklist items to d1 option a
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787415192

### F44 - Make every later test-producing task wait for the test-design reviews

- PR number: 3162
- Source review ID: 6173412847
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787465063
- Concern: In the 2981 specification, if D6 drops T8, T11 could start after T7 without waiting for the test-design review T6a, while `create-issue` requires that review before the next test-producing subtask.
- Solution: T6a comes before the next test-producing task (T8, or T11 if D6 drops T8). T8 depends on T6a and T7. T11 depends on T4, T6a and T7, and on T8a if D6 keeps the request-reviews helper.
- Current-tree verification: Rows T6a, T8 and T11 of the Implementation Plan of the 2981 specification.
- Resolution reference: docs(issues): [#2981] make every later test-producing task wait for the test-design reviews
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787525862

### F45 - Measure the size of AGENTS.md at the merge base

- PR number: 3162
- Source review ID: 6173872152
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787818333
- Concern: In the 2978 specification, M3 takes its diff from the merge base but measures the "before" size on `develop`, which moves and which #3073 is expected to edit.
- Solution: M3 measures the "before" size at the recorded merge base.
- Current-tree verification: Row M3 of the 2978 specification.
- Resolution reference: docs(issues): [#2978] measure the size of agents.md at the merge base in m3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4788888062

### F46 - Add the reply left out of the log

- PR number: 3162
- Source review ID: 6173872152
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4787818350
- Concern: The round 5 log entries of this record leave out review 6173497171, a reply submitted before them.
- Solution: An appended entry adds it and names the later events. No entry is rewritten.
- Current-tree verification: The Processing Log of this record.
- Resolution reference: docs(pr-reviews): [#2003] add the reply left out of the log in the audit of PR #3162
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4788888609

## Processing Log

- 2026-12-03 14:22 UTC - Started audit. Review 6171476729 (da2ce7, `APPROVED`, submitted 2026-12-03 14:14 UTC on the head commit `docs(issues): [#2278] add order 12 for the review-round tool (#2982)`) has seven inline findings, recorded as F1 to F7. Each is fixed in its own commit, not yet pushed; the threads are open and have no reply yet, so the rows say `OPEN` and the reply URLs say `N/A`.
- 2026-12-03 14:22 UTC - Not processed: review 6171082328 by `claude[bot]` (13:51 UTC), which is not a listed reviewer; the maintainer was told. Comment 7380495412 by `coderabbitai[bot]` (13:51 UTC) is a rate-limit notice with no finding.
- 2026-12-03 14:26 UTC - Pushed the seven fix commits (committed 14:15 to 14:21 UTC; the push finished before the first reply). Replied to the seven threads (14:25:09 to 14:25:24 UTC) and recorded the reply URLs. `validate-audit-record.py --pr-number 3162` reported ok for 7 rows before the threads were resolved. Resolved the threads (14:26 UTC); a GraphQL refresh shows 7 threads and no unresolved thread.
- 2026-12-03 14:29 UTC - Correction: the commit `docs(pr-reviews): [#2003] record round 1 in the review audit of PR #3162` carries this record with the reply URLs but with the seven rows still `OPEN` and without the 14:26 entry, because the edit that set them failed and the commit ran anyway. The next commit sets the rows to `RESOLVED` and adds these two entries. Any commit of this record after review 6171476729 makes its approval refer to an earlier head.
- 2026-12-03 14:30 UTC - Correction: the entry stamped 2026-12-03 14:29 UTC was written at 14:27 UTC with an estimated time, and its commit was made at 2026-12-03T14:27:25Z. The entry is kept unchanged. This entry's time comes from `date -u`.
- 2026-12-03 14:58 UTC - Round 2. Events since the last entry, in order. 14:32 UTC: CodeRabbit submitted review 6171804042 (`COMMENTED`, at the head before the round 1 audit commits): 21 findings, recorded as F8 to F28. 14:46 UTC: da2ce7 submitted review 6172050212 (`APPROVED`) with no finding; its one observation (the 2980 specification counts 490 audit files, the tree has 491 with this record) needs no change because the specification states its count at the base commit. 14:33 to 14:51 UTC: 20 fix commits, one per fixed finding. Pushed once. 14:55 UTC: replied on the three threads (F8 to F10) and posted one PR conversation response for F11 to F28, which names the review ID and every finding ID with its disposition and resolution reference. F16 is `NO_ACTION`: the schema and the template allow `enhancement`. The push dismissed both approvals of da2ce7.
- 2026-12-03 14:58 UTC - 14:58 UTC: CodeRabbit submitted review 6172287901 (`COMMENTED`), a reply on the F9 thread that says the fix addresses the finding; no new finding. The F10 thread was already resolved when the threads were listed. Resolved the F8 and F9 threads after the replies. Refreshed the review threads with GraphQL: no unresolved thread remains.
- 2026-12-03 15:25 UTC - Correction to the 14:22 UTC entry about review 6171082328 by `claude[bot]`: the reason it gives ("not a listed reviewer") is not a reason of `process-pr-review`, which processes every author. The review needs no row because it carries no finding: its body only says that automated review is disabled for a pull request from a fork, and it has no inline comment. It needs no reply and no fix.
- 2026-12-03 15:28 UTC - Round 3. 14:59 UTC: CodeRabbit submitted review 6172316167 (`COMMENTED`), a reply on the F8 thread that says the fix addresses the finding; no new finding. 15:21 UTC: da2ce7 submitted review 6172743509 (`APPROVED`) with five findings, recorded as F29 to F33. Four fix commits and one audit correction commit followed, pushed once. 15:28 UTC: replied on the five threads, edited the pull request description for F30, and resolved the threads. Refreshed the review threads with GraphQL: no unresolved thread remains. The push dismissed the approval of da2ce7.
- 2026-12-03 15:57 UTC - Round 4. 15:40 UTC: CodeRabbit submitted review 6173080815 (`COMMENTED`) with ten findings, recorded as F34 to F43. 15:48 UTC: da2ce7 submitted review 6173206373 (`APPROVED`, at the head before this round) with no new finding; it repeats one remark that holds nothing up (R6 of the 2981 specification stated a reported fact as verified), which the commit `docs(issues): [#2981] say in r6 that the unmet precondition is reported and not verified` corrects. Nine fix commits to the specifications and one to this record (F41) followed, pushed once. 15:56 UTC: replied on the nine threads and resolved them. Refreshed the review threads with GraphQL: no unresolved thread remains. The push dismissed the approval of da2ce7.
- 2026-12-03 16:04 UTC - Round 5. 15:59 UTC: CodeRabbit submitted review 6173412847 (`COMMENTED`) with one finding, recorded as F44. One fix commit followed, pushed alone. Replied on the thread and resolved it. Refreshed the review threads with GraphQL: no unresolved thread remains. This is the fifth round of fixes; the `wait-for-pr-review` skill says to ask the contributor before a sixth.
- 2026-12-03 16:05 UTC - 16:03 and 16:04 UTC: CodeRabbit submitted reviews 6173476213 and 6173485989 (`COMMENTED`), replies on the F42 and F43 threads that say the changes address the findings; no new finding. Both say CodeRabbit could not run the audit validator; it passes on this record with 44 rows and no failure.
- 2026-12-03 17:39 UTC - Addition to the last entry, which left out one event of its time: at 16:04 UTC CodeRabbit also submitted review 6173497171 (`COMMENTED`), a reply on the F41 thread that says the change addresses the finding; no new finding. Later events: 16:06 UTC, CodeRabbit review 6173527343 (`COMMENTED`), a reply on the F35 thread that says M9 now covers the credential gap; no new finding. 16:24 UTC, da2ce7 review 6173872152 (`APPROVED`) with two findings, to be recorded as F45 and F46. The maintainer approved a sixth round of fixes in the author's session.
- 2026-12-03 17:42 UTC - Round 6. Two fix commits for F45 and F46, pushed once. Replied on the two threads and resolved them. Refreshed the review threads with GraphQL: no unresolved thread remains. The push dismissed the approval of da2ce7.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve a thread
  (`viewerCanResolve` is `false`), still reply, keep the disposition established from the current
  tree, and record `Thread state=OPEN`; the reviewer or PR author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.

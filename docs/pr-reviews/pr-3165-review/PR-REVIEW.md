---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3165-review/PR-REVIEW.md. -->

# PR #3165 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3165.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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

One row for each independent concern, from CodeRabbit inline comments (review 6171627972) and from da2ce7 (review 6172172786).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3165-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3165-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3165-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3165-f4 | da2ce7 | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3165-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3165-f6 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3165-f7 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3165-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3165-f9 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3165-f10 | coderabbitai[bot] | Minor | correctness | ORIGINAL | NO_ACTION | SUPERSEDED |
| F11 | review-finding:pr-3165-f11 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3165-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3165-f13 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3165-f14 | da2ce7 | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3165-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3165-f16 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F17 | review-finding:pr-3165-f17 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Specify how to handle existing index markers

- PR number: 3165
- Source review ID: 6171627972
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786097296
- Concern: The spec said index rows carry no "amended" marker but not whether the four existing markers are removed or kept, so T3 had no verifiable outcome.
- Solution: Decision 5 and the Out of Scope list now state that the four existing markers stay as history, no new marker is added, and the implementation neither removes nor adds markers.
- Current-tree verification: Counted `amended 20` in `docs/adrs/index.md`: 4 rows (corrected from 5 in round 2, finding F5). Read decision 5 and Out of Scope in the spec: both state the outcome.
- Resolution reference: docs(issues): [ADR maintenance] address CodeRabbit findings on index markers, task table and completion review
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786184192

### F2 - Add task dependencies and focused verification

- PR number: 3165
- Source review ID: 6171627972
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786097311
- Concern: T1 and T3 both included the index row, and no task stated its dependencies or how its own output is verified.
- Solution: The Implementation Plan now has `Depends on` and `Verified by` columns for T1 to T4, and the ADR's index row belongs to T3 only.
- Current-tree verification: Read the Implementation Plan and Commit Points tables in the spec: T1 names the ADR only; the index row appears only in T3.
- Resolution reference: docs(issues): [ADR maintenance] address CodeRabbit findings on index markers, task table and completion review
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786184839

### F3 - Define the completion-review decision

- PR number: 3165
- Source review ID: 6171627972
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786097331
- Concern: The Implementation Completion Review section only said `Not yet assessed`, with no conditions for a retrospective.
- Solution: The section now requires an evidence-based comparison recorded in the progress log, names when `implementation-retrospective.md` is created, and requires a progress-log entry saying why otherwise.
- Current-tree verification: Read the Implementation Completion Review section in the spec: the three conditions are present.
- Resolution reference: docs(issues): [ADR maintenance] address CodeRabbit findings on index markers, task table and completion review
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786185495

### F4 - Record says threads are open and unanswered, but they are answered and resolved

- PR number: 3165
- Source review ID: 6172172786
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786512785
- Concern: The audit rows said `Thread state` OPEN and the Reply URLs were PENDING, so the validator would fail; the F1 verification also carried the wrong marker count.
- Solution: The reply URLs were recorded in the audit commit "docs(pr-reviews): [PR 3165] record reply URLs for round 1" and the threads of F1 to F3 are resolved; the rows now say RESOLVED and the F1 count is corrected to 4.
- Current-tree verification: Ran `validate-audit-record.py --pr-number 3165` with the bot token: 3 rows, 0 failures (before this round). Read rows F1 to F3: RESOLVED, reply URLs present.
- Resolution reference: docs(pr-reviews): [PR 3165] record reply URLs for round 1
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787392749

### F5 - Index has four `amended <date>` markers, not five

- PR number: 3165
- Source review ID: 6172172786
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786512796
- Concern: `grep -c amended` prints 4; the fifth match is a description, and `<date>` outside a code span renders as an HTML tag.
- Solution: The spec and the audit say four and write `amended <date>` in backticks.
- Current-tree verification: `grep -c "amended 20" docs/adrs/index.md` prints 4; searched the spec and the audit for "five": no remaining match about markers.
- Resolution reference: docs(issues): [ADR maintenance] address da2ce7 review on markers, placement and task ownership
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787393407

### F6 - `Amendments` placement has no rule for an ADR without `## References`

- PR number: 3165
- Source review ID: 6172172786
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786512808
- Concern: Decision 2 puts the section before `## References`, but 9 of 54 root ADRs have none, including `20260716000000`, the first case of M1.
- Solution: Decision 2, AC2 and the T3 task now say: before `## References`, or last when there is none (T3 gained the rule in round 3, finding F15).
- Current-tree verification: Counted root ADRs without a `## References` heading: 9 of 54. Read decision 2, AC2 and T3 in the spec.
- Resolution reference: docs(issues): [ADR maintenance] address da2ce7 review on markers, placement and task ownership
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787394046

### F7 - Keep the ADR index row in T1

- PR number: 3165
- Source review ID: 6172172786
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786512818
- Concern: The `create-adr` skill registers a new ADR in the index before the commit, so T1 should keep the row and T3 the pointer.
- Solution: T1 and its commit point include the ADR row; T3 and its commit point have the pointer only.
- Current-tree verification: Read the plan and commit-points tables in the spec; read Quick Reference steps 4 and 5 of the `create-adr` skill.
- Resolution reference: docs(issues): [ADR maintenance] address da2ce7 review on markers, placement and task ownership
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787394589

### F8 - Two background statements are narrower than the ADRs

- PR number: 3165
- Source review ID: 6172172786
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786512825
- Concern: The errors ADR note is also an example of the third form, and the placement ADR also covers supersession of a local ADR.
- Solution: The Background table and the placement description say so.
- Current-tree verification: Read `20261118045443` line 81 and the placement ADR `Supersession` section; read the Background in the spec.
- Resolution reference: docs(issues): [ADR maintenance] address da2ce7 review on markers, placement and task ownership
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787395080

### F9 - `last-updated-utc` and the progress log were not updated

- PR number: 3165
- Source review ID: 6172172786
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786512839
- Concern: The commit "docs(issues): [ADR maintenance] address CodeRabbit findings on index markers, task table and completion review" changed the spec without a progress-log entry or an updated timestamp.
- Solution: `last-updated-utc` is updated and two progress-log entries record rounds 1 and 2.
- Current-tree verification: Read the front matter and the Progress Log of the spec.
- Resolution reference: docs(issues): [ADR maintenance] address da2ce7 review on markers, placement and task ownership
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787395588

### F10 - Allow OPEN for unresolved in-PR findings

- PR number: 3165
- Source review ID: 6173277161
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787355649
- Concern: The OPEN definition in the Status Values text is limited to approved follow-up work, while the text and rows use it for unresolved in-PR findings.
- Solution: No change. The Status Values block is the template text copied verbatim and lines 41 to 43 of it already cover a thread the current identity cannot resolve; no row of this audit uses OPEN now.
- Current-tree verification: Read lines 28 to 30 and 41 to 43 of this record: the identity case is stated; `grep -c "| OPEN |"` on the rows prints 0.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787793120
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787793120

### F11 - Cite the fix commit subject, not its id, in the processing log

- PR number: 3165
- Source review ID: 6173277161
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787355673
- Concern: A processing-log entry named a branch commit id, which a rebase would change.
- Solution: The entry now cites the Conventional Commit subject; the rewrite is named in a correction entry of the log.
- Current-tree verification: Searched the record for 9-hex ids: none remain.
- Resolution reference: docs(pr-reviews): [PR 3165] address round 3 findings
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787793789

### F12 - The description states no validation performed

- PR number: 3165
- Source review ID: 6172172786
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#pullrequestreview-6172172786
- Concern: The review body asked the PR description to state the validation performed, as open-pull-request requires.
- Solution: The description now has a Validation section and a PR conversation comment states the change.
- Current-tree verification: Read the PR description on GitHub: it lists the linter, spell-check and validator runs.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3165#issuecomment-7384743572
- Follow-up PR URL: NA
- Reply URL: N/A

### F13 - No row for the review-body finding of review 6172172786

- PR number: 3165
- Source review ID: 6173708679
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787691884
- Concern: Review 6172172786 had seven findings; its body finding had no row, and the description was unchanged.
- Solution: Row F12 records the review-body finding as NON_RESOLVABLE and the description is updated.
- Current-tree verification: Read row F12 and its detail entry; read the description.
- Resolution reference: docs(pr-reviews): [PR 3165] address round 3 findings
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787794539

### F14 - Three branch commit ids in the record

- PR number: 3165
- Source review ID: 6173708679
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787691897
- Concern: The record cited three branch commit ids that a rebase would leave naming nothing.
- Solution: The ids are replaced by Conventional Commit subjects.
- Current-tree verification: Searched the record and the spec for 9-hex ids: none remain.
- Resolution reference: docs(pr-reviews): [PR 3165] address round 3 findings
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787795336

### F15 - F6 and its reply claim T3 states the placement rule

- PR number: 3165
- Source review ID: 6173708679
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787691915
- Concern: T3 said only that the template shows where Amendments goes; the rule was in decision 2 and AC2.
- Solution: T3 now states the rule, and the F6 text says T3 gained it in round 3. The reply r4787394046 stays as posted; the reply of this round corrects it.
- Current-tree verification: Read task T3 in the spec: it states "before `## References`, or last when there is none".
- Resolution reference: docs(issues): [ADR maintenance] state the Amendments placement rule in task T3
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4787795933

### F16 - The threads of review 6171627972 ... each needed a reply and a row

- PR number: 3165
- Source review ID: 6173708679
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#pullrequestreview-6173708679
- Concern: The body of review 6173708679 asked for a reply and a row for the two CodeRabbit threads r4787355649 and r4787355673, which were resolved without either.
- Solution: Rows F10 and F11 and their replies exist since round 3; this row records the body finding itself. The round 3 log entry named the wrong finding for this body, and a correction entry says so.
- Current-tree verification: Read rows F10, F11 and their reply URLs in this record.
- Resolution reference: docs(pr-reviews): [PR 3165] address round 3 findings
- Follow-up PR URL: NA
- Reply URL: N/A

### F17 - No review-anchored row for the body finding, and F12 severity

- PR number: 3165
- Source review ID: 6174170014
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4788051209
- Concern: The log said the body finding of review 6173708679 was the description item (it was the two threads), there was no review-anchored row for it, and row F12 recorded Minor where the source review body said Nit.
- Solution: Row F16 is the review-anchored row, F12 is Nit, and a correction entry names the rewritten log statement.
- Current-tree verification: Read rows F12 and F16 and the processing log.
- Resolution reference: docs(pr-reviews): [PR 3165] correct the round 3 body finding and the F12 severity
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4788149899

## Processing Log

- 2026-12-03 14:25 UTC - Started audit before the first reply. Review 6171592997 by `claude[bot]` is not from a listed reviewer account and was not processed; the maintainer was told.
- 2026-12-03 14:25 UTC - CodeRabbit comment 7381290062 is a review-in-progress notice and carries no finding.
- 2026-12-03 14:29 UTC - Fixes ("docs(issues): [ADR maintenance] address CodeRabbit findings on index markers, task table and completion review") and this audit were pushed; replied to F1 to F3 and recorded the reply URLs. Threads are resolved after the validator runs.
- 2026-12-03 15:51 UTC - Round 2: review 6172172786 by `da2ce7` (CHANGES_REQUESTED, 14:52 UTC) has 6 findings, F4 to F9. CodeRabbit comments 4786217769 and 4786224121 only confirm F1 and F2 and carry no finding.
- 2026-12-03 15:51 UTC - Correction: while resolving the F1 to F3 threads, the six `da2ce7` threads were resolved too, before they had been read. They were reopened right away and are processed here. The F1 rows and detail entries were also corrected in place (marker count 5 to 4, `Thread state` to RESOLVED); this entry names that rewrite.
- 2026-12-03 15:55 UTC - Round 2 fixes and audit pushed (after "docs(pr-reviews): [PR 3165] record round 2 findings"); replied to F4 to F9 and recorded the reply URLs. The F4 to F9 threads are resolved after the validator runs.
- 2026-12-03 16:19 UTC - Round 3: review 6173277161 by `coderabbitai[bot]` (threads r4787355649 and r4787355673, resolved by mistake with no reply, see the next entry) and review 6173708679 by `da2ce7` (3 inline findings; its body finding on the description is the earlier review's missing row, F12). Rows F10 to F15.
- 2026-12-03 16:19 UTC - Correction: the two CodeRabbit threads of review 6173277161 were resolved in the same loop as round 2, without being read or answered. They are processed here. Entries rewritten in place: the processing-log entries of 14:29 and 15:55 now cite commit subjects instead of commit ids (F11, F14), and the F6 solution says T3 gained the rule in round 3 (F15).
- 2026-12-03 16:23 UTC - Round 3 fixes and audit pushed (after "docs(pr-reviews): [PR 3165] address round 3 findings"); replied to F10, F11, F13, F14 and F15, updated the description and posted the conversation comment for F12. Threads are resolved after the validator runs.
- 2026-12-03 16:44 UTC - Round 4: review 6174170014 by `da2ce7` (APPROVED) has one nit, F17, and its body finding F16 is the review 6173708679 body (the two threads, rows F10 and F11). CodeRabbit comments 4787817477 and 4787818610 followed the round 3 push; the second withdraws its finding and the first read `Reply URL: PENDING` from the earlier commit, so neither adds a finding.
- 2026-12-03 16:44 UTC - Correction: the round 3 entry said the body finding of review 6173708679 was the description item; it was the two CodeRabbit threads (F10, F11) and the description item is the inline finding F13. Row F12's severity was also changed from Minor to Nit to match its source. This entry names both rewrites.
- 2026-12-03 16:49 UTC - Round 4 fix pushed (after "docs(pr-reviews): [PR 3165] correct the round 3 body finding and the F12 severity"); replied to F17 and recorded the reply URL. The thread is resolved after the validator runs.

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

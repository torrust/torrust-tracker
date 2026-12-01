---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3102 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3102.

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

Finding F1 comes from review 6128480347 by `coderabbitai[bot]` (one inline comment, labelled Minor). Findings F2 to F4 come from review 6130324724 by `da2ce7` (an approval with three inline comments: one Minor, two Nits). Findings F5 and F6 come from review 6130468429 by `coderabbitai[bot]` (two inline comments, each labelled Minor), which checked the head of the second push. Finding F7 comes from review 6130531878 by `coderabbitai[bot]` (one inline comment, labelled Minor), which checked the head of the first push of the round. Findings F8 and F9 come from review 6130984727 by `da2ce7` (an approval with two inline Nits). The `claude[bot]` review (6128435390, automated review is disabled for fork pull requests) and the `coderabbitai[bot]` summary comment (7306720032) hold no actionable assertion and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3102-f1 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3102-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3102-f3 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3102-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3102-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3102-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3102-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3102-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3102-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The checkpoint "Reviewer validated acceptance criteria" cites evidence that is not a criterion validation

- PR number: 3102
- Source review ID: 6128480347
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4751899058
- Concern: The checkpoint "Reviewer validated acceptance criteria and updated checkboxes" of the archived `ISSUE.md` was ticked, but the supporting `ACK` of the maintainer names a commit, and the audit of pull request 3089 records finding fixes, not criterion checks. Cite the criterion-level review or leave the checkbox unticked.
- Solution: The finding is valid. No reviewer validated the acceptance criteria criterion by criterion: the author reviewed them in T9 and ticked each with its evidence, and the maintainer's `ACK` approved the pull request at a commit. The checkbox is unticked, and the archive entry of the progress log says which checkpoints were ticked and why this one was not. The other two ticked checkpoints stay: the completion-review section exists and holds the retrospective decision, and the issue is closed and the spec moved.
- Current-tree verification: `grep -n "Reviewer validated" docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md` shows `- [ ] Reviewer validated acceptance criteria and updated checkboxes`, and the progress-log entry of 2026-12-01 names the reason.
- Resolution reference: docs(issues): [#3000] leave the reviewer checkpoint unticked as no criterion validation is recorded
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4751967490

### F2 - The verification tables of the archived spec still read TODO

- PR number: 3102
- Source review ID: 6130324724
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753406341
- Concern: The Manual Verification Scenarios table (M1 to M6) kept `TODO` and pointed at evidence sections V1 to V6 that `manual-verification-evidence.md` does not have, and the Acceptance Verification table (AC1 to AC7) kept `TODO` with the template placeholder, while the new progress-log entry said the criteria were reviewed "with the evidence beside each one".
- Solution: Filled both tables from the evidence file (V0, T4 to T9), and stated what did not run: MySQL and PostgreSQL for M4, and the failed-probe and shutting-down cases of M6. The first option of the review was taken (fill them, as the archived SI-A spec does), so the log clause is true of the file.
- Current-tree verification: `grep -c "| TODO |" docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md` prints 0, and `grep -n "section V[1-6]"` on the same file prints nothing.
- Resolution reference: docs(issues): [#3000] fill the verification tables of the archived spec from the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753474866

### F3 - The EPIC frontmatter date is not bumped

- PR number: 3102
- Source review ID: 6130324724
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753406355
- Concern: The archive changed the SI-B row of the EPIC, but its frontmatter `last-updated-utc` still read `"2026-11-25 13:29"`; steps 4 and 5 of `cleanup-completed-issues` ask for the current date on an affected EPIC.
- Solution: Set the field to the date of the change, in its own commit.
- Current-tree verification: `grep -n "^last-updated-utc" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` prints `"2026-12-01 11:31"`.
- Resolution reference: docs(issues): [#2993] bump the last-updated date of the EPIC after the SI-B row change
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753475402

### F4 - The audit record cites two branch commits by id

- PR number: 3102
- Source review ID: 6130324724
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753406363
- Concern: Two Processing Log entries of the first round cited two branch commits by their abbreviated ids (the heads of the first two pushes); the `open-pull-request` skill asks a review audit to cite a branch commit by its subject, whether or not the branch is later rebased.
- Solution: Both entries now name the commit by its subject. Those two entries were rewritten in place, so a log entry of this round records that, as the process asks. Sweep for the same mistake: the new log entry of this round cited a commit id too and was changed to say "the head of the audit-record commit"; a `git grep` of `docs` for the abbreviated ids of the three commits that this pull request had at the time (the first two pushes and the audit-record commit) finds nothing after the fix.
- Current-tree verification: the `git grep` above prints nothing; the validator passes.
- Resolution reference: docs(pr-reviews): [#3000] record findings F2 and F3 of the pull request 3102 review and cite commits by subject
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753523161

### F5 - Scenario M4 is marked DONE for a run that used SQLite instead of MySQL or PostgreSQL

- PR number: 3102
- Source review ID: 6130468429
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753505154
- Concern: The fix of F2 marked scenario M4 `DONE`, but its steps name a MySQL or PostgreSQL tracker and the recorded run is on SQLite; mark it incomplete until the required run is recorded, or revise the scenario.
- Solution: The finding is valid, and the statement of F2 that both tables were filled "from the evidence" went further than the evidence for this row. M4 is split into M4a (the SQLite variant that ran: `DONE`) and M4b (the original scenario on MySQL or PostgreSQL: `BLOCKED`, not run, with the reason the evidence file records and the note that a manual run is still open). The scenario text was not rewritten to fit the run: the original steps stay on M4b. Sweep for the same mistake: M6 had the same fault (F6), and the five other manual rows and the acceptance rows were rechecked against the evidence sections they cite.
- Current-tree verification: `grep -n "^| M4" docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md` shows the rows M4a (`DONE`) and M4b (`BLOCKED`).
- Resolution reference: docs(issues): [#3000] split the manual scenarios that did not run from the ones that did
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753574324

### F6 - Scenario M6 is marked DONE although only the services-up case ran

- PR number: 3102
- Source review ID: 6130468429
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753505174
- Concern: Scenario M6 was marked `DONE`, but the tracker run covers only the services-up case, not a failed probe or the shutdown; the contract tests do not complete the manual scenario.
- Solution: The finding is valid. M6 is split into M6a (all services up: `DONE`) and M6b (the failed-probe and shutting-down cases as the scenario states them: `BLOCKED`, not run, with the reason the evidence file records and the contract tests of T7b named as coverage, distinct from manual evidence). AC2b now says those two cases were checked by the contract tests only.
- Current-tree verification: `grep -n "^| M6" docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md` shows the rows M6a (`DONE`) and M6b (`BLOCKED`).
- Resolution reference: docs(issues): [#3000] split the manual scenarios that did not run from the ones that did
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753574805

### F7 - The pushed audit has no row or detail entry for F4

- PR number: 3102
- Source review ID: 6130531878
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753546025
- Concern: At the head of the push that fixed F2 to F4 the overview and the processing log mentioned F4, but the findings table and the finding details stopped at F3.
- Solution: The finding is valid and my own doing: I pushed the audit before F4 had its reply, which is the order that produced finding F6 of pull request 3089 and that the log entry of 09:36 UTC says to avoid. The F4 row and detail were added in the next audit commit, once the reply existed. Lesson for the same mistake: an audit pushed in an intermediate state must not mention a finding that it has no row for.
- Current-tree verification: `grep -c "^| F4 \|^### F4 " docs/pr-reviews/pr-3102-review/PR-REVIEW.md` prints 2, and the validator reports one row per finding with 0 failures.
- Resolution reference: docs(pr-reviews): [#3000] record findings F4 to F6 of the pull request 3102 review and the thread resolutions
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753666804

### F8 - The M1 cell points at M4a for the log of a REST database failure

- PR number: 3102
- Source review ID: 6130984727
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753861326
- Concern: The M1 cell sent the reader to M4a for "the log of a database failure with the full error and the request id", but M4a covers the HTTP and UDP servers only; for the REST API that log is shown by the real-boundary test of T7.
- Solution: The cell now names both: M4a for the HTTP and UDP servers and the real-boundary test of T7 for the REST API (its log line holds `the database rejected the statement` and the same request id), and says it is not shown by a manual run. The wording was checked against the T7 section of `manual-verification-evidence.md` before the change.
- Current-tree verification: `grep -c "real-boundary test of T7" docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md` prints 1, and the T7 section of the evidence file holds the log line it cites.
- Resolution reference: docs(issues): [#3000] point the M1 log clause at the REST real-boundary test
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753903204

### F9 - A log entry says the automated replies hold no further request

- PR number: 3102
- Source review ID: 6130984727
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753861335
- Concern: The entry of 11:49 UTC says that the two replies of the automated reviewer hold no further request, but one of them (comment 4753593331) asked to record the finding and its reply URL and to run the validator; the request was met, so the entry should say that, and the time of that comment is 11:46:51 UTC.
- Solution: The Processing Log is append-only, so the entry is not rewritten: the audit commit that records F8 appends an entry that corrects it, with the right time and the statement that the request was met by the commit that records F4 to F6 and that the validator passes.
- Current-tree verification: the log of this record has the correction entry, and `grep -c "4753593331" docs/pr-reviews/pr-3102-review/PR-REVIEW.md` finds both the original entry and the correction; the validator passes.
- Resolution reference: docs(pr-reviews): [#3000] record finding F8 of the pull request 3102 review and correct a log entry
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4753947505

## Processing Log

- 2026-12-01 09:30 UTC - Review 6128480347 (one finding) arrived at 09:30:02 UTC, three minutes after the pull request was opened (the head then was the archive commit `chore(issues): [#3000] archive the spec of issue 3000 to docs/issues/closed`). The finding was checked against the tree and is valid: the archive commit had ticked the reviewer checkpoint on the strength of the `ACK`. Statement sweep: the archive commit body says only "tick the three close-out checkboxes" (history, kept, the fix commit explains), and the pull request body says the reviewer checkpoint was ticked on the strength of the `ACK`, which is corrected in the same round.
- 2026-12-01 09:33 UTC - Started this audit record, before any reply to the review was posted (no reply exists yet).
- 2026-12-01 09:36 UTC - Pushed the fix commit (the head then was the commit `docs(issues): [#3000] leave the reviewer checkpoint unticked as no criterion validation is recorded`) and corrected the sentence of the pull request body, both before the reply. Posted the reply on the F1 thread at 09:36:06 UTC (GitHub `created_at`), with the disposition, the verification and the resolution reference. The audit record was kept out of that push so that the pushed head never shows a reply URL as `PENDING` (finding F6 of the audit of pull request 3089).
- 2026-12-01 09:36 UTC - Refreshed the thread data with GraphQL: the F1 thread is resolved, by `coderabbitai[bot]` (`viewerCanResolve` is `false` for the bot identity of this pull request), so I resolved none myself. No unresolved actionable thread remains.
- 2026-12-01 11:36 UTC - Review 6130324724 by `da2ce7` (an approval of the head of the audit-record commit, with three inline comments) arrived at 11:29 UTC. Each finding was checked against the tree and all three are valid. Fixed F2 and F3 in one signed commit each and pushed them before replying (push output at 11:35:36 UTC); replied on the F2 and F3 threads at 11:35:56 and 11:35:58 UTC (GitHub `created_at`). F4 (this record cited two branch commits by id) is fixed in this commit by naming the subjects in the two log entries of 09:30 and 09:36 UTC; those two entries were rewritten in place for that and this entry is the correction the process asks for. The F4 row, its reply and the thread resolution follow. The pull request head changed after the maintainer's `ACK` of the earlier head: the maintainer needs to `ACK` the new head.
- 2026-12-01 11:49 UTC - Posted the reply on the F4 thread at 11:40:23 UTC (GitHub `created_at`) after pushing the commit that fixes it (push output at 11:40:15 UTC). Review 6130468429 by `coderabbitai[bot]` (two inline comments, 11:38:41 UTC) checked the head of the second push and found two valid faults in my fix of F2: scenarios M4 and M6 were marked `DONE` for runs that did not perform them as written. Fixed both in one signed commit that splits each scenario into the case that ran and the case that did not (F5, F6), pushed at 11:45:01 UTC, and replied on both threads at 11:45:10 and 11:45:12 UTC. The sweep for the same fault found a third instance, the expected result of M1 ("the log holds the detail"), which the recorded log line of the `500` does not show: fixed in its own signed commit and pushed at 11:49:00 UTC.
- 2026-12-01 11:49 UTC - Ran the validator (1 row per finding F1 to F6, 0 failures) and resolved the five threads of F2 to F6 at 11:49:12 UTC (the bot is the author of this pull request, so `viewerCanResolve` is `true` on them; the thread of F1 had been resolved by `coderabbitai[bot]`). Two replies of `coderabbitai[bot]` on the F5 and F6 threads (comments 4753601966 and 4753593331, 11:47 UTC) confirm that the split rows fix the findings; they hold no further request and have no row.
- 2026-12-01 11:53 UTC - Review 6130531878 (one finding, F7, 11:42 UTC) was answered after the audit commit that fixes it was pushed (push output at 11:52:56 UTC); replied on its thread at 11:53:04 UTC (GitHub `created_at`), recorded F7, ran the validator (7 rows, 0 failures) and resolved the thread. Refreshed the thread data with GraphQL: no unresolved thread remains. The head of the pull request changed after the maintainer's `ACK`: the maintainer needs to `ACK` the new head.
- 2026-12-01 12:13 UTC - Review 6130984727 by `da2ce7` (an approval of the head of the F7 commit, with two inline Nits, 12:09 UTC) arrived. Both were checked against the tree and are valid. The first (F8) was fixed in a signed commit and pushed (push output at 12:13:03 UTC); replied on its thread at 12:13:14 UTC (GitHub `created_at`), recorded it, ran the validator (8 rows, 0 failures) and resolved the thread. The second concerns the entry of 11:49 UTC of this log, which is not rewritten: this entry corrects it. That entry says the two replies of `coderabbitai[bot]` on the threads of F5 and F6 hold no further request. The comment 4753601966 (11:47:37 UTC) holds none, but the comment 4753593331 (posted 11:46:51 UTC, on the thread of F6) asked to record that finding and its reply URL in this record and to run the validator; that request was met by the commit `docs(pr-reviews): [#3000] record findings F4 to F6 of the pull request 3102 review and the thread resolutions` and the validator passes.
- 2026-12-01 12:17 UTC - The second Nit of review 6130984727 (F9) was answered after the commit that fixes it was pushed (push output at 12:16:42 UTC); replied on its thread at 12:16:54 UTC (GitHub `created_at`), recorded F9, ran the validator (9 rows, 0 failures) and resolved the thread. Refreshed the thread data with GraphQL: no unresolved thread remains. The head of the pull request changed after the maintainer's `ACK` of the earlier head: the maintainer needs to `ACK` the new head.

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

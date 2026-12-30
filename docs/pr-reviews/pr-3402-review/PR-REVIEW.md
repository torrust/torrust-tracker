---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3402 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3402.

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
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

## Findings

F1 is the inline thread of review 6534528612 by `greptile-apps[bot]`; F2 and F3 are the two findings of the body of review 6534545809 by `coderabbitai[bot]`. All three reviews were made on the first commit of the pull request, `docs(issues): add copied specs for the Docker Security Overhaul (#1457, #1458, #1461)`. F4 and F5 are the two findings of the body of review 6535957796 by `coderabbitai[bot]`, made on the commit `docs(pr-reviews): add the review audit of PR 3402` (first version). F6 is the finding of the body of review 6536043435 by `coderabbitai[bot]`, made on the commit `docs(issues): leave the acceptance criteria to the reviewer and correct the log times`. F7 is the finding of review 6535994021 by `coderabbitai[bot]` (made on the first version of this record); F8 is the inline thread of review 6536043911 by `greptile-apps[bot]`, which raises the concern of F6 again; F9 is the inline thread of review 6536132870 by `greptile-apps[bot]`. The review 6534502231 of `claude[bot]` says automated review is disabled on forks and has no finding. The Greptile summary comment has no further finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3402-f1 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3402-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3402-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3402-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3402-f5 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3402-f6 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3402-f7 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3402-f8 | greptile-apps[bot] | Minor (inferred) | maintainability | RE_RAISE_OF:F6 | FIXED | RESOLVED |
| F9 | review-finding:pr-3402-f9 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The copy check misses changes

- PR number: 3402
- Source review ID: 6534528612
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#discussion_r5077241100
- Concern: V2 of `manual-verification-evidence.md` checked only that each issue line appears somewhere in the spec, so it cannot detect added lines, reordered steps or changed repetition; the reviewer asked for an in-order comparison of each copied body with its source, allowing only the documented formatting changes.
- Solution: Added a second pass to V2: for each issue, `diff -B` of the issue body against the copied body of the spec, with its output. #1457 and #1458 are identical; #1461 differs by exactly the three formatting lines that `linter markdown` required.
- Current-tree verification: Read V2 in `docs/issues/open/3399-3194-specs-docker-security-overhaul/manual-verification-evidence.md` and its recorded `diff` output.
- Resolution reference: docs(issues): compare the copied bodies in order and state the completion review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#discussion_r5077333468

### F2 - Manual verification checkpoint checked while M3 was TODO

- PR number: 3402
- Source review ID: 6534545809
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#pullrequestreview-6534545809
- Concern: At the reviewed head, the checkpoint "Manual verification executed and recorded" of the sub-issue spec was checked while M3 (the scan of the pull request body) was still `TODO`.
- Solution: M3 was recorded as `DONE` (V3 of the evidence file, with the scan of the opened pull request) in a commit pushed before the review was submitted, so the checkpoint is correct on the current tree. The reply of the PR conversation says the finding was already stale; the consolidated response gives the commit.
- Current-tree verification: Read the M3 row, the T3 row and the checkpoint in `docs/issues/open/3399-3194-specs-docker-security-overhaul/ISSUE.md`: M3 and T3 are `DONE`, and V3 of the evidence file is `DONE`.
- Resolution reference: docs(issues): record the pull request scan of batch 5
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#issuecomment-8162806087

### F3 - The completion review section only says "Pending"

- PR number: 3402
- Source review ID: 6534545809
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#pullrequestreview-6534545809
- Concern: The "Implementation Completion Review" section of the sub-issue spec said only "Pending until the pull request is merged", without saying what the review records or when an `implementation-retrospective.md` is created.
- Solution: Rewrote the section: it states what the review compares and that a retrospective is created only for a reusable lesson, a material design change or a meaningful deviation, with a progress-log entry as the alternative.
- Current-tree verification: Read the section in `docs/issues/open/3399-3194-specs-docker-security-overhaul/ISSUE.md`.
- Resolution reference: docs(issues): compare the copied bodies in order and state the completion review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#issuecomment-8162806087

### F4 - The author ticked the acceptance criteria

- PR number: 3402
- Source review ID: 6535957796
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#pullrequestreview-6535957796
- Concern: The acceptance criteria of the sub-issue spec were ticked by the author, while the issue template says a reviewer ticks a criterion once verified and the author leaves them unticked.
- Solution: Unticked AC1 to AC4 and the two automatic and manual verification criteria; the evidence stays in the Acceptance Verification table.
- Current-tree verification: Read `docs/templates/ISSUE.md` ("A reviewer ticks a criterion...") and the Acceptance Criteria section of `docs/issues/open/3399-3194-specs-docker-security-overhaul/ISSUE.md`: no criterion is ticked.
- Resolution reference: docs(issues): leave the acceptance criteria to the reviewer and correct the log times
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#issuecomment-8163190016

### F5 - `last-updated-utc` is older than a log entry

- PR number: 3402
- Source review ID: 6535957796
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#pullrequestreview-6535957796
- Concern: The log of the sub-issue spec has an entry later than its `last-updated-utc`.
- Solution: Set `last-updated-utc` from `date -u`. Checking the finding showed a wider mistake of mine: the times of the log entries (12:10, 12:30), of `last-updated-utc` in the four specs (12:00 to 12:20) and of the evidence file were written without reading a clock, and were earlier than the creation of #3399. Replaced them with the issue creation time (18:00), the pull request creation time (18:11), the commit time of the copied specs (18:07) and the evidence commit time (18:12).
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/issues/3399 --jq .created_at` printed 2026-12-28T18:00:38Z and the same for pulls/3402 printed 2026-12-28T18:11:21Z; `git log --format='%cI %s'` gave 18:07:12 for the first commit and 18:12:55 for the evidence commit; `grep` for `last-updated-utc` over the four spec folders shows the new values.
- Resolution reference: docs(issues): leave the acceptance criteria to the reviewer and correct the log times
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#issuecomment-8163190016

### F6 - The progress log was rewritten in place

- PR number: 3402
- Source review ID: 6536043435
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#pullrequestreview-6536043435
- Concern: The commit that fixed F4 and F5 replaced the times of the first two progress-log entries of the sub-issue spec, while the issue template says the log is append-only and an error is corrected in a new entry.
- Solution: Restored the two original entries as written, kept the entry of the review round, and appended an entry with the correct times from GitHub and `git log`. The same was done for the single entry of each of the specs of #1457, #1458 and #1461 (original entry restored, correction entry appended); the corrected `last-updated-utc` values stay.
- Current-tree verification: Read the Progress Log of the four specs: the entries stamped 12:00, 12:10 and 12:30 are present as written, each followed by a correction entry, and the times are in ascending order.
- Resolution reference: docs(issues): restore the original log entries and append the time correction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#issuecomment-8163404270

### F7 - The recorded comparison ignores blank lines

- PR number: 3402
- Source review ID: 6535994021
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#pullrequestreview-6535994021
- Concern: The ordered comparison of V2 used `diff -B`, which ignores added or removed blank lines, although removing a blank line between Markdown paragraphs can change the rendered text.
- Solution: Added a third pass to V2 of the evidence file: the plain `diff` of each issue body against the copied body, and the same diff after stripping the blank lines at the two ends of both texts (the spec puts one after `## Issue Body` and one before the next heading). #1457 and #1458 are then identical; #1461 differs by the three known formatting lines only.
- Current-tree verification: Read V2 of `docs/issues/open/3399-3194-specs-docker-security-overhaul/manual-verification-evidence.md` and its recorded output.
- Resolution reference: docs(issues): refresh last-updated-utc and compare the copied bodies without diff -B
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#issuecomment-8163628520

### F8 - Earlier log entries are overwritten

- PR number: 3402
- Source review ID: 6536043911
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#discussion_r5078484449
- Concern: The timestamp fix rewrote two existing progress-log entries, but the log is append-only; the same concern as F6, raised on the same head by another reviewer.
- Solution: Fixed together with F6: the original entries are restored and the correct times are in a new entry.
- Current-tree verification: Read the Progress Log of `docs/issues/open/3399-3194-specs-docker-security-overhaul/ISSUE.md`: the entries stamped 12:10 and 12:30 are present as written, followed by the correction entry.
- Resolution reference: docs(issues): restore the original log entries and append the time correction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#discussion_r5078614774

### F9 - Update times miss corrections

- PR number: 3402
- Source review ID: 6536132870
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3402#discussion_r5078557834
- Concern: After the correction entry of 20:27 UTC, `last-updated-utc` of the specs of #1457, #1458 and #1461 still said 18:07, the time of the copy; the field is taken from the clock at each edit.
- Solution: Set `last-updated-utc` of the three specs from `date -u` at the edit, and of the sub-issue spec and its evidence file for the same edit.
- Current-tree verification: `grep -n '^last-updated-utc' docs/issues/open/{1457,1458,1461,3399}-*/*.md` shows the new time in all four specs.
- Resolution reference: docs(issues): refresh last-updated-utc and compare the copied bodies without diff -B
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3402#discussion_r5078615032

## Processing Log

- 2026-12-28 18:24 UTC - Replied to F1 on its thread (resolved) and to F2 and F3 in a PR comment after pushing the commit `docs(issues): compare the copied bodies in order and state the completion review`. The audit record was not started then: it is started late, on the request of the coordinator of EPIC #3194, after those replies.
- 2026-12-28 20:08 UTC - Posted the consolidated response that names the review and finding IDs (the earlier comment on F2 and F3 did not), and added the sentence about this audit to the description of the pull request. The record is created now, before the push that carries it.
- 2026-12-28 20:23 UTC - Review 6535957796 of `coderabbitai[bot]` (F4 and F5) arrived after the push of the first version of this record (the poller reported it at 20:18 UTC); fixed in one commit and answered in one PR comment naming both findings. The sweep for the same mistake found the invented times described in F5.
- 2026-12-28 20:31 UTC - Review 6536043435 of `coderabbitai[bot]` (F6) arrived on the head that carried the fix of F4 and F5 (the poller reported it at 20:25 UTC). It found that my fix rewrote log entries in place, the mistake that this Processing Log's rules forbid for the record itself; fixed in one commit, answered in one PR comment, and the sweep covered the logs of all four specs. The first fix of the F5 times was itself the mistake: the correct way was a new entry.
- 2026-12-28 20:40 UTC - Reviews 6535994021 (`coderabbitai[bot]`, 20:20 UTC, on the first version of this record), 6536043911 (`greptile-apps[bot]`, 20:25 UTC) and 6536132870 (`greptile-apps[bot]`, 20:33 UTC) were processed together as F7 to F9 in round 3 of the fixes: one commit, replies on the two threads and a PR comment for F7. F7 had not been processed in the previous round because the poller reported the later review 6536043435 first; the next rounds list every review of the pull request against this record.
- 2026-12-28 20:45 UTC - No new review finding. The reply and resolution of the thread of F9 had been done before this entry. After the sweep asked by the author-side coordinator, appended to the log of each spec an entry saying that `last-updated-utc` is the time of the last edit, from the clock, and refreshed the field in the four specs and the evidence file; the earlier 20:27 UTC entries stay as written.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve an
  unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), still reply, keep the
  disposition established from the current tree, and record `Thread state=OPEN`; the reviewer or PR
  author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.

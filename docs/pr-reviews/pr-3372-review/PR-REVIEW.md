---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3372 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3372.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3372-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3372-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3372-f3 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3372-f4 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3372-f5 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3372-f6 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3372-f7 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3372-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3372-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3372-f10 | da2ce7 | Suggestion | maintainability | ORIGINAL | NO_ACTION | NON_RESOLVABLE |
| F11 | review-finding:pr-3372-f11 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3372-f12 | coderabbitai[bot] | Nit | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3372-f13 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3372-f14 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The EPIC still calls row 28 unapproved

- PR number: 3372
- Source review ID: 6510080780
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5056898070>
- Concern: Three statements of the EPIC say that rows 27 to 36 are unapproved or not reviewed, although the specification of #2972 records its approval and the instruction to start.
- Solution: The statements now name rows 27 and 29 to 36. The subissue preamble says that row 28 is approved, with the dates.
- Current-tree verification: Searched `EPIC.md` for every mention of rows 27 to 36 and read each one after the edit.
- Resolution reference: `docs(issues): [#2003] record that row 28 is approved`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5056931492>

### F2 - The evidence says that all six reports of F1 are the same

- PR number: 3372
- Source review ID: 6510080780
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6510080780>
- Concern: Section R8 says that all six F1 reports have `Text file busy`, but the list of failed rounds has it only among the dropped lookup errors for one of them (fourth loop, round 141).
- Solution: The list was right. R8 now says that five reports are the same and describes the sixth: only the lookup failed to start, and the poller was still running when the signal came. The outcome table and the analysis in the specification had the same mistake and are corrected.
- Current-tree verification: Read the kept logs of the six F1 failures, of the two F3 failures of these loops and of the 16 F2 failures. Five F1 reports have the same records, round 141 differs, all 16 F2 reports have the error, and one of the two F3 reports has it.
- Resolution reference: `docs(issues): [#2972] describe the sixth failure of F1 as it was`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8075421571>

### F3 - F36 and F37 of PR 3332 do not link their follow-up

- PR number: 3372
- Source review ID: 6510080780
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6510080780>
- Concern: The audit of PR 3332 has `N/A` as Follow-up PR URL for F36 and F37, although this pull request carries their fixes.
- Solution: Both entries name this pull request.
- Current-tree verification: Ran `validate-audit-record.py --pr-number 3332`: exit code 0.
- Resolution reference: `docs(pr-reviews): link the follow-up of PR 3332 and its replies`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8075421571>

### F4 - F36 and F37 of PR 3332 cite commits while they are follow-ups

- PR number: 3372
- Source review ID: 6510080780
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6510080780>
- Concern: A `FOLLOW_UP` row needs a durable reply URL as resolution reference, and both rows cite commit subjects.
- Solution: Both rows cite their reply URL. The commit subjects moved to the processing log, for the change to `FIXED` after the merge.
- Current-tree verification: Ran `validate-audit-record.py --pr-number 3332`: exit code 0.
- Resolution reference: `docs(pr-reviews): link the follow-up of PR 3332 and its replies`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8075421571>

### F5 - The kill of a stalled fake gh leaves its sleep running

- PR number: 3372
- Source review ID: 6514343427
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5060449225>
- Concern: The poller kills only the shell of the fake `gh`. The `sleep 30` that the shell started goes on after the test, in five scenarios and on every run, so "One exception" in R11 is not complete.
- Solution: The fake replaces itself with the `sleep` (`exec sleep 30`) in the three places that stall. R11 says what the review found and names the one scenario that keeps a `sleep` on purpose.
- Current-tree verification: Listed the processes after a run of the poller tests: five `sleep 30` before the change, none after it. The 41 tests pass, and 16 repeated rounds had no failure.
- Resolution reference: `test(dev-tools): [#2972] leave no sleep behind when a stalled fake gh is killed`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5071980805>

### F6 - The 140 lookup errors come from five rounds

- PR number: 3372
- Source review ID: 6514343427
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5060449226>
- Concern: The loop script empties the log of the patch before every round. It keeps the log of the last round and a copy for each failed round, but R12 reads as if the errors of all 6,490 rounds were looked at.
- Solution: R12 says that the kept errors come from the last round of each of the five loops, and what would not have been kept.
- Current-tree verification: Read `evidence/loop.sh` and counted the kept errors: 28 in each of the five logs, none of them `Text file busy`.
- Resolution reference: `docs(issues): [#2972] say which rounds the kept lookup errors come from`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5071981260>

### F7 - The equal pace of the poller does not show an equal load

- PR number: 3372
- Source review ID: 6514343427
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5060449228>
- Concern: Fixed waits set the pace of a poller round, and the binaries without them ran faster after the fix. So the numbers do not show the "same load" of AC3.
- Solution: R12 says that the load was probably lower, gives the rates, and says that the result rests on the removed cause.
- Current-tree verification: Recomputed the rates from the recorded rounds and seconds: 3.5 and 5.8 for `shipped-features-check`, 27.9 and 31.8 for `clippy-allow-reasons`, 0.31 in both runs for the poller.
- Resolution reference: `docs(issues): [#2972] say that the load after the fix was probably lower`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5071981744>

### F8 - The progress log of the EPIC says that row 28 has not started

- PR number: 3372
- Source review ID: 6514343427
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5060449234>
- Concern: The last log entry on row 28 says that the row stays `TODO`, and `last-updated-utc` is older than the change of the row.
- Solution: Added an entry for the approval and the start, with the new time in `last-updated-utc`. The branch was rebased, because `develop` had newer entries in the same place.
- Current-tree verification: Read the row, the preamble and the end of the log together after the rebase.
- Resolution reference: `docs(issues): [#2003] log the approval and the start of row 28`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5071982288>

### F9 - The state of F1, a missing log entry and two old dates

- PR number: 3372
- Source review ID: 6514343427
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6514343427>
- Concern: The specification still says that F1 is not reproduced, the correction of the sixth F1 failure has no log entry, and the dates of the specification and of the evidence are older than their last change.
- Solution: The paragraph says that F1 failed again on 2026-12-25. A new log entry corrects the one of 2026-12-25 14:15 UTC, and both dates are new.
- Current-tree verification: Read the paragraph, the new log entry and both dates after the edit.
- Resolution reference: `docs(issues): [#2972] bring the state of F1 and the progress log up to date`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8144749872>

### F10 - Put the rule about scripts in the write-unit-test skill

- PR number: 3372
- Source review ID: 6514343427
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6514343427>
- Concern: The rule that a test never writes a script and then starts it is only in comments of three test files, where the author of the next crate does not see it.
- Solution: Not done in this pull request: it changes a skill, which is outside the scope of the fix. The maintainer decides whether to add it.
- Current-tree verification: Searched `.claude/skills/write-unit-test/SKILL.md` for the rule: it is not there.
- Resolution reference: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8144749872>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8144749872>

### F11 - Repeat the loops of M1 and M3 on the final fixture

- PR number: 3372
- Source review ID: 6528077096
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5072056929>
- Concern: The fake `gh` changed after the loops of R12, so their 6,490 rounds do not cover the fixture under review.
- Solution: The four poller loops ran again on the final fixture, with the same script, patch and length. R13 records them, and the rows of M1 and M3 name both runs.
- Current-tree verification: Read the summaries of the four loops: 5,865 rounds, no failure. The temporary patch is removed from the source of the poller.
- Resolution reference: `docs(issues): [#2972] record the poller loops on the final fixture`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5073548146>

### F12 - Prevent the fallback to a host gh

- PR number: 3372
- Source review ID: 6528077096
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6528077096>
- Concern: The check of the mode does not cover a checkout on a file system that does not allow execution. There the fake cannot start, and the tests can run the real `gh` with the login of the developer.
- Solution: The tests start the poller with a `PATH` that has only the directory of the fake `gh`, or no `gh` at all for the tests of `--gh-command`. The fake sets its own `PATH`. The check of the mode is removed.
- Current-tree verification: With the executable bit of the fake removed, 27 of the 41 tests failed with `Permission denied (os error 13)` and no report had a login. With the bit back, the 41 tests pass.
- Resolution reference: `test(dev-tools): [#2972] keep the real gh out of the PATH of the poller tests`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8149260421>

### F13 - Name both lookup-error logs that the loop keeps

- PR number: 3372
- Source review ID: 6528077096
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6528077096>
- Concern: The concern of F6 in this record says that the loop script keeps the log only for a failed round, but it also keeps the log of the last round.
- Solution: The concern of F6 names both: the log of the last round and a copy for each failed round.
- Current-tree verification: Compared the sentence with `evidence/loop.sh`.
- Resolution reference: `docs(pr-reviews): name both lookup-error logs that the loop keeps`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8149260421>

### F14 - Mark F4 as pending

- PR number: 3372
- Source review ID: 6528077096
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6528077096>
- Concern: The evidence says that F4 "is fixed" in the second pull request, which does not exist yet.
- Solution: The evidence says that F4 is not fixed yet and that its fix is planned for the second pull request.
- Current-tree verification: Compared the sentence with the tasks T13 to T16 of the specification, which are `TODO`.
- Resolution reference: `docs(issues): [#2972] say that F4 is not fixed yet`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8149260421>

## Processing Log

- 2026-12-25 20:12 UTC - After pushing the three fix commits, replied to the inline finding of review 6510080780 of `coderabbitai[bot]` (F1) and resolved its thread.
- 2026-12-25 20:12 UTC - Replied to the three findings in the body of the same review (F2 to F4) in one comment. This record was created after the replies.
- 2026-12-28 08:48 UTC - After rebasing the branch on `develop` and pushing the fixes of review 6514343427 of `da2ce7`, replied to its four inline findings (F5 to F8) and resolved their threads.
- 2026-12-28 08:48 UTC - Replied to the two points in the body of that review (F9, F10) in one comment.
- 2026-12-28 11:49 UTC - After pushing the fixes of review 6528077096 of `coderabbitai[bot]`, replied to its inline finding (F11) and resolved its thread.
- 2026-12-28 11:49 UTC - Replied to the three findings in the body of that review (F12 to F14) in one comment.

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

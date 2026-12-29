---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3379 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3379.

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

F1 to F10 come from da2ce7's review 6514330034 (`APPROVED`, round 1, head `docs(issues): [#3374] record the pull request number in the spec`). F1 to F6 are its inline threads, in their order. F7 to F10 are the four nits of the review body, in its order; they have no thread and are answered in one PR conversation comment. The review gives no finding IDs.

F11 and F12 come from Greptile's review 6529353637 (`COMMENTED`, round 2, head `docs(pr-reviews): [#3374] record round 1 in the review audit of PR #3379`). Both are inline threads. Greptile marks both `P2`, which is recorded as `Minor (inferred)`.

F13 to F15 come from CodeRabbit's review 6529437090 (`COMMENTED`, round 3, head `docs(pr-reviews): [#3374] record the replies of round 1 in the review audit of PR #3379`). F13 and F14 share one inline comment, so they share one thread and one reply. F15 is in the review body only and has no thread.

F16 comes from the body of CodeRabbit's review 6530204421 (`COMMENTED`, round 4, head `docs(issues): [#3374] record that the maintainer accepted the rule for legacy copies`). It has no thread.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3379-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3379-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3379-f3 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3379-f4 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3379-f5 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3379-f6 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3379-f7 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3379-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3379-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3379-f10 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3379-f11 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3379-f12 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3379-f13 | coderabbitai[bot] | Minor | testing | RE_RAISE_OF:F11 | NO_ACTION | SUPERSEDED |
| F14 | review-finding:pr-3379-f14 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3379-f15 | coderabbitai[bot] | Minor | documentation | RE_RAISE_OF:F12 | NO_ACTION | NON_RESOLVABLE |
| F16 | review-finding:pr-3379-f16 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - Name the issue in the Coordination section of the #3312 specification

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5060439718
- Concern: The `related-artifacts` entry of the #3312 specification points to the open specification, but its Coordination section still calls it a draft with no issue and names a folder that no longer exists.
- Solution: The item of that list starts with the issue number, like the others, and no longer says that there is no issue.
- Current-tree verification: The item about #3374 in the Coordination section of `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3374] name the issue in the coordination section of the 3312 spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073058057

### F2 - Do not record the rule for legacy copies as accepted

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5060439720
- Concern: The table of answers says that the rule for legacy copies is accepted with D7. That rule is not part of option (a) of D7, and no log says that the maintainer accepted it, so a reader cannot tell his decision from the author's inference.
- Solution: The author inferred it: the maintainer accepted option (a) of each decision, and the rule was not asked as a question of its own. The table now says that T1 confirms it with him, the T1 row lists it, and the progress log records the correction.
- Current-tree verification: The D7 row of the table of answers, the T1 row and the last-but-one line of the Progress Log in `docs/issues/open/3374-2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`.
- Resolution reference: docs(issues): [#3374] leave the rule for legacy copies to be confirmed in t1
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073058324

### F3 - Record that the parent and the type of the issue are pending on GitHub

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5060439724
- Concern: The EPIC lists #3374 as a subissue and its specification says it is a task, but on GitHub the issue has no parent and no type, and no record says that this is pending.
- Solution: Both need a maintainer account: GitHub dropped the type because the account that created the issue has no push access. The maintainer was told on 2026-12-25 with the two commands. The EPIC's progress log now says that both are pending.
- Current-tree verification: The entry of 2026-12-28 about row 39 in the Progress Log of `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`; `gh-bot api repos/torrust/torrust-tracker/issues/3374` showed no type and no parent on 2026-12-28.
- Resolution reference: docs(issues): [#3374] record that the parent and the type of the issue are pending on github
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073058587

### F4 - Add a scenario that can fail for the CI step

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5060439726
- Concern: AC5 requires that a failure of the check fails the `Docs Lint` job, but M1 to M3 only run the pre-commit gate on a branch that is not pushed, so nothing runs the workflow step or its comparison with the merge base.
- Solution: A new scenario M4 opens a draft pull request with the M1 change and expects the job to fail, then pushes the M2 change and expects it to pass.
- Current-tree verification: The M4 row of Manual Verification Scenarios and the sentence after the table in the same file.
- Resolution reference: docs(issues): [#3374] add a manual scenario that can fail for the ci step
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073058894

### F5 - Give the legacy marker a place in T4 and AC7

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5060439727
- Concern: Whoever writes a legacy copy follows "Legacy Issues" in `create-issue`, which T4 does not plan to edit, and AC7 asks only for the not-applicable marker to be documented.
- Solution: T4 now edits "Legacy Issues" in `create-issue`, and AC7 names both markers. Both depend on T1 confirming the rule for legacy copies (F2).
- Current-tree verification: The T4 row of the Implementation Plan and AC7 in the same file.
- Resolution reference: docs(issues): [#3374] give the legacy marker a place in t4 and ac7
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073059117

### F6 - Point to the exception from the two other places that state the limit

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5060439730
- Concern: Row 10 of the EPIC's Subissues table and the child EPIC #2264 still say that pre-commit is the validator's single integration tier, so someone who implements T3 from either text would conclude that the CI step is not allowed.
- Solution: Both places now point to the exception approved for #3374. The child EPIC gets a progress-log line for it.
- Current-tree verification: Row 10 of the Subissues table in the EPIC of #2003; the section Relationship to EPIC #2003 in `docs/issues/open/2264-2003-refactor-semantic-link-conventions/EPIC.md`.
- Resolution reference: docs(issues): [#3374] point to the 3374 exception from the two other places that state the validator's limit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073059340

### F7 - Do not call the CI step the one exception while two modes already run in CI

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#pullrequestreview-6514330034
- Concern: The EPIC calls the CI step of #3374 the one approved exception, but `docs-lint.yaml` already runs two modes of the validator, as the specification says.
- Solution: The Scope item now says that two modes already run in the job and that the item was not updated for them; the exception approved under it is the step of #3374.
- Current-tree verification: The Scope item about the child EPIC's frontmatter validator in the EPIC of #2003.
- Resolution reference: docs(issues): [#3374] say that two validator modes already run in docs lint next to the approved exception
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#issuecomment-8147887696

### F8 - Drop the condition on D5

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#pullrequestreview-6514330034
- Concern: AC4 and M3 still say "if D5 is answered (a)", although D5 is answered.
- Solution: Both now refer to D5 (a) without the condition.
- Current-tree verification: AC4 and the M3 row in the specification of #3374.
- Resolution reference: docs(issues): [#3374] drop the condition on d5 now that it is answered
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#issuecomment-8147887696

### F9 - Do not call the spec-only pull request optional

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#pullrequestreview-6514330034
- Concern: D3 and a workflow checkpoint call the spec-only pull request optional, but `create-issue` makes it the default.
- Solution: The checkpoint uses the wording of the current issue template, and D3 names the case in which the checkpoint stays open.
- Current-tree verification: The first paragraph of D3 and the spec-only checkpoint under Workflow Checkpoints in the specification of #3374.
- Resolution reference: docs(issues): [#3374] stop calling the spec-only pull request optional
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#issuecomment-8147887696

### F10 - Update the timestamp when the pull request number is added

- PR number: 3379
- Source review ID: 6514330034
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#pullrequestreview-6514330034
- Concern: `last-updated-utc` was not updated when the pull request number was added.
- Solution: The field is current again, and the progress log says that it was missed on 2026-12-25.
- Current-tree verification: The frontmatter and the last line of the Progress Log in the specification of #3374.
- Resolution reference: docs(issues): [#3374] log the changes of the first review round and bring the timestamp up to date
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#issuecomment-8147887696

### F11 - Say how the failing commit of M4 is made

- PR number: 3379
- Source review ID: 6529353637
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073075793
- Concern: M1 leaves the refused change staged, and the repository requires the pre-commit gate to pass before every commit, so the branch that M4 pushes would hold only the baseline and CI would never see the unsettled archive.
- Solution: M4 now says that the maintainer approves beforehand how this one commit is made, for example with the hook skipped on the scratch branch only, that the evidence records it, and that the settled state is pushed as a second commit.
- Current-tree verification: The M4 row of Manual Verification Scenarios in `docs/issues/open/3374-2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`.
- Resolution reference: docs(issues): [#3374] say how the failing commit of m4 is made although the gate refuses it
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073151959

### F12 - Move the new log entry out of the older entry it split

- PR number: 3379
- Source review ID: 6529353637
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073075800
- Concern: The log entry added to the child EPIC #2264 in round 1 was inserted after the first line of the entry of 2026-10-09, which spans five lines, so the older entry was cut and its remaining lines read as part of the new one.
- Solution: The new entry now stands after the complete older entry, which reads as before, and a correction entry says what happened.
- Current-tree verification: `git diff FETCH_HEAD -- docs/issues/open/2264-2003-refactor-semantic-link-conventions/EPIC.md` shows only added lines in the Progress Log.
- Resolution reference: docs(issues): [#3374] move the new log entry of the 2264 epic out of the older entry it split
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073152314

### F13 - Commit both test states of M4 before the push

- PR number: 3379
- Source review ID: 6529437090
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073142096
- Concern: M1 and M2 stage their changes without committing them, and the pre-commit hook prevents a normal commit of the M1 state, so neither push would send the intended state to CI.
- Solution: The same change as F11, which Greptile raised on the previous head: M4 already says that both states are committed, how the refused commit is made, and that the settled state is a second commit. The review read the head before that fix. No further change.
- Current-tree verification: The M4 row of Manual Verification Scenarios in the specification of #3374 names both commits.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073216220
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073216220

### F14 - Open the pull request of M4 against a base that holds the open copy

- PR number: 3379
- Source review ID: 6529437090
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073142096
- Concern: The open copy exists only on the scratch branch, so a pull request against `develop` shows the closed copy as an added file and not as a rename. M4 could pass although the CI step misses archives renamed from open specifications.
- Solution: The pull request of M4 now targets a disposable base branch in the fork that holds the M1 baseline, and both branches are deleted afterwards.
- Current-tree verification: The M4 row of Manual Verification Scenarios in the specification of #3374.
- Resolution reference: docs(issues): [#3374] open the pull request of m4 against a base branch that holds the open copy
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#discussion_r5073216220

### F15 - Move the new log entry after the previous one

- PR number: 3379
- Source review ID: 6529437090
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#pullrequestreview-6529437090
- Concern: The new log entry of the child EPIC #2264 splits the entry of 2026-10-09.
- Solution: The same change as F12, already made in round 2. The review read the head before that fix. No further change.
- Current-tree verification: The Progress Log of `docs/issues/open/2264-2003-refactor-semantic-link-conventions/EPIC.md`: the entry of 2026-10-09 is complete and the new entries follow it.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3379#issuecomment-8148297600
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#issuecomment-8148297600

### F16 - Tell the author of a legacy copy to mark the table rows too

- PR number: 3379
- Source review ID: 6530204421
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3379#pullrequestreview-6530204421
- Concern: T4 tells the author of a legacy copy to mark the open boxes, but D7 also requires the marker in the Evidence cell of each row of the `Acceptance Verification` table, so a copy written from the planned `create-issue` text would not pass the check.
- Solution: T4 now includes the rows in the planned text of "Legacy Issues", and AC7 names boxes and rows.
- Current-tree verification: The T4 row of the Implementation Plan and AC7 in `docs/issues/open/3374-2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`.
- Resolution reference: docs(issues): [#3374] tell the author of a legacy copy to mark the verification-table rows too
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3379#issuecomment-8150139101

## Processing Log

- 2026-12-28 10:50 UTC - Started audit.
- 2026-12-28 10:50 UTC - Round 1. Reviews on this pull request: da2ce7's review 6514330034 (`APPROVED`, submitted 2026-12-26 12:18 UTC), with six inline findings and four nits in its body, recorded as F1 to F10. Greptile's summary comment has no finding, and CodeRabbit did not review (review limit). claude[bot] submitted review 6510145744; that account is not a listed reviewer, so its review was not read. Each finding is fixed in its own commit, not yet pushed, so the rows of F1 to F6 say `OPEN` and the reply URLs say `N/A`. `ACK` comments for the reviewed head exist from da2ce7 (2026-12-26) and josecelano (2026-12-28, twice); the push makes them stale. The maintainer asked for these fixes on 2026-12-28, in a working session with the AI assistant that wrote this pull request, not in a GitHub comment.
- 2026-12-28 10:54 UTC - Round 1 pushed shortly before 10:54 UTC, when GitHub started the checks of the new head (head `docs(pr-reviews): [#3374] record round 1 in the review audit of PR #3379`). Replied on the six threads of F1 to F6 at 10:54 UTC and resolved them, and answered F7 to F10 in one PR conversation comment; the rows of F1 to F6 now say `RESOLVED` and every finding carries its reply URL. The description was updated at 10:54 UTC, after the replies, for the changes of this round. A first attempt just before the replies failed, because the local copy of its text was gone, and changed nothing on GitHub.
- 2026-12-28 11:00 UTC - Round 2. Greptile submitted review 6529353637 (`COMMENTED`) at 10:56 UTC on the first head of round 1, with two inline findings, recorded as F11 and F12. Both are fixed in their own commits, not yet pushed, so the rows say `OPEN` and the reply URLs say `N/A`. The reply-URL commit of round 1 was pushed at 10:58 UTC, before this review was read. No `ACK` names either head of round 1.
- 2026-12-28 11:04 UTC - Round 2 pushed (head `docs(pr-reviews): [#3374] record round 2 in the review audit of PR #3379`). Replied on the threads of F11 and F12 at 11:03 UTC and resolved them; the rows now say `RESOLVED` and carry the reply URLs.
- 2026-12-28 11:06 UTC - Round 3. CodeRabbit submitted review 6529437090 (`COMMENTED`) on the second head of round 1, with one inline comment that holds two findings and one finding in its body, recorded as F13 to F15. F13 and F15 ask again for the changes of F11 and F12, which round 2 made after the head this review read. F14 is fixed in its own commit, not yet pushed. The rows of F13 and F14 say `OPEN`; the reply URLs say `N/A` and the resolution references of F13 and F15 say `PENDING_REPLY` until the replies exist. The reply commit of round 2 is not pushed yet and goes with this push. No `ACK` names a head of round 1 or 2.
- 2026-12-28 11:11 UTC - Round 3 pushed (head `docs(pr-reviews): [#3374] record round 3 in the review audit of PR #3379`), together with the reply commit of round 2. Replied at 11:10 UTC on the thread of F13 and F14 and resolved it, and answered F15 in a PR conversation comment. F13 is `SUPERSEDED`, F14 `RESOLVED`, F15 `NON_RESOLVABLE`; each carries its reply URL, and the resolution references of F13 and F15 are those replies.
- 2026-12-28 12:18 UTC - Round 4. After round 3 one more commit was pushed at 12:10 UTC (the time GitHub created its workflow run), outside the review rounds: `docs(issues): [#3374] record that the maintainer accepted the rule for legacy copies`, which records a decision he gave on 2026-12-28 in a working session. CodeRabbit submitted review 6530204421 (`COMMENTED`) on that head at 12:14 UTC, with one finding in its body, recorded as F16. It is fixed in its own commit, not yet pushed; the reply URL says `N/A`. No `ACK` names that head.
- 2026-12-28 12:24 UTC - Round 4 pushed (head `docs(pr-reviews): [#3374] correct a push time in the round 4 entry before it is pushed`). Answered F16 in a PR conversation comment at 12:24 UTC; the row carries its reply URL. The commit named as head changed the time of the earlier push in the round 4 entry from 12:09 to 12:10 UTC before that entry was pushed.
- 2026-12-28 18:39 UTC - No review round. Two things happened after round 4. A commit outside the rounds was pushed at 17:53 UTC: `docs(issues): [#3374] say in t4 that the implementing session starts the task review`, a rule the maintainer approved on 2026-12-28 in a working session; no review came on it. Then PR #3372 was merged into `develop` at 18:19 UTC and conflicted with this branch in the EPIC #2003 file (the `last-updated-utc` field and the end of the progress log). The branch was rebased onto `develop`, as `open-pull-request` requires on a conflict: the later timestamp was kept, and the two log entries were ordered by date, so the entry of 2026-12-25 20:10 UTC of this branch now sits before the entry of 2026-12-28 08:29 UTC that came from `develop`. No other file changed in the rebase. No `ACK` named the head before the rebase.
- 2026-12-29 09:53 UTC - No review round. The branch was rebased onto `develop` a second time, at the maintainer's request, because merges made after the first rebase conflicted with it in two files. In the EPIC #2003 file the conflict was again the end of the progress log: the entries are ordered by date. In the specification of #3312 it was the frontmatter: `branch` and `related-pr` keep the values of `develop`, which PR #3373 set, and `last-updated-utc` keeps the later time. No other file changed in the rebase. No review came and no `ACK` named the head between the two rebases.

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

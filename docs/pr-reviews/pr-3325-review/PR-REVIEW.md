---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3325 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3325.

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
| F1 | review-finding:pr-3325-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3325-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3325-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3325-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3325-f5 | da2ce7 | Suggestion (inferred) | security | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |
| F6 | review-finding:pr-3325-f6 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - Describe T4 as planned, not implemented

- PR number: 3325
- Source review ID: 6464318354
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3325#pullrequestreview-6464318354
- Concern: The draft said a test pins the decoder behaviour, while the task table marks that test (T4) as TODO.
- Solution: Both places the reviewer named now use the future tense. The dated log entries are unchanged.
- Current-tree verification: `grep -n 'T4' docs/issues/drafts/bounded-http-response-read/ISSUE.md` shows "T4 will add a test" and "T4 will pin it", and the T4 task row still reads TODO.
- Resolution reference: docs(issues): describe the decoder test as planned in the bounded response read draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3325#issuecomment-7959465007

### F2 - The pull request description no longer matched the diff

- PR number: 3325
- Source review ID: 6464825844
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3325#discussion_r5020996479
- Concern: The description named one file and said the dated verification text was kept, after an audit file was added and one sentence was replaced.
- Solution: Edited the description to name both files and to say the sentence was replaced.
- Current-tree verification: The description, read back after the edit, names both files.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3325#discussion_r5021010128
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3325#discussion_r5021010128

### F3 - Record the nesting limit that 0.2.5 adds

- PR number: 3325
- Source review ID: 6464825844
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3325#discussion_r5020996466
- Concern: The draft compared 0.2.4 and 0.2.5 without saying that 0.2.5 limits nesting depth.
- Solution: Added the limit to the recursion-depth item under Out of Scope.
- Current-tree verification: `grep -n 'MAX_DEPTH' docs/issues/drafts/bounded-http-response-read/ISSUE.md` shows the new sentence.
- Resolution reference: docs(issues): note the decoder nesting limit in the bounded response read draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3325#discussion_r5021269304

### F4 - The later wording change was not logged

- PR number: 3325
- Source review ID: 6464825844
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3325#discussion_r5020996492
- Concern: The timestamp and progress log did not cover the edit that described the decoder test as planned.
- Solution: Updated the timestamp and added one progress-log entry.
- Current-tree verification: The last progress-log entry names PR 3325 and this audit.
- Resolution reference: docs(issues): note the decoder nesting limit in the bounded response read draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3325#discussion_r5021269747

### F5 - Make the nesting limit independent of the lockfile

- PR number: 3325
- Source review ID: 6464825844
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3325#pullrequestreview-6464825844
- Concern: Raised in a follow-on comment to that review, https://github.com/torrust/torrust-tracker/pull/3325#issuecomment-7960283032. The manifests allow `serde_bencode` 0.2.4, which has no nesting limit; the comment also suggested a mention in the 4.0.0 release notes.
- Solution: On 2026-12-22, in the agent session, the maintainer approved raising the minimum version; PR 3328 does that. The release-notes suggestion is not taken up in this pull request.
- Current-tree verification: On the PR 3328 branch, the four manifests that declare `serde_bencode` require `0.2.5`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3325#issuecomment-7961092513
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3328
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3325#issuecomment-7961092513

### F6 - Record the three later review findings

- PR number: 3325
- Source review ID: 6465214901
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3325#pullrequestreview-6465214901
- Concern: At the head reviewed, the audit had no rows for the three findings of review 6464825844.
- Solution: Already covered by the next audit commit, which was made before this review was processed.
- Current-tree verification: `grep -c '^| F[234] ' docs/pr-reviews/pr-3325-review/PR-REVIEW.md` prints 3.
- Resolution reference: docs(pr-reviews): record the second review round of PR 3325
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3325#issuecomment-7961256376

## Processing Log

- 2026-12-22 16:48 UTC - Started audit. Late start: the reply (https://github.com/torrust/torrust-tracker/pull/3325#issuecomment-7959465007) was posted at 2026-12-22 16:48 UTC, before this record was created.
- 2026-12-22 16:48 UTC - Recorded F1: fixed by the commit pushed before the reply.
- 2026-12-22 17:36 UTC - Recorded F2 to F5 from da2ce7's review 6464825844 and comment 7960283032, after the fixes were pushed and the replies posted.
- 2026-12-22 17:41 UTC - Recorded F6 from review 6465214901, after the reply was posted.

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

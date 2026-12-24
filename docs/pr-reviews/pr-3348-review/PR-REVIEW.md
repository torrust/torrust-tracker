---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3348 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3348.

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

F1 comes from the inline thread of review 6484978369 by `greptile-apps[bot]`, whose body is empty. F2 comes from the inline thread of review 6485414423 by `da2ce7`, an approval at the head it reviewed, and F3 to F6 from its body. Review 6484952507 by `claude[bot]` only says that automated review is disabled for a pull request from a fork, and the comment of `coderabbitai[bot]` only says that its review limit was reached; neither has a finding. F7 comes from the body of review 6485587415 by `coderabbitai[bot]`, which names two locations in this record, the entries of F4 and F6, and has no resolvable thread of its own. F8 comes from the body of review 6485704988 by `coderabbitai[bot]`, which names one location in this record, this paragraph, and has no resolvable thread either.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3348-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3348-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3348-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3348-f4 | da2ce7 | Nit | other | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3348-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3348-f6 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3348-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3348-f8 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The record stops before the four points that T3 names

- PR number: 3348
- Source review ID: 6484978369
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3348#discussion_r5037000249
- Concern: T3 points to F35 to F38 of the review record of #3324, but at the reviewed commit the record ended at F34. The reviewer marked it P2.
- Solution: The next commit of the branch, pushed a minute before the thread was opened, adds the four rows and detail entries with the source review and the `FOLLOW_UP` disposition.
- Current-tree verification: Read the findings table and the detail entries F35 to F38 of `docs/pr-reviews/pr-3324-review/PR-REVIEW.md`.
- Resolution reference: docs(pr-reviews): record the four late findings of PR 3324
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3348#discussion_r5037452693

### F2 - Two of the four points concern T2, but only T3 names them

- PR number: 3348
- Source review ID: 6485414423
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3348#discussion_r5037375115
- Concern: F37 is about the T2 row and F35 about step 3, which T2 writes. T2 comes before T3, so whoever takes it reads a row that names neither point.
- Solution: The T2 row names both references and asks to read them before starting. The correction of its dependency sentence stays with the document work.
- Current-tree verification: Read the T2 row of the SI-2 specification.
- Resolution reference: docs(issues): name two late review points of PR 3324 in T2 of SI-2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3348#discussion_r5037453052

### F3 - The choice of T3 is the author's

- PR number: 3348
- Source review ID: 6485414423
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3348#pullrequestreview-6485414423
- Concern: The four entries leave the points to T3 "as the maintainer chose". The quoted question and answer name the SI-2 document work, not a task.
- Solution: The entries say that the maintainer chose the SI-2 document work and that the author placed the points in T3.
- Current-tree verification: Read the Solution fields of F35 to F38 in `docs/pr-reviews/pr-3324-review/PR-REVIEW.md`.
- Resolution reference: docs(pr-reviews): correct two fields of the late findings of PR 3324
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3348#issuecomment-8005555134

### F4 - A thread without a reply and no review record

- PR number: 3348
- Source review ID: 6485414423
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3348#pullrequestreview-6485414423
- Concern: The thread of `greptile-apps[bot]` was resolved without a reply, and this pull request had no review record.
- Solution: Replied on the thread, which its reviewer had resolved, and created this record.
- Current-tree verification: Read this record and the reply on the thread of F1.
- Resolution reference: docs(pr-reviews): audit the first review round of PR 3348; https://github.com/torrust/torrust-tracker/pull/3348#issuecomment-8005555134
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3348#issuecomment-8005555134

### F5 - The description has no line on validation and says "Refs"

- PR number: 3348
- Source review ID: 6485414423
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3348#pullrequestreview-6485414423
- Concern: The `open-pull-request` skill asks for the validation performed and uses "Related to" for a pull request that does not resolve its issue.
- Solution: Edited the description: it has a line on validation and says "Related to #3321 and #3323".
- Current-tree verification: Read the description of the pull request on GitHub after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3348#issuecomment-8005555134
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3348#issuecomment-8005555134

### F6 - The entries name a follow-up that settles none of them

- PR number: 3348
- Source review ID: 6485414423
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3348#pullrequestreview-6485414423
- Concern: F35 to F38 named this pull request as their follow-up, but it settles none of them, and T3 did not say that their rows then get a final disposition.
- Solution: The follow-up field of the four entries is `N/A`, and T3 says that the pull request which settles a point gives its row the final disposition.
- Current-tree verification: Read the detail entries F35 to F38 of `docs/pr-reviews/pr-3324-review/PR-REVIEW.md` and the T3 row of the SI-2 specification.
- Resolution reference: docs(pr-reviews): correct two fields of the late findings of PR 3324; docs(issues): say who closes the late review rows of PR 3324
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3348#issuecomment-8005555134

### F7 - F4 and F6 do not cite every commit that fixed them

- PR number: 3348
- Source review ID: 6485587415
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3348#pullrequestreview-6485587415
- Concern: F4 cited only the conversation reply, although creating this record is a repository change. F6 cited the commit on T3 and left out the one that removed the four follow-up URLs.
- Solution: F4 cites the commit that created this record together with the reply, and F6 cites both commits.
- Current-tree verification: Read the Resolution reference fields of F4 and F6 in this record.
- Resolution reference: docs(pr-reviews): cite every fixing commit in the audit of PR 3348
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3348#issuecomment-8005829047

### F8 - The summary names one location of F7 where the review named two

- PR number: 3348
- Source review ID: 6485704988
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3348#pullrequestreview-6485704988
- Concern: Review 6485587415 names one line of this record and says that its finding also applies to a second. The paragraph above the table said that it names one location.
- Solution: The paragraph says that the review names two locations, the entries of F4 and F6.
- Current-tree verification: Read the paragraph above the findings table in this record.
- Resolution reference: docs(pr-reviews): name both locations of F7 in the audit of PR 3348
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3348#issuecomment-8006139607

## Processing Log

- 2026-12-23 18:37 UTC - The commit that fixes F1 was made, before its thread was opened at 18:38 UTC.
- 2026-12-23 19:13 UTC - Fixed F2, F3 and F6 in three signed commits.
- 2026-12-23 19:16 UTC - Pushed the fixes. The push makes the `ACK` comment of da2ce7 on the previous head stale.
- 2026-12-23 19:16 UTC - Edited the description for F5, replied to F1 and F2 on their threads, and resolved the thread of F2. The thread of F1 was already resolved by its reviewer.
- 2026-12-23 19:16 UTC - Replied to F3 to F6 in the pull request conversation and created this record for F4.
- 2026-12-23 19:25 UTC - Replied to F7 in the pull request conversation and fixed it in this record. F4 could not cite its own commit before that commit existed.
- 2026-12-23 19:35 UTC - Replied to F8 in the pull request conversation and fixed it in this record.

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

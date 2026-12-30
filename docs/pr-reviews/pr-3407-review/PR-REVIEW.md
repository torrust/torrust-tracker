---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3407 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3407.

<!-- Copied verbatim into each audit record after placeholder replacement. -->

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

<!-- Copied verbatim into each audit record. -->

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
| F1 | review-finding:pr-3407-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3407-f2 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The EPIC's delivery strategy still says order 6 makes the suite fail

- PR number: 3407
- Source review ID: 6535220737
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3407#pullrequestreview-6535220737
- Concern: The Delivery Strategy section of the EPIC #2392 specification still said that orders 6 and 7 make the suite fail on a shared machine and gate AC2, while the subissue table of the same file marks order 6 done. The finding is in the review body, on a line outside the diff.
- Solution: The sentence now says in the past tense that orders 6 and 7 made the suite fail and gated AC2, and that both are done. The same wording in the AC2 evidence is now past tense too.
- Current-tree verification: `grep -n "make the suite fail" docs/issues/open/2392-test-isolation/EPIC.md` prints nothing.
- Resolution reference: docs(issues): [#2906] say that orders 6 and 7 are done in the EPIC delivery strategy
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3407#issuecomment-8161536327

### F2 - The record gives a review's author as the reason for skipping it

- PR number: 3407
- Source review ID: 6535341826
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3407#discussion_r5077901852
- Concern: The first Processing Log entry gives the account of review 6535185918 as the reason it has no row, while the repository's `process-pr-review` workflow processes reviews of every author.
- Solution: Read the content of that review and appended a correction: it holds no actionable request, and that is why it has no row.
- Current-tree verification: `grep -n "holds no actionable request" docs/pr-reviews/pr-3407-review/PR-REVIEW.md` finds the correction in the Processing Log.
- Resolution reference: docs(pr-reviews): [#2906] say why the claude[bot] review of PR 3407 has no row
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3407#discussion_r5077937582

## Processing Log

- 2026-12-28 19:19 UTC - Started audit, after the fix commit was pushed (committer time 2026-12-28T19:16:29Z) and the response to review 6535220737 was posted (2026-12-28T19:19:11Z). Review 6535185918 is by `claude[bot]`, an account whose reviews this author does not process; it has no row. The summary comment of greptile-apps[bot] has no finding.
- 2026-12-28 19:25 UTC - Correction to the entry that started this audit, which gave the author of review 6535185918 as the reason it has no row. Its content is the reason: it is a notice that automated review is disabled for pull requests from forks and tells a maintainer how to request one. It holds no actionable request.
- 2026-12-28 19:28 UTC - F2: the correction commit (committer time 2026-12-28T19:25:53Z) was pushed, then the reply was posted on its thread (GitHub `created_at` 19:28:46Z).

<!-- Copied verbatim into each audit record. -->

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

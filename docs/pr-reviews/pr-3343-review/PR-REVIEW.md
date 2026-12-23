---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3343 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3343.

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
| F1 | review-finding:pr-3343-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

F1 comes from Greptile's review 6476366347 of the first head, `docs(issues): [#3312] record the evidence of group A and start the EPIC row`. Its summary comment repeats it. CodeRabbit reviewed up to `docs(issues): [#3312] record the pull request of group A` and reported no actionable comments.

## Finding Details

### F1 - Link the follow-up pull request in the audit of PR 3313

- PR number: 3343
- Source review ID: 6476366347
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030262665
- Concern: The `Follow-up PR URL` fields of F29 to F32 said `N/A`, although this pull request carries the fixes.
- Solution: The four fields hold the URL of this pull request. The number did not exist when the reviewed head was pushed, so the next commit added it. `FOLLOW_UP` stays, as the comment asks.
- Current-tree verification: `git show HEAD:docs/pr-reviews/pr-3313-review/PR-REVIEW.md` has this pull request's URL in the `Follow-up PR URL` field of F29, F30, F31 and F32, and the four rows still say `FOLLOW_UP`.
- Resolution reference: docs(issues): [#3312] record the pull request of group A
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3343#discussion_r5030340435

## Processing Log

- 2026-12-23 09:20 UTC - Started audit with F1. The fix was already pushed, in the commit that records the number of this pull request.
- 2026-12-23 09:20 UTC - Replied to F1. The thread was already resolved: GitHub names `greptile-apps[bot]` as the account that resolved it.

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

---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3434 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3434.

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
| F1 | review-finding:pr-3434-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3434-f2 | coderabbitai[bot] | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The acceptance verification table of the archived spec still says TODO

- PR number: 3434
- Source review ID: 6546406788
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3434#pullrequestreview-6546406788
- Concern: The criteria are ticked, but the acceptance verification table marks AC1 to AC7 as `TODO` without evidence.
- Solution: Filled the table with `DONE` and the evidence of each criterion, and logged it in the spec.
- Current-tree verification: Read the table of the archived spec. Before the edit, a search of the page for the finding files listed the eleven numbers, and `grep -n operator-guide docs/index.md docs/security/README.md` found a link in both. The pre-commit gate passed on the change.
- Resolution reference: docs(issues): [#3353] fill the acceptance verification table of the archived spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3434#issuecomment-8192686636

### F2 - The reference of F1 had no audit record at the reviewed revision

- PR number: 3434
- Source review ID: 6548171066
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3434#discussion_r5088484076
- Concern: The spec cites `review-finding:pr-3434-f1`, and the audit record that the reference resolves to was absent at the reviewed revision.
- Solution: The record was pushed after that revision, as the workflow orders it: fix, reply, then the record, which cites the reply.
- Current-tree verification: `grep -n pr-3434-f1` on this record finds the row of F1.
- Resolution reference: docs(pr-reviews): [#3353] record the review finding of pull request #3434
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3434#discussion_r5088515058

## Processing Log

- 2026-12-29 16:44 UTC - Started audit, after the fix was pushed and the reply posted: the finding is in a review body and was found late, when the poller ended.
- 2026-12-29 16:49 UTC - Replied to the thread of F2 and resolved it.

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

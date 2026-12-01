# PR #3111 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3111.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3111-f1 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The author ticked the reviewer checkpoint and the acceptance criteria

- PR number: 3111
- Source review ID: 6133463068
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3111#discussion_r4755772792
- Concern: The archive commit ticks "Reviewer validated acceptance criteria and updated checkboxes" and the ten acceptance-criteria boxes, resting on the approval and the maintainer ACK of pull request 3104. Those name a commit and record no criterion-level validation; `commit-changes` (Checks Before The Commit, item 1) says the author of the work never ticks a criterion, and the spec itself says the boxes are left for the reviewer.
- Solution: Took the second option of the finding: the reviewer checkpoint and the ten criteria are unticked again, and a progress-log entry says why. The sentence under the Acceptance Verification table ("left for the reviewer to tick") is true again without a change.
- Current-tree verification: `grep -c '^- \[ \]' docs/issues/closed/3055-key-expiry-beyond-domain-maximum/ISSUE.md` prints 11 (the checkpoint and the ten criteria); the "Committer verified" and "Issue closed" checkpoints, which are the author's own, stay ticked.
- Resolution reference: docs(issues): [#3055] uncheck the reviewer checkpoint and the acceptance criteria in the archived spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3111#discussion_r4755898587

## Processing Log

- 2026-12-01 14:40 UTC - Started audit for da2ce7 review 6133463068 (APPROVED, submitted 2026-12-01T14:37:43Z at the head commit `chore(issues): archive closed issue #3055 spec to docs/issues/closed`). Its body lists one finding with an inline thread (F1); the items it lists as "checked, no finding" need no action. Other entries on the pull request need no reply or fix: the `claude[bot]` review 6133047520 (automated review is disabled for fork pull requests) and the `coderabbitai[bot]` comment 7313967606 (review in progress, no finding yet).
- 2026-12-01 14:40 UTC - F1 fixed in one commit. No reply is posted and the thread is not resolved yet: the reply follows the push, and a later commit records its URL and the thread state.
- 2026-12-01 14:46 UTC - The fix and audit commits were pushed (`git ls-remote` equal to the local head). The reply to F1 was posted after the push (GitHub `created_at` 2026-12-01T14:46:40Z) and its thread was then resolved (`isResolved: true` from the mutation).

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

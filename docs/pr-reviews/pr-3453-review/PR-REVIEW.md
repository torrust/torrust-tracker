---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3453 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3453.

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
| F1 | review-finding:pr-3453-f1 | coderabbitai[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3453-f2 | coderabbitai[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3453-f3 | coderabbitai[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The related artifacts name a file that the issue deletes

- PR number: 3453
- Source review ID: 6564296745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5101322253
- Concern: task T3 deletes `packages/configuration/src/v3_0_0/udp_tracker_server.rs`, but the frontmatter of the spec lists it under `semantic-links.related-artifacts`, so the staged frontmatter check would fail on the next commit of the spec after the deletion.
- Solution: valid. The entry is removed now, so no later commit of the spec depends on the file; `udp_tracker.rs`, where the option moves, stays in the list. The reviewer also asked to add the removal to the T3 row: that is not needed, because nothing is left to remove at T3.
- Current-tree verification: in lines 1 to 30 of `docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md`, `grep -c "udp_tracker_server.rs$"` prints `0`.
- Resolution reference: docs(issues): [#3450] drop the file that the issue deletes from the related artifacts
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5101401504

### F2 - Task T8 leaves the control row of the EPIC with the removed setting

- PR number: 3453
- Source review ID: 6564296745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5101322265
- Concern: T8 updates only the A10 sub-issue row of EPIC #2411, but the `Configuration` cell of its control row "UDP connection-ID validation" names `udp_tracker_server.connection_id_validation`, which points to a removed section after the move.
- Solution: valid. The "In Scope" list, task T8 and AC9 now also cover that control row.
- Current-tree verification: `grep -c "UDP connection-ID validation" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `4`: the scope item, T8, AC9 and the progress-log entry of the round. `grep -c "udp_tracker_server.connection_id_validation" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints `1`, the cell that T8 updates.
- Resolution reference: docs(issues): [#3450] update the control row of EPIC 2411 in the EPIC task
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#discussion_r5101401804

### F3 - The two-listener test checks the error counter but not the missing reply

- PR number: 3453
- Source review ID: 6564296745
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3453#pullrequestreview-6564296745
- Concern: the test plan said that, if `strict` means "no reply", the test waits for the error counter of the `strict` listener. The counter shows that an error was recorded, not that no reply was sent, so a regression that restores the reply could pass.
- Solution: valid. The test plan now says that the test first waits for the error counter and then asserts that the socket receives no datagram within a bounded interval. The finding is in the review body and has no thread, so the reply is a comment on the pull request.
- Current-tree verification: `grep -c "datagram within a bounded interval" docs/issues/open/3450-per-listener-connection-id-validation/ISSUE.md` prints `1`; in `packages/udp-server/src/handlers/error.rs`, `handle_error` calls `trigger_udp_error_event` before it returns the `ErrorResponse`.
- Resolution reference: docs(issues): [#3450] assert that the strict listener sends no reply in the two-listener test
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3453#issuecomment-8230117108

## Processing Log

- 2026-12-30 18:10 UTC - Started audit. Review 6564296745 by `coderabbitai[bot]` holds two inline findings, F1 and F2, and one in its body, F3. The summary comment 8229835722 of `greptile-apps[bot]` says that it found no actionable issue, and the CodeRabbit comment 8229792956 is a summary with no request, so neither has a row. Review 6564258577 by `claude[bot]` was not processed; the maintainer was told of it. The three fixes were pushed, F1 and F2 were answered on their threads and F3 in a comment on the pull request, before this entry was written. The thread of F1 was already resolved when it was read after the reply; the thread of F2 was resolved by the author. A refresh of the threads shows none unresolved.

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

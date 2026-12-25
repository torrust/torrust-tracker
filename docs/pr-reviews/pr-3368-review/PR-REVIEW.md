---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3368 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3368.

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
| F1 | review-finding:pr-3368-f1 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3368-f2 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - An interrupted V1 run leaves the lock helper and its marker behind

- PR number: 3368
- Source review ID: 6508074414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5055288486
- Concern: The exit trap of `v1-sqlite.sh` stops the tracker but not the process that locks SQLite. After an interrupted run a stale `unlock.held` makes the next run skip the wait for the lock.
- Solution: Valid. The trap also stops the helper and removes both marker files, the script removes old markers when it starts, and it stops with an error when the lock is not taken within about 5 seconds.
- Current-tree verification: Ran `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/evidence/v1-sqlite.sh` with an `unlock.held` file already in the run directory: it printed "lock held" and the removal of case B ended with `408`, as before. A run stopped after 4 seconds, during case B, left no marker file, and `pgrep` found no process of that run. The path that stops the script when the lock is not taken was not run.
- Resolution reference: docs(issues): [#3364] clean up the SQLite lock helper of the reproduction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5055323489

### F2 - V2 does not check that the row lock is held

- PR number: 3368
- Source review ID: 6508074414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5055288490
- Concern: `v2-database-servers.sh` waits 1.5 seconds and then sends the removal. On a busy machine the removal can arrive before the lock, succeed, and make an unchanged tracker look fixed.
- Solution: Valid. The script asks for the same row with `FOR UPDATE NOWAIT` from another session and goes on only after a lock error. It stops when it gets none, or when the lock session fails. The evidence holds the output of the new runs.
- Current-tree verification: Ran `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/evidence/v2-database-servers.sh` for both databases: each printed "lock held" before the removal, which ended with `408`; the row was gone afterwards and the key still worked. The path that stops the script was not run.
- Resolution reference: docs(issues): [#3364] confirm the row lock before the removal in the reproduction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5055323608

## Processing Log

- 2026-12-25 13:32 UTC - Started audit. Review 6508074414 by `greptile-apps[bot]` holds two inline findings, F1 and F2; its summary (comment 8067519444) repeats them. The CodeRabbit comment 8067475832 says that its review limit is reached, and review 6508054045 of `claude[bot]` is an automatic notice, so neither has a row.
- 2026-12-25 13:38 UTC - The fixes are pushed. Replied on the threads of F1 and F2 and resolved both.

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

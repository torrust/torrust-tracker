---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3221 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3221.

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

Review 6298818747 (`claude[bot]`) only says that automated review is disabled for fork pull requests: it holds no request, so it has no row. Review 6298889215 (`coderabbitai[bot]`) holds one inline finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3221-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Require the original reproduction in the final recheck

- PR number: 3221
- Source review ID: 6298889215
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4887894342
- Concern: The plan ran only the M2 rejection check as the final recheck and said not to rerun the V2 test, while the bug-fix process asks for a like-for-like recheck of the original reproduction (or a reason it is infeasible).
- Solution: The Bug-Fix Process of the spec and the `Final recheck` section of the evidence file now also require the original V2 test to be run once after the fix, in the same temporary way. Its assertion of the bug is expected to fail, and that failure with the printed `Err` values is recorded as the proof. The M2 check stays.
- Current-tree verification: Read the last bullet of `Bug-Fix Process` in `docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md` and the `Final recheck` section of `manual-verification-evidence.md` in the same folder.
- Resolution reference: docs(issues): [#3219] require the original reproduction in the final recheck
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3221#discussion_r4887978859

## Processing Log

- 2026-12-11 12:53 UTC - Started audit (review 6298889215 arrived at 12:48 UTC). F1 fixed in a local commit, not yet pushed or replied to.
- 2026-12-11 12:56 UTC - Pushed the fix (head `ba2aac7cf`) and replied on the F1 thread. The thread was already resolved by `coderabbitai[bot]` when read (the bot account cannot resolve: `viewerCanResolve` is `false`).
- 2026-12-11 13:46 UTC - Correction (F2): the commit `docs(pr-reviews): [#3219] record the reply and resolution of PR 3221 round 1` rewrote the 12:53 entry in place, dropping `, not yet pushed or replied to`; the entry is restored above. The 12:56 entry names the pushed head by a branch commit id; the commit it means is `docs(pr-reviews): [#3219] start the review audit of PR 3221`. That entry is left as written, because the log is append-only.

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

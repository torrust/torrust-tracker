---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3423 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3423.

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
| F1 | review-finding:pr-3423-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The recorded AC1 check ran with the ignore file uncommitted

- PR number: 3423
- Source review ID: 6544509533
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3423#pullrequestreview-6544509533
- Concern: AC1 asks that `git status --short` shows no file in the probe folder. The result recorded in `agent-review-reports.md` still listed the new, uncommitted `.gitignore` of that folder, so it did not satisfy AC1. The reviewer asks to repeat the check with the fix committed and to record that result.
- Solution: Valid. The check was repeated with the `.gitignore` committed and recorded as V3 in `manual-verification-evidence.md`. The report file is append-only, so its earlier entry stays and a correction entry follows it. The AC1 and M1 rows and the progress log of `ISSUE.md` name the new run. The V2 record has the same output and stays as it is, because it describes that run correctly; V3 follows it.
- Current-tree verification: At a clean working tree on the commit "docs(issues): [#3419] record the fix pull request number", deleted the probe's `Cargo.lock` and ran `cargo machete --with-metadata` (exit 0): the lock file was written again, `git status --short` printed nothing, and `git check-ignore -v` named line 2 of the probe folder's `.gitignore`. The run used the pull request's worktree, not a new clone.
- Resolution reference: docs(issues): [#3419] record the AC1 check with the ignore file committed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3423#issuecomment-8185395161

## Processing Log

- 2026-12-29 12:23 UTC - Started audit. Review 6544509533 by `coderabbitai[bot]` (submitted 2026-12-29 12:04:19 UTC) has one finding, F1, in its review body. It has no inline comment, and a GraphQL fetch returned 0 review threads, so F1 is `NON_RESOLVABLE`. Comment 8184799200 of `coderabbitai[bot]` (review limit and walkthrough) and comment 8184845554 of `greptile-apps[bot]` (summary, "appears safe to merge") hold no other finding. The fix is committed locally; nothing is replied yet.
- 2026-12-29 12:25 UTC - The fix is pushed (`git ls-remote` showed the local head on the fork before the reply; the head is the commit "docs(issues): [#3419] record the AC1 check with the ignore file committed"). Replied to F1 in the pull request conversation (comment 8185395161, created 12:25:22 UTC), then added the sentence about this record to the pull request description. A new GraphQL fetch after the reply returned 0 review threads, so there is none to resolve.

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

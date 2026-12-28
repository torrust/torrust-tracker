---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->
<!-- cspell:ignore rqfq pxmg -->

# PR #3367 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3367.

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
| F1 | review-finding:pr-3367-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3367-f2 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | NO_ACTION | SUPERSEDED |

## Finding Details

### F1 - The disclosure note gives the advisory the wrong date

- PR number: 3367
- Source review ID: 6508051599
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055277669
- Concern: The disclosure note at the top of the #3366 spec said pull request #3294 and the advisory both disclosed the fix on 2026-12-15, while the progress log records that the advisory was published on 2026-12-25. Greptile marked it P2; the severity is inferred from that badge.
- Solution: The note now says the fix was disclosed on 2026-12-15 through pull request #3294 and that advisory GHSA-rqfq-cwr6-pxmg was published on 2026-12-25. The same mistake was searched for in the security report, the spec's References and progress log, and the pull request body: the report's `date-disclosed: 2026-12-15` is the public pull request's date and stays; no other text dates the advisory to 2026-12-15.
- Current-tree verification: `grep -n "published on 2026-12-25" docs/issues/closed/3366-udp-receive-loop-windows-recv-error/ISSUE.md` finds the disclosure note.
- Resolution reference: docs(issues): give the advisory its own publication date in the #3366 spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055305186

### F2 - The audit recorded F1 as resolved before its thread was resolved

- PR number: 3367
- Source review ID: 6508126477
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055312711
- Concern: At the commit `docs(pr-reviews): start the review audit of PR #3367` the audit recorded F1 with `Thread state=RESOLVED` while its GitHub thread was still unresolved; Greptile asked to record `OPEN` until the thread is resolved. Greptile marked it P2; the severity is inferred from that badge.
- Solution: No change. The concern was right for that commit: the record was pushed at 13:33 UTC and the F1 thread was resolved at 13:34 UTC, so for a minute the record stated an event before it happened. On the current tree the F1 thread is resolved, so `RESOLVED` matches the live state. For this finding the reply and the resolution were done before the record was written, so the record states them only after they happened.
- Current-tree verification: GraphQL `reviewThreads` for PR 3367 returns `isResolved: true` for thread `PRRT_kwDOGp2yqc7I6TCA` (comments 5055277669 and 5055305186), resolved by `josecelano-bot`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055324697
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3367#discussion_r5055324697

## Processing Log

- 2026-12-25 13:28 UTC - Started audit. Greptile review 6508051599 has one inline finding (F1); its review body repeats it and adds no other request. CodeRabbit posted only its rate-limit notice. Review 6508033758 by `claude[bot]`, an account outside the watched reviewers, is not processed.
- 2026-12-25 13:34 UTC - Pushed the F1 fix and this record (head `5d1e8b3e4`, 13:33 UTC), replied on the F1 thread and resolved it.
- 2026-12-25 13:38 UTC - Greptile review 6508126477 on `5d1e8b3e4` raised F2. Replied on its thread and resolved it before updating this record.
- 2026-12-28 08:33 UTC - Correction to the entries above, after da2ce7 review 6514337333. The id `5d1e8b3e4` in the entries of 13:34 and 13:38 is the commit `docs(pr-reviews): start the review audit of PR #3367`. The first entry gives the wrong reason for not processing review 6508033758 by `claude[bot]`: every reviewer is processed, and that review holds only an automated notice with no finding.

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

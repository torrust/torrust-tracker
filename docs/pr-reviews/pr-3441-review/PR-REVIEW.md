---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-<PR_NUMBER>-review/PR-REVIEW.md. -->

# PR #3441 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3441>.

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
| F1 | review-finding:pr-3441-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3441-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Archive progress log misstated what changed during the #3433 review

- PR number: 3441
- Source review ID: 6561108045
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3441#discussion_r5098719725>
- Concern: The new archive progress-log entry in `ISSUE.md` said the code, ADR, and tests were stable from the first push, but the PR #3433 review audit records an ADR correction for F1/F2. A reader would have to consult that audit to learn what actually changed during review.
- Solution: Reworded the entry to state accurately that the production code and tests were stable from the first push, F1/F2 corrected the ADR's Windows coverage claim, and F3-F5 concerned only the PR-review audit record. The entry is part of this unmerged archive PR, so correcting it is a review fix, not a rewrite of a recorded history entry.
- Current-tree verification: `rg -n "F1/F2 corrected the ADR" docs/issues/closed/3413-udp-receive-loop-windows-icmp-receive-errors/ISSUE.md` matches the corrected entry; `./contrib/dev-tools/git/hooks/pre-commit.sh` passed.
- Resolution reference: docs: correct the #3413 archive's review account and log the ADR link change
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3441#discussion_r5098777476>

### F2 - ADR related-artifact link change not logged in Amendments

- PR number: 3441
- Source review ID: 6561110388
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3441#discussion_r5098721292>
- Concern: The per-datagram receive-error ADR's `related-artifacts` link was repointed from `docs/issues/open/` to `docs/issues/closed/` without a corresponding dated entry in the ADR's Amendments section, which records each link change.
- Solution: Added a dated Amendments entry (2026-12-30, issue #3413) recording the related-artifact link change to `docs/issues/closed/` because the spec was archived when the issue closed; the decision is unchanged. This mirrors the existing 2026-12-28 #3366 precedent entry.
- Current-tree verification: `rg -n "2026-12-30, \[issue #3413\]" packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md` matches the new entry; `./contrib/dev-tools/git/hooks/pre-commit.sh` passed.
- Resolution reference: docs: correct the #3413 archive's review account and log the ADR link change
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3441#discussion_r5098777767>

## Processing Log

- 2026-12-30 13:50 UTC - Started audit. The first review round on PR #3441 brought one Greptile inline finding (F1) and one CodeRabbit inline finding (F2), both on the archive change itself. Fixes were pushed in commit `docs: correct the #3413 archive's review account and log the ADR link change`, both threads were replied to and resolved, and this record was created from the template.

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

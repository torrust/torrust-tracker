---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3383 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3383.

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
| F1 | review-finding:pr-3383-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The completion review section does not state its requirements

- PR number: 3383
- Source review ID: 6529981732
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3383#pullrequestreview-6529981732
- Concern: The "Implementation Completion Review" section of the spec only records a pending retrospective decision, while the `create-issue` skill requires an evidence-based completion review. The reviewer asks the section to require that the acceptance criteria are checked against observed behavior before closure, and an issue-local retrospective for reusable lessons, material design changes or meaningful plan deviations, or else a progress-log entry that says why none was needed.
- Solution: Valid. The draft had cut the template's section down to one line. The section now requires the re-review of every acceptance criterion against the behavior observed on the image built after the fix, with the evidence in the Acceptance Verification table, the comparison of the result with the spec, and the retrospective rule (create `implementation-retrospective.md` from the template for a reusable lesson, a material design change or a meaningful deviation; otherwise a progress-log entry that says why none was needed).
- Current-tree verification: Read the "Implementation Completion Review" section of `docs/issues/open/3125-2758-entry-script-shell-trace-on-stderr/ISSUE.md` after the change and compared it with the same section of `docs/templates/ISSUE.md`. `linter markdown` and `linter cspell` passed.
- Resolution reference: docs(issues): [#3125] define the completion review requirements of the spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3383#issuecomment-8149487398

## Processing Log

- 2026-12-28 11:59 UTC - Started audit. Review 6529981732 by `coderabbitai[bot]` holds one finding, F1, in its body, so it has no thread; the pull request has no inline comment. The Greptile summary (comment 8149301311) has no finding, the CodeRabbit summary (comment 8149180024) has no request, and review 6529913842 of `claude[bot]` is an automatic notice with no request in it, so none of them has a row. The fix was pushed before the audit started (commit time 11:55:51 UTC). Answered F1 in a conversation comment (8149487398, created 11:59:12 UTC).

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

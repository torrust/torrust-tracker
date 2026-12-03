---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3165-review/PR-REVIEW.md. -->

# PR #3165 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3165.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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

One row for each independent concern, from CodeRabbit inline comments (review 6171627972).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3165-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | OPEN |
| F2 | review-finding:pr-3165-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | OPEN |
| F3 | review-finding:pr-3165-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | OPEN |

## Finding Details

### F1 - Specify how to handle existing index markers

- PR number: 3165
- Source review ID: 6171627972
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786097296
- Concern: The spec said index rows carry no "amended" marker but not whether the five existing markers are removed or kept, so T3 had no verifiable outcome.
- Solution: Decision 5 and the Out of Scope list now state that the five existing markers stay as history, no new marker is added, and the implementation neither removes nor adds markers.
- Current-tree verification: Counted `amended` in `docs/adrs/index.md`: 5 rows. Read decision 5 and Out of Scope in the spec: both state the outcome.
- Resolution reference: docs(issues): [ADR maintenance] address CodeRabbit findings on index markers, task table and completion review
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786184192

### F2 - Add task dependencies and focused verification

- PR number: 3165
- Source review ID: 6171627972
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786097311
- Concern: T1 and T3 both included the index row, and no task stated its dependencies or how its own output is verified.
- Solution: The Implementation Plan now has `Depends on` and `Verified by` columns for T1 to T4, and the ADR's index row belongs to T3 only.
- Current-tree verification: Read the Implementation Plan and Commit Points tables in the spec: T1 names the ADR only; the index row appears only in T3.
- Resolution reference: docs(issues): [ADR maintenance] address CodeRabbit findings on index markers, task table and completion review
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786184839

### F3 - Define the completion-review decision

- PR number: 3165
- Source review ID: 6171627972
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786097331
- Concern: The Implementation Completion Review section only said `Not yet assessed`, with no conditions for a retrospective.
- Solution: The section now requires an evidence-based comparison recorded in the progress log, names when `implementation-retrospective.md` is created, and requires a progress-log entry saying why otherwise.
- Current-tree verification: Read the Implementation Completion Review section in the spec: the three conditions are present.
- Resolution reference: docs(issues): [ADR maintenance] address CodeRabbit findings on index markers, task table and completion review
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3165#discussion_r4786185495

## Processing Log

- 2026-12-03 14:25 UTC - Started audit before the first reply. Review 6171592997 by `claude[bot]` is not from a listed reviewer account and was not processed; the maintainer was told.
- 2026-12-03 14:25 UTC - CodeRabbit comment 7381290062 is a review-in-progress notice and carries no finding.
- 2026-12-03 14:29 UTC - Fixes (commit f10cf43f7's parent) and this audit were pushed; replied to F1 to F3 and recorded the reply URLs. Threads are resolved after the validator runs.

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

---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3437 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3437.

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
| F1 | review-finding:pr-3437-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3437-f2 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The delivery strategy still says that issue 15 goes next

- PR number: 3437
- Source review ID: 6560027153
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3437#discussion_r5097879337
- Concern: The Delivery Strategy of the EPIC #2758 spec says that issue 15 goes next, while the new progress log entry marks issue 15 as done and names issue 10 as the next one.
- Solution: Valid. The sentence now says that issue 15 went first and is done, and that issue 10 (#2769) goes next.
- Current-tree verification: `grep -n 'goes next' docs/issues/open/2758-cli-output-contract-tools-migration/EPIC.md` prints one line, and it names issue 10 (#2769).
- Resolution reference: docs(issues): [#2758] name issue 10 as the next one in the delivery strategy
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3437#discussion_r5097922769

### F2 - The new frontmatter of the retrospective has no archive fields

- PR number: 3437
- Source review ID: 6560031022
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3437#discussion_r5097882383
- Concern: The frontmatter added to `implementation-retrospective.md` has no `spec-path` and no `last-updated-utc`, which the `cleanup-completed-issues` skill requires when a supplementary document had no frontmatter before.
- Solution: Valid. Both fields were added; `spec-path` is the path of the retrospective, as the reviewer suggested.
- Current-tree verification: `head -n 4 docs/issues/closed/3125-2758-entry-script-shell-trace-on-stderr/implementation-retrospective.md` prints both fields.
- Resolution reference: docs(issues): [#3125] add the archive fields to the retrospective frontmatter
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3437#discussion_r5097922999

## Processing Log

- 2026-12-30 12:18 UTC - Started audit. Reviews 6560027153 (`coderabbitai[bot]`) and 6560031022 (`greptile-apps[bot]`) hold one inline finding each, F1 and F2. The CodeRabbit body and both summary comments repeat them and add no request. The `claude[bot]` review is an automatic notice with no request, so it has no row.
- 2026-12-30 12:21 UTC - Replied on both threads (12:21:00 and 12:21:02 UTC) after the fixes were pushed.
- 2026-12-30 12:21 UTC - Both threads show as resolved in GraphQL.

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

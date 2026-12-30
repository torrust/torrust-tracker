---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3435 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3435>.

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
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3435-f1 | greptile-apps[bot] | Minor (inferred) | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3435-f2 | coderabbitai[bot] | Minor | link-integrity | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F3 | review-finding:pr-3435-f3 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Archived audit links break

- PR number: 3435
- Source review ID: 6557554021
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3435#discussion_r5095973551
- Concern: After the move to `closed/`, the links to the parent EPIC and findings 01 and 04 no longer resolve.
- Solution: The eight links now start with `../../open/3286-`.
- Current-tree verification: Every relative link of the moved specification and of its evidence file was resolved against the file system; none is broken.
- Resolution reference: docs(issues): [#3356] repair the links and dates of the archived specification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3435#discussion_r5096016089

### F2 - Repair the relative links after moving the specification

- PR number: 3435
- Source review ID: 6557564969
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3435#discussion_r5095982752
- Concern: The same eight broken links as F1.
- Solution: Fixed with F1.
- Current-tree verification: Every relative link of the moved specification and of its evidence file was resolved against the file system; none is broken.
- Resolution reference: docs(issues): [#3356] repair the links and dates of the archived specification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3435#discussion_r5096016310

### F3 - Update the evidence document timestamp

- PR number: 3435
- Source review ID: 6557564969
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3435#discussion_r5095982760
- Concern: The archive edit changed the frontmatter of the evidence file but not `last-updated-utc`.
- Solution: Set `last-updated-utc` to the time of the edit and left the verification date unchanged.
- Current-tree verification: `grep last-updated-utc` in the evidence file shows 2026-12-30.
- Resolution reference: docs(issues): [#3356] repair the links and dates of the archived specification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3435#discussion_r5096016556

## Processing Log

- 2026-12-30 08:46 UTC - Started audit after the fix was pushed and the three threads were answered and resolved; the record was not created before the first reply. The review of `claude[bot]` (6557529874) is a notice that it does not review forks, with no finding.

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

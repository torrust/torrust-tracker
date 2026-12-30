---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3426 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3426.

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

F1 is the inline thread of review 6545426053 by `coderabbitai[bot]`, made on the commit `docs(issues): [#3399] close out the spec of sub-issue 3399`. The review 6545396231 of `claude[bot]` says automated review is disabled on forks and has no finding. The Greptile summary comment has no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3426-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FOLLOW_UP | RESOLVED |

## Finding Details

### F1 - The parent EPIC still shows the batch as unfinished

- PR number: 3426
- Source review ID: 6545426053
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3426#discussion_r5086246052>
- Concern: The spec of #3399 says `done`, but row 5 of the Subissues table of EPIC #3194 still says `IN_PROGRESS` with the unassigned placeholder. The follow-up of the coordinator must record #3399, its closed spec path and `DONE`.
- Solution: Correct, and not changed in this pull request: the scope of #3399 excludes the EPIC spec, whose table its coordinator updates in a separate pull request. That pull request was not open when this record was written. It needs #3399, the path `docs/issues/closed/3399-3194-specs-docker-security-overhaul/ISSUE.md` and `DONE`.
- Current-tree verification: Row 5 in `docs/issues/open/3194-sync-missing-issue-specs/EPIC.md` has `#[To be assigned]`, a `{number}` path and `IN_PROGRESS`; `git diff --quiet HEAD torrust/develop` on that folder reported no difference.
- Resolution reference: <https://github.com/torrust/torrust-tracker/pull/3426#discussion_r5086252338>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3426#discussion_r5086252338>

## Processing Log

- 2026-12-29 13:20 UTC - Started audit, after the reply to F1 (posted at 13:19:59 UTC) and the resolution of its thread; the record should have been created before the reply.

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

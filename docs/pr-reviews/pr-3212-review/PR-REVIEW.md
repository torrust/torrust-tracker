# PR #3212 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3212.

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

Row F1 comes from the CodeRabbit review 6268501321 of the head `c9f56a16c`.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3212-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Row 1 says DONE while the #3201 spec is not closed out

- PR number: 3212
- Source review ID: 6268501321
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3212#discussion_r4863047067
- Concern: The EPIC table marks #3201 `DONE`, but its spec still says `status: planned` and leaves the acceptance review and the reviewer validation unchecked.
- Solution: Row 1 is now `IN_PROGRESS` with a note that the close-out of the sub-issue spec is pending, and the progress log says the same. The close-out (acceptance review recorded, spec moved to `docs/issues/closed/`) is a separate pull request of the batch 1 session; the row becomes `DONE` when it merges.
- Current-tree verification: Read row 1 of the Subissues table and the progress log at the head; read `status` and the checkboxes of `docs/issues/open/3201-3194-specs-closed-legacy-issues/ISSUE.md` on `develop`.
- Resolution reference: docs(issues): keep batch 1 in progress until its spec is closed out
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3212#discussion_r4863118735

## Processing Log

- 2026-12-09 20:23 UTC - Round 1 started: CodeRabbit review 6268501321 (2026-12-09 20:21 UTC) on `c9f56a16c` raised F1.
- 2026-12-09 20:27 UTC - Round 1: fix pushed (`docs(issues): keep batch 1 in progress until its spec is closed out`, `docs(pr-reviews): record review round 1 of PR 3212`), reply posted on the thread, `validate-audit-record.py --pr-number 3212 --base torrust/develop` (run with the bot token) printed status ok, 1 row, 0 failures.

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

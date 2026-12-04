---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3176 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3176.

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

F1 is the only inline finding of review 6185062349 by `coderabbitai[bot]` (round 1). The review
body lists the same finding and holds no other actionable assertion, so it gets no row of its own.
Not recorded as findings, because they hold no actionable assertion: the CodeRabbit walkthrough
comment 7404635437. Not processed, because `claude[bot]` is not one of the reviewer accounts this
pull request processes: review 6185040140 (automated review disabled for forks).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3176-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The sibling table of the scrape cap spec still calls the promoted `ip` row a draft

- PR number: 3176
- Source review ID: 6185062349
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3176#discussion_r4796765681
- Concern: In `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md`, the `ip` row now points at `docs/issues/open/3175-align-ip-adr-with-rejecting-code/ISSUE.md`, but the column header says "Draft spec" and the prose around the table says every sibling has no GitHub issue number and an open spec PR.
- Solution: Kept the dated snapshot and the scope minimal, as the session lead decided: the column header is now "Spec", the `ip` row's "Spec PR" cell reads "#3142 (merged); issue #3175", and a dated update note after the table says that the `ip` spec was merged with #3142 and promoted to the open issue #3175, while the other rows are as checked on 2026-12-03. The other claims of the section (the 2026-12-03 status of #3144, #3146 and #3148) are not rewritten; they belong to that spec's own wider refresh. `last-updated-utc` was bumped to the time of the change.
- Current-tree verification: Read the table, the update note and the frontmatter of `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md`; `git log --oneline` shows the merge commit of #3142; `linter all` exited 0.
- Resolution reference: docs(issues): note that the ip sibling of the scrape cap spec is now issue 3175
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3176#discussion_r4796816313

## Processing Log

- 2026-12-04 07:28 UTC - Started audit for round 1: `coderabbitai[bot]` review 6185062349 (COMMENTED, 07:26:13 UTC, on the head "docs(issues): move the announce ip spec to open/ as issue 3175") with one inline Minor finding (F1), verified against the current tree and fixed in one commit, as the session lead decided. Review 6185040140 by `claude[bot]` was not processed. No reply was posted yet.
- 2026-12-04 07:32 UTC - The fix commit and the round 1 audit commit were pushed by one `git-bot-push` run, whose pre-push hook passed on the first run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 1 of PR 3176"). Then the F1 thread was replied to (07:32:36 UTC) and resolved; the mutation returned `isResolved: true`, and a refresh showed 0 unresolved threads.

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

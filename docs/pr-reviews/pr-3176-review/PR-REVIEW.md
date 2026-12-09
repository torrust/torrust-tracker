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

F2 is the only inline finding of review 6185189989 by `coderabbitai[bot]` (round 2, submitted
2026-12-04 07:38:27 UTC); the review body lists the same finding and holds no other actionable
assertion. Review 6185231982 by `coderabbitai[bot]` (07:42:26 UTC) has an empty body and one
reply, comment 4796893734 in the resolved F1 thread, which acknowledges the F1 fix and holds no
actionable assertion, so it gets no row. F3 is the inline finding of review 6247131556 by da2ce7
(APPROVED, 2026-12-08 18:43:40 UTC). F4 is the second finding of that review's body: the F2 thread
is open with no reply or audit row, and its concern sits in text copied from the audit template. The
body's first finding is the F3 inline comment and gets no row of its own; the rest of the body
(process, change, consistency, hygiene and check statements) holds no request and gets no row. Not
recorded as findings, because they hold no actionable assertion: the `ACK` comment 7527307398 by
da2ce7, which names the head before this round's rebase and push.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3176-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3176-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | SUPERSEDED |
| F3 | review-finding:pr-3176-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3176-f4 | da2ce7 | Minor | documentation | RE_RAISE_OF:F2 | NO_ACTION | NON_RESOLVABLE |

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

### F2 - The completion check conflicts with the `OPEN` state of approved follow-up threads

- PR number: 3176
- Source review ID: 6185189989
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3176#discussion_r4796862362
- Concern: The Status Values section says that `OPEN` applies to approved follow-up work, while the last Completion Rule requires that no unresolved actionable thread remains; the record does not say whether an approved follow-up thread left open satisfies that check.
- Solution: No change to this record's rule text. Both sentences are in the sections that `docs/templates/PR-REVIEW-TEMPLATE.md` marks "Copied verbatim into each audit record", so this record must not diverge from the template on its own, and changing the template is out of scope for this docs-only pull request; the question was reported to the maintainer as a possible template follow-up. For this record the two rules do not meet: no finding of this pull request is approved follow-up work and no thread is recorded `OPEN`, so the completion check applies as written.
- Current-tree verification: `docs/templates/PR-REVIEW-TEMPLATE.md` carries both sentences word for word (its Status Values and Completion Rules sections); no row of this record has `Disposition=FOLLOW_UP` or `Thread state=OPEN`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3176#discussion_r4857548540
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3176#discussion_r4857548540

### F3 - The scrape cap spec still says no sibling spec PR is merged

- PR number: 3176
- Source review ID: 6247131556
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3176#discussion_r4845856058
- Concern: Below the dated note of F1, the scrape cap spec still says that the sibling PRs are open, none is merged and the draft paths exist only on their PR branches, and its Background says each sibling is in an open spec-only PR; the port and `num_want` sibling PRs had merged on 2026-12-03.
- Solution: Resolved together with the merge conflict: `develop` had moved the scrape cap spec to `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md` without changing its sibling table, so the branch was rebased onto `develop` (the F1 commit's table change applied to the new path; only `last-updated-utc` conflicted and kept the later stamp of that commit). A new commit then made the section true at `develop`: all four sibling spec PRs are merged, the table gives each merge date (#3144 and #3146 on 2026-12-03, #3142 on 2026-12-04, #3148 on 2026-12-08), the prose says that the `ip` spec is the open issue #3175 and that the other three specs are still under `docs/issues/drafts/` (checked 2026-12-09), and the dated note of F1 is folded into it. The spec's progress log has an entry for the change.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/<n>` (for 3142, 3144, 3146 and 3148) gave the four `merged_at` times; `git ls-tree -r --name-only torrust/develop docs/issues` lists the three other specs under `docs/issues/drafts/`; read the Background section of `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`; `linter all` and the pre-commit gate exited 0.
- Resolution reference: docs(issues): state that all four sibling spec PRs of the scrape cap spec are merged
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3176#discussion_r4857549025

### F4 - The F2 thread was open with no reply or audit row, and its concern belongs to the template

- PR number: 3176
- Source review ID: 6247131556
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3176#pullrequestreview-6247131556
- Concern: The thread of review 6185189989 on line 92 of this record was open with no reply or audit row, opened after the last thread refresh of round 1; its concern sits in text copied verbatim from the audit template, so it belongs to the template, not to this pull request.
- Solution: The same current-tree outcome as F2: this round records F2, replies on its thread and resolves it, without changing the copied template text; the template question went to the maintainer.
- Current-tree verification: The F2 row and detail entry exist in this record; the reply and resolution of the F2 thread are in the Processing Log.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3176#issuecomment-7553291780
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3176#issuecomment-7553291780

## Processing Log

- 2026-12-04 07:28 UTC - Started audit for round 1: `coderabbitai[bot]` review 6185062349 (COMMENTED, 07:26:13 UTC, on the head "docs(issues): move the announce ip spec to open/ as issue 3175") with one inline Minor finding (F1), verified against the current tree and fixed in one commit, as the session lead decided. Review 6185040140 by `claude[bot]` was not processed. No reply was posted yet.
- 2026-12-04 07:32 UTC - The fix commit and the round 1 audit commit were pushed by one `git-bot-push` run, whose pre-push hook passed on the first run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 1 of PR 3176"). Then the F1 thread was replied to (07:32:36 UTC) and resolved; the mutation returned `isResolved: true`, and a refresh showed 0 unresolved threads.
- 2026-12-09 13:50 UTC - Started round 2, late. The review poller started after round 1 ended without reporting, and the session that owns this pull request did not notice it for about five days, so reviews 6185189989 and 6185231982 by `coderabbitai[bot]` (2026-12-04 07:38 and 07:42 UTC) and review 6247131556 by da2ce7 (APPROVED, 2026-12-08 18:43 UTC) were not processed when they arrived; the gap was noticed on 2026-12-09. By then the branch conflicted with `develop`, which had moved the scrape cap spec to `docs/issues/open/3163-scrape-info-hash-cap-policy/`. The branch was rebased onto `develop` as the `open-pull-request` skill requires on a conflict; the rebase rewrote every commit id of the branch, including the head that the three reviews and the `ACK` comment 7527307398 name, which was the commit "docs(pr-reviews): record the round 1 reply URL of PR 3176". The moved spec, its evidence file and this record came out of the rebase byte-identical. F2 to F4 were recorded; F3 was fixed in one commit. No reply was posted yet.
- 2026-12-09 13:54 UTC - The F3 fix commit and the round 2 audit commit were pushed by one `git-bot-push --force-with-lease` run, whose pre-push hook passed on the first run (`git ls-remote` then showed the head commit "docs(pr-reviews): audit review round 2 of PR 3176"). Then the F2 and F3 threads were replied to (13:54 UTC), F4 was answered in PR comment 7553291780, which also names F3, and the F2 and F3 threads were resolved; both mutations returned `isResolved: true`.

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

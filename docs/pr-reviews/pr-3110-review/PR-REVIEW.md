---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3110 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3110.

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

Findings F1 and F2 come from review 6133061860 by `coderabbitai[bot]` (two inline comments, each labelled Minor), on the head of the commit `docs(issues): [#2993] record the EPIC outcome and review its acceptance criteria`. The `claude[bot]` review (6132988174, automated review is disabled for fork pull requests) and the `coderabbitai[bot]` status comment (7313888556) hold no actionable assertion and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3110-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3110-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The manual-verification checkpoint and AC13 claim scenarios that were not run

- PR number: 3110
- Source review ID: 6133061860
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4755482143
- Concern: SI-B scenarios M4b and M6b were not run, but the EPIC checkpoint "manual verification completed and recorded" was ticked, and the AC13 evidence cited "M1 to M5" without excluding M4b.
- Solution: The finding is valid. The checkpoint is unticked and names the two scenarios that did not run. The AC13 evidence lists the scenarios that ran (M1, M2, M3, M4a and M5) and says M4b was not run. AC6 already named both blocked scenarios; the PR body now says two checkpoints stay open. Sweep for the same mistake: the other acceptance rows that cite manual scenarios (AC6, AC11) were rechecked against the archived specifications; AC11 cites SI-A M3, which ran.
- Current-tree verification: `grep -n "manual verification completed" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows `- [ ]`, and `grep -n "^| AC13" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` names M4a and says M4b was not run.
- Resolution reference: docs(issues): [#2993] keep the manual-verification checkpoint open and state the sub-issue links
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4755552202

### F2 - The sub-issue checkpoint says the GitHub links still wait for the maintainer

- PR number: 3110
- Source review ID: 6133061860
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4755482157
- Concern: AC1 says #2999 and #3000 are linked as GitHub sub-issues, but the checkpoint "Subissues created and linked" still said the links wait for the maintainer.
- Solution: The finding is valid. The `sub_issues` endpoint of #2993 lists #2999 and #3000 (checked on 2026-12-01), so the checkpoint now says they are linked. The two progress-log entries of 2026-11-22 and 2026-11-23 that say the links wait are history and stay as written.
- Current-tree verification: `grep -n "Subissues created and linked" docs/issues/open/2993-secrets-and-client-error-text/EPIC.md` shows the checked statement, and `gh-bot api repos/torrust/torrust-tracker/issues/2993/sub_issues --jq '.[].number'` prints 2999 and 3000.
- Resolution reference: docs(issues): [#2993] keep the manual-verification checkpoint open and state the sub-issue links
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3110#discussion_r4755552716

## Processing Log

- 2026-12-01 14:21 UTC - Review 6133061860 by `coderabbitai[bot]` (two findings) arrived at 14:16 UTC. Both were checked against the tree and are valid. Fixed both in one signed commit and pushed it before replying (push output at 14:21:24 UTC); replied on the F1 and F2 threads at 14:21:38 and 14:21:40 UTC (GitHub `created_at`), and updated the PR body to say two checkpoints stay open. This audit record follows in its own commit, so the pushed head never shows a reply URL as `PENDING`.
- 2026-12-01 14:24 UTC - Ran the validator (2 rows, 0 failures). Refreshed the thread data with GraphQL: both threads are resolved, by `coderabbitai[bot]` (`viewerCanResolve` is `false` for the bot identity on them), so I resolved none myself. No unresolved thread remains.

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

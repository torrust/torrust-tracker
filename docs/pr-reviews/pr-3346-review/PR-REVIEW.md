---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3346 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3346.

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

F1 is the one finding of the review 6483195728 by `coderabbitai[bot]`, at the head of `docs(issues): close out the spec of sub-issue 3333`; it is in the review body, with no inline thread. The comment of `greptile-apps[bot]` has no finding, and the review of `claude[bot]` says automated review is disabled on forks. F2 and F3 are the two inline threads of review 6484238280 by `da2ce7`, an approval; F4 to F7 are the three nits and the suggestion of its body.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3346-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3346-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3346-f3 | da2ce7 | Minor | documentation | ORIGINAL | FOLLOW_UP | RESOLVED |
| F4 | review-finding:pr-3346-f4 | da2ce7 | Nit | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3346-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3346-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3346-f7 | da2ce7 | Suggestion | documentation | ORIGINAL | FOLLOW_UP | NON_RESOLVABLE |

## Finding Details

### F1 - V4 does not record its commands and output

- PR number: 3346
- Source review ID: 6483195728
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3346#pullrequestreview-6483195728
- Concern: V4 of the manual verification gives a placeholder `ls` command, no body-comparison command and no output, so the merged-result check cannot be reproduced from the record.
- Solution: Ran the check again and recorded the script and its output in V4.
- Current-tree verification: Read V4 in `docs/issues/closed/3333-3194-specs-recent-bugs-and-chores/manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#3333] record the commands and output of V4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3346#issuecomment-8000865466

### F2 - The reviewer checkpoint does not say who validated the criteria

- PR number: 3346
- Source review ID: 6484238280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3346#discussion_r5036450996
- Concern: The reviewer checkpoint was ticked with no reviewer validation of the criteria on record.
- Solution: Named on that line the review of `da2ce7` that confirms AC1 to AC4.
- Current-tree verification: Read the "Reviewer validated acceptance criteria" line of the closed sub-issue spec.
- Resolution reference: docs(issues): [#3333] name who validated the criteria and narrow V4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3346#discussion_r5036842993

### F3 - Row 2 of the EPIC table does not match the archived spec

- PR number: 3346
- Source review ID: 6484238280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3346#discussion_r5036451015
- Concern: Row 2 of the Subissues table of EPIC #3194 has no issue number, an `open/` path and `TODO`.
- Solution: Not changed here: the coordinator of the EPIC updates that table, and this batch never edits the EPIC spec.
- Current-tree verification: Read row 2 of the Subissues table in `docs/issues/open/3194-sync-missing-issue-specs/EPIC.md`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3346#issuecomment-8003930715
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3346#discussion_r5036843483

### F4 - The V4 heading claims more than its script checks

- PR number: 3346
- Source review ID: 6484238280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3346#pullrequestreview-6484238280
- Concern: The heading says AC1 to AC3, but the script reads neither `github-issue` and `spec-path` nor the note.
- Solution: Narrowed the heading and the goal of V4.
- Current-tree verification: Read the heading and goal of V4.
- Resolution reference: docs(issues): [#3333] name who validated the criteria and narrow V4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3346#issuecomment-8003930715

### F5 - The audit record cites commits by id

- PR number: 3346
- Source review ID: 6484238280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3346#pullrequestreview-6484238280
- Concern: The record cites two commits of the branch by id, which a rebase changes.
- Solution: The findings introduction now cites the commit by subject; the log is append-only, so a later entry gives the subjects.
- Current-tree verification: Read the findings introduction and the Processing Log.
- Resolution reference: docs(pr-reviews): [#3346] record the second review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3346#issuecomment-8003930715

### F6 - The description leaves out the audit record and the V4 output

- PR number: 3346
- Source review ID: 6484238280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3346#pullrequestreview-6484238280
- Concern: The description mentions neither.
- Solution: Added both to the description.
- Current-tree verification: Read the description of the pull request.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3346#pullrequestreview-6484238280
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3346#issuecomment-8003930715

### F7 - The open placement question is not in the EPIC

- PR number: 3346
- Source review ID: 6484238280
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3346#pullrequestreview-6484238280
- Concern: Where the specs of #3069 and #3058 belong is open, and EPIC #3194 does not say so.
- Solution: Not changed here: passed to the coordinator of the EPIC with the report of this sub-issue.
- Current-tree verification: Read the EPIC spec.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3346#issuecomment-8003930715
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3346#issuecomment-8003930715

## Processing Log

- 2026-12-23 16:43 UTC - Started audit after the review of `coderabbitai[bot]` (16:39 UTC) on head `9619067d4`. No reply had been posted yet; no ACK was on the pull request.
- 2026-12-23 16:47 UTC - Pushed head `13374ff9e` (the fix and the audit start) and posted the response to F1; recorded its URL. The maintainer's `ACK` of 16:46 UTC on `9619067d4` is stale; the new head needs one.
- 2026-12-23 18:20 UTC - Recorded review 6484238280 of `da2ce7` (F2 to F7); the maintainer asked in the session to fix the findings. The entries of 16:43 and 16:47 name the heads of `docs(issues): close out the spec of sub-issue 3333` (`9619067d4`) and `docs(pr-reviews): [#3346] start the review audit record` (`13374ff9e`). The `ACK`s on `1b8a26a33` go stale with the next push.
- 2026-12-23 18:25 UTC - Pushed the fixes, edited the description (F6), replied to F2 to F7, resolved the two threads and recorded the URLs.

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

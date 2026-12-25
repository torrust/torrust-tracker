---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3372 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3372.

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
| F1 | review-finding:pr-3372-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3372-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3372-f3 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3372-f4 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The EPIC still calls row 28 unapproved

- PR number: 3372
- Source review ID: 6510080780
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5056898070>
- Concern: Three statements of the EPIC say that rows 27 to 36 are unapproved or not reviewed, although the specification of #2972 records its approval and the instruction to start.
- Solution: The statements now name rows 27 and 29 to 36. The subissue preamble says that row 28 is approved, with the dates.
- Current-tree verification: Searched `EPIC.md` for every mention of rows 27 to 36 and read each one after the edit.
- Resolution reference: `docs(issues): [#2003] record that row 28 is approved`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#discussion_r5056931492>

### F2 - The evidence says that all six reports of F1 are the same

- PR number: 3372
- Source review ID: 6510080780
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6510080780>
- Concern: Section R8 says that all six F1 reports have `Text file busy`, but the list of failed rounds has it only among the dropped lookup errors for one of them (fourth loop, round 141).
- Solution: The list was right. R8 now says that five reports are the same and describes the sixth: only the lookup failed to start, and the poller was still running when the signal came. The outcome table and the analysis in the specification had the same mistake and are corrected.
- Current-tree verification: Read the kept logs of the six F1 failures, of the two F3 failures of these loops and of the 16 F2 failures. Five F1 reports have the same records, round 141 differs, all 16 F2 reports have the error, and one of the two F3 reports has it.
- Resolution reference: `docs(issues): [#2972] describe the sixth failure of F1 as it was`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8075421571>

### F3 - F36 and F37 of PR 3332 do not link their follow-up

- PR number: 3372
- Source review ID: 6510080780
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6510080780>
- Concern: The audit of PR 3332 has `N/A` as Follow-up PR URL for F36 and F37, although this pull request carries their fixes.
- Solution: Both entries name this pull request.
- Current-tree verification: Ran `validate-audit-record.py --pr-number 3332`: exit code 0.
- Resolution reference: `docs(pr-reviews): link the follow-up of PR 3332 and its replies`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8075421571>

### F4 - F36 and F37 of PR 3332 cite commits while they are follow-ups

- PR number: 3372
- Source review ID: 6510080780
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3372#pullrequestreview-6510080780>
- Concern: A `FOLLOW_UP` row needs a durable reply URL as resolution reference, and both rows cite commit subjects.
- Solution: Both rows cite their reply URL. The commit subjects moved to the processing log, for the change to `FIXED` after the merge.
- Current-tree verification: Ran `validate-audit-record.py --pr-number 3332`: exit code 0.
- Resolution reference: `docs(pr-reviews): link the follow-up of PR 3332 and its replies`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3372#issuecomment-8075421571>

## Processing Log

- 2026-12-25 20:12 UTC - After pushing the three fix commits, replied to the inline finding of review 6510080780 of `coderabbitai[bot]` (F1) and resolved its thread.
- 2026-12-25 20:12 UTC - Replied to the three findings in the body of the same review (F2 to F4) in one comment. This record was created after the replies.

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

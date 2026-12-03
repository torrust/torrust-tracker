---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3162 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3162.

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

F1 to F7 are the seven inline comments of da2ce7's review 6171476729 (`APPROVED`), in source order. Its body lists the same findings in four lines (three Minor, and one Nit line that covers F4 to F7) and makes no further request. The review gives no finding IDs, so they are assigned here.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3162-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3162-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3162-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3162-f4 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3162-f5 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3162-f6 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3162-f7 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Say that rows 27 to 36 are listed but not yet approved

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975702
- Concern: The Subissues preamble of the EPIC 2003 specification says every row is approved and meets the Scope exception. Row 36 says it does not meet it, and the paragraph after the table says the maintainer has not reviewed rows 27 to 36.
- Solution: The preamble now says rows 1 to 26 are the approved subissues and rows 27 to 36 are listed but not yet approved, and where row 36 waits. The Delivery Strategy sentence about the early-implementation subissues points to the preamble.
- Current-tree verification: The first two paragraphs of `## Subissues` and the last sentence of the first Delivery Strategy status paragraph in `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`.
- Resolution reference: docs(issues): [#2003] say that rows 27 to 36 are listed but not yet approved
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786134518

### F2 - Record the decisions on the order of work

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975722
- Concern: The paragraph after the Subissues table cites a maintainer decision of 2026-11-19 that no order is fixed ahead and that a bug goes first. No file records it, and it is not under Decisions Recorded on This EPIC.
- Solution: Decisions Recorded on This EPIC has a new entry, "No order of work is fixed ahead, and bugs go first", which names both decisions, their dates (2026-11-13 and 2026-11-23) and their source. The date 2026-11-19 was wrong and the entry says so; the paragraph after the table now points to the entry.
- Current-tree verification: `grep -n "No order of work is fixed ahead" docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md` prints two lines: the paragraph after the table and the decision entry.
- Resolution reference: docs(issues): [#2003] record the decisions on the order of work
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786135145

### F3 - Name the seven places that pin the linter version

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975734
- Concern: The 2974 specification says four places pin `torrust-linting@0.2.0`; the tree has seven, so a version bump made from the list would leave three stale pins. T5 repeats "the four places".
- Solution: Background names the seven places and the search that finds them. Option B of D1 and task T5 no longer say four.
- Current-tree verification: `git grep -n 'torrust-linting@' -- . ':!docs/issues' ':!docs/pr-reviews'` prints seven lines, in the seven files the specification names.
- Resolution reference: docs(issues): [#2974] name the seven places that pin the linter version
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786135736

### F4 - Count four other places that assert the gh_identity record

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975740
- Concern: The 2972 specification says five other places assert the `gh_identity` record and then lists four.
- Solution: The sentence says four.
- Current-tree verification: The paragraph "F3 is not identified" in the 2972 specification.
- Resolution reference: docs(issues): [#2972] count four other places that assert the gh_identity record
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786136247

### F5 - Quote the evidence of issue 2822 in its own words

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975753
- Concern: The 2972 specification puts "a fake script that fails to start" in quotation marks twice. The evidence of issue 2822 does not contain those words.
- Solution: Both places now quote the evidence: "one run had one failing scenario (a new one, whose fake command failed to start)" and "whose fake command failed to start".
- Current-tree verification: `grep -n "failed to start" docs/issues/closed/2822-2003-wait-for-pr-review-gh-option/manual-verification-evidence.md` shows the source words on lines 49 and 50; `grep -c "fails to start"` on the 2972 specification prints 0.
- Resolution reference: docs(issues): [#2972] quote the evidence of issue 2822 in its own words
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786136772

### F6 - Correct the counts of NO_ACTION audit rows

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975763
- Concern: The 2980 specification counts 265 rows `NO_ACTION` with `SUPERSEDED` and 37 with `RESOLVED` (302). The reviewer recomputed 271 and 39 (310).
- Solution: Recomputed over the Findings rows of the 490 `PR-REVIEW.md` files under `docs/pr-reviews/`: 271 and 39. Both places in the specification use these figures and the first names the scope of the count.
- Current-tree verification: A script that reads every table row whose last two cells are a disposition and a thread state counted 271 `NO_ACTION`/`SUPERSEDED`, 39 `NO_ACTION`/`RESOLVED` and 1 `SUPERSEDED`/`SUPERSEDED` in 490 files.
- Resolution reference: docs(issues): [#2980] correct the counts of NO_ACTION audit rows
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786137283

### F7 - Count this issue among the orders of the 2278 table

- PR number: 3162
- Source review ID: 6171476729
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4785975777
- Concern: The 2982 specification says the 2278 table has 11 orders; the last commit of this pull request adds order 12.
- Solution: The sentence says 12 orders, including this issue as order 12.
- Current-tree verification: The first sentence of the overlap section in the 2982 specification; the 2278 table has rows 1 to 12.
- Resolution reference: docs(issues): [#2982] count this issue among the orders of the 2278 table
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3162#discussion_r4786137820

## Processing Log

- 2026-12-03 14:22 UTC - Started audit. Review 6171476729 (da2ce7, `APPROVED`, submitted 2026-12-03 14:14 UTC on the head commit `docs(issues): [#2278] add order 12 for the review-round tool (#2982)`) has seven inline findings, recorded as F1 to F7. Each is fixed in its own commit, not yet pushed; the threads are open and have no reply yet, so the rows say `OPEN` and the reply URLs say `N/A`.
- 2026-12-03 14:22 UTC - Not processed: review 6171082328 by `claude[bot]` (13:51 UTC), which is not a listed reviewer; the maintainer was told. Comment 7380495412 by `coderabbitai[bot]` (13:51 UTC) is a rate-limit notice with no finding.
- 2026-12-03 14:26 UTC - Pushed the seven fix commits (committed 14:15 to 14:21 UTC; the push finished before the first reply). Replied to the seven threads (14:25:09 to 14:25:24 UTC) and recorded the reply URLs. `validate-audit-record.py --pr-number 3162` reported ok for 7 rows before the threads were resolved. Resolved the threads (14:26 UTC); a GraphQL refresh shows 7 threads and no unresolved thread.
- 2026-12-03 14:29 UTC - Correction: the commit `docs(pr-reviews): [#2003] record round 1 in the review audit of PR #3162` carries this record with the reply URLs but with the seven rows still `OPEN` and without the 14:26 entry, because the edit that set them failed and the commit ran anyway. The next commit sets the rows to `RESOLVED` and adds these two entries. Any commit of this record after review 6171476729 makes its approval refer to an earlier head.
- 2026-12-03 14:30 UTC - Correction: the entry stamped 2026-12-03 14:29 UTC was written at 14:27 UTC with an estimated time, and its commit was made at 2026-12-03T14:27:25Z. The entry is kept unchanged. This entry's time comes from `date -u`.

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

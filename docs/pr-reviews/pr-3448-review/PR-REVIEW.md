---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3448 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3448.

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

Review 6564242247 of `coderabbitai[bot]` (`COMMENTED`) holds four findings, one per inline thread. Review 6565024055 of `coderabbitai[bot]` (`COMMENTED`) holds two more, F5 and F6. The summary comment of `greptile-apps[bot]` has no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3448-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3448-f2 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3448-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3448-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3448-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3448-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Row 26 of the EPIC contradicts row 35 on #3073

- PR number: 3448
- Source review ID: 6564242247
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101275407
- Concern: Row 35 says that #3073 is closed, and row 26 gives it as `IN_PROGRESS` without the closure.
- Solution: Row 26 now says that the issue was closed on 2026-12-22 and that the row stays `IN_PROGRESS` until its specification is closed out and archived. A progress-log entry of the EPIC says so.
- Current-tree verification: `gh-bot issue view 3073` gives `CLOSED`, 2026-12-22T13:28:11Z; the specification is still in `docs/issues/open/`; read rows 26 and 35 together.
- Resolution reference: docs(issues): [#2003] say in row 26 that issue 3073 is closed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101353796

### F2 - Related open specifications are named by path in the frontmatter

- PR number: 3448
- Source review ID: 6564242247
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101275419
- Concern: The `related-artifacts` entries of #2362, #2503, #2982 and #3073 are paths in `docs/issues/open/`, which go stale when a specification is archived.
- Solution: The four entries now have the `"issue #NNNN"` form, as the semantic-link convention asks for issue specifications.
- Current-tree verification: Read the "Use `issue #NNNN` for issue specs" rule in `docs/skills/semantic-skill-link-convention.md`; the frontmatter validator passed on the commit.
- Resolution reference: docs(issues): [#2980] name the related open specs by issue number
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101354013

### F3 - The audit of #3127 is in the wrong row

- PR number: 3448
- Source review ID: 6564242247
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101275433
- Concern: The audit of #3127 first appended a correction and then replaced the id in place, so it belongs to the first row, and the counts are eleven and five.
- Solution: Moved #3127, corrected the count in the recommendation, and noted that its replacement names the review and not the commit subject. The other five logs of the second row were searched again: none replaced the id later. The audit of #3148 records a decision of the maintainer for that record (its finding F34), which the specification now names.
- Current-tree verification: Read the entry of 2026-12-01 22:36 UTC in `docs/pr-reviews/pr-3127-review/PR-REVIEW.md` and F34 in `docs/pr-reviews/pr-3148-review/PR-REVIEW.md`.
- Resolution reference: docs(issues): [#2980] correct the audits that replaced a commit id
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101354244

### F4 - A pointer does not remove the instruction to restore an entry

- PR number: 3448
- Source review ID: 6564242247
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101275447
- Concern: Three texts ask to restore an entry that was rewritten in place. T12 only adds a pointer beside them, so they would still conflict with D6 Option B.
- Solution: D6 part 5 and T12 now say that the three sentences no longer ask it for an id replaced under the rule, and leave the words to the implementation.
- Current-tree verification: Read the three sentences in `docs/templates/PR-REVIEW-TEMPLATE.md`, `process-pr-review` step 5 and `review-pr`, and the changed T12 row.
- Resolution reference: docs(issues): [#2980] limit the restore instructions in task T12
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101354514

### F5 - The append-only sentences forbid the edits that D6 allows

- PR number: 3448
- Source review ID: 6565024055
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101939063
- Concern: The issue and EPIC templates say to never change an entry, and the agent-report template says that an earlier entry cannot be edited, but D6 allows an edit before the push. A pointer does not limit those sentences.
- Solution: D6 part 5 and T12 now say that these sentences hold from the push on. The implementation chooses the words.
- Current-tree verification: Read the Progress Log section of `docs/templates/ISSUE.md` and `docs/templates/EPIC.md` and the opening note of `docs/templates/AGENT-REVIEW-REPORTS.md`, then the changed T12 row.
- Resolution reference: docs(issues): [#2980] limit the bans on changing a log entry to pushed entries
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101982919

### F6 - A correction that is not committed passes the check

- PR number: 3448
- Source review ID: 6565024055
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101939081
- Concern: The check reads the working tree, so it can print nothing while the commit to be pushed still holds the id.
- Solution: The text for the home asks to commit the correction and to run the check again before the push. M6 also searches the committed file.
- Current-tree verification: The snippet runs `grep` on the files of the working tree; in the scratch clone it printed nothing after an edit that was not committed.
- Resolution reference: docs(issues): [#2980] ask to commit a log correction before the check runs again
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3448#discussion_r5101983286

## Processing Log

- 2026-12-30 18:04 UTC - Started audit for review 6564242247. The four fixes are committed, one signed commit per finding.
- 2026-12-30 18:04 UTC - Pushed the four fixes (head subject `docs(issues): [#2003] say in row 26 that issue 3073 is closed`), updated the description, replied on the threads of F1 to F4 and resolved them as the PR author. The thread list after that shows 4 of 4 resolved.
- 2026-12-30 19:05 UTC - Round 2: review 6565024055 holds F5 and F6. Both were fixed in signed commits and pushed (head subject `docs(issues): [#2980] ask to commit a log correction before the check runs again`), then answered on their threads and resolved as the PR author. The thread list after that shows 6 of 6 resolved. The introduction of Findings now names both reviews.

Append entries only, each at the end of this section, above `## Completion Rules`. If an entry was
rewritten in place, restore the prior entries, then append a correction that names the rewritten
content; do not rewrite the record again.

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

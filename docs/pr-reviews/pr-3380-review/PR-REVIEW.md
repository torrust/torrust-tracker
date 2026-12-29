---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
    - docs/issues/closed/3378-repository-records-over-github-comments/ISSUE.md
---

<!-- skill-link: process-pr-review -->

# PR #3380 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3380>.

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
| F1 | review-finding:pr-3380-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3380-f2 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3380-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3380-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The reason for having no reply file is wrong and the review left no output

- PR number: 3380
- Source review ID: 6514323740
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3380#discussion_r5060435279
- Concern: The log entry of the review said that there was no `task-reviewer` reply file "because the specification names none". The caller names the file, and `review-task` allows no file only without a folder-style specification. The entry gave no command, count or output, and did not report `linter all`.
- Solution: A separate agent did the review again, following `.claude/agents/task-reviewer.md` because that agent type was not registered in the session, and wrote `agent-replies/task-reviewer-pr3213-r1.json`. An appended log entry corrects the reason; the earlier entry is unchanged. The new review found two errors in the M2 evidence, corrected there by an appended section with a rerun.
- Current-tree verification: `agent-reply-validator` on the reply file reports 0 problems. The file records `linter all` with exit code 0 and the M3 search with 89 files (43, 4 and 42), the counts of the finding.
- Resolution reference: docs(issues): [#3378] record the task review as a reply file and correct the log; docs(issues): [#3378] correct the M2 evidence and its update time
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3380#discussion_r5073031875

### F2 - The log and the description say that several links were repaired

- PR number: 3380
- Source review ID: 6514323740
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3380#pullrequestreview-6514323740
- Concern: The second log entry and the pull request description said that the links that depend on the folder depth were repaired. One link changed, and its old form still resolves from the new folder.
- Solution: The appended log entry says so, and the description now names the one link.
- Current-tree verification: `git show -M -U0` of the move commit shows one changed link, to the spec of issue 3186. From `docs/issues/closed/3378-repository-records-over-github-comments`, both `../3186-...` and `../../closed/3186-...` name the same folder.
- Resolution reference: docs(issues): [#3378] record the task review as a reply file and correct the log; https://github.com/torrust/torrust-tracker/pull/3380#issuecomment-8147809097
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3380#issuecomment-8147809097

### F3 - The log says that `process-pr-review` links policy 9

- PR number: 3380
- Source review ID: 6514323740
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3380#pullrequestreview-6514323740
- Concern: The first log entry said that `process-pr-review` links the policy; the skill names policy 9 without a link.
- Solution: The appended log entry corrects the claim.
- Current-tree verification: `grep -n 'policy 9' .claude/skills/process-pr-review/SKILL.md` prints one line, which has no link.
- Resolution reference: docs(issues): [#3378] record the task review as a reply file and correct the log
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3380#issuecomment-8147809097

### F4 - The update time of the evidence file did not change with the file

- PR number: 3380
- Source review ID: 6514323740
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3380#pullrequestreview-6514323740
- Concern: `issue-spec` in `manual-verification-evidence.md` changed with the move, but `last-updated-utc` did not, as step 4 of `cleanup-completed-issues` asks.
- Solution: Updated `last-updated-utc` in the commit that appends the M2 correction.
- Current-tree verification: The frontmatter of the file has a `last-updated-utc` of 2026-12-28.
- Resolution reference: docs(issues): [#3378] correct the M2 evidence and its update time
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3380#issuecomment-8147809097

## Processing Log

- 2026-12-28 10:50 UTC - Pushed the fixes of F1 to F4 from review 6514323740.
- 2026-12-28 10:51 UTC - Replied to F1 on its thread, and to F2 to F4 in one comment. This record was started after the replies, not before them as the workflow asks.
- 2026-12-28 10:51 UTC - Corrected the pull request description (F2) and added the sentence about this record. The comment on F2 already said that the description was corrected, but the first attempt to edit it had failed; this edit makes the statement true.
- 2026-12-28 10:51 UTC - `validate-audit-record.py` exited 0; resolved the thread of F1.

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

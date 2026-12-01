---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3102 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3102.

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

Finding F1 comes from review 6128480347 by `coderabbitai[bot]` (one inline comment, labelled Minor). The `claude[bot]` review (6128435390, automated review is disabled for fork pull requests) and the `coderabbitai[bot]` summary comment (7306720032) hold no actionable assertion and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3102-f1 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The checkpoint "Reviewer validated acceptance criteria" cites evidence that is not a criterion validation

- PR number: 3102
- Source review ID: 6128480347
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4751899058
- Concern: The checkpoint "Reviewer validated acceptance criteria and updated checkboxes" of the archived `ISSUE.md` was ticked, but the supporting `ACK` of the maintainer names a commit, and the audit of pull request 3089 records finding fixes, not criterion checks. Cite the criterion-level review or leave the checkbox unticked.
- Solution: The finding is valid. No reviewer validated the acceptance criteria criterion by criterion: the author reviewed them in T9 and ticked each with its evidence, and the maintainer's `ACK` approved the pull request at a commit. The checkbox is unticked, and the archive entry of the progress log says which checkpoints were ticked and why this one was not. The other two ticked checkpoints stay: the completion-review section exists and holds the retrospective decision, and the issue is closed and the spec moved.
- Current-tree verification: `grep -n "Reviewer validated" docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md` shows `- [ ] Reviewer validated acceptance criteria and updated checkboxes`, and the progress-log entry of 2026-12-01 names the reason.
- Resolution reference: docs(issues): [#3000] leave the reviewer checkpoint unticked as no criterion validation is recorded
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3102#discussion_r4751967490

## Processing Log

- 2026-12-01 09:30 UTC - Review 6128480347 (one finding) arrived at 09:30:02 UTC, three minutes after the pull request was opened (head `8495ea03e` at the time; the branch can be rebased later). The finding was checked against the tree and is valid: the archive commit had ticked the reviewer checkpoint on the strength of the `ACK`. Statement sweep: the archive commit body says only "tick the three close-out checkboxes" (history, kept, the fix commit explains), and the pull request body says the reviewer checkpoint was ticked on the strength of the `ACK`, which is corrected in the same round.
- 2026-12-01 09:33 UTC - Started this audit record, before any reply to the review was posted (no reply exists yet).
- 2026-12-01 09:36 UTC - Pushed the fix commit (head `0db59851c` at the time; the branch can be rebased later) and corrected the sentence of the pull request body, both before the reply. Posted the reply on the F1 thread at 09:36:06 UTC (GitHub `created_at`), with the disposition, the verification and the resolution reference. The audit record was kept out of that push so that the pushed head never shows a reply URL as `PENDING` (finding F6 of the audit of pull request 3089).
- 2026-12-01 09:36 UTC - Refreshed the thread data with GraphQL: the F1 thread is resolved, by `coderabbitai[bot]` (`viewerCanResolve` is `false` for the bot identity of this pull request), so I resolved none myself. No unresolved actionable thread remains.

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

---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3349 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3349.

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
| F1 | review-finding:pr-3349-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3349-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3349-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3349-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

F1 to F4 come from CodeRabbit's review 6487158283 of the head `docs(issues): [#3312] record pull request 3349 for group B`. F1 is an inline comment; F2 to F4 are in the review body and have no thread. Greptile reviewed up to `docs(issues): [#3312] record the issue type research and the evidence of group B` and reported no actionable issues.

## Finding Details

### F1 - Allow a pull request without an issue link for a draft

- PR number: 3349
- Source review ID: 6487158283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5038772037
- Concern: `create-issue` allows a draft with no parent EPIC and no related issue, but `open-pull-request` asked for an issue link in every pull request.
- Solution: `open-pull-request` has the exception, in the list of what the body must include and in the checklist after creation: such a body says that no GitHub issue exists yet.
- Current-tree verification: Read both passages of `.claude/skills/open-pull-request/SKILL.md`.
- Resolution reference: docs(skills): [#3312] allow a draft's pull request without an issue link
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5038845272

### F2 - Say that an unscheduled draft is not implemented yet

- PR number: 3349
- Source review ID: 6487158283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487158283
- Concern: The section on unscheduled drafts follows Step 6, which ends with the start of the implementation, so the wait for the scheduling was only implied.
- Solution: The section says that the implementation does not start when the pull request merges, but after the maintainer schedules the work and the issue exists.
- Current-tree verification: Read "Keep an Approved Draft Without an Issue" in `.claude/skills/create-issue/SKILL.md`.
- Resolution reference: docs(skills): [#3312] say that a draft is not implemented before it has an issue
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8009561708

### F3 - Record the check that supports the new dispositions in the audit of PR 3313

- PR number: 3349
- Source review ID: 6487158283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487158283
- Concern: F29 to F32 were changed to `FIXED`, but their verification fields still described the tree before the fix.
- Solution: The four fields describe the text on `develop` after #3343 was merged.
- Current-tree verification: Read the details of F29 to F32 in `docs/pr-reviews/pr-3313-review/PR-REVIEW.md`, and the passages that they name.
- Resolution reference: docs(pr-reviews): [#3312] record the check and the fix commits of the late findings of PR 3313
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8009561708

### F4 - Use commit subjects as the resolution references of F29 to F32 in the audit of PR 3313

- PR number: 3349
- Source review ID: 6487158283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487158283
- Concern: The template asks for a unique Conventional Commit subject for `FIXED`, and the four entries had the URL of the reply.
- Solution: The entries name the commits that made each change. The review proposed the subject of the merge commit, which does not say which commit holds the fix.
- Current-tree verification: Read the four `Resolution reference` fields in `docs/pr-reviews/pr-3313-review/PR-REVIEW.md`; `git log torrust/develop` has each subject once.
- Resolution reference: docs(pr-reviews): [#3312] record the check and the fix commits of the late findings of PR 3313
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8009561708

## Processing Log

- 2026-12-23 21:30 UTC - Started audit with F1 to F4 from review 6487158283. Their fixes were pushed at 21:30 UTC.
- 2026-12-23 21:30 UTC - Replied to F1 on its thread, and to F2 to F4 in one comment.
- 2026-12-23 21:30 UTC - `validate-audit-record.py` exited 0; resolved the thread of F1.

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

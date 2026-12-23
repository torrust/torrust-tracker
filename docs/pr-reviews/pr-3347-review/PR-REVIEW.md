---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3347 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3347.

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
| F1 | review-finding:pr-3347-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3347-f2 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3347-f3 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3347-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3347-f5 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3347-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The acceptance criteria are ticked by the author of the work

- PR number: 3347
- Source review ID: 6484240622
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3347#discussion_r5036452968
- Concern: The boxes of AC2 to AC4 and of the general criteria were ticked by their author, while the file says that no separate reviewer check is recorded.
- Solution: Opened the boxes again. A sentence above them says why and points to the table in Acceptance Verification as the author's evidence. A progress-log entry corrects the closing one.
- Current-tree verification: Read Acceptance Criteria: all eight boxes are open, and AC1 keeps its result.
- Resolution reference: docs(issues): [#3202] leave the acceptance criteria boxes to a reviewer
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3347#discussion_r5036543641

### F2 - The folder records no run of `linter all`

- PR number: 3347
- Source review ID: 6484240622
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3347#pullrequestreview-6484240622
- Concern: The checkpoint for the automatic verification is ticked, but only the description of PR #3338 says that the hooks passed.
- Solution: A progress-log entry records that the pre-commit gate, which runs `linter all`, and the pre-push gate passed for the commit that moved the folder.
- Current-tree verification: Read the entry against the hook output of that commit: the pre-commit gate exited 0, with "Running all linters" as one of its steps.
- Resolution reference: docs(issues): [#3202] record the run of the automatic checks
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3347#issuecomment-8003178071

### F3 - The capacity of GitHub is given as the cause while H2 is open

- PR number: 3347
- Source review ID: 6484240622
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3347#pullrequestreview-6484240622
- Concern: The completion review names GitHub's capacity as the reason that AC1 failed, but the organization's own limit is still unchecked.
- Solution: The review now says that GitHub's annotation names its capacity, and that it is not known whether the organization's limit adds to it.
- Current-tree verification: Read Implementation Completion Review: it names H2 and T9 of issue #3337.
- Resolution reference: docs(issues): [#3202] do not present the capacity of GitHub as the only cause
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3347#issuecomment-8003178071

### F4 - The new frontmatter block lacks two fields

- PR number: 3347
- Source review ID: 6484240622
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3347#pullrequestreview-6484240622
- Concern: `baseline-evidence.md` has no `spec-path` and no `last-updated-utc`, which the archive skill asks for.
- Solution: Added both fields.
- Current-tree verification: Read the frontmatter of `baseline-evidence.md`. The frontmatter check of the pre-commit gate passed.
- Resolution reference: docs(issues): [#3202] complete the frontmatter of the baseline evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3347#issuecomment-8003178071

### F5 - T9 of issue #3337 does not stand alone

- PR number: 3347
- Source review ID: 6484240622
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3347#pullrequestreview-6484240622
- Concern: T9 names no expected result and no place to record it, and the hypothesis that explains the question stayed in the archived file.
- Solution: T9 names its output, where to record it, and the question it answers.
- Current-tree verification: Read the T9 row of the specification of issue #3337.
- Resolution reference: docs(issues): [#3337] say what the check of the organization limit must deliver
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3347#issuecomment-8003178071

### F6 - The output of T9 does not answer its question

- PR number: 3347
- Source review ID: 6484408295
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3347#pullrequestreview-6484408295
- Concern: The limit and the list of repositories do not show whether the repositories reach the limit together, so T9 could deliver its output and leave its question open.
- Solution: T9 also asks how many macOS jobs the repositories ran at the same time during at least one burst of failures, or a record that the question stays open.
- Current-tree verification: Read the T9 row of the specification of issue #3337.
- Resolution reference: docs(issues): [#3337] ask for the concurrent macOS jobs in the organization limit check
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3347#issuecomment-8003473148

## Processing Log

- 2026-12-23 18:00 UTC - Started audit, after the push of the fixes and before the first reply. Review
  6484240622 by `da2ce7` (approved) holds five findings, F1 to F5. The Greptile summary has no finding.
- 2026-12-23 18:00 UTC - Replied on the thread of F1 and answered F2 to F5 in one conversation comment.
- 2026-12-23 18:00 UTC - Resolved the thread of F1.
- 2026-12-23 18:10 UTC - Second round: review 6484408295 by `coderabbitai[bot]` holds one finding, F6. Its fix is pushed.
- 2026-12-23 18:10 UTC - Answered F6 in a conversation comment. It has no thread.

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

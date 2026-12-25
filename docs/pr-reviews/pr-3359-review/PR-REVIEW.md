---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3359 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3359.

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
| F1 | review-finding:pr-3359-f1 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3359-f2 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3359-f3 | coderabbitai[bot] | Minor | testing | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F4 | review-finding:pr-3359-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3359-f5 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3359-f6 | coderabbitai[bot] | Minor | documentation | RE_RAISE_OF:F2 | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3359-f7 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |

F1 and F2 come from Greptile's review 6507892724, and F3 to F6 from CodeRabbit's review 6507896239. Both are of the head `docs(issues): [#3358] add the specification of the label workflow bug`. F4 and F5 are two findings in one inline comment. F6 is in the review body and has no thread.

F7 comes from Greptile's review 6507998110 of the head `docs(issues): [#3358] make the trigger and label checks of the label workflow reliable`.

## Finding Details

### F1 - Push the trigger test to the branch that the workflow names

- PR number: 3359
- Source review ID: 6507892724
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055185650
- Concern: M2 pushed to the default branch of a disposable repository, but the workflow only accepts pushes to `develop`.
- Solution: M2 pushes to `develop`, the branch that the workflow names, once with each filter.
- Current-tree verification: Read M2 in `docs/issues/open/3358-label-workflow-trigger-and-missing-labels/ISSUE.md` and the `branches` filter in `.github/workflows/labels.yaml`.
- Resolution reference: docs(issues): [#3358] make the trigger and label checks of the label workflow reliable
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055242067

### F2 - State the conditions of the completion review

- PR number: 3359
- Source review ID: 6507892724
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055185656
- Concern: The completion review did not say when a retrospective is needed.
- Solution: The section names both conditions: when to create `implementation-retrospective.md`, and when a progress-log entry is enough.
- Current-tree verification: Read "Implementation Completion Review" in `docs/issues/open/3358-label-workflow-trigger-and-missing-labels/ISSUE.md`.
- Resolution reference: docs(issues): [#3358] make the trigger and label checks of the label workflow reliable
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055242201

### F3 - Push the trigger test to the branch that the workflow names

- PR number: 3359
- Source review ID: 6507896239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055188539
- Concern: The same concern as F1.
- Solution: M2 pushes to `develop`, the branch that the workflow names, once with each filter.
- Current-tree verification: Read M2 in `docs/issues/open/3358-label-workflow-trigger-and-missing-labels/ISSUE.md`.
- Resolution reference: docs(issues): [#3358] make the trigger and label checks of the label workflow reliable
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055242320

### F4 - Wait for the first run before comparing the labels

- PR number: 3359
- Source review ID: 6507896239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055188544
- Concern: M3 could list the labels before the sync had run.
- Solution: M3 waits until the run that the merge starts has succeeded.
- Current-tree verification: Read M3 in `docs/issues/open/3358-label-workflow-trigger-and-missing-labels/ISSUE.md`.
- Resolution reference: docs(issues): [#3358] make the trigger and label checks of the label workflow reliable
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055242441

### F5 - List all labels in the comparison

- PR number: 3359
- Source review ID: 6507896239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055188544
- Concern: `gh label list` shows only 30 labels by default, fewer than the repository has.
- Solution: M3 uses `gh label list --limit 500` for both lists.
- Current-tree verification: Read M3 in `docs/issues/open/3358-label-workflow-trigger-and-missing-labels/ISSUE.md`; `gh label list --help` gives 30 as the default of `--limit`.
- Resolution reference: docs(issues): [#3358] make the trigger and label checks of the label workflow reliable
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055242441

### F6 - State the conditions of the completion review

- PR number: 3359
- Source review ID: 6507896239
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3359#pullrequestreview-6507896239
- Concern: The same concern as F2.
- Solution: The section names both conditions: when to create `implementation-retrospective.md`, and when a progress-log entry is enough.
- Current-tree verification: Read "Implementation Completion Review" in `docs/issues/open/3358-label-workflow-trigger-and-missing-labels/ISSUE.md`.
- Resolution reference: docs(issues): [#3358] make the trigger and label checks of the label workflow reliable
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3359#issuecomment-8067311122

### F7 - Say why no automatic regression test is practical

- PR number: 3359
- Source review ID: 6507998110
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055250815
- Concern: The strategy was manual only, without the reason and the condition that `fix-bug` asks for.
- Solution: The strategy says for the trigger and for the deletion why a maintained test is not practical, and what would make it possible.
- Current-tree verification: Read "Regression Test Strategy" in `docs/issues/open/3358-label-workflow-trigger-and-missing-labels/ISSUE.md` next to "Regression-Test Boundary Rules" in `.claude/skills/fix-bug/SKILL.md`.
- Resolution reference: docs(issues): [#3358] say why the label workflow has no automatic regression test
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3359#discussion_r5055280662

## Processing Log

- 2026-12-25 13:19 UTC - Pushed the fixes of F1 to F6 and started this audit.
- 2026-12-25 13:19 UTC - Replied to F1 to F5 on their threads, and to F6 in a comment.
- 2026-12-25 13:19 UTC - `validate-audit-record.py` exited 0; resolved the four threads.
- 2026-12-25 13:27 UTC - Pushed the fix of F7 from review 6507998110.
- 2026-12-25 13:27 UTC - Replied to F7 on its thread.
- 2026-12-25 13:28 UTC - `validate-audit-record.py` exited 0; resolved the thread of F7.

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

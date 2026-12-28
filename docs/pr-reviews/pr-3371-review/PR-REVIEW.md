---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3371 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3371.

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

F1 is the inline thread of review 6514329116 by `da2ce7`, an approval at head `758094fd3`; F2 and F3 are the nit and the suggestion of its body. The review of `claude[bot]` says automated review is disabled on forks. The comments of `coderabbitai[bot]` and `greptile-apps[bot]` have no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3371-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3371-f2 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3371-f3 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The decision of 2026-12-25 does not say where it was given

- PR number: 3371
- Source review ID: 6514329116
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3371#discussion_r5060439023
- Concern: The line added to decision 4 of the EPIC gives the date of the maintainer's decision and cites finding F7 of the review record of PR #3346, which only raises the question; it does not say where the decision was given.
- Solution: Named the place: the maintainer gave the decision in the session chat of the coordinator of the EPIC, as an answer to that finding.
- Current-tree verification: Read the last lines of decision 4 in `docs/issues/open/3194-sync-missing-issue-specs/EPIC.md`.
- Resolution reference: docs(issues): [#3194] say where the decision of 2026-12-25 was given
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3371#discussion_r5072807075

### F2 - "(author ...)" reads as the author of the pull request

- PR number: 3371
- Source review ID: 6514329116
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3371#pullrequestreview-6514329116
- Concern: In the notes of the two moved specs, "finished by PR #3190 (author josecelano-bot)" and "finished by PR #3251 (author da2ce7)" read as the authors of those pull requests, while the other copied specs use the words for the author of the issue.
- Solution: Moved the author next to the issue: "The issue (author ...) was closed on GitHub when it was copied, finished by PR #N." `gh-bot issue view` gives `da2ce7` as the author of #3069 and `josecelano-bot` as the author of #3058.
- Current-tree verification: Read the copied-spec note of both specs under `docs/issues/closed/`.
- Resolution reference: docs(issues): [#3194] clarify the notes of the two moved specs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3371#issuecomment-8147182851

### F3 - The #3069 spec does not say what "done" covers

- PR number: 3371
- Source review ID: 6514329116
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3371#pullrequestreview-6514329116
- Concern: PR #3251 corrected the trigger, but the tree records no upload run since, nor the lint step the issue proposes, so `status: done` claims more than the record shows.
- Solution: Said in the note what `done` means: it follows the state of the issue on GitHub, and the spec does not check what the finishing pull request changed. Copied specs are not reviewed against the code (decision 4 of the EPIC), so the note does not claim more. The same sentence went into the #3058 spec, whose note has the same shape.
- Current-tree verification: Read the copied-spec note of both specs under `docs/issues/closed/`.
- Resolution reference: docs(issues): [#3194] clarify the notes of the two moved specs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3371#issuecomment-8147182851

## Processing Log

- 2026-12-28 10:19 UTC - Started audit after review 6514329116 of `da2ce7` (2026-12-26 12:18 UTC) on head `758094fd3`; the maintainer asked in the session to fix it first. No reply had been posted yet. The `ACK`s of `da2ce7` (2026-12-26 12:18 UTC) and of the maintainer (2026-12-28 10:17 UTC) on `758094fd3` go stale with the next push.
- 2026-12-28 10:25 UTC - Pushed head `a8dc5030f` (the commits `docs(issues): [#3194] say where the decision of 2026-12-25 was given` and `docs(issues): [#3194] clarify the notes of the two moved specs`), added the audit sentence to the description, replied to F1 on its thread and to F2 and F3 in a PR comment, and recorded the URLs. The F1 thread is resolved after this record is pushed.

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

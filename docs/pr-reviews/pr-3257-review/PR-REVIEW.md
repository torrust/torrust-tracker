---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3257-review/PR-REVIEW.md. -->

# PR #3257 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3257.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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

<!-- Guidance omitted from an audit record; instantiate the heading and table below. -->

## Findings

F1 is the one finding of the review of CodeRabbit 6329224821 (COMMENTED, on the head with the
commit `chore(issues): archive closed issue #3175 spec to docs/issues/closed`). It is in the review
body under "Outside the diff", with no inline thread, so it has no thread to reply to or resolve.

F2 is the one inline finding of the review of CodeRabbit 6329415406 (COMMENTED, on the head with
the commit `docs(issues): [#3175] say in the #3163 spec that the ip spec is archived`).

F3 is the one inline finding of the review of CodeRabbit 6331748842 (COMMENTED, on the head with
the commit `docs(issues): [#3175] say in the #3163 spec that all three promoted specs are archived`).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3257-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3257-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3257-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The #3163 spec still says the `ip` spec is under `docs/issues/open/`

- PR number: 3257
- Source review ID: 6329224821
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3257#pullrequestreview-6329224821
- Concern: The sibling table of `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md` now links the archived `ip` spec, but the sentence after it (line 119) still says the `ip` spec is under `docs/issues/open/`.
- Solution: The sentence first said that the `num_want` spec is under `docs/issues/open/` and that the specs of the closed issues #3175 and #3169 are archived. After the rebase onto PR #3256, which archived the #3173 spec, it says that the three issues #3175, #3169 and #3173 are closed and their specs are archived under `docs/issues/closed/` (see F3).
- Current-tree verification: `docs/issues/closed/3175-align-ip-adr-with-rejecting-code/ISSUE.md`, `docs/issues/closed/3169-announce-port-zero-udp-http-parity/ISSUE.md` and `docs/issues/closed/3173-num-want-parity/ISSUE.md` exist; read the changed sentence against the table above it, which links all three under `docs/issues/closed/`.
- Resolution reference: docs(issues): [#3175] say in the #3163 spec that the ip spec is archived; docs(issues): [#3175] say in the #3163 spec that all three promoted specs are archived
- Follow-up PR URL: NA
- Reply URL: NA

### F2 - The audit record shortens the template's Status Values and Completion Rules

- PR number: 3257
- Source review ID: 6329415406
- Reviewer finding ID: 4912055944
- Source URL: https://github.com/torrust/torrust-tracker/pull/3257#discussion_r4912055944
- Concern: The Status Values and Completion Rules sections of this record leave out rules of `docs/templates/PR-REVIEW-TEMPLATE.md`: outdated threads, limited resolve permissions and consolidated responses.
- Solution: Both sections are copied verbatim from the template.
- Current-tree verification: the two sections of this record equal the same sections of `docs/templates/PR-REVIEW-TEMPLATE.md`, compared by a script that extracts each section from both files.
- Resolution reference: docs(pr-reviews): [PR 3257] add finding F2 and restore the template sections
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3257#discussion_r4912102246

### F3 - F1 still describes the #3173 spec as under `docs/issues/open/`

- PR number: 3257
- Source review ID: 6331748842
- Reviewer finding ID: 4913922396
- Source URL: https://github.com/torrust/torrust-tracker/pull/3257#discussion_r4913922396
- Concern: After the rebase, the #3173 spec is under `docs/issues/closed/` and the #3163 spec says all three sibling specs are archived, but F1's Solution and Current-tree verification still say the `num_want` spec is under `docs/issues/open/`.
- Solution: F1's Solution, Current-tree verification and Resolution reference now match the current tree; F1 stays `FIXED`.
- Current-tree verification: F1 names the three archived specs under `docs/issues/closed/` and both commits that changed the sentence; `docs/issues/open/3173-num-want-parity/` no longer exists.
- Resolution reference: docs(pr-reviews): [PR 3257] add finding F3 and bring F1 up to date after the rebase
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3257#discussion_r4913997035

## Processing Log

- 2026-12-14 10:59 UTC - Started audit. Added F1 (CodeRabbit, review 6329224821, a review-body finding outside the diff). It has no thread; the skill asks for a reply only on resolvable threads, so no PR comment is posted for it. The CodeRabbit issue comment 7696259570 is its walkthrough and holds no finding.
- 2026-12-14 11:10 UTC - Added F2 (CodeRabbit, review 6329415406) before the reply; the fix is in the same commit, because the fix is this record.
- 2026-12-14 11:14 UTC - The F2 fix and row were pushed (head after `docs(pr-reviews): [PR 3257] add finding F2 and restore the template sections`); replied to F2, recorded the reply URL, and `josecelano-bot` resolved its thread. A GraphQL refresh shows no unresolved review thread on the pull request.
- 2026-12-14 13:47 UTC - Rebased onto develop after PR #3256 archived the #3173 spec, and changed the #3163 sentence to say all three promoted specs are archived. Added F3 (CodeRabbit, review 6331748842) before the reply and brought F1 up to date in the same commit, because the fix is this record.
- 2026-12-14 13:51 UTC - The F3 fix was pushed (head after `docs(pr-reviews): [PR 3257] add finding F3 and bring F1 up to date after the rebase`); replied to F3, recorded the reply URL, and `josecelano-bot` resolved its thread. A GraphQL refresh shows no unresolved review thread on the pull request.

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

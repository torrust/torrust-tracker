---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3456 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3456>.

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

| Finding ID | Review finding reference   | Reviewer           | Severity         | Category      | Relationship | Disposition | Thread state |
| ---------- | -------------------------- | ------------------ | ---------------- | ------------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3456-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The guardrail row asks for a `BREAKING CHANGE` footer in the pull request title

- PR number: 3456
- Source review ID: 6564362331
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5101376388>
- Concern: The review-step row for `commit-changes` and `open-pull-request` in the Guardrails section of the EPIC specification asks for a `BREAKING CHANGE` footer in the pull request title, while `open-pull-request` requires a single-line title. The author of subissue 6 would carry conflicting instructions into the skills. The reviewer marked it `P2`; the severity here is inferred from that mark.
- Solution: The row now separates the two rules: `!` goes in the commit subject and in the pull request title, which stays a single line, and the `BREAKING CHANGE` footer goes in the commit message only.
- Current-tree verification: `grep -n 'BREAKING CHANGE' docs/issues/open/3455-release-roadmap-notes-and-changelog/EPIC.md` prints the row at line 212 with the new wording, and line 61, which only reports how many commits have the footer.
- Resolution reference: docs(issues): [#3455] keep the breaking-change footer out of the pull request title
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3456#discussion_r5101422684>

## Processing Log

- 2026-12-30 18:07 UTC - Review 6564362331 by `greptile-apps[bot]` on the commit `docs(issues): add issue specification for #3455`: one inline finding (F1). Its conversation comment <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8230037760> repeats F1 and holds no other request.
- 2026-12-30 18:09 UTC - Committed the fix of F1.
- 2026-12-30 18:12 UTC - Replied to F1 on its thread, after the fix was pushed, and resolved the thread `PRRT_kwDOGp2yqc7KkUyO` as the pull request author; a GraphQL read after it shows the thread resolved and no other thread.
- 2026-12-30 18:13 UTC - Started audit. Late start: the reply to F1 was posted before this record was created from the template.
- 2026-12-30 18:13 UTC - No finding in the other two items on the pull request: review 6564329448 by `claude[bot]` (<https://github.com/torrust/torrust-tracker/pull/3456#pullrequestreview-6564329448>) only says that automated review is disabled for a pull request from a fork, and the comment <https://github.com/torrust/torrust-tracker/pull/3456#issuecomment-8229960632> by `coderabbitai[bot]` only says that its review limit was reached.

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

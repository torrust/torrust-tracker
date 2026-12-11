---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3222-review/PR-REVIEW.md. -->

# PR #3222 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3222.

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

## Findings

One row for each independent concern, from the review of da2ce7 (review 6299760389).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3222-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3222-f2 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3222-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3222-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - T2 and the template scope bullet do not carry decision 9

- PR number: 3222
- Source review ID: 6299760389
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3222#discussion_r4888587555
- Concern: T2, the template bullet of In Scope and the Verified by of T1 omitted decision 9 and AC7 although T3 and AC7 carry it, and the description said T1 to T3 changed.
- Solution: T2 now lists the optional Decision history section and AC7 as its check, T1 lists AC7, and the template bullet names the Decision history placement.
- Current-tree verification: Read T1, T2, T3 and the In Scope bullets in the spec: decision 9 and AC7 appear in each.
- Resolution reference: docs(pr-reviews): [PR 3222] add review audit record
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3222#discussion_r4888667942

### F2 - `branch:` names the implementation branch, not the spec-only branch

- PR number: 3222
- Source review ID: 6299760389
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3222#discussion_r4888587565
- Concern: The frontmatter `branch:` was the implementation branch name; the create-issue skill sets the -spec branch for a spec-only PR.
- Solution: `branch:` is now `3186-maintain-adrs-by-amending-or-superseding-spec`.
- Current-tree verification: Read the frontmatter of the spec; `git branch --show-current` prints the same name.
- Resolution reference: docs(pr-reviews): [PR 3222] add review audit record
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3222#discussion_r4888668318

### F3 - "in this session" gives the confirmation no source a reader can find

- PR number: 3222
- Source review ID: 6299760389
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3222#discussion_r4888587577
- Concern: The confirmation of decisions 7 and 8 and decision 9 cited a session that no reader can find.
- Solution: A PR comment on #3222 quotes the maintainer's answer, and the spec cites its URL.
- Current-tree verification: Read decision 7 to 9 intro in the spec and the comment https://github.com/torrust/torrust-tracker/pull/3222#issuecomment-7622591907.
- Resolution reference: docs(pr-reviews): [PR 3222] add review audit record
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3222#discussion_r4888668676

### F4 - The records spec calls an open/ spec "the draft spec"

- PR number: 3222
- Source review ID: 6299760389
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3222#discussion_r4888587588
- Concern: The sentence called the moved spec a draft and kept a reason for a path that no longer holds.
- Solution: The sentence says "the spec" and links it.
- Current-tree verification: Read the sentence in docs/issues/drafts/repository-records-over-github-comments/ISSUE.md: it links ../../open/3186-.../ISSUE.md.
- Resolution reference: docs(pr-reviews): [PR 3222] add review audit record
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3222#discussion_r4888669100

## Processing Log

- 2026-12-11 13:52 UTC - Started audit before the first reply. Review 6299356915 by `claude[bot]` is not from a listed reviewer account and was not processed; the maintainer is told.
- 2026-12-11 13:52 UTC - CodeRabbit comment 7621815733 is a review-limit notice (no review was done) and carries no finding; the only review is da2ce7's.
- 2026-12-11 13:57 UTC - Fixes and this audit pushed (after "docs(pr-reviews): [PR 3222] add review audit record"); replied to F1 to F4 and recorded the reply URLs. The threads are resolved after the validator runs.
- 2026-12-11 13:59 UTC - Correction: the replies to F1 to F4 cite a commit subject that was never created (the first commit attempt failed and its staged fixes went into the audit commit). The Resolution reference of F1 to F4 was rewritten in place to "docs(pr-reviews): [PR 3222] add review audit record", and the PR conversation comment https://github.com/torrust/torrust-tracker/pull/3222#issuecomment-7622793899 states the correction for all four findings.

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

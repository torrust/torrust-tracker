---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3243-review/PR-REVIEW.md. -->

# PR #3243 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3243.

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

One row for each independent concern, from the review of da2ce7 (review 6305006673). `claude[bot]` review 6304410718 is not from a listed reviewer and is not processed.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3243-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3243-f2 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3243-f3 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The acceptance ticks cite only a chat request

- PR number: 3243
- Source review ID: 6305006673
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3243#discussion_r4892719439
- Concern: The reviewer checkpoint and the seven DONE rows were set by the implementing agent, and the entry cited only a chat request that a later reader cannot check.
- Solution: The 18:38 entry now says it was the implementing agent's check and cites the maintainer's ACK of the merged head of PR 3228 and da2ce7's recomputation in review 6305006673; the other statements of the entry are unchanged.
- Current-tree verification: Read the 18:38 entry in the spec: it carries both links. The statuses were not changed, since da2ce7 recomputed AC1 to AC7 and found each met.
- Resolution reference: docs(issues): [#3186] cite the acceptance verification records and tighten the log
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3243#discussion_r4892854046

### F2 - The new entry is appended after a blank line

- PR number: 3243
- Source review ID: 6305006673
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3243#discussion_r4892719456
- Concern: The progress log was a loose list; one line per update is the template form.
- Solution: The blank lines between the entries from 17:26 on are removed, and the new entry follows directly.
- Current-tree verification: Read the Progress Log of the spec: no blank line between the entries.
- Resolution reference: docs(issues): [#3186] cite the acceptance verification records and tighten the log
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3243#discussion_r4892854450

### F3 - The title carries [#3186] for an issue the PR neither implements nor closes

- PR number: 3243
- Source review ID: 6305006673
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3243#pullrequestreview-6305006673
- Concern: open-pull-request keeps an already-closed issue that the PR neither implements nor closes out of the title.
- Solution: The PR title is now "docs(issues): record the acceptance verification of the ADR maintenance spec". The commit subject keeps its form; the merge tool uses the title.
- Current-tree verification: Read the PR title on GitHub after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3243#issuecomment-7632240066
- Follow-up PR URL: NA
- Reply URL: N/A

## Processing Log

- 2026-12-11 19:27 UTC - Started the audit before the first reply. `claude[bot]` review 6304410718 is not from a listed reviewer and was not processed. The maintainer and da2ce7 had posted `ACK d3ac18a48` at the previous head; the fix push makes those ACKs stale and the maintainer is told.

- 2026-12-11 19:32 UTC - Fixes and this audit were pushed (after "docs(pr-reviews): [PR 3243] add review audit record"); replied on F1 and F2, edited the PR title for F3 and posted the PR comment; recorded the reply URLs. The threads are resolved after the validator runs.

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

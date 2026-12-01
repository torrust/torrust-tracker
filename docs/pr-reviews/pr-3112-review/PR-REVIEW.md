---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3112 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3112.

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

Findings F1 and F2 come from review 6135399132 by `coderabbitai[bot]` (COMMENTED, submitted 2026-12-01T16:24:57Z) on the head whose last commit is `docs(issues): [#2904] record the passed task review of T11 and tick AC9`, two inline comments:

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3112-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | OPEN |
| F2 | review-finding:pr-3112-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | OPEN |

## Finding Details

### F1 - AC9 counts a pull request that the review handler did not run

- PR number: 3112
- Source review ID: 6135399132
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757318076
- Concern: AC9 and M6 count the first three pull requests handled by `pr-review-handler`, but #3049 had no round run by that agent (a `general-purpose` agent ran its first three rounds, the owning session the rest), and the progress entry of 2026-11-25 13:47 UTC says the agent ran round 2 of #3049. The reviewer asks for a maintainer decision that counts substitute rounds, with its scope, or a count limited to pull requests the agent handled.
- Solution: The finding is valid. The maintainer decided on 2026-12-01 to keep #2963, #3002 and #3049, with the scope stated in V6 (the agent ran 7 of the 16 rounds), as long as the rounds of later pull requests can be measured again. V6 records the decision and a "Measuring again" method; the progress entry of 2026-11-25 13:47 UTC now names the `general-purpose` agent, and a new entry records the decision.
- Current-tree verification: `git grep -n "pr-review-handler" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md` shows the entry of 2026-11-25 13:47 UTC naming the `general-purpose` agent; V6 has the maintainer's decision and the section "Measuring again"
- Resolution reference: docs(issues): [#2904] record the decision on the scope of the review-round count and correct its comparison
- Follow-up PR URL: N/A
- Reply URL: PENDING

### F2 - The comparison with the baseline is wrong

- PR number: 3112
- Source review ID: 6135399132
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3112#discussion_r4757318088
- Concern: V6 says the reviews with a `FIXED` finding are not lower for every pull request, but 5, 17 and 10 are all lower than the baseline's 19.
- Solution: The sentence now says all three counts are lower than 19 and that #3002's 17 is close to it, with the reason.
- Current-tree verification: `grep -n "lower than the baseline" docs/issues/open/2904-2003-migrate-custom-agents-to-claude-code/manual-verification-evidence.md` finds the corrected sentence
- Resolution reference: docs(issues): [#2904] record the decision on the scope of the review-round count and correct its comparison
- Follow-up PR URL: N/A
- Reply URL: PENDING

## Processing Log

- 2026-12-01 16:48 UTC - Started audit. Review 6135399132 of `coderabbitai[bot]` (two inline comments, F1 and F2) on the head named above; a listing of the reviews showed no other review with a finding (the `claude[bot]` review says automated review is disabled on fork pull requests). F1 waited on the maintainer's decision, given in this session; both fixes are committed locally and go out with one push, followed by the replies.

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

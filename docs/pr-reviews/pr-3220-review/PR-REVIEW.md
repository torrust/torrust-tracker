---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
    - docs/issues/open/2986-replace-testenv-listener-start-sleep/ISSUE.md
---

<!-- skill-link: process-pr-review -->

# PR #3220 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3220.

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

F1 comes from the CodeRabbit review 6298877393 on the first head of the PR. `claude[bot]` posted
review 6298805363, an automated-review-disabled notice for fork PRs with no finding; it is not a
listed reviewer and was not processed.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3220-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The polling helper can accept success after its deadline

- PR number: 3220
- Source review ID: 6298877393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4887885488
- Concern: `condition_holds_within_deadline` checks the deadline only after a failed condition, so a condition that turns true during the last 10 ms sleep returns `true` after the five seconds, and the awaited reads of the condition are not bounded by the deadline.
- Solution: The whole polling loop now runs under one `tokio::time::timeout` of five seconds, so a condition that holds only after the deadline counts as not held and the awaited reads are bounded too.
- Current-tree verification: Read `condition_holds_within_deadline` in `packages/tracker-core/tests/integration.rs` after the change; `cargo clippy -p torrust-tracker-core --tests` is clean and `cargo test -p torrust-tracker-core --test integration` passed 16 tests twice.
- Resolution reference: test(tracker-core): [#2986] bound the whole listener wait of the new test by one deadline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4887948657

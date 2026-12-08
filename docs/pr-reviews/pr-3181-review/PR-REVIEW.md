---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3181-review/PR-REVIEW.md. -->

# PR #3181 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3181.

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

One row for each independent concern, from the inline comments of the review `coderabbitai[bot]` submitted at 2026-12-08 19:19 UTC.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3181-f1 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3181-f2 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3181-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3181-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Resolve the rejection-counter dependency

- PR number: 3181
- Source review ID: 6247776868
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3181#discussion_r4846352616
- Concern: The plan adds rejections but excludes the metric (ADR agreement 5); gate the fix on the counter work, include counting, or amend the ADR.
- Solution: The spec now states the decision (not gated, no amendment): it says the counter issue owns agreement 5 for all rejections, existing ones are uncounted the same way, and the fix gives the counter something to count. Risk and counter-interaction sections updated. Of the reviewer's three options, the fix is a recorded decision that the counter is not a gate; the spec does not include counting and proposes no amendment.
- Current-tree verification: Read the "Does the rejection counter work interact?" section of `ISSUE.md` on the pushed head: it states the counter is not a gate and proposes no amendment.
- Resolution reference: docs(issues): [review] fix: the percent-escape spec answers the four CodeRabbit findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3181#discussion_r4846442485

### F2 - Add the required test-development loop

- PR number: 3181
- Source review ID: 6247776868
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3181#discussion_r4846352635
- Concern: T2 bundled the regression tests with no recorded design review per increment and no maintainer-review stop.
- Solution: T2 is now incremental with a recorded prose-first Arrange-Act-Assert design review per increment and a maintainer-review stop before the fix; the Regression Test Strategy and Commit Points say the same.
- Current-tree verification: Read T2, the Commit Points row and the Regression Test Strategy in `ISSUE.md` on the pushed head: all three carry the design review and the maintainer stop.
- Resolution reference: docs(issues): [review] fix: the percent-escape spec answers the four CodeRabbit findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3181#discussion_r4846442990

### F3 - Define the completion-review decision

- PR number: 3181
- Source review ID: 6247776868
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3181#discussion_r4846352643
- Concern: The Implementation Completion Review did not say when a retrospective is created or why none is needed.
- Solution: The section names both outcomes: create `implementation-retrospective.md` for lessons, material design changes or deviations, otherwise a progress-log entry saying why none was needed.
- Current-tree verification: Read the Implementation Completion Review section on the pushed head: both outcomes are named.
- Resolution reference: docs(issues): [review] fix: the percent-escape spec answers the four CodeRabbit findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3181#discussion_r4846443457

### F4 - Require the zero-count scrape entry in the recheck

- PR number: 3181
- Source review ID: 6247776868
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3181#discussion_r4846352656
- Concern: V2 accepted "no entry" for the scrape of step 2, which would let a fix that drops valid scrape results pass.
- Solution: V2 and M2 require an entry for that info-hash with complete 0. Verified in `packages/tracker-core/src/scrape_handler.rs` that an unknown hash gets `SwarmMetadata::zeroed()`.
- Current-tree verification: Read V2 and M2 on the pushed head: the zero-count entry is required; `scrape_handler.rs` line 178 uses `SwarmMetadata::zeroed()` for an unknown hash.
- Resolution reference: docs(issues): [review] fix: the percent-escape spec answers the four CodeRabbit findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3181#discussion_r4846444095

## Processing Log

- 2026-12-08 19:25 UTC - Started audit before replying. Review 6247776868 of `coderabbitai[bot]` (COMMENTED, 4 inline findings, head `e94a309d9`) reported by the poller at 2026-12-08 19:19 UTC. The `claude[bot]` review (fork, automated review disabled) is not from a listed reviewer and was not processed; the CodeRabbit issue comment 7528106849 is its walkthrough with no finding.
- 2026-12-08 19:33 UTC - Pushed the fixes (`a4371c8f5` head with the audit), replied on the four threads (reply URLs above) and resolved them: F1 by me, F2 to F4 had already been resolved by CodeRabbit. GraphQL review threads show no unresolved thread.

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

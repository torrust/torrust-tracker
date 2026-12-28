---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3400 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3400.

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

F1, F2 and F3 are the three findings in the body of review 6534496521 by `coderabbitai[bot]`, at the head whose last commit is "docs(issues): record the spec-only PR in the #3398 specification". The review has no inline thread. The first comment of `greptile-apps[bot]` has no finding. F4 is the inline thread of its review 6534663476, at the head whose last commit is "docs(pr-reviews): add the review audit of PR 3400". Review 6534411884 by `claude[bot]` has no finding: its body is a notice that automated review is disabled for a pull request from a fork.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3400-f1 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3400-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3400-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3400-f4 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The note for T1 lets the boolean case assert only on `kind`, against AC2

- PR number: 3400
- Source review ID: 6534496521
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3400#pullrequestreview-6534496521
- Concern: AC2 requires the invalid value to be absent from the full `Debug` output, while the note for T1 allows the boolean case to assert only on the `kind`. The reviewer asks to say that `emitted: Some(true)` is metadata and not the supplied value, and to keep full-output assertions with values that cannot collide.
- Solution: AC2 now says that text `figment` prints about a provider is not the configured value, and that the tests use values this text cannot contain, except the boolean case. The note for T1 says that every case other than the boolean one keeps the assertions on the full `Display` and the full `Debug`, and that the boolean case asserts on the full `Display` and on the `Debug` of the `kind`, because a boolean has no value that cannot collide with `emitted: Some(true)`.
- Current-tree verification: Read the note for T1 and AC2 in `docs/issues/open/3398-migrate-configuration-to-figment-0-11/ISSUE.md`.
- Resolution reference: docs(issues): clarify how the boolean case meets the full-output criterion of #3398
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3400#issuecomment-8159910985

### F2 - Scenario M4 names no override and no way to observe it

- PR number: 3400
- Source review ID: 6534496521
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3400#pullrequestreview-6534496521
- Concern: M4 does not say which override is set or how to see that it was applied.
- Solution: M4 now names the command, with `TORRUST_TRACKER_CONFIG_OVERRIDE_HEALTH_CHECK_API__BIND_ADDRESS=127.0.0.1:1399`, the check `curl -i http://127.0.0.1:1399/health_check`, and the expected `200` on the overridden port. The scenario is planned and was not run.
- Current-tree verification: Read the M4 row in `docs/issues/open/3398-migrate-configuration-to-figment-0-11/ISSUE.md`; `grep -rn '"/health_check"' packages/*/src` shows the route in `packages/axum-health-check-api-server/src/server.rs`.
- Resolution reference: docs(issues): name the override and its check in manual scenario M4 of #3398
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3400#issuecomment-8159910985

### F3 - The reproduction of the array-form gap was not recorded before the spec review

- PR number: 3400
- Source review ID: 6534496521
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3400#pullrequestreview-6534496521
- Concern: The specification treats the array form of `core.database` as bug work, and the bug-fix process requires a real-artifact reproduction recorded in `manual-verification-evidence.md` before the maintainer reviews the spec. The issue folder held only `ISSUE.md` and the approval checkbox was already ticked.
- Solution: Ran the tracker binary built from `develop` with `core.database` written as an array and recorded the command, the times, the output and the outcome (reproduced) in section V0 of `manual-verification-evidence.md`. The Bug-Fix Process section points to it. The progress log says that the reproduction was recorded after the maintainer's approval and that the defect had only been seen through `Configuration::load` in a temporary test before.
- Current-tree verification: Read `docs/issues/open/3398-migrate-configuration-to-figment-0-11/manual-verification-evidence.md`, and the Bug-Fix Process section and the last progress-log entry of `docs/issues/open/3398-migrate-configuration-to-figment-0-11/ISSUE.md`.
- Resolution reference: docs(issues): record the reproduction of the array-form database gap for #3398
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3400#issuecomment-8159910985

### F4 - The audit skipped the `claude[bot]` review because of its author

- PR number: 3400
- Source review ID: 6534663476
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3400#discussion_r5077354621
- Concern: The audit said that review 6534411884 was not processed because it came from `claude[bot]`. `AGENTS.md` requires processing every review, whoever wrote it, and telling the maintainer does not record an exception.
- Solution: Read the review. Its body is a notice that automated review is disabled for a pull request from a fork, and it has no finding. The Findings introduction now says that instead of saying the review was not processed.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3400/reviews/6534411884 --jq .body` printed the notice; read the Findings introduction of this record.
- Resolution reference: docs(pr-reviews): say what the claude[bot] review of PR 3400 holds
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3400#discussion_r5077394123

## Processing Log

- 2026-12-28 18:20 UTC - Started audit, late: the consolidated reply was posted before this record existed. Review 6534496521 (`coderabbitai[bot]`, submitted 2026-12-28T18:10:54Z) has three findings in its body; a GraphQL query of the review threads returned `totalCount: 0`. The three fixes were pushed (last commit date 2026-12-28T18:16:02Z) and the reply https://github.com/torrust/torrust-tracker/pull/3400#issuecomment-8159910985 was created at 2026-12-28T18:19:20Z.
- 2026-12-28 18:30 UTC - Review 6534663476 (`greptile-apps[bot]`, submitted 2026-12-28T18:26:23Z) has one inline thread, F4. The fix was pushed (commit date 2026-12-28T18:27:24Z), the reply was created at 2026-12-28T18:30:31Z, and the `resolveReviewThread` mutation returned `isResolved: true`.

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

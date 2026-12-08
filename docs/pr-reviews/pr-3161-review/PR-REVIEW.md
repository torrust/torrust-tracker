---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3161-review/PR-REVIEW.md. -->

# PR #3161 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3161.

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

One row for each independent concern, from the inline comments of the review `da2ce7` submitted at 2026-12-03 13:35 UTC.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3161-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3161-f2 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3161-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3161-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3161-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3161-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The final independent task review was optional in the plan

- PR number: 3161
- Source review ID: 6170817751
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4785458599
- Concern: The plan said "(if used)" for independent reviewer reports and neither T6 nor the S5 row scheduled the task review that `create-issue` requires.
- Solution: T6, the S5 row and the workflow checkpoint now schedule the independent task review (`review-task` skill, `task-reviewer` agent) of the completed issue, and "(if used)" is gone.
- Current-tree verification: Read the T6 row, the S5 row and the checkpoint in `ISSUE.md` on the pushed head: all three name the task review.
- Resolution reference: docs(issues): [review] fix: the independent task review is scheduled in T6 and S5 in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845607300

### F2 - The package has 14 doctests, not 12

- PR number: 3161
- Source review ID: 6170817751
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4785458613
- Concern: The spec and `coverage-evidence.md` said 12 doctests; two `compile_fail` examples are run and counted too.
- Solution: Both documents now say 14 doctests (12 plain, 2 `compile_fail`).
- Current-tree verification: Counted 14 `rust` doc-code blocks in `packages/http-protocol/src` and ran `cargo test --doc` (stable Rust): 12 passed, 2 passed.
- Resolution reference: docs(issues): [review] fix: the package has 14 doctests in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845606794

### F3 - announce.rs sat in two ledger rows

- PR number: 3161
- Source review ID: 6170817751
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4785458628
- Concern: Row 1 and row 5 both named `announce.rs`, so "each once" did not hold, and row 5's figure is `scrape_builder.rs` alone.
- Solution: Row 1 covers the whole of `announce.rs` (S1 and S2); row 5 is `scrape_builder.rs` only.
- Current-tree verification: Read ledger rows 1 and 5 on the pushed head: `announce.rs` appears once, and row 5's 24 / 69 is the figure of `scrape_builder.rs`.
- Resolution reference: docs(issues): [review] fix: announce.rs is one ledger row in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845608455

### F4 - Two findings came from reading the code, not from a probe

- PR number: 3161
- Source review ID: 6170817751
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4785458645
- Concern: The register lead-in and the progress log said all six findings were probed with a throwaway test; F3 and F6 came from code reading.
- Solution: The lead-in and the progress log now name which findings were probed (F1, F2, F4, F5) and which were read from the code (F3, F6). The PR description had the same claim and was corrected through the GitHub API.
- Current-tree verification: Read the register lead-in and the progress-log entry on the pushed head, and the PR body on GitHub: all three agree with the evidence column.
- Resolution reference: docs(issues): [review] fix: the findings register names how each finding was probed in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845606198

### F5 - The S0 row named a step that does not update the EPIC

- PR number: 3161
- Source review ID: 6170817751
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4785458659
- Concern: The S0 row pointed to `create-issue` for the EPIC row and baseline update, but that step only moves the folder and updates `spec-path`.
- Solution: The S0 row now says the issue's row is added to the EPIC subissue table and to its Package Coverage Tracking tables, and that only the move to `open/` is `create-issue` step 4.
- Current-tree verification: Read the S0 row on the pushed head.
- Resolution reference: docs(issues): [review] fix: the S0 row names where the EPIC update lands in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845607910

### F6 - QueryBuilder is not used by the tracker client

- PR number: 3161
- Source review ID: 6170817751
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4785458668
- Concern: The sentence said `scrape_builder::QueryBuilder` is public API used by `tracker-client`; the client uses `scrape_builder::Query`.
- Solution: The sentence names `scrape_builder::Query` as the client-used type and says `QueryBuilder` is used only by the `axum-http-server` tests.
- Current-tree verification: Searched the workspace for `QueryBuilder`: outside `http-protocol` it appears only in `packages/axum-http-server/tests/` (and unrelated `sqlx` types).
- Resolution reference: docs(issues): [review] fix: the scrape builder used by the client is Query in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845605643

## Processing Log

- 2026-12-08 18:30 UTC - Started audit. Late start: the replies to F1 to F6 were posted (18:24 UTC) and the threads resolved before this record existed; it is created now from the template and the reply URLs are filled in from GitHub.
- 2026-12-08 18:30 UTC - The review of `da2ce7` (APPROVED, with an `ACK` comment for head `7496ba1ae`) was submitted on 2026-12-03 at 13:35 UTC. The poller reported it that day, but the session did not read the result until 2026-12-08, so the findings waited five days. The fixes are pushed on this branch; the head changed, so the `ACK` names a commit that is no longer the head and needs a new one.
- 2026-12-08 18:30 UTC - Review `claude[bot]` (2026-12-03 13:11 UTC, "automated review is disabled for forks") is not from a listed reviewer account and was not processed; the maintainer was told. CodeRabbit comment 7379444075 is a rate-limit notice with no finding.
- 2026-12-08 18:30 UTC - The PR description carried the same all-probed claim as F4; it was corrected through the GitHub API (`gh pr edit` fails with this token's scopes).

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

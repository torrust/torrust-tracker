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

One row for each independent concern: F1 to F6 from the inline comments of the review `da2ce7` submitted at 2026-12-03 13:35 UTC, F7 to F12 from the inline comments of the review `coderabbitai[bot]` submitted at 2026-12-08 18:37 UTC (review 6247029321). F13 from the review `coderabbitai[bot]` submitted at 2026-12-09 13:42 UTC (review 6261303459).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3161-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3161-f2 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3161-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3161-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3161-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3161-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3161-f7 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3161-f8 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3161-f9 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3161-f10 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3161-f11 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3161-f12 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3161-f13 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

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

### F7 - The coverage evidence did not show how the package totals are computed

- PR number: 3161
- Source review ID: 6247029321
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845778216
- Concern: The evidence said the figures are filtered to `packages/http-protocol/src/` but did not show the filter or the sum, so the tables could not be reproduced from `unit.json` and `aggregate.json`.
- Solution: `coverage-evidence.md` now states that each total is the sum of the per-file summaries under `packages/http-protocol/src/` (in-file test helpers included) and gives the `jq` command with its output.
- Current-tree verification: Ran the documented `jq` command on both kept reports: both print 15 files, 1221/1500 lines, 1342/1647 regions, 178/228 functions, the table values.
- Resolution reference: docs(issues): [review] fix: the coverage evidence shows how the package totals are computed in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4857260278

### F8 - The per-file workflow lacked the per-increment design review

- PR number: 3161
- Source review ID: 6247029321
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845778226
- Concern: `create-issue` requires an explicit design review after focused validation and before maintainer review and commit for each test-producing increment, recorded; the spec only recorded an AAA review.
- Solution: The Per-File Workflow now requires, for each increment, the design review after focused validation and before the next increment, the maintainer review and the commit, with its result in the decision record, and names what it confirms.
- Current-tree verification: Read the Per-File Workflow in `ISSUE.md` against `.claude/skills/create-issue/SKILL.md` (the test-development loop paragraph): every required element is named.
- Resolution reference: docs(issues): [review] fix: each test increment gets a recorded design review in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4857261059

### F9 - M1 expected messages that name a rule for every case

- PR number: 3161
- Source review ID: 6247029321
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845778232
- Concern: M1 expected every `failure reason` to name the parameter and the rule, but only the `info_hash` text names a rule, and the no-query reply was not stated.
- Solution: The M1 Expected column lists the current text of each case, including the no-query reply, and says to re-read the code when M1 runs (#3181 may change the `info_hash` text).
- Current-tree verification: Read `ParseAnnounceQueryError`, `From<ParseAnnounceQueryError> for responses::error::Error` and the `axum-http-server` announce extractor; `git diff` against `torrust/develop` `e15b11cd0` shows no change to them.
- Resolution reference: docs(issues): [review] fix: M1 expects the current rejection texts in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4857261765

### F10 - QuickCheck 1.1.0 does not print a seed

- PR number: 3161
- Source review ID: 6247029321
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845778246
- Concern: The Risks entry said a `quickcheck` failure prints its seed; the locked 1.1.0 prints only the shrunk arguments, so the original run cannot be replayed from its output.
- Solution: The Risks entry says the shrunk failing input is recorded in the decision record and added as a unit test, and no longer mentions a seed.
- Current-tree verification: `Cargo.lock` locks `quickcheck` 1.1.0; its `src/tester.rs` failure message is `[quickcheck] TEST FAILED. <arguments>` and it reads no seed variable.
- Resolution reference: docs(issues): [review] fix: a property-test failure is reproduced from its shrunk input in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4857262575

### F11 - The Processing Log start time was later than the record's commit

- PR number: 3161
- Source review ID: 6247029321
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845778254
- Concern: The first four Processing Log entries say 18:30 UTC, but the commit that adds the record is dated 2026-12-08 18:26:12 UTC.
- Solution: A correction entry is appended to the Processing Log: the 18:30 UTC stamps were estimated, not read from the clock; the audit was written between the replies (18:24 UTC) and the commit (18:26 UTC). The original entries are kept, as the skill requires for a log.
- Current-tree verification: `git log -1 --format=%ci 70a471bde` prints 2026-12-08 18:26:12 +0000; the reply comments are dated 18:24 UTC.
- Resolution reference: docs(pr-reviews): audit round 2 of the review of PR 3161
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4857263806

### F12 - The log cited a PR-branch commit as the ACK target

- PR number: 3161
- Source review ID: 6247029321
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4845778260
- Concern: The second Processing Log entry names the ACK target by the branch SHA `7496ba1ae`, which a rebase could make stale; the skill asks for a durable reference.
- Solution: A correction entry is appended to the Processing Log naming the reviewed version by its commit subject and the review URL; the original entry is kept.
- Current-tree verification: `process-pr-review` step 6 says to cite the commit subject, not a branch SHA; the ACK target's subject is `docs(issues): draft spec to add tests to the http-protocol package`.
- Resolution reference: docs(pr-reviews): audit round 2 of the review of PR 3161
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4857264643

### F13 - Q3 left the accepted F5 values with no test and no owner

- PR number: 3161
- Source review ID: 6261303459
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4857370910
- Concern: The coverage objective needs a unit test or an owner-based reason for every highest-risk decision, but Q3 said no test pins F5, while the leading `+` and leading zeros are accepted with no owner (the rejection counter is a trigger, not an owner).
- Solution: The maintainer decided those values are accepted as is, which is a recorded decision, so Q3, the F5 row, the S1 row and the Risks entry now say S1 tests them as accepted; F1 to F4 and duplicate parameters stay untested until their owners decide.
- Current-tree verification: Read the coverage objective, the F5 row, Q3, S1, AC (a test may pin reported behavior only with a recorded maintainer decision) and Risks in `ISSUE.md`: they now agree.
- Resolution reference: docs(issues): [review] fix: S1 tests the F5 values decided as accepted in the http-protocol tests spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3161#discussion_r4857441569

## Processing Log

- 2026-12-08 18:30 UTC - Started audit. Late start: the replies to F1 to F6 were posted (18:24 UTC) and the threads resolved before this record existed; it is created now from the template and the reply URLs are filled in from GitHub.
- 2026-12-08 18:30 UTC - The review of `da2ce7` (APPROVED, with an `ACK` comment for head `7496ba1ae`) was submitted on 2026-12-03 at 13:35 UTC. The poller reported it that day, but the session did not read the result until 2026-12-08, so the findings waited five days. The fixes are pushed on this branch; the head changed, so the `ACK` names a commit that is no longer the head and needs a new one.
- 2026-12-08 18:30 UTC - Review `claude[bot]` (2026-12-03 13:11 UTC, "automated review is disabled for forks") is not from a listed reviewer account and was not processed; the maintainer was told. CodeRabbit comment 7379444075 is a rate-limit notice with no finding.
- 2026-12-08 18:30 UTC - The PR description carried the same all-probed claim as F4; it was corrected through the GitHub API (`gh pr edit` fails with this token's scopes).
- 2026-12-09 13:30 UTC - Started round 2. The review `coderabbitai[bot]` 6247029321 (2026-12-08 18:37 UTC, at the previous audit head) was missed: after the push of the next head (subject `docs(issues): record the maintainer's answers and the follow-up owners in the http-protocol tests spec`) the poller was restarted with `--since` set to the restart time instead of the last processed event, so the earlier review fell outside its window. It was found on 2026-12-09 when the maintainer asked whether the PR was ready; the maintainer's `ACK` on the later head was given before these findings were handled.
- 2026-12-09 13:30 UTC - Correction to the first four entries above: their 18:30 UTC stamps were estimated, not read from the clock. The record was written after the replies (18:24 UTC) and committed at 18:26 UTC (F11).
- 2026-12-09 13:30 UTC - Correction to the second entry above: the `ACK` of `da2ce7` was for the head whose subject is `docs(issues): draft spec to add tests to the http-protocol package`, review https://github.com/torrust/torrust-tracker/pull/3161#pullrequestreview-6170817751 (F12).
- 2026-12-09 13:30 UTC - Review `da2ce7` 6247124717 (2026-12-08 18:43 UTC, at the previous audit head) has no inline comments and no findings; GitHub shows it dismissed by a later push. Its `ACK` comment names a head that is no longer current.
- 2026-12-09 13:44 UTC - Round 3: the poller (restarted from the last processed event) reported review 6261303459 of `coderabbitai[bot]` at head `docs(pr-reviews): add the round 2 reply URLs to the audit of PR 3161`, one finding (F13). The three `josecelano-bot` reviews of 2026-12-09 13:33 UTC are the round 2 thread replies.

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

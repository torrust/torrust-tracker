---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3232-review/PR-REVIEW.md. -->

# PR #3232 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3232.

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

One row for each inline finding of the review of da2ce7 (review 6303953217, APPROVED, on the head
with the commit `docs(issues): [#3175] mark T3 done after the maintainer's review of the added test`).
Its body summarizes the change and the checks and repeats the six findings; it holds no other
actionable assertion. The issue comment 7630195538 of da2ce7 is an `ACK` with no request, and the
issue comment 7630522732 is the bot's own record of the maintainer's T3 review; neither gets a row.

F7 is the one inline finding of the review of CodeRabbit (review 6304500048, COMMENTED) on the
head with the commit `docs(pr-reviews): [PR 3232] record the reply URLs and resolved threads`; its
body only repeats that finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3232-f1 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3232-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3232-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3232-f4 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3232-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3232-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3232-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The evidence file records no test output and only a summary of the recheck

- PR number: 3232
- Source review ID: 6303953217
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4891875399
- Concern: The evidence file held no red or green run of the regression tests and no per-test design review, R1 kept a decoded table instead of the printed output, and R1's environment line dropped the toolchain.
- Solution: Ran the red run (only the production change of `select_peer_ip_with_policy` reverted, then restored) and the green run of the unit test and of the `peer_ip` contract tests, and recorded both as printed, with the toolchain, in the new section RT1; added the prose-first Arrange-Act-Assert review of the two added tests; R1 now holds the raw output of its run and says that it did not record its toolchain.
- Current-tree verification: Read `manual-verification-evidence.md`: RT1 shows the red runs failing (2 unit cases, 2 contract tests) and the green runs passing; `git diff` was empty after restoring `packages/http-core/src/services/announce.rs`; R1 holds the raw output.
- Resolution reference: docs(issues): [#3175] record the red and green test runs and the raw output of R1
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4892178384

### F2 - The ADR index row summarizes a decision that its ADR does not contain

- PR number: 3232
- Source review ID: 6303953217
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4891875406
- Concern: The `ip` row of `docs/adrs/index.md` stated the new behavior while the linked ADR and the #2842 inventory row still say the opposite until the amendment of T2.
- Solution: Restored the row to its text at the merge base; the spec moves the row from T4 to T2, which amends the ADR and the row together, and notes that the T4 search still finds the row and both ADRs until T2.
- Current-tree verification: `git diff 84799a430 -- docs/adrs/index.md` prints nothing; T2, T4 and the Scope bullet of the spec name the move.
- Resolution reference: docs(adrs): [#3175] keep the ip row of the ADR index until the amendment
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4892178764

### F3 - T3 is marked done on a review that nothing outside the session records

- PR number: 3232
- Source review ID: 6303953217
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4891875413
- Concern: T3 was marked done on a maintainer review cited only as given in the session, and the log did not say that the contract-test commit came before that review.
- Solution: The progress-log entry of 2026-12-11 13:30 UTC now says the contract test was committed before the maintainer's review and cites PR comment https://github.com/torrust/torrust-tracker/pull/3232#issuecomment-7630522732, which records it; a correcting entry names the in-place edit.
- Current-tree verification: Read the progress log of the spec: the 13:30 entry cites issue comment 7630522732 and the new correction entry states the order commit, R1, review.
- Resolution reference: docs(issues): [#3175] cite the record of the T3 review and name the real E2E job
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4892179114

### F4 - T6 and the frontmatter do not match the state at this head

- PR number: 3232
- Source review ID: 6303953217
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4891875423
- Concern: T6's expected output claimed the qBittorrent E2E jobs pass, which its commit cannot show; AC6 named the `docker-e2e` job of `testing.yaml`, skipped for pull requests into `develop`; the frontmatter still said `status: planned` and an old `last-updated-utc`.
- Solution: Frontmatter `status: in-progress` and a current `last-updated-utc`; T6 says the E2E jobs are checked on the implementation PR (AC6); AC6, the Verification Plan and the Decision bullet name the `Test (Docker)` job of `.github/workflows/container.yaml`.
- Current-tree verification: `grep -n qbittorrent .github/workflows/container.yaml` lists the three qBittorrent steps in the `Test (Docker)` job; the `if:` of `docker-e2e` in `testing.yaml` excludes pull requests into `develop` and `main`; read the frontmatter, T6, AC6 and the Verification Plan.
- Resolution reference: docs(issues): [#3175] cite the record of the T3 review and name the real E2E job
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4892179502

### F5 - The protocol-crate docs that T6 names are unchanged

- PR number: 3232
- Source review ID: 6303953217
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4891875431
- Concern: T6 named the doc comment of `PeerIp::Empty`, which stayed unchanged, and the `Announce` doc said "without silently ignoring non-empty values", which read as if an empty value might be ignored.
- Solution: The `Announce` doc says the `ip` field keeps its raw state (absent, empty, literal, DNS name or invalid), holds no policy, and that no value is ignored silently; the T6 note says why `PeerIp::Empty` stays neutral (the protocol crate holds no policy; the behavior is documented at the service).
- Current-tree verification: Read `packages/http-protocol/src/v1/requests/announce.rs` above `pub struct Announce` and the T6 row of the spec.
- Resolution reference: docs(http-protocol): [#3175] say the announce ip field keeps its raw state for the service
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4892179877

### F6 - The absent case leaves out the loopback replacement

- PR number: 3232
- Source review ID: 6303953217
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4891875440
- Concern: The crate notice for an absent `ip` stopped at the connection or `X-Forwarded-For` address and left out the replacement of a loopback address by `network.external_ip`.
- Solution: Added the clause: the tracker replaces a loopback address with the listener's `network.external_ip` when it is set.
- Current-tree verification: Read the `ip` notice in `packages/axum-http-server/src/lib.rs` and `external_ip_for_loopback_connection` in `packages/http-core/src/services/announce.rs`, which takes `external_ip` from the HTTP tracker's `network.external_ip`.
- Resolution reference: docs(axum-http-server): [#3175] name the loopback replacement for an absent ip
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4892180252

### F7 - T5 is marked done before the final recheck after the amendment

- PR number: 3232
- Source review ID: 6304500048
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4892306101
- Concern: The spec makes the run of M1a and M1b after the ADR amendment the final recheck, but T5 was marked done on R1, which ran before the amendment, and R1 said it needed no repeat.
- Solution: T5 is IN_PROGRESS: R1 (2026-12-11, before the amendment) is the recheck of the code change, and M1a and M1b are repeated as R2 after T2 lands, in the PR of T2. The M1a and M1b rows say "R1 done, R2 after T2", the Verification Plan notes name R1 and R2, and the evidence file's R1 limit and purpose say R2 follows T2. R2 was not run. In the same commit, the present-tense statements that PR #3165 is open or that the ADR on patching ADRs is still to come say that PR #3165 merged and the ADR merged with PR #3228.
- Current-tree verification: Read the T5 row, the M1a and M1b rows and the notes under them in the spec, and the purpose and R1 limit in `manual-verification-evidence.md`; `gh-bot pr view` reports PR #3165 merged on 2026-12-09 and PR #3228 on 2026-12-11.
- Resolution reference: docs(issues): [#3175] keep T5 open until the recheck after the amendment
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3232#discussion_r4892403771

## Processing Log

- 2026-12-11 18:33 UTC - Started audit before the first reply. Review 6303359490 by `claude[bot]` is not from a listed reviewer account and was not processed; the maintainer is told. The CodeRabbit issue comment 7629052730 is a review-limit notice (no review was done) and holds no finding.
- 2026-12-11 18:37 UTC - The fixes and this audit were pushed (head after `docs(pr-reviews): [PR 3232] add review audit record`); replied to F1 to F6 between 18:37:26 and 18:37:35 UTC and recorded the reply URLs. The threads are resolved after the validator runs.
- 2026-12-11 18:38 UTC - The validator exited 0 (6 rows, 0 failures); the six threads were resolved, and a GraphQL refresh shows no unresolved review thread on the pull request.
- 2026-12-11 18:52 UTC - Round 2: added F7 (CodeRabbit, review 6304500048) before the reply.
- 2026-12-11 18:54 UTC - The fix and the F7 row were pushed (head after `docs(pr-reviews): [PR 3232] add finding F7 of the CodeRabbit review`); replied to F7 at 18:54:49 UTC and recorded the reply URL. The thread is resolved after the validator runs.
- 2026-12-11 18:55 UTC - The validator exited 0 (7 rows, 0 failures); the F7 thread was resolved, and a GraphQL refresh shows no unresolved review thread on the pull request.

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

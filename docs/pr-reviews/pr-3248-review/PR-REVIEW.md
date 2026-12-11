---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-3248-review/PR-REVIEW.md. -->

# PR #3248 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3248.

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

One row for each inline finding of the review of CodeRabbit (review 6306443860, COMMENTED, on the
head with the commit `docs(adrs): [#3175] amend the announce ip ADR to the behavior of the code`).
Its body only lists the same five findings.

F6 is the one finding of the review of CodeRabbit 6306685120 (COMMENTED, on the head with the
commit `docs(pr-reviews): [PR 3248] name who resolved each thread`). It is in the review body under
"Outside the diff", with no inline thread, so it has no thread to reply to or resolve.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3248-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3248-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3248-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3248-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3248-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3248-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - A repeated `ip` parameter is not covered by the rejection wording

- PR number: 3248
- Source review ID: 6306443860
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893808201
- Concern: With the override on, `ip=192.0.2.1&ip=` succeeds because the parser reads only the first value, while the reverse order is rejected; the ADR, the inventory and the index state the rejection without that qualification.
- Solution: Verified: `extract_ip` calls `query.get_param(IP)` (`packages/http-protocol/src/v1/requests/announce.rs`), and `Query::get_param` returns only the first value of a repeated parameter (`packages/http-protocol/src/v1/query.rs`, doc test `param1=value1&param1=value2`); no open PR changes this. The Decision of the ADR states that only the first `ip` value is read and validated, and the 2026-12-11 Amendments entry of this PR names that sentence. The inventory row of the #2842 ADR and the index row describe which values are rejected, which stays true for the value that is read, so they are unchanged.
- Current-tree verification: Read `extract_ip` and `Query::get_param` on the branch (base `develop` at the merge of PR #3232); `gh-bot pr list --state open --search duplicate` lists no PR on duplicate parameters.
- Resolution reference: docs(adrs): [#3175] say that the first of repeated ip values is the one validated
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893900940

### F2 - The loopback condition names the connection instead of the resolved client address

- PR number: 3248
- Source review ID: 6306443860
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893808213
- Concern: The ADR said `network.external_ip` is used when the connection is a loopback address; in reverse-proxy mode the code tests the resolved right-most `X-Forwarded-For` address, not the proxy's connection address.
- Solution: Verified: `handle_announce` passes `resolve_remote_client_addr(...).ip()` to `select_peer_ip`, and `external_ip_for_loopback_connection` tests that address with `is_loopback()`; `resolve_remote_client_addr` returns the `X-Forwarded-For` address when the reverse-proxy mode is on. The ADR Decision now says the replacement applies when the resolved client address is a loopback address, and the crate notice of `packages/axum-http-server/src/lib.rs` says the same. Step 10 of `packages/configuration/docs/migrate-v2-to-v3.md` already says "When that resolved address is a loopback address" and is unchanged.
- Current-tree verification: Read `handle_announce`, `select_peer_ip_with_policy` and `external_ip_for_loopback_connection` in `packages/http-core/src/services/announce.rs` and `resolve_remote_client_addr` in `packages/http-protocol/src/v1/services/peer_ip_resolver.rs`.
- Resolution reference: docs(adrs): [#3175] tie the external_ip replacement to the resolved client address
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893901320

### F3 - Row A of the considered alternatives was changed

- PR number: 3248
- Source review ID: 6306443860
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893808220
- Concern: The ADR on amending ADRs says the Alternatives Considered never change, but row A got an "(amended: ...)" parenthetical.
- Solution: Row A is restored to its text at the merge base; the Amendments entry already records the change. The spec's Scope bullet and a progress-log entry say that the earlier instruction to add the marker was superseded by the merged rule. The past-tense rewrite of the closing paragraph stays.
- Current-tree verification: `git show 41edc6d49:docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md` and the branch show the same row A line; read the rule "The original date, the Alternatives Considered, the Evidence and the core decision never change" in `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md`.
- Resolution reference: docs(adrs): [#3175] restore row A of the considered alternatives of the ip ADR
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893901714

### F4 - The T2 row still says a later PR closes the issue

- PR number: 3248
- Source review ID: 6306443860
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893808232
- Concern: T2 is done in this PR, but its row still said T2 is unblocked and ships in a later PR that closes #3175.
- Solution: The T2 row says T2 is done in PR #3248, which closes #3175, and that what is left is the task reviewer's acceptance review and the separate close-up PR that moves the spec to `closed/`.
- Current-tree verification: Read the T2 row of the spec.
- Resolution reference: docs(issues): [#3175] state the steps left after T2 and restore the 18:50 log entry
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893902088

### F5 - The 18:50 log entry was rewritten with a later status

- PR number: 3248
- Source review ID: 6306443860
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893808235
- Concern: The progress-log entry of 2026-12-11 18:50 UTC was edited to say the M1 rows said "R1 and R2 done", although R2 had not run then.
- Solution: The entry is restored to its wording at the merge base ("R1 done, R2 after T2"); the current status is in the scenario table and the 20:48 entry. No other entry changed.
- Current-tree verification: `git show 41edc6d49:docs/issues/open/3175-align-ip-adr-with-rejecting-code/ISSUE.md | grep '^- 2026-12-11 18:50'` matches the line on the branch.
- Resolution reference: docs(issues): [#3175] state the steps left after T2 and restore the 18:50 log entry
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4893902466

### F6 - The crate notice says an empty `ip=` is always rejected, without the repeated-parameter case

- PR number: 3248
- Source review ID: 6306685120
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#pullrequestreview-6306685120
- Concern: With the override on, `ip=192.0.2.1&ip=` uses the first value and does not read the empty one, while the crate notice of `packages/axum-http-server/src/lib.rs` (lines 70-71) says an empty value is always rejected, which conflicts with the amended ADR.
- Solution: The crate notice says these values are rejected under either setting and that only the first value of a repeated `ip` is read and validated. Step 10 of `packages/configuration/docs/migrate-v2-to-v3.md` made the same unqualified claim ("Under either setting an empty `ip=` ... rejected", "always rejects an empty `ip=`") and now says the same. The index row and the inventory row of the #2842 ADR say which values are rejected, without "always", and are unchanged. In the same commit, the Evidence cell of the M1a and M1b rows of the spec names R1 and R2.
- Current-tree verification: `extract_ip` reads `query.get_param(IP)`, and `Query::get_param` returns the first value of a repeated parameter; read the changed notice, step 10, the index row and the inventory row.
- Resolution reference: docs(axum-http-server): [#3175] say that only the first of repeated ip values is read
- Follow-up PR URL: NA
- Reply URL: NA

## Processing Log

- 2026-12-11 20:58 UTC - Started audit before the first reply. Review 6306384142 by `claude[bot]` is not from a listed reviewer account and was not processed; the maintainer is told. The CodeRabbit issue comment 7634546568 is its walkthrough and holds no finding.
- 2026-12-11 21:06 UTC - The fixes and this audit were pushed (head after `docs(issues): [#3175] state the steps left after T2 and restore the 18:50 log entry`); replied to F1 to F5 between 21:06:00 and 21:06:08 UTC and recorded the reply URLs. Correction: the pushed record named the function `parse_peer_ip` in F1; the function is `extract_ip`, fixed in this update. The threads are resolved after the validator runs.
- 2026-12-11 21:06 UTC - The validator exited 0 (5 rows, 0 failures). All five threads are resolved: the bot resolved two, and three were already resolved when it ran (no other account was asked to). A GraphQL refresh shows no unresolved review thread on the pull request.
- 2026-12-11 21:08 UTC - Correction to the entry above: GraphQL `resolvedBy` shows that `coderabbitai[bot]` resolved the threads of F2, F3 and F5 after the replies, and `josecelano-bot` resolved those of F1 and F4; the words "no other account was asked to" add nothing the data shows.
- 2026-12-11 21:16 UTC - Round 2: added F6 (CodeRabbit, review 6306685120, a review-body finding outside the diff). It has no thread; the skill asks for a reply only on resolvable threads, so no PR comment is posted for it.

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

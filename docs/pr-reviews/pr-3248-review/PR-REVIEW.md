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

F7 to F12 are the six inline findings of the review of da2ce7 6307144534 (CHANGES_REQUESTED, on
the head with the commit `docs(axum-http-server): [#3175] say that only the first of repeated ip values is read`,
after the rebase onto `develop`). Its body summarizes the checks and repeats the six findings.

F13 to F16 are the four inline findings of the review of CodeRabbit 6307402018 (COMMENTED, on the
head with the commit `docs(pr-reviews): [PR 3248] record the round 3 reply URLs and resolved threads`).

F17 is the one inline finding of the review of da2ce7 6308037439 (APPROVED, on the head with the
commit `docs(pr-reviews): [PR 3248] record the round 4 reply URLs and resolved threads`, after the
branch was rebased onto `develop` at the merge of #3236).

F18 and F19 are the two inline findings of the review of CodeRabbit 6308194773 (COMMENTED, on the
head with the commit `docs(pr-reviews): [PR 3248] record the round 5 reply URL and resolved thread`).
The maintainer approved this sixth round of fixes in the session that owns the PR on 2026-12-12.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3248-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3248-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3248-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3248-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3248-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3248-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3248-f7 | da2ce7 | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3248-f8 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3248-f9 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3248-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3248-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3248-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3248-f13 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3248-f14 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3248-f15 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3248-f16 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3248-f17 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3248-f18 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3248-f19 | coderabbitai[bot] | Minor | other | ORIGINAL | NO_ACTION | SUPERSEDED |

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

### F7 - First-value reading of a repeated `ip` reads as the decided policy

- PR number: 3248
- Source review ID: 6307144534
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894358068
- Concern: The Decision and the Amendments entry record that only the first value of a repeated `ip` is read, while the open spec of #3234 decided (option A, 2026-12-09) to reject any repeated scalar announce parameter, `ip` included, and rejected keeping first-wins (option B). The F1 check looked only at open pull requests.
- Solution: The ADR Decision, this PR's own 2026-12-11 Amendments entry, the crate notice of `packages/axum-http-server/src/lib.rs` and step 10 of `packages/configuration/docs/migrate-v2-to-v3.md` say that today only the first value of a repeated `ip` is read, and that issue #3234 decided to reject a repeated scalar parameter, `ip` included. The #3234 spec is not edited. The index row and the inventory row say nothing about repeats and stay true.
- Current-tree verification: Read the Decision History row of 2026-12-09 and the `ip` row of the scope of `docs/issues/open/3234-http-announce-duplicate-params/ISSUE.md`; read the changed sentences in the four files.
- Resolution reference: docs(adrs): [#3175] state first-value reading of a repeated ip as today's behavior
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894455209

### F8 - "the others are not read" misses a later malformed pair

- PR number: 3248
- Source review ID: 6307144534
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894358073
- Concern: `Query::from_str` parses every pair before `extract_ip` runs, so a later `ip` with no `=` or with two makes the whole query malformed and the announce is refused; the crate notice and step 10 said the later values are not read.
- Solution: The crate notice, step 10 and the ADR sentence of F7 say that later values of a repeated `ip` are not read, but the query as a whole must still be well formed, as the `numwant` row of the crate docs says.
- Current-tree verification: Read `Query::from_str` and `NameValuePair::from_str` in `packages/http-protocol/src/v1/query.rs` (a pair that does not split into exactly two parts is an error) and `it_should_refuse_a_query_with_a_malformed_later_numwant_pair` in `packages/http-protocol/src/v1/requests/announce.rs`.
- Resolution reference: docs(adrs): [#3175] state first-value reading of a repeated ip as today's behavior
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894455512

### F9 - The implementer's completion review is not recorded

- PR number: 3248
- Source review ID: 6307144534
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894358081
- Concern: Merging closes the issue, but step 6 of `implement-task` (record the completion review: a retrospective or a progress-log entry saying why none is needed) was not done; the checkpoint was unticked and the section still read `Not yet assessed`.
- Solution: A progress-log entry records the completion review and why no `implementation-retrospective.md` is needed; the `Retrospective:` line of the Implementation Completion Review section points to it. The checkpoint "Evidence-based implementation completion review recorded" stays unticked, because the issue template does not say the implementer ticks it, and the T2 row names it as left for the task reviewer.
- Current-tree verification: Read step 6 of `.claude/skills/implement-task/SKILL.md`, the Implementation Completion Review section and the checkpoint of `docs/templates/ISSUE.md`, and the changed section, log entry and T2 row of the spec.
- Resolution reference: docs(issues): [#3175] record the implementer's completion review
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894455835

### F10 - The PR description's file list omits three changed files

- PR number: 3248
- Source review ID: 6307144534
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894358088
- Concern: The Changes list of the PR description did not name `packages/configuration/docs/migrate-v2-to-v3.md`, `packages/axum-http-server/src/lib.rs` or the audit record, and its summary said the wording outside the ADR was fixed earlier.
- Solution: The session that owns the pull request edited the description (GitHub `updatedAt` 2026-12-11T21:49:25Z): the Changes list names the two files and the audit record, and the summary says this PR corrects the two statements outside the ADR. The fix is outside the repository tree, so the reply on the thread is the resolution reference.
- Current-tree verification: `gh-bot pr view 3248 --json body,updatedAt` shows the edited Changes list and summary.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894456219
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894456219

### F11 - R2 names no code state

- PR number: 3248
- Source review ID: 6307144534
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894358095
- Concern: R2 named no code state for its binary, and its stamp (20:48:29 UTC) precedes the author time of the amendment commit and the rebase onto `develop`.
- Solution: R2's artifact line names the code under test: a binary built before the announce run of 20:48:29 UTC, so before the amendment commit and the rebase, from the branch whose last commit was the merge of PR #3232 into `develop`; between that merge and the head of review round 3 (the branch then rebased onto `develop` at `d5d037a98`, the merge of #3223), the production code of the HTTP announce path differs only in doc comments and in the removal of a function only UDP called. That comparison does not hold for the current head: a later rebase onto `develop` at `6d001485d` brought the refusal of port 0 on that path (see F17). R2's raw output is unchanged.
- Current-tree verification: during review round 3, `git diff --stat 41edc6d49 HEAD` with `HEAD` the round 3 head rebased onto `d5d037a98` (not the current head), over the announce packages and `git diff` of the non-test hunks of `packages/http-core`, `packages/http-protocol`, `packages/tracker-core/src/announce_handler.rs` and `packages/primitives/src/announce.rs`; `git grep from_client_request 41edc6d49` finds its only caller in `udp-core`.
- Resolution reference: docs(issues): [#3175] name the code under test of R2
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894456599

### F12 - The 2026-12-03 history rows cite the author's records

- PR number: 3248
- Source review ID: 6307144534
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894358114
- Concern: The Where cells of the three 2026-12-03 rows cite PR comments 7385042131 and 7387631554, which are the bot account's records of decisions the maintainer gave outside GitHub, not the maintainer's own comments.
- Solution: Each Where cell says the maintainer gave the decision outside GitHub, in the agent session that owns PR #3142, that the cited comment is that session's record posted by the bot account, and that the maintainer's `ACK` of the PR #3142 head that cites it (comment 7404365671, head `7288cc260`) and his merge of PR #3142 on 2026-12-04 confirm it. The same cells of the spec's Decision History are edited the same way, so the two tables stay equal.
- Current-tree verification: `gh-bot api` on comments 7385042131 (16:33 UTC) and 7387631554 (18:06 UTC), both by `josecelano-bot`, and on the `ACK` comments of PR #3142: 7383261175 and 7383669330 came before both records, and 7404365671 (`josecelano`, 2026-12-04 07:11 UTC) acks head `7288cc260`, whose spec cites both comments (`git grep` at `7288cc260`); PR #3142 was merged by `josecelano` at 2026-12-04 07:17 UTC.
- Resolution reference: docs(adrs): [#3175] say whose records the 2026-12-03 history rows cite
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894456958

### F13 - The query check for a repeated `ip` is described as "well formed"

- PR number: 3248
- Source review ID: 6307402018
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894566420
- Concern: `Query` only requires each parameter to be a name and a value separated by exactly one `=`; it does not decode or validate the values, so `ip=192.0.2.1&ip=%ZZ` passes it and the later value is not read. The ADR said the query as a whole must be well formed.
- Solution: The ADR Decision says that later values of a repeated `ip` are not decoded or validated, and that the query parser only requires every parameter to be a name and a value separated by exactly one `=`. This PR's Amendments entry does not describe the query check and is unchanged.
- Current-tree verification: Read `Query::from_str` and `NameValuePair::from_str` in `packages/http-protocol/src/v1/query.rs`: each pair is split on `=` and must give exactly two parts; no value is decoded there.
- Resolution reference: docs(adrs): [#3175] state the pair check of the query for a repeated ip
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894665212

### F14 - New client evidence restores the tolerance without the policy of the #2842 ADR

- PR number: 3248
- Source review ID: 6307402018
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894566452
- Concern: The "what would change the decision again" bullets said evidence from a named client restores the empty-`ip=` tolerance, while rule 3 of the #2842 ADR counts only open-source clients and weighs evidence by how widely the client is used.
- Solution: The first bullet, in the ADR and in the spec's Decision History, says that such evidence triggers a decision under rule 3 of the #2842 ADR, and that only if that decision restores the tolerance does it become a register row and a new history row. The third bullet points to the first and is unchanged. The two lists are not copies of each other (the spec's second bullet points to open question 5), so each got the same change to its first bullet; the spec's change is in `docs(issues): [#3175] route new client evidence through the #2842 policy in the spec too`.
- Current-tree verification: Read rule 3 of `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md` and the changed first bullet in both files.
- Resolution reference: docs(adrs): [#3175] route new client evidence through the policy of the #2842 ADR
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894665520

### F15 - The audit gives 20:48:29 as R2's build time

- PR number: 3248
- Source review ID: 6307402018
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894566466
- Concern: The F11 Solution said the binary was built at 20:48:29 UTC, but the evidence records 20:48:29 as the time of the announce run and says only that the binary was built before it.
- Solution: The F11 Solution now says the binary was built before the announce run of 20:48:29 UTC. The evidence file already makes that distinction ("The binary was built before the 20:48:29 run") and is unchanged.
- Current-tree verification: Read the R2 Date and Code under test lines of `manual-verification-evidence.md` and the F11 entry of this record.
- Resolution reference: docs(pr-reviews): [PR 3248] add findings F13 to F16 and correct the R2 build time
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894665821

### F16 - The crate notice and step 10 describe the query check as "well formed"

- PR number: 3248
- Source review ID: 6307402018
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894566476
- Concern: A later `ip=%GG` passes the query parser, which only checks that each pair has exactly one `=`; the crate notice of `packages/axum-http-server/src/lib.rs` and step 10 of `packages/configuration/docs/migrate-v2-to-v3.md` said the query as a whole must still be well formed.
- Solution: Both places now say that later values of a repeated `ip` are not decoded or validated, and that every parameter must still be a name and a value separated by exactly one `=`, the same statement as the ADR (F13).
- Current-tree verification: Same check as F13; read the changed notice and step 10.
- Resolution reference: docs(adrs): [#3175] state the pair check of the query for a repeated ip
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4894666185

### F17 - R2's code-under-test line is falsified by the later rebase

- PR number: 3248
- Source review ID: 6308037439
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4895055477
- Concern: Since the rebase onto `develop` at the merge of #3236, "the rebased branch" also holds production code on the HTTP announce path (`AnnounceService::peer_from_request` refuses port 0 with `HttpAnnounceError::PortZero`; `axum-http-server/src/v1/routes.rs` changed), so the line about the `git diff` from the merge of #3232 no longer holds as written. R2's result stands, because every R2 announce sends `port=17000` and `select_peer_ip` runs before `peer_from_request`.
- Solution: R2's "Code under test" line names the base the diff was read against: the branch rebased onto `develop` at the merge of #3223 (`d5d037a98`), read during review round 3. It says R2 itself ran earlier, before any rebase, from the branch whose last commit was the merge of #3232, and that a later rebase onto `develop` at the merge of #3236 brought the port-0 refusal, which runs after the `ip` selection and which R2's announces (all with `port=17000`) do not reach. R2's raw output is unchanged. A new spec log entry records it.
- Current-tree verification: `git merge-base --is-ancestor 6d001485d HEAD` succeeds; `git diff --stat d5d037a98 6d001485d` over the announce packages lists `http-core/src/services/announce.rs`, `axum-http-server/src/v1/routes.rs` (a `map_or_default` rewrite) and `tracker-core/src/authentication/key/mod.rs` (test durations); in `handle_announce`, `select_peer_ip` (line 217) runs before `peer_from_request` (line 219); the R2 script sends `port=17000` in every announce.
- Resolution reference: docs(issues): [#3175] name the base of the R2 code diff and the later port-0 refusal
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4895107241

### F18 - F11's comparison with `HEAD` no longer holds after the later rebase

- PR number: 3248
- Source review ID: 6308194773
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4895172754
- Concern: F11's Solution and verification cite a `git diff ... HEAD` from the merge of #3232; after the later rebase that brought the refusal of port 0 (F17), that comparison with the current head no longer supports the claim that only doc comments and UDP-only code changed.
- Solution: F11 now names the comparison it made: from `41edc6d49` to the head of review round 3, rebased onto `develop` at `d5d037a98`, and says it does not hold for the current head, pointing to F17. The Processing Log records the correction.
- Current-tree verification: Read F11 and F17 of this record and the R2 "Code under test" line of `manual-verification-evidence.md`, which names the same base.
- Resolution reference: docs(pr-reviews): [PR 3248] add findings F18 and F19 and name the base of the F11 comparison
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4897179288

### F19 - The audit leaves out a review by an unlisted account

- PR number: 3248
- Source review ID: 6308194773
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4895172764
- Concern: The Processing Log says review 6306384142 by `claude[bot]` was not processed because its account is not a listed reviewer; the `process-pr-review` skill says to process all authors.
- Solution: Not applied. Which accounts' reviews are processed in this session is set by the maintainer's own instructions outside the repository: a review from an account other than the listed reviewers is not processed and is reported to him, which the Processing Log of 2026-12-11 20:58 UTC records. The conflict between that rule and the skill sentence "Process all authors through this workflow" is reported to the maintainer for a decision; the audit is not changed to process the review.
- Current-tree verification: Read `.claude/skills/process-pr-review/SKILL.md` ("Process all authors through this workflow; author classification adds context but never changes the audit or resolution requirements.") and the Processing Log entry of 2026-12-11 20:58 UTC.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4897179478
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3248#discussion_r4897179478

## Processing Log

- 2026-12-11 20:58 UTC - Started audit before the first reply. Review 6306384142 by `claude[bot]` is not from a listed reviewer account and was not processed; the maintainer is told. The CodeRabbit issue comment 7634546568 is its walkthrough and holds no finding.
- 2026-12-11 21:06 UTC - The fixes and this audit were pushed (head after `docs(issues): [#3175] state the steps left after T2 and restore the 18:50 log entry`); replied to F1 to F5 between 21:06:00 and 21:06:08 UTC and recorded the reply URLs. Correction: the pushed record named the function `parse_peer_ip` in F1; the function is `extract_ip`, fixed in this update. The threads are resolved after the validator runs.
- 2026-12-11 21:06 UTC - The validator exited 0 (5 rows, 0 failures). All five threads are resolved: the bot resolved two, and three were already resolved when it ran (no other account was asked to). A GraphQL refresh shows no unresolved review thread on the pull request.
- 2026-12-11 21:08 UTC - Correction to the entry above: GraphQL `resolvedBy` shows that `coderabbitai[bot]` resolved the threads of F2, F3 and F5 after the replies, and `josecelano-bot` resolved those of F1 and F4; the words "no other account was asked to" add nothing the data shows.
- 2026-12-11 21:16 UTC - Round 2: added F6 (CodeRabbit, review 6306685120, a review-body finding outside the diff). It has no thread; the skill asks for a reply only on resolvable threads, so no PR comment is posted for it.
- 2026-12-11 21:51 UTC - Round 3: added F7 to F12 (da2ce7, review 6307144534) before the replies. The branch had been rebased onto `develop` and force-pushed by the session that owns the PR; the commit subjects cited above are unchanged by the rebase.
- 2026-12-11 21:58 UTC - The fixes and the F7 to F12 rows were pushed (head after `docs(adrs): [#3175] say whose records the 2026-12-03 history rows cite`); replied to F7 to F12 between 21:58:19 and 21:58:29 UTC and recorded the reply URLs. F10 was fixed outside the tree by the description edit of the session that owns the PR, so its reply is its resolution reference. The threads are resolved after the validator runs.
- 2026-12-11 21:59 UTC - The validator exited 0 (12 rows, 0 failures); `josecelano-bot` resolved the six threads of F7 to F12, and a GraphQL refresh shows no unresolved review thread on the pull request.
- 2026-12-11 22:11 UTC - Round 4: added F13 to F16 (CodeRabbit, review 6307402018) before the replies. Correction (F15): the F11 Solution, written in round 3, said the R2 binary was built at 20:48:29 UTC; that is the time of the announce run, and the binary was built before it. The F11 Solution was edited for this only.
- 2026-12-11 22:15 UTC - Correction (F14), before any reply: the F14 entry said the bullets of the ADR and the spec stay equal and that a `diff` prints nothing; the two lists differ by design, the fix of the spec's bullet came in a second commit, and the entry now says so.
- 2026-12-11 22:19 UTC - The fixes and the F13 to F16 rows were pushed (head after `docs(pr-reviews): [PR 3248] correct the F14 entry before the replies`); replied to F13 to F16 between 22:19:07 and 22:19:13 UTC and recorded the reply URLs. The threads are resolved after the validator runs.
- 2026-12-11 22:19 UTC - The validator exited 0 (16 rows, 0 failures); `josecelano-bot` resolved the four threads of F13 to F16, and a GraphQL refresh shows no unresolved review thread on the pull request.
- 2026-12-11 23:05 UTC - Round 5: added F17 (da2ce7, review 6308037439) before the reply.
- 2026-12-11 23:09 UTC - The fix and the F17 row were pushed (head after `docs(issues): [#3175] name the base of the R2 code diff and the later port-0 refusal`); replied to F17 at 23:09:51 UTC and recorded the reply URL. The thread is resolved after the validator runs. The F11 Solution (round 3) also says "the rebased head"; it states what that round read against `d5d037a98`, and F17 records the later rebase.
- 2026-12-11 23:10 UTC - The validator exited 0 (17 rows, 0 failures); `josecelano-bot` resolved the F17 thread, and a GraphQL refresh shows no unresolved review thread on the pull request.
- 2026-12-12 05:52 UTC - Round 6, approved by the maintainer: added F18 and F19 (CodeRabbit, review 6308194773) before the replies. Correction (F18): the F11 Solution and verification, written in review round 3 on 2026-12-11, compared the merge of #3232 with `HEAD`, which then was the round 3 head rebased onto `d5d037a98`; they now say so and that the comparison does not hold for the current head (F17). The round 5 entry of 23:09 UTC said the same in short.
- 2026-12-12 05:55 UTC - The F18 fix and the F18 and F19 rows were pushed (head after `docs(pr-reviews): [PR 3248] add findings F18 and F19 and name the base of the F11 comparison`); replied to F18 at 05:55:26 UTC and to F19, with the prescribed `Superseded by` reply, at 05:55:28 UTC, and recorded the URLs. The threads are resolved after the validator runs.
- 2026-12-12 05:56 UTC - The validator exited 0 (19 rows, 0 failures); `josecelano-bot` resolved the threads of F18 and F19, and a GraphQL refresh shows no unresolved review thread on the pull request.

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

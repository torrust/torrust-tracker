# PR #3230 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3230.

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

Reviews processed: da2ce7 6303666200 (APPROVED; F1 to F8, inline). The `claude[bot]` review 6303214310 holds only a notice that automated review is disabled for a pull request from a fork, with no finding and no inline comment, so there was nothing to process; the maintainer was told about it. CodeRabbit's comment 7628736004 is a rate-limit notice with no finding. The `josecelano` comment 7628772678 is an `ACK` of the first head. Round 2: da2ce7 6304245748 (COMMENTED; F9 to F11 inline, F12 in the review body). The `josecelano` comment 7630443864 is an `ACK` of the second head. The da2ce7 comment 7629912820 holds two observations outside this pull request, see the Processing Log. Round 3: da2ce7 6305029675 (APPROVED; F13 and F14 inline, F15 in the review body). The comments 7630903808 (`josecelano`) and 7631995636 (da2ce7) are `ACK`s of earlier heads. Round 4: `coderabbitai[bot]` 6329268304 (COMMENTED; F16 and F17 inline), received after the sixth rebase. The da2ce7 reviews 6305490612, 6307208402 and 6307905594 (all APPROVED) have no finding. The `ACK` comments on heads between the rounds carry no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3230-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3230-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3230-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3230-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3230-f5 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3230-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3230-f7 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3230-f8 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3230-f9 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3230-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3230-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3230-f12 | da2ce7 | Nit | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3230-f13 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3230-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3230-f15 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3230-f16 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3230-f17 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The comment at `MAX_PACKET_SIZE` does not link to the register of policy limits

- PR number: 3230
- Source review ID: 6303666200
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891658269
- Concern: The UDP row of the register names `MAX_PACKET_SIZE` as where the transport limit is defined, and the rule above the register, T4 and AC3 ask the code that defines a limit to link to the register. The comment only pointed to `MAX_SCRAPE_INFO_HASHES`.
- Solution: The doc comment of `MAX_PACKET_SIZE` now says it is a transport limit and names the "Register of policy limits" of the tolerance ADR.
- Current-tree verification: Read `packages/udp-protocol/src/common.rs` and the UDP row of the register in the tolerance ADR.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891777105

### F2 - The amendment calls a counter that does not exist yet "not exposed"

- PR number: 3230
- Source review ID: 6303666200
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891658289
- Concern: Both ADRs said the counter `http_tracker_core_scrapes_truncated_total` "is not exposed yet", which reads as if truncations were already counted. Nothing counts them.
- Solution: The scrape cap ADR amendment says "Nothing counts it yet: the counter ... is not implemented (issue #3163, task T7)". The Metric cell of the HTTP register row says "None yet ... not implemented yet".
- Current-tree verification: Read `labels_and_request_kind` in `packages/http-core/src/statistics/event/handler.rs` (matches `Event::TcpScrape { connection, .. }` and does not read `truncated`); `grep -rn scrapes_truncated packages src` finds nothing.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891777532

### F3 - The completion review of T4 to T6 is not recorded

- PR number: 3230
- Source review ID: 6303666200
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891658306
- Concern: `implement-task` asks for a retrospective, or a progress-log entry saying why none is needed. The spec still said "Retrospective: Not yet assessed" although T3 replaced the planned separate event with a field.
- Solution: A progress-log entry records the completion review: no retrospective file now, because the one deviation was agreed in T3 before any code and "T3 agreement" records it; the retrospective is assessed when T7 is done or moved. "Implementation Completion Review" points to that entry.
- Current-tree verification: Read the progress log and "Implementation Completion Review" of the spec.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891778013

### F4 - V1 does not show the commands behind its output, and its byte count is not the body length

- PR number: 3230
- Source review ID: 6303666200
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891658319
- Concern: The evidence had a `<query>` placeholder, did not show how the entries and bytes were counted, did not embed the configuration, and recorded 6910 bytes where the body is 7011 (a shell variable dropped 101 NUL bytes).
- Solution: V1 was run again. The evidence embeds the configuration and the query helper, shows the exact commands, writes each body to a file, and records 7011 bytes for both requests and that the two bodies are identical. It also says why the first number was wrong.
- Current-tree verification: Re-ran the two requests against a local tracker; `wc -c` of each body file gives 7011 and `cmp` reports no difference.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891778429

### F5 - V3 states as a fact what the run did not observe

- PR number: 3230
- Source review ID: 6303666200
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891658327
- Concern: V3 said the event of the 101-parameter request carries `truncated: true`, which the `info`-level run could not see, and said nothing shows the event although `send_event` logs it at `debug`.
- Solution: The second run used log level `debug`. V3 quotes the two `Sending TcpScrape event` lines (`truncated: true`, then `truncated: false`) and says that a debug line is not the counter M3 asks for, so M3 stays BLOCKED.
- Current-tree verification: Read `send_event` in `packages/http-core/src/services/scrape.rs`; the two lines were read from the tracker log of the second run.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891778830

### F6 - The decisions recorded for 2026-12-11 cite no source a later reader can check

- PR number: 3230
- Source review ID: 6303666200
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891658338
- Concern: The T3 agreement, the review of the T1 evidence and "confirmed by the maintainer" are in the implementing session's words, with no link to anything the maintainer wrote.
- Solution: A new section "Where these decisions were given" says they were given in the conversation of the implementing agent session, not in a GitHub comment, so there is no URL to cite, and quotes the maintainer's replies. It also says an `ACK` accepts a head and does not state the decisions. The maintainer was told that only a comment of his own can add an independent source.
- Current-tree verification: Read the new section of the spec against the session conversation.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891779167

### F7 - The length assertions on the HTTP result cannot fail

- PR number: 3230
- Source review ID: 6303666200
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891658352
- Concern: `common::http_scrape` builds its vector from the requested info hashes and panics when one is missing, so `http_scrape.len()` always equals the request.
- Solution: Both scenarios now assert the length of the UDP answer, which the helper does not fix, with a comment that `http_scrape` enforces the HTTP count.
- Current-tree verification: Read `http_scrape` in `tests/common/http_requests.rs` and `udp_scrape` in `tests/common/udp_requests.rs` (it maps `response.torrent_stats`, so its length is the tracker's); `cargo test --test scrape-protocol-parity` passes.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891779518

### F8 - Scope the mandatory register so the tree meets it when it lands

- PR number: 3230
- Source review ID: 6303666200
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891658360
- Concern: The rule "every policy limit and every transport limit on inbound requests must have a row" also read on the announce peer cap (`max_peers_per_announce`), which has no row, and the definition said the value "is hardcoded today", which a configured cap is not.
- Solution: The rule is scoped to limits on what one inbound request may carry (a number of items or of bytes) and says a limit on what the tracker returns, such as `max_peers_per_announce`, is not in scope. The definition says the value is a constant or a configuration setting.
- Current-tree verification: Read `packages/tracker-core/src/announce_handler.rs` (the cap on the peers returned) and the two register rows, which both limit what a request carries.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4891779898

### F9 - The audit record shows every reply as pending and every thread as `OPEN`

- PR number: 3230
- Source review ID: 6304245748
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892099564
- Concern: On the second head the eight entries read "Reply URL: pending" and the table recorded `OPEN`, although the replies were posted and the threads resolved. The audit validator fails such rows.
- Solution: The reply URLs, `RESOLVED` and a Processing Log entry were recorded right after the replies, in a commit that was held back so the running checks were not restarted. It is pushed with this round.
- Current-tree verification: Read the table and the eight "Reply URL" lines of this record; a GraphQL refresh showed 8 threads and 0 unresolved at that time.
- Resolution reference: docs(pr-reviews): record the replies of round 1 of PR 3230
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892185927

### F10 - The ADR patches do not follow the amendment form `develop` now holds

- PR number: 3230
- Source review ID: 6304245748
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892099573
- Concern: `develop` gained the ADR `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md` after this branch's last commit. It asks for one one-line banner that links `## Amendments`, for that section at the end or immediately before `## References`, for older notes to be collected into it, and for the PR description to say why the decision still stands.
- Solution: Both ADRs have the one-line banner under the title. In the scrape cap ADR `## Amendments` is now the last section (it has no `## References`). In the tolerance ADR the three notes under the title are replaced by the banner, and the new entry keeps the one detail of the 2026-12-02 note that no entry had. The entries carry a link to the issue. The PR description says why each decision still stands.
- Current-tree verification: Read decisions 1, 2 and 7 of that ADR with `git show torrust/develop:<path>`; read the head and the end of both patched ADRs. The new ADR is named by its path and not linked, because the file is not on this branch.
- Resolution reference: docs(adrs): [#3163] put the two ADR patches in the amendment form of develop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892186245

### F11 - V1 and V3 name their artifact by an event, not by a commit

- PR number: 3230
- Source review ID: 6304245748
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892099578
- Concern: "after the rebase on `develop`, with the same production code" does not say which tree ran.
- Solution: The evidence names the commit by its subject and the uncommitted edits that were in the tree, and says the only production source they change is the doc comment of `MAX_PACKET_SIZE`.
- Current-tree verification: Read "Environment and Prerequisites" of `manual-verification-evidence.md` against the commit times of the branch.
- Resolution reference: docs(issues): [#3163] name the tree of the second manual verification run
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892186642

### F12 - One commit carried eight fixes of different kinds

- PR number: 3230
- Source review ID: 6304245748
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#pullrequestreview-6304245748
- Concern: The round 1 commit put eight fixes, a code comment and a test change under `docs(issues)`, where `process-pr-review` asks for one commit per independent fix. No history rewrite is asked, only later fixes.
- Solution: The fixes of round 2 are one commit each. The round 1 commit stays as it is.
- Current-tree verification: `git log` of the branch after round 2.
- Resolution reference: docs(adrs): [#3163] put the two ADR patches in the amendment form of develop
- Follow-up PR URL: N/A
- Reply URL: N/A (finding in the review body, no thread)

### F13 - Say whose limit bounds the parsing of the query

- PR number: 3230
- Source review ID: 6305029675
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892738520
- Concern: The comment at the HTTP `MAX_SCRAPE_INFO_HASHES` named "the HTTP server's limit on the request head", which the tree does not set, and the register rule would then ask for a row that does not exist.
- Solution: The comment says the bound is the default limit of the HTTP library and that the tracker sets none. The register's scope says a library default the tracker does not set is out of scope, and becomes a row when the tracker sets its own value.
- Current-tree verification: Read `packages/axum-server/src/custom_axum_server.rs` (it configures timeouts only); read the comment and the scope paragraph of the register.
- Resolution reference: docs(http-protocol): [#3163] name the HTTP library default that bounds query parsing
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892828584

### F14 - The register row still states the UDP cut for every platform

- PR number: 3230
- Source review ID: 6305029675
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892738530
- Concern: The comment at `MAX_PACKET_SIZE` limits the cut to Linux, while the UDP register row and the amendment entry of the scrape cap ADR stated it without a platform.
- Solution: Both now say "on Linux" and that other platforms are not verified.
- Current-tree verification: Read the UDP row of the register, the amendment entry of the scrape cap ADR and the comment at `MAX_PACKET_SIZE`.
- Resolution reference: docs(adrs): [#3163] state the UDP datagram cut for Linux only
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4892828976

### F15 - The evidence file kept its old `last-updated-utc`

- PR number: 3230
- Source review ID: 6305029675
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#pullrequestreview-6305029675
- Concern: The commit that named the tree of the second run changed the evidence file and left its stamp at 17:57.
- Solution: The stamp is updated.
- Current-tree verification: Read the frontmatter of `manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#3163] update the stamp of the manual verification evidence
- Follow-up PR URL: N/A
- Reply URL: N/A (finding in the review body, no thread)

### F16 - The scrape parity claim holds only for counters that fit the UDP field

- PR number: 3230
- Source review ID: 6329268304
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4911938078
- Concern: The register and the amendment entry of the tolerance ADR say that up to 74 info hashes both protocols give the same answer. A counter above 2147483647 is reported in full on HTTP and clamped to 2147483647 on UDP, and the parity test uses small counters only.
- Solution: The register paragraph and the amendment entry state the exception, and say that the test does not cover that boundary. The module comment of the parity test says the same.
- Current-tree verification: Read `saturating_wire_i32` in `packages/udp-server/src/handlers/mod.rs` and its use in `handlers/scrape.rs` (UDP clamps the three counters); read `packages/http-protocol/src/v1/responses/scrape/encoding.rs` (HTTP writes the `u32` as an `i64`, with a test for `u32::MAX`).
- Resolution reference: docs(adrs): [#3163] qualify the scrape parity claim for counters above the UDP field
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4912036573

### F17 - The record gave the account as the reason a review was not processed

- PR number: 3230
- Source review ID: 6329268304
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4911938088
- Concern: The summary said the `claude[bot]` review was not processed because its account is not a listed reviewer. The review holds only a notice that automated review is disabled, with no finding.
- Solution: The summary now gives that reason: the review has no finding and no inline comment, so there was nothing to process.
- Current-tree verification: Read review 6303214310 through the API: a 166-character body with the notice, and zero inline comments.
- Resolution reference: docs(pr-reviews): say why the claude[bot] review of PR 3230 has no finding
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3230#discussion_r4912037132

## Processing Log

- 2026-12-11 17:58 UTC - Created this record before the first reply. The eight findings were checked against the tree and fixed in one signed commit; replies and thread resolution follow the push. The check "Test (Docker) (release)" failed on the first head in the step "Run Persistence Transition Regression": the tracker logged "Torrust tracker successfully shutdown." and `run_tracker` then reported exit status 137. The step sends no scrape, and the same workflow passed on other branches the same day; the next head runs it again.
- 2026-12-11 18:04 UTC - Pushed the fix commit and this record; `git ls-remote` showed the pushed head, the commit `docs(pr-reviews): record the review round of PR 3230`. Replied on the eight threads and resolved them; a GraphQL refresh shows 8 threads and 0 unresolved. This update stays local and goes up with the next push of the branch.
- 2026-12-11 18:32 UTC - Round 2: review 6304245748 (da2ce7), F9 to F12. Each fix is its own commit. The da2ce7 comment 7629912820 has two observations that this pull request did not introduce. The first, about the UDP receive loop, is outside issue #3163 and was handed to the maintainer. The second, that the HTTP limit bounds decoding and lookup and not the parsing of the query, led to the commit `docs(http-protocol): [#3163] say what the scrape limits bound and where`. The check "Test (Docker) (release)" has not finished on the second head.
- 2026-12-11 18:38 UTC - Pushed round 2; `git ls-remote` showed the pushed head, the commit `docs(pr-reviews): record round 2 of the review of PR 3230`. Replied on the three threads of F9 to F11 and resolved them; a GraphQL refresh shows 11 threads and 0 unresolved. F12 has no thread. This entry is pushed by itself, because the reviewer waits for the reply URLs in this record.
- 2026-12-11 19:26 UTC - Round 3: review 6305029675 (da2ce7, APPROVED), F13 to F15, none blocking. The scope sentence for library defaults (F13) is in the commit of F14, because both edit the same ADR file and were staged together; the commit of F13 says so.
- 2026-12-11 19:30 UTC - Pushed round 3; `git ls-remote` showed the pushed head, the commit `docs(pr-reviews): record round 3 of the review of PR 3230`. Replied on the two threads of F13 and F14 and resolved them; a GraphQL refresh shows 13 threads and 0 unresolved. F15 has no thread. This entry is pushed by itself, so the record on the branch is complete.
- 2026-12-11 21:24 UTC - Required rebase: the branch conflicted with `develop` in the tolerance ADR, after the pull request for issue #3173 added its own entry to the same `## Amendments` section. Rebased the twenty commits onto `develop`. Two commits stopped: `docs(adrs): [#3163] register the scrape limits as policy limits (T6)` and `docs(adrs): [#3163] put the two ADR patches in the amendment form of develop`. In both, the entry of issue #3173 is kept first and the entry of issue #3163 follows it, unchanged. The other files merged without conflict. After the rebase the tests of the five changed packages and the `scrape-protocol-parity` test pass. The rebase replaces the head that da2ce7 approved, the commit `docs(pr-reviews): record the replies of round 3 of PR 3230`; no review finding is open.
- 2026-12-11 22:24 UTC - Second required rebase: `develop` moved again and the branch conflicted in two files. `tests/AGENTS.md`: the file tree gained `protocol/announce_port_parity.rs` on `develop`; both lines are kept. Tolerance ADR: `develop` gained the entry of issue #3169 in `## Amendments` and the commit `docs(adrs): use the one-line amendment banner in the inbound tolerance ADR`, which already replaces the three notes under the title. The entries of `develop` are kept in their order and the entry of issue #3163 follows them. Its last sentences now say that the banner came from that commit, not from this pull request; this also corrects the Solution text of F10 above for the tolerance ADR. Three commits stopped: `feat(http-protocol): [#3163] report a truncated scrape in the TcpScrape event`, `docs(adrs): [#3163] register the scrape limits as policy limits (T6)` and `docs(adrs): [#3163] put the two ADR patches in the amendment form of develop`. After the rebase the tests of the five changed packages and the `scrape-protocol-parity` test pass. The rebase replaces the head that da2ce7 approved, the commit `docs(pr-reviews): record the rebase of PR 3230 onto develop`; no review finding is open.
- 2026-12-14 09:17 UTC - Third required rebase: `develop` moved again and the branch conflicted in one file, this time in code: `packages/http-protocol/src/v1/requests/scrape.rs`. The fix for issue #3198 on `develop` made the info-hash decoder return two kinds of error (wrong length, malformed percent escape) inside the function this pull request replaced. One commit stopped: `feat(http-protocol): [#3163] report a truncated scrape in the TcpScrape event`. The resolution keeps the shape of this pull request (`decode_info_hash`, called for at most the first 100 params) and gives it the error mapping of `develop`, so both error variants are kept. After the rebase the tests of the five changed packages and the `scrape-protocol-parity` test pass. The rebase replaces the head that da2ce7 approved and both he and the maintainer ACKed, the commit `docs(pr-reviews): record the second rebase of PR 3230 onto develop`; no review finding is open.
- 2026-12-14 09:52 UTC - The third rebase was not pushed: `git-bot-push` stopped because the SSH key of the contributor account was not loaded, and the maintainer loaded it later. By then `develop` had moved again, so the branch was rebased a fourth time before the push. One file conflicted, the tolerance ADR: `develop` gained the entry of issue #3187 in `## Amendments`. It is kept after the entry of issue #3169, and the entry of issue #3163 follows it, unchanged. Two commits stopped: `docs(adrs): [#3163] register the scrape limits as policy limits (T6)` and `docs(adrs): [#3163] put the two ADR patches in the amendment form of develop`. After the rebase the tests of the five changed packages and the `scrape-protocol-parity` test pass. The head on GitHub that this push replaces is still the one of the second rebase.
- 2026-12-14 09:59 UTC - Fifth required rebase: `develop` moved again and the branch conflicted in one file, the issue specification `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`, in one line: the `last-updated-utc` stamp, which two commits on `develop` had changed while they recorded that the specification of issue #3169 is archived. One commit stopped: `docs(issues): [#3163] add the BEP texts and client evidence for the scrape cap (T1)`. The text changes of `develop` merged without conflict and are kept. This commit sets the stamp to the time of the rebase, because the rebased commits carried an older value than `develop`. After the rebase the tests of the five changed packages and the `scrape-protocol-parity` test pass. The rebase replaces the head that the maintainer ACKed, the commit `docs(pr-reviews): record the fourth rebase of PR 3230 onto develop`; no review finding is open.
- 2026-12-14 10:51 UTC - Sixth required rebase: `develop` moved again and the branch conflicted in one file, the tolerance ADR, in two places. The pull request for issue #3175 changed the inventory row of the announce `ip`, which is next to the scrape row this pull request changes, and added its entry to `## Amendments`. The `ip` row of `develop` and the scrape row of this pull request are both kept; the entry of issue #3175 is kept and the entry of issue #3163 follows it, unchanged. Two commits stopped: `docs(adrs): [#3163] register the scrape limits as policy limits (T6)` and `docs(adrs): [#3163] put the two ADR patches in the amendment form of develop`. No code changed in this rebase. After it the tests of the five changed packages and the `scrape-protocol-parity` test pass. The head it replaces, the commit `docs(pr-reviews): record the fifth rebase of PR 3230 onto develop`, had no ACK; no review finding is open.
- 2026-12-14 11:04 UTC - Round 4: review 6329268304 of `coderabbitai[bot]` on the head of the sixth rebase, with two inline findings, F16 and F17, both Minor. Both were checked against the tree and are valid. Each is fixed in its own commit. The fix of F16 changes text only: no code and no test assertion changed.
- 2026-12-14 11:09 UTC - Pushed round 4; `git ls-remote` showed the pushed head, the commit `docs(pr-reviews): record round 4 of the review of PR 3230`. Replied on the two threads of F16 and F17. Both threads were already resolved when the replies were posted (not by this session); a GraphQL refresh shows 15 threads and 0 unresolved. This entry is pushed by itself, so the record on the branch is complete.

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

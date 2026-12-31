---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

<!-- Store completed audits at docs/pr-reviews/pr-<PR_NUMBER>-review/PR-REVIEW.md. -->

# PR #3454 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3454>.

<!-- Copied verbatim into each audit record after placeholder replacement. -->

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

<!-- Copied verbatim into each audit record. -->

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3454-f1 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3454-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3454-f3 | coderabbitai[bot] | Minor | testing | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F4 | review-finding:pr-3454-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3454-f5 | da2ce7 | Minor | correctness | RE_RAISE_OF:F2 | NO_ACTION | SUPERSEDED |
| F6 | review-finding:pr-3454-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3454-f7 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3454-f8 | da2ce7 | Minor | testing | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F9 | review-finding:pr-3454-f9 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3454-f10 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3454-f11 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3454-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3454-f13 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3454-f14 | da2ce7 | Suggestion | documentation | RE_RAISE_OF:F4 | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3454-f15 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3454-f16 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F17 | review-finding:pr-3454-f17 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3454-f18 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3454-f19 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F20 | review-finding:pr-3454-f20 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F21 | review-finding:pr-3454-f21 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F22 | review-finding:pr-3454-f22 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F23 | review-finding:pr-3454-f23 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F24 | review-finding:pr-3454-f24 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F25 | review-finding:pr-3454-f25 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | SUPERSEDED |

## Finding Details

### F1 - The completed-count scenario times out a read, not a write

- PR number: 3454
- Source review ID: 6564286314
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5101313697>
- Concern: Manual scenario M4 locks the `torrents` table before it sends the completed event. `increase_downloads_for_torrent` reads that table first, so the read times out, the error returns, and the write never runs. The scenario checks a read timeout, not a write that times out with an unknown outcome. The reviewer asks for a case that lets the read finish and blocks the write, and that checks the error, the absence of a retry and the handling of later events.
- Solution: M4 has a second session hold the row of the torrent with `SELECT ... FOR UPDATE`, so the read answers and only the `UPDATE` waits. The note of T5 says "a write that times out after its read answered". The severity is inferred from the reviewer's `P2` badge.
- Current-tree verification: On 2026-12-30, on MySQL 8.0.46 and PostgreSQL 16.16 with a stand-in `torrents` table: while a second session held the row, a plain `SELECT` of it answered in under 0.1 seconds and the `UPDATE` waited until that session committed. `docs/issues/open/3451-running-query-time-bound/ISSUE.md` has the M4 row with the row lock and the paragraph below the scenarios table.
- Resolution reference: `docs(issues): [#3451] block the write, not the read, in the completed-count scenario`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108066571>

### F2 - The deadline does make the keys and whitelist disagreement worse

- PR number: 3454
- Source review ID: 6564370429
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5101382985>
- Concern: Design point 5 says that the deadline makes the disagreement between memory and the database no worse. A delete that the database answers after 3 to 5 seconds completes today, inside the 5 second REST timeout. With the 3 second deadline it returns an error before memory is changed, and the database still deletes the row, so the key stays accepted. The reviewer asks to correct the wording and to record the window as a risk, and leaves the choice of a design change to the maintainer.
- Solution: Design point 5 states the window and that a deadline above 5 seconds has none. Decision 5 no longer gives "no worse" as a reason and lists the window as a cost of the chosen option. The first risk names it. The option that removes the window, no deadline on the REST key and whitelist writes only, is recorded as not decided: the maintainer was asked in the session on 2026-12-30 and had not answered when this row was written.
- Current-tree verification: `grep -n "no worse"` on `docs/issues/open/3451-running-query-time-bound/ISSUE.md` prints one line, the progress entry that records the correction. The order of the two writes was read in `KeysHandler::remove_peer_key` (`packages/tracker-core/src/authentication/handler.rs`) and `WhitelistManager::remove_torrent_from_whitelist` (`packages/tracker-core/src/whitelist/manager.rs`): the database first, memory second.
- Resolution reference: `docs(issues): [#3451] state the window the deadline adds for key and whitelist writes`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108066889>

### F3 - Block the write, not its preceding read, and check that the write was issued

- PR number: 3454
- Source review ID: 6564370429
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5101382993>
- Concern: The same concern as F1: the lock of M4 blocks the read that precedes the write. The reviewer also asks that the scenario verifies that the update was issued before the deadline.
- Solution: The lock is fixed by the change of F1. New for this finding: before the deadline passes, M4 checks on the database server that the `UPDATE` is waiting (the process list on MySQL, `pg_stat_activity` on PostgreSQL).
- Current-tree verification: The paragraph below the scenarios table of `docs/issues/open/3451-running-query-time-bound/ISSUE.md` has that check.
- Resolution reference: `docs(issues): [#3451] check in the completed-count scenario that the update is waiting`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108067176>

### F4 - The 6 second sum holds only once #3121 is implemented

- PR number: 3454
- Source review ID: 6564370429
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6564370429>
- Concern: Design point 2 gives 6 seconds as the longest wait, the sum of the acquire timeout and the query timeout. The 3 second acquire timeout is the default of #3121, which is not implemented; until then the acquire has the 30 second `sqlx` default. The reviewer asks to state the acquire timeout for both implementation orders.
- Solution: Design point 2 and decision 2 also give the figures that hold while #3121 is not implemented: 33 seconds for the sum and 30 seconds for a failed acquire.
- Current-tree verification: Design point 2 and decision 2 of `docs/issues/open/3451-running-query-time-bound/ISSUE.md` have both figures. The 30 second default is `acquire_timeout` in `sqlx-core` 0.8.6, `src/pool/options.rs`.
- Resolution reference: `docs(issues): [#3451] state the longest wait for both implementation orders`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250756695>

### F5 - "Makes it no worse" does not hold for a delete that takes 3 to 5 seconds

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5107664642>
- Concern: The same concern as F2, reviewed at the head that still had the claim. The reviewer asks to state the window in design point 5, in the reason of decision 5 and in the first risk, and notes that repeating the key delete does not repair it.
- Solution: No further change: the commit of F2 states the window in those three places, and design point 5 says that repeating the removal of a key does not repair it.
- Current-tree verification: `grep -n "no worse"` on `docs/issues/open/3451-running-query-time-bound/ISSUE.md` prints one line, the progress entry that records the correction; design point 5, decision 5 and the first risk each name the writes answered after 3 to 5 seconds.
- Resolution reference: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108067434>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108067434>

### F6 - The approved fix for key removal, #3364, is not mentioned

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5107664669>
- Concern: The specification of #3364 records that the maintainer approved "memory first, then the database" for `KeysHandler::remove_peer_key` on 2026-12-25 and left the whitelist out. This specification discards the same order and leaves it to an EPIC that has no number or draft, so a reader gets two owners for one fix. The reviewer asks to add #3364 to the related issues, to say which part it closes and which stays with the EPIC, and what "not changed" in AC11 means if #3364 lands first.
- Solution: Design point 5 says what #3364 owns (the removal of a key) and what the EPIC owns (the removal of a torrent from the whitelist, additions, concurrent changes), and that the EPIC has no issue and no draft yet. Decision 5 names #3364 as the owner of the order for keys. AC11 defines "not changed" by the code the issue is implemented on. #3364 is added to the related issues, the related artifacts, Out of Scope, the first risk and the implementation plan.
- Current-tree verification: Read `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md`: Q1 (a) and Q3 (a) are approved on 2026-12-25. That a whitelist delete which finds no row is not an error was read in `remove_info_hash_from_whitelist` of the MySQL driver. `grep -c 3364` on `docs/issues/open/3451-running-query-time-bound/ISSUE.md` prints `17`.
- Resolution reference: `docs(issues): [#3451] name issue #3364 as the owner of the key removal order`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108067778>

### F7 - The scenarios table has no row for the reproduction

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5107664683>
- Concern: The `fix-bug` workflow asks that the manual scenarios table always has at least one row for the reproduction and one for the final recheck. M1 to M7 all describe the state after the fix, and the finished reproduction has no row. The reviewer asks to add it as `DONE` and to mark which of M1, M2 and M6 is its like-for-like recheck.
- Solution: Rows R1, R2 and R3 are added as `DONE` with the outcome Reproduced, each pointing to its section of the evidence. M1 and M2 are marked as the recheck of R1 and R3, and M6 as the recheck of R2 and R3. A paragraph below the table says that M3, M4, M5 and M7 have no run before the fix.
- Current-tree verification: The rule is in `.claude/skills/fix-bug/SKILL.md`, "Status of Each Row". The scenarios table of `docs/issues/open/3451-running-query-time-bound/ISSUE.md` has the three rows, and `docs/issues/open/3451-running-query-time-bound/manual-verification-evidence.md` has the sections R1, R2 and R3 they point to.
- Resolution reference: `docs(issues): [#3451] add the reproduction rows to the manual scenarios table`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108068115>

### F8 - M4 never reaches the write that it should time out

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5107664688>
- Concern: The same concern as F1, reviewed at the head that still had the table lock. The reviewer proposes a lock that lets reads through (`LOCK TABLES torrents READ` on MySQL, `LOCK TABLE torrents IN SHARE MODE` on PostgreSQL) and asks to check, after the release, that the stored count grew by exactly one for the timed-out event.
- Solution: The lock is fixed by the change of F1, with a row lock instead of the table locks the reviewer names; those were not run. New for this finding: M4 expects the stored count to be exactly 1 higher after the commit of the second session, and says that this shows both that the abandoned `UPDATE` was applied late and that it was not repeated.
- Current-tree verification: The statement is `UPDATE torrents SET completed = completed + 1` in the MySQL and PostgreSQL drivers (`torrent_metrics_store.rs`), so an abandoned statement that is applied once adds exactly 1. The M4 row and its paragraph in `docs/issues/open/3451-running-query-time-bound/ISSUE.md` have the new expectation.
- Resolution reference: `docs(issues): [#3451] expect exactly one more download after the timed-out write`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108068417>

### F9 - M7 does not exercise the statements that have no deadline

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5107664694>
- Concern: M7 is the only check of AC8. On a migrated database startup does not read `torrents`, so the locked table delays nothing and M7 passes even if the deadline is applied to the loads by mistake. A tracker that has just started has no torrent in memory either, so "in-memory requests unaffected" cannot be observed. The reviewer asks to lock `keys` or `whitelist` for longer than the deadline, with private or listed mode on, and to expect the tracker to start when the lock is released.
- Solution: M7 locks `keys` in private mode and `whitelist` in listed mode for 10 seconds, and expects the tracker to wait and to start when the lock is released, with no `ERROR`. A paragraph below the table says what startup reads.
- Current-tree verification: `src/app.rs` loads the keys only in private mode (`load_peer_keys`) and the whitelist only in listed mode (`load_whitelisted_torrents`); `load_torrents_from_database` has no caller outside tests. The M7 row of `docs/issues/open/3451-running-query-time-bound/ISSUE.md` has the new steps.
- Resolution reference: `docs(issues): [#3451] lock a table that startup reads in the startup scenario`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108068779>

### F10 - The configuration of the reproduction no longer loads

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5107664699>
- Concern: Since #3356 a `mysql` or `postgresql` configuration needs `[core.database.tls]` with a `mode`, and the configuration in the evidence has none. It was valid where the reproduction ran. The progress log says that the TLS settings do not change the reproduction, but the like-for-like recheck cannot start with this file. The reviewer asks to note the added table in the evidence and to correct that entry.
- Solution: The evidence keeps the configuration as it ran and says that the recheck adds `[core.database.tls]` with `mode = "preferred"`, and why that matches the run. The progress entry of 2026-12-30 17:49 has a dated correction.
- Current-tree verification: `build_database_tls` in `packages/configuration/src/v3_0_0/database/tls.rs` returns the missing-mode error for a network database without a `mode`. `git grep -i -e ssl -e tls bd4d189bf -- packages/tracker-core/src/databases/driver/mysql packages/tracker-core/src/databases/driver/postgres` prints nothing, so the drivers set no TLS mode in the reproduction. The `sqlx` 0.8.6 defaults are `MySqlSslMode::Preferred` and `PgSslMode::Prefer` (`src/options/ssl_mode.rs` of each driver crate).
- Resolution reference: `docs(issues): [#3451] record the TLS table the reproduction configuration now needs`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108069105>

### F11 - More timed-out statements than pooled connections cannot be reached

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6572329641>
- Concern: AC6 and the note of T4 ask for recovery after more timed-out statements than pooled connections. Each timed-out statement keeps its slot, so one lock cannot time out more statements than the pool has connections. The reviewer notes that "timed-out requests" is reachable.
- Solution: AC6 counts timed-out requests and says that the requests beyond the pool size fail at the acquire timeout. The note of T4 counts timed-out calls.
- Current-tree verification: AC6 and the T4 row of `docs/issues/open/3451-running-query-time-bound/ISSUE.md` have the new wording. R5 of the evidence measured that an abandoned statement keeps its slot.
- Resolution reference: `docs(issues): [#3451] count timed-out requests, not statements, beyond the pool size`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250757173>

### F12 - "The tests above" are below

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6572329641>
- Concern: The In Scope list says "the tests above", but the tests are described in later sections.
- Solution: The item names the sections: "Regression Test Strategy" and the implementation plan.
- Current-tree verification: The In Scope list of `docs/issues/open/3451-running-query-time-bound/ISSUE.md` has the new item.
- Resolution reference: `docs(issues): [#3451] name the sections that hold the tests in scope`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250757173>

### F13 - The HTTP tracker is not the only caller that abandons a statement

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6572329641>
- Concern: The goal of R5 in the evidence says that on `develop` only the 5 second timeout of the HTTP tracker stops waiting for a statement. The REST API timeout and the UDP ring of 50 also abandon a statement.
- Solution: The goal of R5 no longer says "only", and names the timeout of the REST API and the UDP server when it aborts the oldest of its 50 active requests, which the run did not use.
- Current-tree verification: The REST API has a `TimeoutLayer` in `packages/axum-rest-api-server/src/routes.rs`, and the UDP server aborts the task of the oldest request in `packages/udp-server/src/server/request_buffer.rs`.
- Resolution reference: `docs(issues): [#3451] list the other callers that abandon a statement on develop`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250757173>

### F14 - Until #3121 is implemented the sum is 33 seconds

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6572329641>
- Concern: The same concern as F4, reviewed at the head before its fix, for decision 2 and for the paragraph of the implementation plan that says this issue does not need #3121 first.
- Solution: Design point 2 and decision 2 have the 33 seconds since the change of F4. New for this finding: the paragraph of the implementation plan says that, if this issue is implemented first, a request can take up to 33 seconds and T6 documents that figure.
- Current-tree verification: The paragraph below the implementation plan table of `docs/issues/open/3451-running-query-time-bound/ISSUE.md` has the sentence.
- Resolution reference: `docs(issues): [#3451] give the 33 second sum in the implementation plan too`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250757173>

### F15 - A connection older than its maximum lifetime frees its slot early

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6572329641>
- Concern: Design point 4 says that the slot of an abandoned statement stays taken until the server answers or the connection fails. `sqlx` closes a connection older than its 30 minute lifetime at once, which frees the slot early.
- Solution: Design point 4 records the exception, as read in the source and not measured, and that each such connection can leave one more statement on the server. The reason for keeping the slot in decision 4 counts those statements.
- Current-tree verification: `return_to_pool` in `sqlx-core` 0.8.6, `src/pool/connection.rs`, closes a connection for which `is_beyond_max_lifetime` is true before the ping that waits for the server; the default `max_lifetime` is 30 minutes in `src/pool/options.rs`. The `close` of both driver crates sends the quit message and shuts the stream down without waiting for a pending answer.
- Resolution reference: `docs(issues): [#3451] note that a connection past its maximum lifetime frees its slot`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250757173>

### F16 - The global count of the same event is still written

- PR number: 3454
- Source review ID: 6572329641
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6572329641>
- Concern: Design point 5 says that the listener continues with the next event after a torrent count that timed out. The handler still writes the global count of the same event first.
- Solution: Design point 5 says that the listener still writes the global count of the same event, as a statement of its own with its own deadline, and then takes the next event.
- Current-tree verification: `packages/tracker-core/src/statistics/event/handler.rs` calls `increase_torrent_downloads`, which logs the error and returns, and then `increase_global_downloads` for the same event.
- Resolution reference: `docs(issues): [#3451] say that the global count of the event is still written`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250757173>

### F17 - AC6 excludes the maximum lifetime exception

- PR number: 3454
- Source review ID: 6572843322
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108087425>
- Concern: AC6, as changed for F11, says that each timed-out statement keeps its slot and caps the timed-out statements at the pool size. Design point 4, as changed for F15, says that a connection past its maximum lifetime frees its slot at once and can leave one more statement on the server. A reviewer who tests with older connections could reject a correct implementation. The reviewer asks to qualify AC6 or to include the exception in its expected result.
- Solution: AC6 says that a timed-out statement keeps its slot while its connection is below the maximum lifetime, that the cap holds with such connections, and that a connection past its maximum lifetime frees its slot instead, which is also correct. The lifetimes note of "Design and Ownership Review" has the same exception. The severity is inferred from the reviewer's `P2` badge.
- Current-tree verification: AC6 and the lifetimes note of `docs/issues/open/3451-running-query-time-bound/ISSUE.md` both refer to design point 4. A search of that file for "keeps its slot", "keep the slot" and "stays taken" finds no other sentence that says every timed-out statement keeps its slot without pointing to design point 4 or sitting in it.
- Resolution reference: `docs(issues): [#3451] allow the maximum lifetime exception in AC6`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108150814>

### F18 - M4 produces no write unless the same peer announced before

- PR number: 3454
- Source review ID: 6573198938
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108381498>
- Concern: The tracker counts a download only when a peer it already knows changes to completed. A first announce with `event=completed` only adds the peer, and a second one from a peer that has already completed counts nothing. M4 says only to send `event=completed`, so the client that creates the persisted count produces no `UPDATE` and no `ERROR` afterwards, and the scenario looks like a failure of the fix. The reviewer asks to say that each counted event is a `started` followed by a `completed` from the same address and port.
- Solution: A paragraph below the scenarios table says that each counted event of M4 is a `started` and then a `completed` from the same address and port, and that M4 needs three peers. The M4 row points to it.
- Current-tree verification: `upsert_peer` and `update_metadata_on_update` in `packages/swarm-coordination-registry/src/swarm/coordinator.rs`: a download is counted only when a previous announce of the peer exists and was not completed.
- Resolution reference: `docs(issues): [#3451] say which announces make a counted completed event`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108474455>

### F19 - A reload can put a removed key back while its delete still waits

- PR number: 3454
- Source review ID: 6573198938
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6573198938>
- Concern: Design point 5 says that with #3364 a timeout cannot leave the running tracker accepting a removed key. That leaves out a case that #3364 still lists for its T3: the removal has failed, its delete still waits, and a reload puts the key back.
- Solution: The sentence says "a timeout alone", and names the two reloads that can put the key back: when the database never applies the delete, and when a reload runs while the delete still waits, as one of the orders of T3 in #3364.
- Current-tree verification: Order 3 of "Concurrent reload or upload" in `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md` describes that case.
- Resolution reference: `docs(issues): [#3451] name the reload that can put a removed key back`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8251945320>

### F20 - Decision 5 lists options that are neither chosen nor discarded

- PR number: 3454
- Source review ID: 6573198938
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6573198938>
- Concern: The introduction of "Alternatives considered" says that each decision lists the chosen option and then the discarded ones. Decision 5 now also has an option that is not decided and one that is not part of the issue.
- Solution: The introduction says that decision 5 also lists one option that is not decided yet and one that belongs to another issue.
- Current-tree verification: The introduction of "Alternatives considered" in `docs/issues/open/3451-running-query-time-bound/ISSUE.md` has the sentence.
- Resolution reference: `docs(issues): [#3451] say that decision 5 lists more than chosen and discarded options`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8251945320>

### F21 - The slot of an abandoned REST reload lacks the lifetime exception

- PR number: 3454
- Source review ID: 6573198938
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6573198938>
- Concern: Decision 3 says that a REST reload whose statement is not answered keeps a pool slot until the server answers, without the maximum lifetime exception of design point 4.
- Solution: The sentence ends with "with the exception of design point 4".
- Current-tree verification: The "Against" of the chosen option of decision 3 in `docs/issues/open/3451-running-query-time-bound/ISSUE.md` has the reference.
- Resolution reference: `docs(issues): [#3451] point the slot of an abandoned reload to the lifetime exception`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8251945320>

### F22 - The AC6 change has no progress entry

- PR number: 3454
- Source review ID: 6573198938
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6573198938>
- Concern: The change that qualified AC6 and the lifetimes note, made for F17, has no entry in the progress log of the specification.
- Solution: The progress log has an entry for it, stamped 10:04 UTC, the time of that commit.
- Current-tree verification: `git log -1 --format=%cI` of the commit `docs(issues): [#3451] allow the maximum lifetime exception in AC6` prints `2026-12-31T10:04:16Z`.
- Resolution reference: `docs(issues): [#3451] add the progress entry of the AC6 change`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8251945320>

### F23 - The undecided option would change more than AC3 and M3

- PR number: 3454
- Source review ID: 6573198938
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6573198938>
- Concern: The option without the deadline on the REST key and whitelist writes names AC3 and M3. It would also change AC4, AC11, design point 3, the window of design point 5, the first risk, and T3, T4 and T6. The four writes are driver methods of their own, so they can be exempt by statement, as in design point 3.
- Solution: The "Against" of the option no longer says that the drivers need a kind of statement chosen by caller: it says that the exemption would follow the statement and names the four methods. A new bullet lists everything the option would change.
- Current-tree verification: `add_key_to_keys` and `remove_key_from_keys` are methods of `AuthKeyStore`, and `add_info_hash_to_whitelist` and `remove_info_hash_from_whitelist` of `WhitelistStore`, in `packages/tracker-core/src/databases/traits/`.
- Resolution reference: `docs(issues): [#3451] list what the undecided option would change`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8251945320>

### F24 - No scenario delays a migration

- PR number: 3454
- Source review ID: 6573198938
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#pullrequestreview-6573198938>
- Concern: AC8 also names table creation and migrations, and no scenario delays them. A lock on `_sqlx_migrations` would.
- Solution: M7 has a third run that locks `_sqlx_migrations`, and its paragraph says that this delays a schema statement of AC8 and that it was read in the code and not run.
- Current-tree verification: The MySQL and PostgreSQL drivers run the `sqlx` migrator from their `schema_migrator.rs`, and it reads the applied migrations from `_sqlx_migrations`. No tracker was started against a locked `_sqlx_migrations` table.
- Resolution reference: `docs(issues): [#3451] delay the schema step too in the startup scenario`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8251945320>

### F25 - The audit does not record the second da2ce7 review

- PR number: 3454
- Source review ID: 6573352547
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108508062>
- Concern: The specification records changes made after the second review by `da2ce7`, but this audit stops at F17 and does not identify that review. The reviewer asks for a tracking row and a detail entry for each of its findings.
- Solution: No change in answer to this finding. The review read the head that held the fixes of that review. This record is pushed after the fixes, because it cites the replies, and the commit that adds F18 to F24 was pushed after the reviewed head. The reviewer marked its comment as addressed by that commit.
- Current-tree verification: The findings table and the detail entries of this record have F18 to F24, all with source review `6573198938`.
- Resolution reference: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108515574>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3454#discussion_r5108515574>

## Processing Log

- 2026-12-30 18:04 UTC - Started audit. Reviews on the pull request so far: `6564260164` by `claude[bot]`, a notice that automated review is disabled for a pull request from a fork, with no finding and no row; `6564286314` by `greptile-apps[bot]`, with one inline finding (F1). CodeRabbit shows a review in progress.
- 2026-12-30 18:07 UTC - Review `6564370429` by `coderabbitai[bot]`, at the head that records the pull request number: two inline findings (F2, and F3, which re-raises F1) and one finding in the review body with no thread (F4).
- 2026-12-30 18:14 UTC - F1, F3 and F4 fixed in three local commits, made between 18:03 and 18:14 and not pushed. F2 was held: its wording depends on whether key and whitelist writes keep the deadline, which is the maintainer's choice, and he was asked in the session.
- 2026-12-31 09:02 UTC - Review `6572329641` by `da2ce7`, state `APPROVED`, at the same pushed head: six inline findings (F5 to F10) and six in the review body with no thread (F11 to F16). F5 re-raises F2, F8 re-raises F1 and F14 re-raises F4. `da2ce7` at 09:02 and `josecelano` at 09:23 each commented an `ACK` of that head.
- 2026-12-31 09:54 UTC - F2 and F6 to F16 fixed in twelve commits, made between 09:38 and 09:51, each after the pre-commit script passed. F2 is fixed for the design as the maintainer approved it: the specification states the window, and records the option that removes it as not decided. Two more commits record the round in the progress log of the specification and update the timestamp of the evidence.
- 2026-12-31 09:59 UTC - Pushed the 17 commits made since the reviewed head, which makes both `ACK` comments stale. Then replied on the nine threads (09:58 to 09:59), posted one conversation comment for F4 (<https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250756695>) and one for F11 to F16 (<https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8250757173>), and resolved the seven threads that were still open. The two threads of `coderabbitai[bot]` (F2, F3) were already resolved when the replies were posted. A GraphQL read of the review threads after that showed nine threads, all resolved.
- 2026-12-31 10:00 UTC - Review `6572843322` by `greptile-apps[bot]`, at the head of the first push of the day: one inline finding (F17), caused by the changes for F11 and F15. In the same minute the sentence about this record was added to the pull request description and the record, without F17, was committed; it was pushed after that.
- 2026-12-31 10:08 UTC - F17 fixed in one commit and pushed; replied on its thread at 10:08 and resolved it. A GraphQL read of the review threads after that showed ten threads, all resolved.
- 2026-12-31 10:41 UTC - Review `6573198938` by `da2ce7`, state `APPROVED`, at the head that holds this record with F17: one inline finding (F18) and six in the review body with no thread (F19 to F24). `da2ce7` commented an `ACK` of that head at 10:41.
- 2026-12-31 10:54 UTC - F18 to F24 fixed in seven commits, made between 10:44 and 10:49, with an eighth for the progress log of the specification, and pushed, which makes that `ACK` stale. Replied on the thread of F18 at 10:53, posted one conversation comment for F19 to F24 (<https://github.com/torrust/torrust-tracker/pull/3454#issuecomment-8251945320>), and resolved the thread. A GraphQL read of the review threads after that showed eleven threads, all resolved.
- 2026-12-31 10:58 UTC - Review `6573352547` by `coderabbitai[bot]`, submitted at 10:57 at the head that held the fixes of F18 to F24 and not yet their rows in this record: one inline finding (F25), which asks for those rows. They were committed at 10:54 and pushed after the reviewed head. Replied on the thread at 10:58; the reviewer had already resolved it.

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

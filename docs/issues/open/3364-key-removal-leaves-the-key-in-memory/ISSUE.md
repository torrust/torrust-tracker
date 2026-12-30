---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3364
spec-path: docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md
branch: "3364-key-removal-leaves-the-key-in-memory-spec"
related-pr: 3368
last-updated-utc: "2026-12-28 09:58"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - packages/tracker-core/src/authentication/handler.rs
    - packages/axum-rest-api-server/src/v1/context/auth_key/mod.rs
    - docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3364 - A removed authentication key keeps working when the database removal does not succeed

## Goal

After an operator asks the tracker to remove an authentication key, the running tracker stops accepting that key,
whatever the database answers and however long it takes. The key is refused after the first request, so the operator
does not have to repeat it to close the access. A repeated removal that finds nothing left to remove answers `500`, as
today (Q4).

## Background

Source: da2ce7's hardening note on PR 3331,
[comment 7988201037](https://github.com/torrust/torrust-tracker/pull/3331#issuecomment-7988201037). The maintainer
asked to file it on 2026-12-25, in the session that closed issue #1166. The behavior predates that pull request.

### What happens

In private mode the tracker checks each announce against the keys it holds in memory. The database keeps the same keys
so they survive a restart. `DELETE /api/v1/key/{key}` must remove the key from both.

`KeysHandler::remove_peer_key` in `packages/tracker-core/src/authentication/handler.rs` first deletes the row, and
removes the key from memory only if that succeeded. Step by step, on a slow PostgreSQL or MySQL server:

1. The operator asks to remove a key. The `DELETE` statement waits in the database, for example for a row lock.
2. After 5 seconds the time limit of the REST API drops the request. The operator gets `408 Request Timeout`. The code
   that removes the key from memory never runs.
3. The database server still finishes the statement, so the row is gone.
4. The key keeps working, because it is still in memory.
5. The operator tries again. The delete finds no row, and the three drivers report that as `DeleteFailed`. The answer
   is `500`, and the key stays in memory. Every further attempt ends the same way.

Only `GET /api/v1/keys/reload` or a restart makes the tracker refuse the key. A key with an expiry is also refused once
it expires, unless the configuration sets `check_keys_expiration` to `false`.

The same dead end follows when the row disappears in another way while the tracker runs: somebody deletes it by hand,
or restores an older database.

### What it violates

The operator expects that a key they removed stops working. The rustdoc of `remove_peer_key` says that the key "is
removed from both the database and the in-memory repository".

### Impact

- A key that the operator is revoking, perhaps because it leaked, keeps giving access. The operator does see an error,
  but nothing tells them that the key still works or that a reload repairs it.
- Nobody can cause this from outside. It needs a slow database, or a change in the database behind the tracker's back.

### Verified against `torrust/develop` at `bd8aebd13` (2026-12-25)

Reproduction outcome: **Reproduced**, in `manual-verification-evidence.md`.

| Case | Trigger | First answer | Row after it | Key still works | Repeating the removal |
| ---- | ------- | ------------ | ------------ | --------------- | --------------------- |
| A | The row is deleted outside the tracker (SQLite) | `500` | gone | yes | `500` again, key still works |
| B | SQLite is locked for longer than 5 s | `408` | still there | yes | not run; the row is there, so it should succeed |
| C | The row is locked for 8 s (PostgreSQL 16 and MySQL 8.0) | `408` | gone | yes | `500` again, key still works |

Case C was found while writing this specification. The note on PR 3331 names only case A.

### The current behavior is pinned by a test

`it_should_keep_the_key_in_memory_when_removing_it_from_the_database_fails`, in the same file, expects the key to stay
in memory after a failed removal. It was added by issue #2902 (commit `b519bf113`), which described the existing
behavior in tests. Its [test plan](../../closed/2902-1347-add-tests-tracker-core/test-refactor-plans/authentication-handler-tests.md)
lists "every write goes to the database first, then to memory" as a decision of the module, read from the code. It also
names removing from memory first as a mutation that the test must catch. So the order may be intended, although the plan
gives no reason for it. The maintainer confirms the change with Q1; the fix then changes this test on purpose.

The order is right for adding a key: a key that could not be stored should not work. For removing one, it fails in the
unsafe direction.

## Scope

### In Scope

- `KeysHandler::remove_peer_key`: the order of the two removals, and the meaning of a delete that finds no row.
- A log line for a removal that finds the key in neither place, so that an operator can tell it from a failure of the
  database (Q4).
- The existing test named above, and new regression tests.
- The rustdoc of `remove_peer_key` and the "Delete an authentication key" section of
  `packages/axum-rest-api-server/src/v1/context/auth_key/mod.rs`.

### Out of Scope

- The answer to a request for a key that is in neither the database nor memory. It stays `500`, as documented (Q4).
  A better answer is a breaking change of the REST API and belongs to its version 2, issue #144.
- The level of the existing log lines of a failed removal: the draft `docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md`
  owns it.
- The 5 second time limit of the REST API.
- The whitelist. `WhitelistManager::remove_torrent_from_whitelist` has the same order, so a dropped request can also
  leave a torrent in memory. There a delete that finds no row is a success, so repeating the request repairs it. This
  was read in the code and not reproduced. See Q3.

## Design Decisions

The maintainer (josecelano) approved this specification with every recommendation of the table on 2026-12-25, in the
session that wrote it, with the words "Approve, open both". So the answers are Q1 (a), Q2 (a) and Q3 (a). Q4 came
up in review and was decided on 2026-12-28; its section is below the table.

| ID | Question | Options | Recommendation |
| -- | -------- | ------- | -------------- |
| Q1 | Which removal goes first? | (a) Memory first, then the database. (b) Database first as today, but a delete that finds no row also removes the key from memory. | (a). The key stops working at once, also when the request is dropped. With (b) the first answer of case C still leaves the key working until the operator repeats the request. The cost of (a): if the database really fails, the key is refused now but returns at the next reload or restart, because its row is still there. The operator got an error and can repeat the removal. A second cost, found in review: when the database does delete the row after the request was dropped, a repeated removal answers `500` although the key is gone (Q4). With (b) and Q2 (a) that repeat would answer `200`, but the key would work until then. |
| Q2 | What is the answer when the key was in memory but had no row? | (a) `200`, because the key is now in neither place. (b) `500` as today, although the key was removed. | (a). The operator asked for the key to be gone, and it is. |
| Q3 | Does the whitelist get the same order in this issue? | (a) No, only record it. (b) Yes. | (a). Repeating the request already repairs it, and it gives no access that somebody is trying to revoke. |
| Q4 | What does a repeated removal answer when the first one already removed the key from both places? | (a) `500` as today. (b) `200` for any delete that finds no row. (c) `404`. | (a). See below. |

### Q4: a repeated removal can answer `500` although the key is gone

da2ce7's review of PR 3368 found this case
([comment 5060444804](https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5060444804)). With Q1 (a) and
Q2 (a), the first removal of case C ends with `408`, the key leaves memory, and the database then deletes the row. The
same happens when the delete commits and its reply is lost. A repeated removal finds the key in neither place. That is
the request the Out of Scope section keeps at `500`, so every repeat answers `500`. The access is closed after the first
request; what is wrong is only the answer the operator gets.

The maintainer (josecelano) decided on 2026-12-28, in the session that processed that review:

- **Keep the `500` now**, with the words "Keep 500". Both other options change a documented answer that the contract
  test `should_fail_without_a_source_path_when_the_auth_key_to_delete_does_not_exist` holds. His reason, the same day:
  "we are postponing breaking changes in the REST API until we publish version 2 of the API. We should make only
  changes that are bugs or security issues." The security problem is closed by Q1 (a).
- **`404` is the better answer, for version 2 of the REST API** (issue #144). It tells the operator that the key does
  not exist, which is what they want after a removal. It reveals nothing to an attacker today, because every API token
  has full administration permissions. It must be reviewed if the endpoint becomes public or tokens get different
  permissions.

What this issue does about it:

- The operator documentation says that a `500` on a repeated removal can mean that the key is already gone, and that
  the key stops working after the first request either way (T4).
- The tracker writes a log line when a removal finds the key in neither place, so that the operator can tell this `500`
  from a failure of the database. This was part of the proposal the maintainer answered with "Keep 500". The answer of
  the REST API does not change. The request causes the line and the tracker did not fail, so by the ADR on request log
  levels its level is not `ERROR`; the implementation chooses the level by that ADR.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` (log lines of failed
  requests; not changed here).
- ADRs to create: `None known`. If Q1 is answered with (a), the rustdoc of `remove_peer_key` states the order and why.

## Design and Ownership Review

- **Responsibility:** `KeysHandler` owns the agreement between the database and memory. The drivers keep reporting how
  many rows they deleted; the REST API keeps mapping the result to an answer.
- **Drop path:** the caller can drop the future of `remove_peer_key` at any `await`. With Q1 (a), the key is out of
  memory before the first `await` on the database, so a dropped request cannot leave it usable.
- **Deadline:** the time limit of the REST API already bounds the request. This issue adds none.
- **Concurrent reload or upload:** four orders can end with the key accepted and no row. T3 closes or accepts each one:
  1. A reload reads the rows and replaces the keys in memory between the two removals. The delete then succeeds.
  2. A reload reads the rows before the removal starts, and replaces the keys in memory after the removal ended.
     `load_peer_keys_from_database` waits for the rows and only then calls `reset_with`. Removing the key from memory a
     second time after the delete does not cover this order.
  3. The removal ended with `408`, its delete still waits in the database, and the operator reloads the keys, which is
     today's remedy. The reload puts the key back and the row goes afterwards. A lock held inside `remove_peer_key` does
     not cover this order, because its future was dropped. Repeating the removal repairs it, with `200` (Q2).
  4. An upload of the same key overlaps the removal. It writes the row first and memory second, so the removal can run
     between the two.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- Analysis: the section "What happens".
- Reproduction: done, V1 and V2 in `manual-verification-evidence.md`.
- Regression tests: written and seen red before the fix (T1).
- Fix, green run and like-for-like recheck with the same two scripts (T2 to T5).

## Regression Test Strategy

The boundary is a unit test of `KeysHandler` over `MockAuthKeyStore`, next to the existing tests in `handler.rs`. The
defect is a decision of that function, and the mock gives each outcome of the store without a database. Four cases:

1. The store finds no row, and the key is in memory: the key is no longer in memory, and the result is `Ok` (Q2).
2. The store never answers and the caller drops the future: the key is no longer in memory.
3. The store fails for another reason: the key is no longer in memory and the error is returned. This replaces the
   existing test that expects the opposite.
4. The store finds no row, and the key is not in memory: the error is returned (Q4). This is the repeated removal of
   case C, and it holds the other side of case 1: only a key that was in memory turns "no row" into `Ok`.

These cases assume Q1 (a). With (b), only the first one applies.

At the REST API, the existing contract test `should_fail_without_a_source_path_when_the_auth_key_to_delete_does_not_exist`
already holds the `500` of case 4 and does not change.

Two facts for whoever writes them:

- The handler sees "no row" as `DeleteFailed` with `error_code` 0, the number of deleted rows. The mock of the existing
  test uses `error_code: 1`, a count for which the drivers return `Ok`, so it stands for no real outcome.
- `InMemoryKeyRepository::remove` returns nothing today, so it cannot say whether the key was there. Cases 1 and 4
  and the log line of Q4 need that answer.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO | Regression tests, seen red | The four cases above run against the current code; the red output is in the evidence file. Case 4 already passes today, because it describes an answer that stays. |
| T2  | TODO | Fix `remove_peer_key` | The tests of T1 pass. The answer for a key without a row follows Q2, and for a key in neither place Q4, with its log line. |
| T3  | TODO | Decide the concurrent reload and upload | Each of the four orders in "Design and Ownership Review" is closed with a test, or recorded as accepted with the reason. Depends on T2. |
| T4  | TODO | Update the documentation | The rustdoc of `remove_peer_key` and of the REST API endpoint describe the new behavior. The endpoint documentation says that a `500` on a repeated removal can mean that the key is already gone, and that the key is refused after the first request either way (Q4). |
| T5  | TODO | Recheck and close | V1 and V2 repeated with the same scripts on the final code; acceptance criteria and completion review. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1, T2 | The regression tests and the fix, so that no commit has failing tests; the red run is in the evidence file | Commit after focused validation and required review. |
| T3 | The reload decision, with its test if the gap is closed | Commit after focused validation and required review. |
| T4 | Documentation | Commit after review. |
| T5 | Recheck evidence and acceptance updates | Commit after review. |

For tests, follow the `write-unit-test` skill and record the design review of each increment before its commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/key-removal-leaves-the-key-in-memory/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (open questions answered)
- [x] GitHub issue created and issue number added to this spec
- [ ] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-25 12:55 UTC - Claude Code (Claude Opus 5.6) - Drafted from da2ce7's note on PR 3331. Reproduced on SQLite, PostgreSQL and MySQL, and found that a slow database is enough to cause it (case C). Q1 to Q3 are open for the maintainer - `manual-verification-evidence.md`
- 2026-12-25 13:09 UTC - Claude Code (Claude Opus 5.6) - The maintainer approved the specification and the recommended answers: Q1 (a), Q2 (a) and Q3 (a). The approval includes creating the public GitHub issue.
- 2026-12-25 13:10 UTC - Claude Code (Claude Opus 5.6) - Created GitHub issue #3364 and moved this specification from `docs/issues/drafts/` to `docs/issues/open/`. - <https://github.com/torrust/torrust-tracker/issues/3364>
- 2026-12-25 13:32 UTC - Claude Code (Claude Opus 5.6) - Review round 1 of PR 3368 (Greptile, 2 findings, both in the reproduction scripts): V1 cleans up its lock helper and markers, and V2 confirms the row lock before the removal. Repeated V1 and V2 with the same results - `docs/pr-reviews/pr-3368-review/PR-REVIEW.md`
- 2026-12-28 09:58 UTC - Claude Code (Claude Fable 5.2) - Review round 2 of PR 3368 (da2ce7, 7 findings). The maintainer decided the blocking one in the session that processed the review: a repeated removal keeps answering `500` when nothing is left to remove, and `404` is a candidate for version 2 of the REST API (Q4). The Goal, AC1, AC3, AC4, the planned tests, M2, T2, T4 and the risks follow it; the reload orders for T3 are named - `docs/pr-reviews/pr-3368-review/PR-REVIEW.md`

## Acceptance Criteria

A reviewer ticks a criterion once it is verified; the author of the work leaves the criteria unticked.

- [ ] AC1: After a removal request that ends in any answer, or that is dropped by the time limit, the running tracker
      refuses the key, until the keys are loaded again from a database that still has its row (Q1 (a)). A reload or an
      upload of the same key that overlaps the removal follows what T3 decides.
- [ ] AC2: Removing a key that is in memory but has no row succeeds as Q2 decides, and the key is refused.
- [ ] AC3: When the database fails, the caller still gets an error. If the row is still there, repeating the removal
      once the database works succeeds. If the database deleted the row after all, the repeated removal answers `500`
      (Q4), the tracker logs that the key was in neither place, and the key stays refused.
- [ ] AC4: A normal removal, and the removal of a key that is in neither place, answer as before: `200` and `500`.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-core` and `cargo test -p torrust-tracker-axum-rest-api-server`
- Pre-push checks

### Manual Verification Scenarios

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | The row is missing, or SQLite is locked | `evidence/v1-sqlite.sh` | Before the fix: the key keeps working. After it: refused after the first request | IN_PROGRESS | V1 (before the fix, done) |
| M2  | The row is locked for 8 s on PostgreSQL and MySQL | `evidence/v2-database-servers.sh` | Before the fix: the key keeps working and repeating fails. After it: refused after the first request; the repeated removal still answers `500` (Q4), the key stays refused, and the log has the line for a key in neither place | IN_PROGRESS | V2 (before the fix, done) |

The scripts in `evidence/` are disposable: they automate a reproduction that needs a real tracker and an outside
actor, and the maintained protection is the regression tests. They stay in this folder with the closed spec. The short
Python parts only hold a lock, open a listener or edit a configuration file, where a Rust program would add a crate for
a few lines.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |
| AC4 | TODO | |

## Risks and Trade-offs

- With Q1 (a), a key whose database delete failed is refused now but returns after a reload or a restart. Mitigation:
  the operator gets an error, and the documentation says to repeat the removal.
- After a removal that was dropped or whose reply was lost, a repeated removal answers `500` although the key is gone
  (Q4). An operator can read it as a failure. Mitigation: the endpoint documentation explains it, the log line names
  the case, and `404` is recorded for version 2 of the REST API (issue #144).
- A client that treats the `500` for a key without a row as expected would now get `200` (Q2). The documented case, a
  key that does not exist anywhere, does not change.
- The draft on REST API log levels touches the same path. Whichever lands second checks the other.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.

## References

- Source comment: <https://github.com/torrust/torrust-tracker/pull/3331#issuecomment-7988201037>
- Related issues: #1166, #2902, #144 (version 2 of the REST API)
- Related PRs: #3331
- Related ADRs: `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md`

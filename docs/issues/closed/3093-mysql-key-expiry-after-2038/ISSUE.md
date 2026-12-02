---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p1
epic: null
github-issue: 3093
spec-path: docs/issues/closed/3093-mysql-key-expiry-after-2038/ISSUE.md
branch: "3093-mysql-key-expiry-after-2038"
related-pr: 3106
last-updated-utc: "2026-12-01 18:56"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - packages/tracker-core/migrations/README.md
    - packages/tracker-core/migrations/mysql/20240730183000_torrust_tracker_create_all_tables.sql
    - packages/tracker-core/migrations/mysql/20240730183500_torrust_tracker_keys_valid_until_nullable.sql
    - packages/tracker-core/migrations/mysql/20260409120000_torrust_tracker_widen_download_counters.sql
    - packages/tracker-core/src/databases/driver/mod.rs
    - packages/tracker-core/src/databases/driver/mysql/mod.rs
    - packages/tracker-core/src/databases/driver/mysql/auth_key_store.rs
    - packages/tracker-core/src/databases/driver/mysql/schema_migrator.rs
    - .github/workflows/db-compatibility.yaml
---

<!-- skill-link: create-issue -->

# Issue #3093 - MySQL Cannot Store an Authentication Key That Expires After 2038-01-19

Related: #3055 (a maximum key expiry in the domain), where the bug was found. Not a subissue: #3055 depends on this
fix, because the domain maximum must fit every store.

## Goal

The MySQL `keys.valid_until` column holds the same range as the SQLite and PostgreSQL columns (signed 64-bit), on
new and on existing databases, so a key that expires after 2038-01-19 03:14:07 UTC is stored and loaded on MySQL as
on the other two drivers.

## Background

### What happens

1. An admin asks a tracker that uses MySQL for a key valid for more than about 11 years: `POST /api/v1/keys` with
   `{"key": null, "seconds_valid": 400000000}`, or the generate-key endpoint `POST /api/v1/key/400000000`.
2. The tracker computes the expiry as the current time plus the duration, a Unix timestamp in seconds. For that
   request it is above 2147483647, the last second of 2038-01-19 03:14:07 UTC.
3. The MySQL driver (`add_key_to_keys` in `mysql/auth_key_store.rs`) binds the expiry as an `i64` and inserts it into
   `keys.valid_until`.
4. The column is `INT`, a signed 32-bit integer. MySQL rejects the insert with SQL state `22003` (numeric value out
   of range). No row is stored.
5. The driver reports `InvalidQuery`, the handler turns it into `PeerKeyError::DatabaseError`, and the client gets
   `500` (`failed to add key`, or `failed to generate key` on the generate-key endpoint).

The column was created as `INT (10) NOT NULL` by `20240730183000_torrust_tracker_create_all_tables.sql` and made
nullable, still `INT (10)`, by `20240730183500_torrust_tracker_keys_valid_until_nullable.sql`. A database that was
created before the embedded migrations existed (pre-v4) has the same column.

### Which contract it violates

The persistence layer must hold what the domain allows. The domain type of the expiry is a duration since the Unix
epoch, and the other two stores hold a signed 64-bit value (`INTEGER` in SQLite, `BIGINT` in PostgreSQL), so the same
request succeeds there. The limit is a property of one store only and the client cannot see it: the answer is a `500`,
not a validation error.

### Impact

Observable today on MySQL only: an admin cannot create a key that is valid for more than about 11.1 years (on
2026-11-30). The window shrinks by one second every second, and on 2038-01-19 no expiring key can be created at
all. Permanent keys (stored as `NULL`) are not affected. Loading is not affected: a value that could not be stored
cannot be loaded. Only a holder of an admin token reaches the endpoints.

Issue #3055 will define the maximum expiry of the domain (8210266876799 seconds). Its driver test "the store accepts
the domain maximum" cannot pass on MySQL until this column is widened.

### Reproduction

**Reproduced** on 2026-11-30 at the store seam and through a real tracker on MySQL 8.0. See
[`manual-verification-evidence.md`](manual-verification-evidence.md) (V1 and V2).

## Decision

Widen the column with a new forward-only migration, as `20260409120000_torrust_tracker_widen_download_counters.sql`
did for the download counters. Points for the maintainer to confirm in the review of this specification:

1. **The MySQL statement** is ``ALTER TABLE `keys` MODIFY `valid_until` BIGINT;``. `MODIFY` replaces the whole
   column definition, so leaving out `NOT NULL` keeps the column nullable (a permanent key is a `NULL`). Widening
   `INT` to `BIGINT` keeps every stored value. The plan proves both with rows that exist before the migration runs.
2. **One migration file per backend, with the same timestamp.** `packages/tracker-core/migrations/README.md` asks
   for the file in every backend folder so the migration history stays aligned, and the SQLite file of the
   download-counter migration is a comment-only no-op for that reason. So the SQLite and PostgreSQL files of this
   migration are comment-only no-ops (their columns are 64-bit already). PostgreSQL has no comment-only migration
   yet: if `sqlx` does not accept one there, the implementation stops and asks before choosing another form.
3. **The shipped migration files are not edited** (`README.md`, "Migration file immutability"): `sqlx` checks their
   checksums on every database that applied them.
4. **The `CREATE TABLE` in `mysql/mod.rs` is not changed.** The GitHub issue lists it as a place to update, but it
   is not production code: it is the test helper `create_legacy_pre_v4_schema`, which rebuilds the schema of a
   pre-v4 database on purpose, and that schema has `INT(10)`. It is the starting state the migration must upgrade,
   so it stays. No production `CREATE TABLE` exists outside the migration files.
5. **Test values.** The regression tests use 2147483648 seconds (the first second the column rejects) and
   4294967296 seconds (above the unsigned 32-bit range, so an `INT UNSIGNED` column would not pass). They do not
   use the maximum of the domain, which belongs to #3055.

How the migration reaches each kind of database (read from `mysql/schema_migrator.rs`):

| Database                                      | What `create_database_tables` does at startup                                                       |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| New                                           | Runs every migration in order; the column is created as `INT` and widened by the new one.           |
| Created by a tracker with embedded migrations | Runs only the new migration; `_sqlx_migrations` records the others.                                  |
| Pre-v4 (tables, no `_sqlx_migrations`)        | Records the three legacy migrations as applied, then runs the two later ones, the new one included. |

## Scope

### In Scope

- A new migration `<timestamp>_torrust_tracker_widen_keys_valid_until.sql` in `migrations/mysql/` (the `ALTER
  TABLE`), `migrations/sqlite/` and `migrations/postgresql/` (no-ops). The timestamp is taken from the clock when the
  file is written and is later than `20260409120000`.
- Driver tests: the regression tests below, and the migration counts that the three drivers' tests assert (4
  becomes 5).
- The evidence file: red and green runs, and the recheck on a real tracker.

### Out of Scope

- The maximum key expiry of the domain and the `500` for an expiry above `i64::MAX` seconds: #3055, owned by another
  session.
- Any change to the REST responses or to the error mapping of the key endpoints.
- The `id` columns and the other `INT` columns of the MySQL schema.
- `migrations/README.md` lists only the SQLite and MySQL folders, and the module documentation of
  `databases/mod.rs` says that every key must have an expiration date. Both are stale; neither is touched here.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: None known. The change follows the existing migration convention.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. Analysis: the `INT` column (hypothesis above, confirmed by the column type and SQL state `22003`).
2. Reproduction: at the store seam and through a real tracker on MySQL, recorded in
   [`manual-verification-evidence.md`](manual-verification-evidence.md) (**Reproduced**).
3. Regression-test boundary: see below.
4. Red run recorded before the fix (T2).
5. Fix (T3), then the green run and the like-for-like recheck on a real tracker after the last production change
   (T4).

## Regression Test Strategy

The defect is a property of a real MySQL column, so the smallest maintained boundary that can fail for it is the
existing database-compatibility test of the driver (`run_mysql_driver_tests`, behind the `db-compatibility-tests`
feature and `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST`), which starts a MySQL container. A unit test with a fake
store cannot see a column type. The Database Compatibility workflow runs that test on MySQL 8.0 and 8.4 for every
change under `packages/tracker-core/`.

| Boundary                                                   | Test (name sketch)                                                                                       | Why this boundary                                                                                  |
| ---------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Shared driver scenarios (`driver::tests::run_tests`)       | `it_should_save_and_load_an_authentication_key_that_expires_after_2038`, for 2147483648 and 4294967296 s | The causal seam, `add_key_to_keys` then `get_key_from_keys`. It runs on the three drivers, so it states the range every store must hold. |
| MySQL upgrade path (legacy part of `run_mysql_driver_tests`) | Rows stored before the migration (one `NULL`, one 2147483647) are loaded unchanged after it; `keys.valid_until` is `bigint` and nullable; a key that expires after 2038 is then stored | The migration must keep existing rows and `NULL`s, and must reach a database that already has the `INT` column. |

Red before the fix, on MySQL: the shared scenario fails at the insert with `StatementRejected` and code `22003`; the
upgrade test fails at the column-type assertion. On SQLite and PostgreSQL the shared scenario passes before and after
the fix, which is the expected result there (their columns are 64-bit).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                                                                   | Notes / Expected Output                                                                                                   |
| --- | ------ | -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| T0  | DONE   | Analyze and reproduce at the store seam and on a real tracker                          | Evidence file sections V1 and V2.                                                                                         |
| T1  | DONE   | Write the two regression tests                                                         | The tests compile; no production change yet.                                                                              |
| T2  | DONE   | Run them red on MySQL 8.0 and record the output                                        | Shared scenario fails with `22003`; upgrade test fails at the column type. Output in the evidence file (V3).              |
| T3  | DONE   | Fix: the migration files in the three backend folders; the migration counts in the tests | `run_mysql_driver_tests` green on MySQL 8.0 locally; on MySQL 8.4 its Database Compatibility job passed at the first head of the PR on the commit `docs(pr-reviews): [#3093] record the second review round of PR 3106 in the audit record` and, after the merge of `develop`, on the commit `docs(issues): [#3093] record the merge of develop and the maximum key expiry run on MySQL` (V3). `run_postgres_driver_tests` and the SQLite tests green (V3). |
| T4  | DONE   | `linter all`, then the like-for-like recheck on a real tracker                         | On the database state of V2 (an `INT` column with rows), the fixed tracker migrates at startup, keeps both rows, and requests 2 and 3 of V2 answer `200` (V4). |
| T5  | IN_PROGRESS   | Review loop, completion review                                                         | Checks green, reviews addressed.                                                                                          |

## Commit Points

| Task  | Coherent change set                                   | Commit policy                                        |
| ----- | ----------------------------------------------------- | ---------------------------------------------------- |
| T1-T2 | Failing regression tests plus the red evidence        | Commit after focused validation and required review. |
| T3    | The migration files and the migration counts          | Commit after focused validation and required review. |
| T4    | Green and recheck evidence                            | Commit after focused validation and required review. |

Tests follow the `write-unit-test` skill. The test-design review (the prose-first Arrange-Act-Assert comparison) of
each passing increment is recorded in `test-design-review.md` in this folder, before maintainer review and commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/closed/3093-mysql-key-expiry-after-2038/ISSUE.md` (drafted in `open/`, archived after the merge)
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer reports recorded in issue-local `agent-review-reports.md` when reviewers received this folder-style specification
- [x] Committer verified spec progress is up to date before commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-30 17:17 UTC - Claude Code (Claude Fable 5.2) - Drafted the spec for the existing GitHub issue #3093 and reproduced the bug at the store seam and on a real tracker on MySQL 8.0 - [evidence](manual-verification-evidence.md)
- 2026-11-30 17:22 UTC - Claude Code (Claude Fable 5.2) - Maintainer approved the draft; spec-only PR next
- 2026-12-01 10:05 UTC - Maintainer merged the spec-only PR (#3097)
- 2026-12-01 10:20 UTC - Claude Code (Claude Sonnet 5.5) - Wrote the two regression tests and saw them red on MySQL 8.0; added the migration and the migration counts and saw them green on MySQL 8.0, PostgreSQL and SQLite; like-for-like recheck on the V2 database passed (V4). No material discovery: the cause, the fix and the verification matched this spec, so no retrospective is needed - [evidence](manual-verification-evidence.md), [test design review](test-design-review.md)
- 2026-12-01 11:42 UTC - Claude Code (Claude Sonnet 5.5) - Review round 1 of PR #3106 (da2ce7, approved, six minor and nit findings): restored a dropped column-type assertion in the upgrade test, named the 32-bit limit constant, re-ran the red runs on the test code of the test commit, and corrected commit ids, a stale statement and the request stamps in the evidence - [audit record](../../../pr-reviews/pr-3106-review/PR-REVIEW.md)
- 2026-12-01 16:10 UTC - Claude Code (Claude Sonnet 5.5) - PR #3106 conflicted with `develop` (issue #3055 added a shared driver test next to the one of this branch): merged `torrust/develop` into the branch, kept both tests, and enabled the maximum key expiry test on MySQL, as the comment of #3055 asked; MySQL 8.0, PostgreSQL and the default tests pass on the merged tree - [evidence](manual-verification-evidence.md)
- 2026-12-01 18:56 UTC - Claude Code (Claude Sonnet 5.5) - PR #3106 merged by the maintainer on 2026-12-01 18:54 UTC after four review rounds (da2ce7 approved three heads, CodeRabbit's findings answered; audit record `docs/pr-reviews/pr-3106-review/PR-REVIEW.md`); GitHub issue #3093 closed by it. Archived this spec to `docs/issues/closed/`. No `agent-review-reports.md` was created: the reviews are on the pull request and in the audit record.

## Acceptance Criteria

- [x] AC1: On a MySQL database, new or existing, `keys.valid_until` is `BIGINT` and nullable after the tracker
      starts.
- [x] AC2: The MySQL driver stores and loads a key whose expiry is 2147483648 seconds and one whose expiry is
      4294967296 seconds; the same scenario passes on SQLite and PostgreSQL.
- [x] AC3: The migration keeps the rows that exist before it runs: an expiring key and a permanent key (`NULL`) are
      loaded unchanged after it.
- [x] AC4: On a real tracker on MySQL, `POST /api/v1/keys` with `seconds_valid` 400000000 and the generate-key
      endpoint with the same duration answer `200`.
- [x] AC5: No migration file that `develop` already has is modified.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass (MySQL 8.4: not run locally; its Database Compatibility job passed at the first head of the PR, on the commit `docs(pr-reviews): [#3093] record the second review round of PR 3106 in the audit record` and, after the merge of `develop`, on the commit `docs(issues): [#3093] record the merge of develop and the maximum key expiry run on MySQL`, see V3)
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes (none needed: the migration runs at startup and no setting changes)

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-core` (SQLite scenarios included)
- `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_mysql_driver_tests -- --nocapture`,
  with the default image tag `8.0` and with `TORRUST_TRACKER_CORE_MYSQL_DRIVER_IMAGE_TAG=8.4`
- `TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_postgres_driver_tests -- --nocapture`
- The pre-commit and pre-push checks, and the Database Compatibility workflow on the PR.

### Manual Verification Scenarios

| ID  | Scenario                                              | Human-oriented command/steps                                                                                       | Expected Result                                                                                         | Status | Evidence                                     |
| --- | ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Before the fix: the store seam                        | Temporary code in `run_mysql_driver_tests` that stores three expiries with `add_key_to_keys`                       | 2147483647 is stored; 2147483648 and 4294967296 are rejected with `22003`                               | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Before the fix: four requests on a real tracker on MySQL | `curl` the four requests of V2 (two controls, the two requests for a key valid for 400000000 seconds), then query the table | `200` for the controls, `500` for the two long keys; the column is `int`                                | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | After the fix: the same four requests as M2, on a database that the unfixed tracker created and filled | Build the unfixed tracker, repeat the two controls of M2 on a fresh MySQL database, stop it, start the fixed tracker on the same database, send the four requests, then query the table | The new migration is recorded; the two rows from before are unchanged; the four requests answer `200`; the column is `bigint` and nullable | DONE   | `manual-verification-evidence.md` section V4 |

The M3 recheck runs after the last production change, including changes made for review findings.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | Evidence V4 (`bigint`, `YES` on the real database) and the upgrade test assertions, green in V3. |
| AC2   | DONE                   | Shared scenario: red then green on MySQL 8.0, green on PostgreSQL and SQLite (V3). |
| AC3   | DONE                   | Upgrade test (V3) and rows 1 and 2 unchanged in V4. |
| AC4   | DONE                   | Requests 2 and 3 answer `200` in V4. |
| AC5   | DONE                   | The diff of the branch adds three files and changes no migration file that `develop` has. |

## Risks and Trade-offs

- The migration runs by itself when the upgraded tracker starts. On MySQL, changing `INT` to `BIGINT` rebuilds the
  table and blocks writes to it meanwhile. Mitigation: the `keys` table has one row per authentication key, so it is
  small; the download-counter migration already did the same on the much larger `torrents` table.
- After the migration, an older tracker binary does not start on that database: `sqlx` refuses a database that
  records a migration the binary does not have. This is the same for every migration added since the embedded
  migrator exists, and it is not new here.
- A comment-only migration is new for PostgreSQL (Decision, point 2). Mitigation: `run_postgres_driver_tests` runs it
  on a real server before the PR is opened.
- The regression tests need Docker, so they do not run in the default `cargo test`. Mitigation: the Database
  Compatibility workflow runs them on every PR that changes `packages/tracker-core/`.

## Implementation Completion Review

- Retrospective: not needed; see the last progress-log entry
- After implementation, compare the result with this specification. Create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this folder when there are invalidated assumptions, material
  design changes, unexpected validation findings or reusable lessons; otherwise add a progress-log entry that says
  why the work had no material discovery.

## References

- Related issues: #3055
- Related ADRs: none

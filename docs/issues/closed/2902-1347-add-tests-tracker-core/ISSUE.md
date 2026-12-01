---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: 1347
github-issue: 2902
spec-path: docs/issues/closed/2902-1347-add-tests-tracker-core/ISSUE.md
branch: "2902-1347-add-tests-tracker-core-final"
related-pr: 3098
last-updated-utc: "2026-12-01 10:30"
semantic-links:
  skill-links:
    - create-issue
    - write-unit-test
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/issues/open/1347-overhaul-packages-testing/EPIC.md
    - docs/issues/open/1347-overhaul-packages-testing/subissue-spec-guidelines.md
    - docs/issues/closed/2824-1347-add-tests-primitives/ISSUE.md
    - docs/issues/closed/2637-1347-add-tests-axum-rest-api-server/ISSUE.md
    - docs/issues/closed/1349-1347-add-tests-http-core/ISSUE.md
    - docs/issues/closed/1348-1347-add-tests-udp-core/ISSUE.md
    - docs/issues/closed/2902-1347-add-tests-tracker-core/coverage-evidence.md
    - packages/tracker-core
---

<!-- skill-link: create-issue -->

# Issue #2902 - Add Tests to the Tracker-Core Package

Parent EPIC: #1347 - Overhaul: Packages Testing

## Goal

Increase the maintainable, package-local test coverage of `torrust-tracker-core` by going over
every Rust source file in `packages/tracker-core/src/`. For each file: review the existing tests
against the `write-unit-test` skill, analyse coverage, add unit tests for the package-owned
behavior (the persistence failure paths, the statistics counters and listeners, and the failing
collaborator cases), and record the resulting per-file coverage. Behavior that needs a real
database server is assessed and owned explicitly, not left implicit.

Deliver the work as a short sequence of small pull requests, each merged before the next slice
starts.

## Background

`torrust-tracker-core` is the domain core of the tracker: the announce and scrape handlers, peer
authentication keys, the whitelist, torrent and swarm statistics, the in-memory and persisted
repositories, the database drivers (SQLite, MySQL, PostgreSQL) and the container that wires them.
It is 11,369 source lines in 62 files (51 with executable lines), with 157 unit tests, 12 integration tests
(`tests/integration.rs`) and a container-gated database suite. EPIC #1347 names it "the reference
for effective package-level test coverage" (see its Scope), and most of it is: 26 of the 51 files with
executable lines are at or above 98% unit-only coverage. The remaining gap is concentrated:

- The MySQL and PostgreSQL drivers (10 files, 728 measured lines) are 0-4% covered because their
  suite skips itself unless Docker and two environment variables are present.
- The SQLite stores and `databases/{error,setup}.rs` have their failure branches untested.
- `statistics/` (repository, metrics, persisted load, event listeners, handlers) is reached only by
  the integration binary.
- Many `?` regions (a failing `Database` or whitelist) are untested in the handlers and repositories.

Its unit-only lines (79.32%) are the lowest of the packages with a unit-only figure in the EPIC
coverage table: the latest figures there are `primitives` 94.07%, `axum-rest-api-server` 96.67%,
`udp-core` 98.04%, `udp-server` 98.18% and `http-core` 99.28%. Since the integration binary reaches only the `statistics/` files that no unit test
reaches, the aggregate and unit-only numbers differ in exactly that area.

## Baseline Coverage

Measured at `develop` commit `5833cdae9` with `cargo-llvm-cov 0.9.1` and stable Rust 1.100.0 from
a clean workspace (re-measured on 2026-11-18, after `stable` moved from Rust 1.99.1 and
`cargo-llvm-cov 0.6.16` stopped reading Cargo's new test-binary layout; see
[coverage-evidence.md](coverage-evidence.md)); totals include only `packages/tracker-core/src/`
(the helpers of in-file test modules and `src/test_helpers.rs` included; `#[test]` functions are
not counted).

| Scope | Tests | Lines | Regions | Functions |
| --- | ---: | ---: | ---: | ---: |
| Unit-only (`--all-features --lib`) | 157 unit | 4,009 / 5,054 (79.32%) | 4,338 / 5,518 (78.62%) | 686 / 953 (71.98%) |
| Integration-only (`--all-features --test integration`) | 12 integration | 827 / 1,931 (42.83%) | 712 / 2,033 (35.02%) | 145 / 484 (29.96%) |
| Aggregate (`--all-features`) | 157 unit + 12 integration | 4,138 / 5,099 (81.15%) | 4,433 / 5,570 (79.59%) | 702 / 957 (73.35%) |
| Unit-only without `db-compatibility-tests` (`--lib`) | 155 unit (the two driver tests are not compiled) | 3,995 / 4,730 (84.46%) | 4,324 / 5,210 (82.99%) | 682 / 915 (74.54%) |

With the MySQL and PostgreSQL suites actually running (Docker `mysql:8.0` and `postgres:16`, both
`TORRUST_TRACKER_CORE_RUN_*_DRIVER_TEST=true`, images pulled with the maintainer's permission)
the aggregate is lines 4,725 / 5,099 (92.67%), regions 89.39%, functions 84.43%: the server drivers
reach 53-94% per file, and what stays uncovered there are the failure branches (F2). The default
runs above do not include them (F1).
The per-file inventory and the uncovered-line groups are in [coverage-evidence.md](coverage-evidence.md).
Indirect coverage from other packages' tests is not accepted as evidence.

## Key Package Responsibilities

| Rank | Responsibility | Source modules | Why it matters |
| ---: | --- | --- | --- |
| 1 | Persistence boundary | `databases/` (traits, `error.rs`, `setup.rs`, SQLite, MySQL, PostgreSQL drivers) | Keys, the whitelist and the download counters survive restarts only through it; a malformed row, a negative timestamp or a broken connection must surface as a typed error, never as silent loss. |
| 2 | Statistics and startup load | `statistics/` (repository, metrics, persisted load, listeners, handlers) | Counters and gauges feed the `/stats` and metrics endpoints; `load_persisted_metrics` restores the downloads total at startup; listeners must drain on shutdown. |
| 3 | Authentication, whitelist, torrent state | `authentication/`, `whitelist/`, `torrent/` | Decide who may announce; every one of their repositories depends on a `Database` that can fail. Already well covered; the failure cases are the gap. |
| 4 | Announce and scrape | `announce_handler.rs`, `scrape_handler.rs` | The hot path of the tracker. 99-100% covered; confirm no decision is left to the integration binary. |
| 5 | Wiring | `container.rs`, `lib.rs`, `error.rs`, `test_helpers.rs`, `peer_tests.rs` | Composition and error conversions. |

## Coverage Objectives

EPIC #1347 sets qualitative, risk-based objectives, not a numeric target.

1. **Highest** - the SQLite persistence boundary: every store's parse and query failure branch, the
   `MalformedDatabaseRecord` mapping, `Sqlite::new` path handling, and the `sqlx` error to
   `databases::error::Error` mapping (including the migration error).
2. **High** - the statistics counters, gauges and the persisted-load path, and the listener
   wrappers (spawn, event handled, cancel); each must be protected by a unit test, not only the
   integration binary.
3. **Medium** - failing-`Database` propagation in the authentication, whitelist and announce paths
   (the `?` regions), the container's `Persistence` error mapping and the `TrackerCoreError`
   conversions.
4. **Assessed, owner recorded** - the MySQL and PostgreSQL drivers: unit tests only for what needs
   no server (error mapping against an unreachable endpoint, if non-flaky); the happy path stays
   with the `db-compatibility` workflow and its owner is recorded (questions Q1-Q3).
5. **Low** - logging-only handlers, test support and assertion-only lines.

The objective is met when every package-owned highest and high decision is protected by a unit
test, and every other uncovered group has a recorded owner-based reason, not when a percentage is
reached.

## Test-Technique Assessment

See the table in [coverage-evidence.md](coverage-evidence.md#test-technique-assessment-initial).
Unit tests are the primary level; the 12 existing integration tests stay as they are. Property-based
testing is assessed per seam: the candidates are the authentication `Key` round trip and the
expiry/`parse_valid_until` bounds (the package has no property-test dependency; `quickcheck` was
added to `primitives` and `udp-core` by their issues, following `add-rust-dependency`). A property
is added only if it protects a state that examples miss.

## Scope

### In Scope

- The complete per-file inventory and baseline ([coverage-evidence.md](coverage-evidence.md)).
- Process every file through the per-file workflow below. Each file gets one concise decision record
  (about 40 lines) in `test-refactor-plans/`; no-change files may share one record.
- Add focused, deterministic unit tests for package-owned decisions, using temp SQLite files, the
  `testing` feature's `TorrentMetricsStore` mock and small failing fakes of the persistence traits.
  Review existing tests against `write-unit-test` and refactor those that have smells only when a
  record says so.
- Record the container-gated measurement (T1b, done).
- Dev-dependencies a record justifies (`quickcheck`), following `add-rust-dependency` and
  `cargo machete --with-metadata`.
- Documentation-comment corrections in the files under test.
- Hand off production findings through the [findings procedure](#findings-during-implementation).
- A bounded mutation sample after the last test increment.
- Issue-local `lessons.md` for reusable lessons; promoting them elsewhere is a separate small PR.

### Out of Scope

- Production behavior changes in `packages/tracker-core/src/`, unless the maintainer decides a
  small defect is fixed here (it then goes to its own `fix` commit in the first test slice that
  needs it).
- Tests of other packages that use `tracker-core`; shared test-support reorganization; #2301 and
  #2361.
- Changing the container-gated MySQL/PostgreSQL suites or their CI workflow (assessed only; see Q2).
- Refactoring the three copies of `parse_valid_until` and the row mapping into one helper
  (finding F2).
- Coverage-percentage targets and tests added only to move line totals.
- Cross-cutting process, skill or pattern-catalog edits.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260429000000_keep_database_as_aggregate_supertrait.md` (the `Database`
  trait shape the failing fakes implement),
  `docs/adrs/20261021190318_share_workspace_test_support_through_testing_features.md` (the
  `testing` feature and the `TorrentMetricsStore` mock),
  `docs/adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md` (any log
  assertion), `docs/adrs/20260603000000_keep_unit_tests_inside_container_build.md` (unit tests run
  in the container build, so they must not need Docker) and
  `docs/adrs/20260926142648_adopt_self_hosted_hetzner_runner_for_container_tests.md` (where the
  container-gated suites run).
- No package-local ADRs. None to create; if a design question (Q2) needs a decision record, it goes
  to its own issue under `create-adr`.

## Design and Ownership Review

Questions each file's record must answer; the first four are already in the
[Findings Register](#findings-register):

- The database suites pass without running (F1): never claim their coverage from a green run.
- Three copies of the same row-to-key mapping (F2): a test of one copy does not protect the others.
- `Key` derives `Deserialize` without validation (F3): do not pin the accepted inputs of the derive.
- The persisted whitelist `add` and `remove` check then write (F4): do not pin the race.
- The swarm registry and the `events` package own the registry state and the drain behavior: this
  package tests its own wiring and statistics, not theirs.

## Asynchronous Work, Cleanup and Test Fixtures

S1 spawns and cancels the statistics listeners, S2, S4 and S5 open SQLite databases on disk, and
each slice may add a failing fake of the persistence traits, so the `create-issue` rules for
asynchronous I/O, resource cleanup and reusable fixtures apply. Each file's decision record that adds
such a test restates the parts it uses.

Responsibility and ownership map:

| Resource | Created by | Owner of normal cleanup | Owner of failure and drop-path cleanup |
| --- | --- | --- | --- |
| Spawned listener task (`run_*_event_listener`) | The test | The test: cancels the `CancellationToken`, then awaits the `JoinHandle` | The `#[tokio::test]` runtime: when a test panics, dropping the per-test runtime drops the task. The test never relies on a detached task finishing |
| Event sender and receiver | The test, through the swarm registry's channel | The test drops the sender after the last event | Dropped with the test's stack frame |
| SQLite database file (new tests) | The test, in a `tempfile::TempDir` it owns | `TempDir` drop at the end of the test | `TempDir` drop during unwinding after a failed assertion |
| SQLite database file (existing tests) | `test_helpers::tests::ephemeral_configuration`, `ephemeral_configuration_for_listed_tracker` and `ephemeral_tracker_configuration`, and `tests/common/fixtures.rs` (since the F5 fix) | The test: the returned value's private `TempDir` removes the directory when the test drops it | `TempDir` drop during unwinding; an early drop makes SQLite fail to open the file, so misuse fails the test (F5, fixed) |
| Failing fake of a persistence trait | The slice's test module | Dropped with the test | Dropped with the test; holds no global or shared state |
| MySQL and PostgreSQL containers | `testcontainers` in the existing suites | `testcontainers` (unchanged by this issue) | `testcontainers` (unchanged) |
| Drain of queued events after cancellation | `torrust-tracker-events` (`drain`) | The `events` package; this package tests only that its listeners call it | The `events` package |

Lifetime invariants:

- Normal path: when a test returns, its listener task has finished (the `JoinHandle` was awaited), its
  temporary directory is removed and no fake is shared with another test.
- Failure and drop path: a failed assertion unwinds through the `TempDir` (directory removed) and
  ends the per-test runtime (task dropped); no test leaves a running task or a new file behind.
- New tests do not call `ephemeral_sqlite_database()` without a cleanup owner.

Deadlines: every awaited operation that waits on another task (awaiting a listener's `JoinHandle`,
waiting until an event has been handled, a drain) is wrapped in `tokio::time::timeout` with an
absolute deadline (5 seconds unless the record justifies another value) and fails with a message
naming the operation. Database calls on a local temporary SQLite file use the same bound when they
can wait on the pool. No test sleeps for a fixed time to wait for a result.

Design-review checkpoint (T2b): after the first passing vertical slice, meaning the first listener
test (spawn, handle one event, cancel, join under a deadline) and the first `TempDir`-owned SQLite
test pass in S1, stop and ask the maintainer to review the fixture shape before any other file
reuses it.

## Bug-Fix Process

The issue as a whole is coverage and test-design work, not a known defect. A defect found is handed
off through the findings procedure and fixed in its own issue under the `fix-bug` skill, unless the
maintainer decides a small one is fixed here; then the first slice that needs it follows the
`fix-bug` workflow and records the reproduction, the red and green regression-test results and the
final recheck in `manual-verification-evidence.md`.

## Regression Test Strategy

For each increment choose the smallest deterministic test that protects the package-owned behavior
and record it in the decision record. Never pin behavior that a handed-off finding reports as
wrong without a recorded maintainer decision: leave it uncovered with the finding as owner until
the fix merges.

## Findings During Implementation

A finding that needs a production change is handled this way (same procedure as #1348, #1349, #2637
and #2824):

1. Stop the current increment at a clean point.
2. Write a draft bug spec under `docs/issues/drafts/<short-topic>/ISSUE.md` on its own branch cut
   from `develop` (never on a slice branch), with the `Bug-Fix Process` and `Regression Test
   Strategy` sections, and a git-ignored `.tmp/<issue>-<short-topic>/HANDOFF.md`.
3. Stop and tell the maintainer; he decides whether this work pauses.
4. Record a progress-log entry and a `lessons.md` row naming the draft or issue.
5. Resume after a pause: rebase, re-measure the affected rows, re-check their records.

Non-bug findings (dead code, misleading docs) need only a `lessons.md` row.

### Findings Register

Found while writing this specification (code reading and the coverage runs, 2026-11-17). Each is a
proposal for the maintainer unless its status says otherwise.

| ID | Finding | Evidence | Proposed owner | Status |
| --- | --- | --- | --- | --- |
| F1 | `run_mysql_driver_tests` and `run_postgres_driver_tests` return `Ok(())` immediately when `TORRUST_TRACKER_CORE_RUN_*_DRIVER_TEST` is unset, so a local `cargo test --all-features` (and the Testing, coverage and container-build runs) reports them as `ok` without running anything; the skip notice is only a `tracing::info!` line. **This is by design, not a gap in CI:** `.github/workflows/db-compatibility.yaml` sets the variables and runs both suites on every change under `packages/tracker-core/`, against MySQL 8.0 and 8.4 and PostgreSQL 14 to 17; the gate keeps Docker out of the container-image build, which runs the unit tests (`packages/tracker-core/README.md`). What remains: (1) the README and `packages/AGENTS.md` commands omit `--features db-compatibility-tests` (without it the test module is not compiled, so they run nothing) and name only MySQL; (2) a skipped run reads as passed; (3) the published coverage (`coverage.yaml`) leaves the drivers out. | `databases/driver/mysql/mod.rs:204-207`, `postgres/mod.rs:185-188`, `.github/workflows/db-compatibility.yaml`, `packages/tracker-core/README.md` (Testing), `packages/AGENTS.md` (Testing Packages); the unit-only coverage log reports both tests `ok` in a 157-test run that finished in 0.13 s, and the run with the variables set took 9.32 s | Q2 answered: (1) fixed in S3 (documentation only); (2) and (3) handed to a separate issue (visible skip, for example `#[ignore = "..."]` with the workflow running `-- --ignored`, and the driver coverage in the published report). | DECIDED: (1) S3, (2)-(3) separate issue (to open) |
| F2 | The row-to-`PeerKey` mapping and `parse_valid_until` (negative timestamp to `MalformedDatabaseRecord`) are copied in the SQLite, MySQL and PostgreSQL `auth_key_store.rs`; the `u32` conversion of the aggregate metric is copied likewise. A test of the SQLite copy protects none of the others, and Docker-less tests cannot reach the MySQL and PostgreSQL copies. | `parse_valid_until` is identical in the three files (MySQL and PostgreSQL lines 119-125, SQLite lines 122-128) | Q4 answered: extract `parse_valid_until` into one shared function (taking the driver) in S2 and test it once; the plan of `sqlite/auth_key_store.rs` decided on 2026-11-22 that the row mapping follows: both are extracted (`parse_valid_until` and `peer_key_from_row`), the six copies of the mapping included. | DECIDED: S2 ([plan](test-refactor-plans/sqlite-auth-key-store-tests.md)) |
| F3 | `authentication::key::Key` derives `Deserialize` over its inner `String`, so deserializing a key skips the 32-character, ASCII-alphanumeric validation of `Key::new`. To confirm in the `peer_key.rs` record: where (if anywhere) a `Key` is deserialized from untrusted input (REST path and JSON are the candidates). | `authentication/key/peer_key.rs:127` | Confirm first; if reachable, a bug issue under `fix-bug`. | DECIDED: record only, not reachable (2026-11-25) |
| F4 | `PersistedWhitelist::add` and `remove` read `is_info_hash_whitelisted` and then write, without a transaction; two concurrent adds of the same hash can reach the driver's duplicate-insert error (a duplicate add was an error of the driver at the time). Probably benign (the in-memory whitelist is the read path), but the behavior is unspecified. | `whitelist/repository/persisted.rs:29-54` | Confirm with a throwaway test in the whitelist record; at most a documentation or small fix issue. | CONFIRMED as a bug on 2026-11-25 (199 of 200 concurrent duplicate adds fail); tracked as #3052 and fixed by #3061 (spec #3053, close-out #3071), which added its own concurrent add and remove tests: no further test is owed here |
| F5 | `ephemeral_sqlite_database()` (`packages/test-helpers/src/configuration.rs:85`) returns a bare `PathBuf` under `env::temp_dir()` with no cleanup owner. In this package it is called directly by `src/test_helpers.rs`, three other source files (`databases/driver/sqlite/mod.rs`, `sqlite/schema_migrator.rs`, `authentication/key/repository/persisted.rs`) and `tests/common/fixtures.rs`, and indirectly through `test_helpers::ephemeral_configuration` by most test modules that open a database, so every run leaves `data_*.db` files behind, the leak #2637 fixed for its own package in its S5. | Code reading, 2026-11-17 (review finding F1 of #2903); `grep -rn ephemeral_sqlite_database packages/tracker-core` | Q7 answered: fixed in this package with a `TempDir` guard owned by the test, in its own PR (split from S1 because #2907 planned the shared fix, which #2924 and #2925 (EPIC #2392) now take for the shared helper and the other packages). New tests never use the helper without a cleanup owner. | FIXED ([plan](test-refactor-plans/test-support-ephemeral-database-tests.md)): 0 files after a run, 72 before |
| F6 | `statistics::repository::Repository::set_gauge`, `increment_gauge` and `decrement_gauge` (and the `Metrics` wrappers they call) are public but unused: `describe_metrics` describes no gauge and no code in the workspace calls them. | `grep -rn` over `packages/` and `src/`, 2026-11-17 ([repository plan](test-refactor-plans/statistics-repository-tests.md)) | D1 answered: tested as public API in S1 while they exist; removing them is a breaking change for a separate issue if wanted. | DECIDED: tested in S1 |
| F7 | `key::generate_key(Some(lifetime))` unwraps `now_add(..)`, so a random expiring key with a `seconds_valid` that overflows the clock panics; the REST add-key and generate-key endpoints reach it with `u64::MAX`. | Reproduced 2026-11-25 while planning row 30 | A fix issue and session. | CONFIRMED as a bug; tracked as #3051 and fixed by #3064 (spec #3054, close-out #3072): `generate_key` now returns `Result<PeerKey, DurationOverflow>` and the fix added its own overflow tests: no further test is owed here |
| F8 | An expiry above `i64::MAX` seconds, which the fix of F7 no longer rejects, gives a 500 from the stores. | Found by the session of #3051 | A fix issue. | Tracked as #3055; nothing in this issue |

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`, `DEFERRED`.

| ID | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1 | DONE | Coverage evidence and complete module inventory | [coverage-evidence.md](coverage-evidence.md): baseline in four scopes, per-file uncovered groups, property candidacy, initial hypothesis for the 62 files. Delivered with this spec (S0). |
| T1b | DONE | Measure the container-gated scope | The `--all-features` run with `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST` and `TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST` set (images pulled with the maintainer's permission, 2026-11-17): lines 92.67% (re-measured 2026-11-18 with Rust 1.100.0). Recorded in `coverage-evidence.md`; informs the scope of S3. |
| T2 | DONE | Shared plan guidance | [`test-refactor-plans/README.md`](test-refactor-plans/README.md): two-phase sequence, guardrails, toolchain-pinned commands. First test slice (S1). |
| T2b | DONE | Design-review checkpoint | After the first listener test and the first `TempDir`-owned SQLite test pass in S1, the maintainer reviews the fixture shape (see [Asynchronous Work, Cleanup and Test Fixtures](#asynchronous-work-cleanup-and-test-fixtures)) before other files reuse it. The SQLite half is done: the fixture shape of the [temporary-database fix](test-refactor-plans/test-support-ephemeral-database-tests.md) was approved on 2026-11-17; the listener half (spawn, handle one event, cancel, join under a deadline) was approved on 2026-11-18 with the [listener tests](test-refactor-plans/statistics-event-listener-tests.md). |
| T3 | DONE | Process every ledger row through the per-file workflow | Each row ends in exactly one of: test added, no-change with reason, deferred with owner. |
| T4 | DONE | Bounded mutation assessment | `mutation-evidence.md`: configuration, survivors, reason for each unviable mutant. Last slice. |
| T5 | DONE | Reconcile evidence and progress state | Ledger, records, slice table, acceptance rows and both EPIC coverage tables agree; grep for `status: proposed` and stray `TODO` labels in finished records. |
| T6 | DONE | Final verification, acceptance review, retrospective | Automatic checks, manual verification, acceptance review, `implementation-retrospective.md` (or a log entry saying none was needed). |

After the last test-producing increment, stop for maintainer review before T4-T6 and the final PR.

## Pull-Request Slices

Each slice is one PR, merged before the next slice branch is cut from `develop`. The slicing below
is the proposal for the maintainer's approval (questions Q5, Q6):

| Slice | Content | Ledger rows | Branch | PR | Status |
| --- | --- | --- | --- | --- | --- |
| S0 | This specification, the T1 evidence, and the EPIC registration with the baseline | - | `2902-1347-add-tests-tracker-core-spec` | #2903 | DONE |
| S1 | T2, then `statistics/`: `repository.rs`, `metrics.rs`, `persisted/mod.rs`, `persisted/downloads.rs`, `event/listener.rs`, `event/handler.rs`, `mod.rs` (the only area reached just by the integration binary) | 1-7 | `2902-1347-add-tests-tracker-core-statistics` | #2988 | DONE |
| S2 | The SQLite persistence boundary: `sqlite/{auth_key_store,torrent_metrics_store,whitelist_store,mod,schema_migrator}.rs`, `databases/{error,setup}.rs`, `error.rs`, the extraction of `parse_valid_until` and the row mapping (Q4, F2), plus the `databases/traits` and `driver/mod.rs` no-change decisions | 8-17 | `2902-1347-add-tests-tracker-core-sqlite` | #3009 | DONE |
| S3 | MySQL and PostgreSQL drivers: Docker-free error-path tests if non-flaky, otherwise no-change rows with the `db-compatibility` workflow as owner (Q3); the README and `packages/AGENTS.md` driver-test commands (Q2) | 18-27 | `2902-1347-add-tests-tracker-core-server-drivers` | #3036 | DONE |
| S4 | Authentication and whitelist: failing-`Database` propagation, `Key` property decision (F3, F4 checks) | 28-39 | `2902-1347-add-tests-tracker-core-auth-whitelist` | #3056 | DONE |
| S5 | `torrent/`, `announce_handler.rs`, `scrape_handler.rs`, `container.rs`, `lib.rs`, `test_helpers.rs`, `peer_tests.rs`, then T4-T6; updates the EPIC tables; the spec moves to `docs/issues/closed/` in a separate `cleanup-completed-issues` PR after the issue closes | 40-45 | `2902-1347-add-tests-tracker-core-final` | #3098 | DONE |

Rules: S0 to S4 use `Related to #2902`; only S5 uses `Closes #2902`. Do not stack branches; keep
at most one implementation PR open. Titles follow the repository convention, for example
`test(tracker-core): [#2902] cover the statistics counters and gauges`. Each PR updates the
ledger, the slice table, the slice measurement in `coverage-evidence.md` and the EPIC "Latest"
values. The tracker-wide manual scenarios (M1-M3) and the mutation run happen once, in S5.
Re-measure the baseline at the start of every slice, in all four scopes.

## Commit Points

| Task | Change set | Policy |
| --- | --- | --- |
| Spec (S0) | This specification, evidence, EPIC registration | One signed `docs(issues)` commit after approval, plus follow-ups recording the PR number and review fixes. |
| T3 | One source file: its decision record, tests and recorded coverage | One signed commit per completed file after the completed-file review. Never mix two source files. |
| Slice close | Measurement, EPIC update, records | One documentation commit per slice. |
| Review round | `docs/pr-reviews/pr-<PR>-review/PR-REVIEW.md` and fixes | Audit commit separate from fix commits, as `process-pr-review` requires. |

Conventional Commit messages, for example `test(tracker-core): cover the statistics counters`; all
commits GPG signed. Cite commits in issue-local evidence by their unique subject, never by SHA,
until merged. If work stops mid-task, record `interruption-note.md` (next action, validation state,
uncommitted-work location) and remove it on resume.

## Per-File Workflow

T3 applies to every row, one file at a time, in the ledger order within a slice.

Each file has one decision record `test-refactor-plans/<file>.md` of about 40 lines: current state
(unit-only coverage, existing tests, hypothesis); review of existing tests (`clean` or `refactor`
with smells); uncovered lines grouped by behavior, each classified **unit**, **collaborator-owned**,
**finding**, **container-gated** or **unselected** (with the answer to "hard to test, owned
elsewhere, or merely unselected?"); the property-test decision; the Prose-First AAA review of
every added or changed test; and results (before/after, mutation proofs). No-change rows share one
record.

Two maintainer gates per file: approve the decision record before changing tests, then review the
completed result. Intra-file steps proceed without stopping unless the record flags a risk.
Validation per file: focused `cargo test -p torrust-tracker-core`,
`cargo +nightly fmt --all -- --check`, `git diff --check`, and the pre-commit gate; then re-run
unit-only coverage and record before and after.

## Source File Ledger

States: `PENDING`, `IN_PROGRESS`, `BLOCKED`, `DONE`. Unit-only lines are the baseline measurement
(`--all-features --lib`). The rows cover every one of the 62 `.rs` files under `packages/tracker-core/src/`, each once
(declaration-only files are grouped with their neighbors, so there are fewer rows than files);
rows are ordered by slice, then by risk.

| Order | Source module | Slice | Unit-only lines | Initial hypothesis | State |
| ---: | --- | --- | ---: | --- | --- |
| 1 | `statistics/repository.rs` | S1 | 85 / 139 | Test candidate (four counter/gauge methods and error arms) | DONE |
| 2 | `statistics/metrics.rs` | S1 | 11 / 45 | Test candidate; no change, covered 45 / 45 by the repository tests ([record](test-refactor-plans/statistics-metrics-tests.md)) | DONE |
| 3 | `statistics/persisted/mod.rs` | S1 | 0 / 11 | Test candidate (`load_persisted_metrics`); 11 / 11 with five tests ([plan](test-refactor-plans/statistics-persisted-mod-tests.md)) | DONE |
| 4 | `statistics/event/listener.rs` | S1 | 360 / 411 | Test candidate (spawn wrappers); 538 / 542 with four tests ([plan](test-refactor-plans/statistics-event-listener-tests.md)) | DONE |
| 5 | `statistics/event/handler.rs` | S1 | 175 / 196 | Mostly logging-only; one error arm; 311 / 311 with two event tables and a failure test ([plan](test-refactor-plans/statistics-event-handler-tests.md)) | DONE |
| 6 | `statistics/persisted/downloads.rs` | S1 | 77 / 77 | Failing-`Database` case (line 133, `increase_global_downloads`), covered by row 5; two increment tests kill a surviving mutant ([plan](test-refactor-plans/statistics-persisted-downloads-tests.md)) | DONE |
| 7 | `statistics/mod.rs`, `statistics/event/mod.rs` | S1 | 42 / 43, no entries | Test candidate (`statistics/mod.rs:49`, usage statistics disabled); `event/mod.rs` declarations only; 60 / 60 with one table test, `event/mod.rs` no change ([plan](test-refactor-plans/statistics-mod-tests.md)) | DONE |
| 8 | `databases/driver/sqlite/auth_key_store.rs` | S2 | 29 / 55 | Test candidate; 97 / 102 with 22 tests, the shared `parse_valid_until` and `peer_key_from_row` extracted ([plan](test-refactor-plans/sqlite-auth-key-store-tests.md)) | DONE |
| 9 | `databases/driver/sqlite/torrent_metrics_store.rs` | S2 | 27 / 46 | Test candidate; 99 / 99 with 21 tests ([plan](test-refactor-plans/sqlite-torrent-metrics-store-tests.md)) | DONE |
| 10 | `databases/driver/sqlite/whitelist_store.rs` | S2 | 17 / 31 | Test candidate; 47 / 54 with 5 tests ([plan](test-refactor-plans/sqlite-whitelist-store-tests.md)) | DONE |
| 11 | `databases/driver/sqlite/mod.rs` | S2 | 81 / 91 | Test candidate (aggregate-metric error branches); 137 / 139 with 8 tests ([plan](test-refactor-plans/sqlite-mod-tests.md)) | DONE |
| 12 | `databases/driver/sqlite/schema_migrator.rs` | S2 | 136 / 149 | No change likely; challenge each `?`: three tests, 175 / 184, the rest left with reasons ([plan](test-refactor-plans/sqlite-schema-migrator-tests.md)) | DONE |
| 13 | `databases/error.rs` | S2 | 28 / 35 | Test candidate (migration-error mapping); 35 / 35 since rows 8-12; classification and driver pinned by 15 cases, five mutants that survived line coverage now killed ([plan](test-refactor-plans/databases-error-tests.md)) | DONE |
| 14 | `databases/setup.rs` | S2 | 33 / 41 | Test candidate (SQLite arm and unreachable endpoint); 96 / 104 with 4 tests, the server arms left to S3 ([plan](test-refactor-plans/databases-setup-tests.md)) | DONE |
| 15 | `error.rs` | S2 | 38 / 50 | Test candidate (`From` conversions); 69 / 69 with a four-case table ([plan](test-refactor-plans/tracker-core-error-tests.md)) | DONE |
| 16 | `databases/driver/mod.rs` | S2 | 186 / 189 | No change to the test-only retry helper; receives the shared functions of row 8, tested there; 214 / 219 ([record](test-refactor-plans/databases-driver-mod-and-traits-no-change.md)) | DONE |
| 17 | `databases/mod.rs`, `databases/traits/*` (6 files) | S2 | 2 / 2, no entries | No change (declarations and the mock) ([record](test-refactor-plans/databases-driver-mod-and-traits-no-change.md)) | DONE |
| 18-22 | `databases/driver/mysql/{mod,auth_key_store,schema_migrator,torrent_metrics_store,whitelist_store}.rs` | S3 | 7 / 211, 0 / 55, 0 / 77, 0 / 46, 0 / 31 | Test candidate for the constructor only (`mod.rs`: 19 / 217 with 3 tests); the other four files are no change, owned by `db-compatibility.yaml`: every executable line talks to the database, and an unreachable endpoint takes 30 s to fail ([plan](test-refactor-plans/databases-server-drivers-tests.md)) | DONE |
| 23-27 | `databases/driver/postgres/{mod,auth_key_store,schema_migrator,torrent_metrics_store,whitelist_store}.rs` | S3 | 7 / 188, 0 / 55, 0 / 6, 0 / 46, 0 / 31 | Test candidate for the constructor only (`mod.rs`: 19 / 194 with 3 tests); the other four files are no change, as for MySQL ([plan](test-refactor-plans/databases-server-drivers-tests.md)) | DONE |
| 28 | `authentication/handler.rs` | S4 | 373 / 373 (2 regions uncovered) | Test candidate: 493 / 493 lines, all regions (after the rebase), with 3 tests (a failed removal and a failed load leave memory untouched; a load replaces the in-memory keys) ([plan](test-refactor-plans/authentication-handler-tests.md)) | DONE |
| 29 | `authentication/key/peer_key.rs` | S4 | 99 / 100 | Test candidate: 170 / 170 lines (after the rebase) with 19 tests (key validation table and property, peer-key equality including the mixed-expiry arm); F3 checked, not reachable ([plan](test-refactor-plans/authentication-peer-key-tests.md)) | DONE |
| 30 | `authentication/key/mod.rs` | S4 | 77 / 77 | Test candidate: 97 / 97 lines (after the rebase) with 10 tests (the expiry boundary, a property on the comparison, the generated expiry) and a misplaced test fixed; the overflow panic of `generate_key` is a separate bug ([plan](test-refactor-plans/authentication-key-mod-tests.md)) | DONE |
| 31 | `authentication/key/repository/persisted.rs` | S4 | 73 / 74 | No change: the failing-`Database` cases are reached through the handler tests of row 28; all three mutants killed ([record](test-refactor-plans/authentication-repositories-and-service-no-change.md)) | DONE |
| 32 | `authentication/key/repository/in_memory.rs` | S4 | 91 / 91 | Test candidate (one assertion): the existing reset test also asserts that a key missing from the new list is dropped, so the rule is pinned in the repository that owns it; all six mutants killed ([record](test-refactor-plans/authentication-repositories-and-service-no-change.md)) | DONE |
| 33 | `authentication/service.rs` | S4 | 143 / 143 | No change; breadth reviewed, all six mutants killed ([record](test-refactor-plans/authentication-repositories-and-service-no-change.md)) | DONE |
| 34 | `authentication/mod.rs`, `authentication/key/repository/mod.rs` | S4 | 114 / 114, no entries | No change: declarations and combined tests ([record](test-refactor-plans/authentication-repositories-and-service-no-change.md)) | DONE |
| 35 | `whitelist/repository/persisted.rs` | S4 | 74 / 74 | Test candidate: 193 / 193 lines with 5 tests (a store failure is returned and stops later writes); F4 confirmed as a bug, handled by its own issue ([plan](test-refactor-plans/whitelist-persisted-and-manager-tests.md)) | DONE |
| 36 | `whitelist/manager.rs` | S4 | 97 / 97 | Test candidate: 212 / 212 lines with 4 tests (database first, memory untouched on a failure, a load replaces memory) ([plan](test-refactor-plans/whitelist-persisted-and-manager-tests.md)) | DONE |
| 37 | `whitelist/authorization.rs` | S4 | 71 / 71 | No change: all three mutants killed ([record](test-refactor-plans/whitelist-authorization-and-setup-no-change.md)) | DONE |
| 38 | `whitelist/repository/in_memory.rs` | S4 | 51 / 51 | Test candidate after the mutation check: `add` and `remove` could return `true` always and no test noticed; 4 cases pin the return values ([plan](test-refactor-plans/whitelist-in-memory-tests.md)) | DONE |
| 39 | `whitelist/{mod,setup,test_helpers}.rs`, `whitelist/repository/mod.rs` | S4 | 18 / 18, 7 / 7, 12 / 12, no entries | No change: the setup wiring mutant is killed ([record](test-refactor-plans/whitelist-authorization-and-setup-no-change.md)) | DONE |
| 40 | `torrent/repository/in_memory.rs` | S5 | 56 / 60 | Test candidate: 123 / 123 lines with 11 tests; a 16-mutant sweep left five survivors (the peers of a torrent by limit, `contains`, `count_peers`, `count_peerless_torrents`, the aggregate metadata), all pinned and killed ([plan](test-refactor-plans/torrent-in-memory-repository-tests.md)) | DONE |
| 41 | `torrent/manager.rs`, `torrent/services.rs`, `torrent/persisted_downloads.rs`, `torrent/mod.rs`, `torrent/repository/mod.rs` | S5 | 150 / 156, 272 / 272, 22 / 22, no entries | `manager.rs`: test candidate, 169 / 175 lines with 5 tests (the failed load and the cleanup cutoff boundary; six surviving mutants killed, one equivalent) ([plan](test-refactor-plans/torrent-manager-tests.md)); `persisted_downloads.rs`: 38 / 38 lines with 2 tests (a disabled lookup finds nothing); `services.rs` and the two module files no change after 12 mutants, all killed ([record](test-refactor-plans/torrent-services-and-persisted-downloads.md)) | DONE |
| 42 | `announce_handler.rs` | S5 | 388 / 389 | Test candidate: 514 / 515 lines with 7 tests; an 18-mutant sweep left survivors in the whitelist rejection, the failed persisted lookup, the repeated lookup, the configured peer cap, the announce policy and the wish of one peer, all pinned and killed ([plan](test-refactor-plans/announce-handler-tests.md)) | DONE |
| 43 | `scrape_handler.rs` | S5 | 184 / 184 | Test candidate after the mutation check: a rejected torrent could report its real swarm metadata and no test noticed; two cases pin the whitelist rejection and acceptance on a listed tracker ([plan](test-refactor-plans/scrape-handler-tests.md)) | DONE |
| 44 | `container.rs` | S5 | 136 / 138 | Test candidate: 265 / 265 lines with 6 tests; a sweep of 11 mutants left seven wiring survivors (the `Persistence` mapping, the statistics flags, and services given a fresh whitelist, key repository or torrent repository), all pinned and killed ([plan](test-refactor-plans/container-tests.md)) | DONE |
| 45 | `lib.rs`, `peer_tests.rs`, `test_helpers.rs` | S5 | 57 / 57, no entries (only `#[test]` functions), 110 / 124 | No change: one mutant (the log target value) survives and is recorded as unpinned; `peer_tests.rs` tests `primitives` code; the persistent branch of `initialize_handlers` is an unused branch of test support ([record](test-refactor-plans/crate-root-and-test-support-no-change.md)) | DONE |

The first slice's record checks the grouping against `find packages/tracker-core/src -name '*.rs'`.

## Progress Tracking

### Workflow Checkpoints

- [x] Read EPIC #1347, the subissue guidelines, the `create-issue` workflow and the closed specs of
      #1348, #1349, #2637 and #2824.
- [x] Clean baseline coverage measured in four scopes and the complete module inventory recorded (T1).
- [x] Specification and slicing reviewed and approved by the maintainer (#2903 merged, 2026-11-17).
- [x] GitHub issue #2902 created and linked as a subissue of #1347 by the maintainer.
- [x] Spec-only PR (S0) merged before implementation (#2903).
- [x] Container-gated scope measured (T1b) with the maintainer's permission.
- [ ] Every ledger row `DONE` with a decision record, merged through its slice.
- [x] Maintainer review after the final test-producing increment (2026-11-30: "Go on to T4-T6").
- [x] Automatic verification with toolchain-qualified evidence.
- [x] Manual verification in `manual-verification-evidence.md`.
- [x] Bounded mutation assessment in `mutation-evidence.md`.
- [x] Independent reviewer reports in `agent-review-reports.md`: not used; the maintainer and the other reviewers of each slice pull request reviewed it.
- [x] Acceptance criteria and implementation retrospective ([implementation-retrospective.md](implementation-retrospective.md)).
- [x] Issue closed (by the S5 PR); spec moved to `docs/issues/closed/` (separate PR after the close).

### Progress Log

- 2026-11-17 10:57 UTC - Claude Code (Sonnet 5.5) - Created issue #2902; measured the baseline at `5833cdae9` in four scopes; drafted this specification and the coverage evidence; registered the subissue in EPIC #1347 (row 14). Open questions Q1-Q6 are for the maintainer.
- 2026-11-17 12:16 UTC - Claude Code (Sonnet 5.5) - The maintainer allowed the Docker image pull (Q1); T1b measured the container-gated scope: lines 93.80% (server drivers 58-96% per file). No review of #2903 arrived within 60 minutes.
- 2026-11-17 12:45 UTC - Claude Code (Opus 5.5) - Correction of the 12:16 UTC entry above: its last sentence is wrong as written. The poller I started right after the PR opened (11:05:26 UTC) timed out after its 60-minute wait with no review, but Cameron (`da2ce7`) had submitted a review of `690cfb5f5` with findings F1-F6 at 12:08:23 UTC, before that entry was written, and the six threads had no reply. A second review of `2b0c3fe36` (F7-F10) followed at 12:28:40 UTC. The ten findings are processed in `docs/pr-reviews/pr-2903-review/PR-REVIEW.md` (review finding F7 of #2903).
- 2026-11-17 16:16 UTC - Claude Code (Opus 5.5) - S0 merged (#2903); the maintainer linked #2902 to #1347 and said to start S1. S1 baseline: no file under `packages/` changed since the measured commit and the unit-only run gives the same 80.31% (4,099 / 5,104 lines). T2 done ([guidance](test-refactor-plans/README.md)). First plan proposed: [`statistics/repository.rs`](test-refactor-plans/statistics-repository-tests.md), which proposes finding F6 (unused public gauge methods) and asks decision D1. Questions Q2-Q7 still wait for the maintainer; Q7 decides the first S1 commit.
- 2026-11-17 18:04 UTC - Claude Code (Opus 5.5) - F5 fixed for this package in its own PR, split from S1 at the maintainer's request because #2907 (EPIC #2392) plans the same fix for the shared helper: a full `cargo test -p torrust-tracker-core --all-features` leaves 0 `data_*.db` files (72 before). The maintainer approved the shape (a struct with a private `TempDir`, owned by the test), the scope (all six sources in the package) and the completed change. S1 continues on its own branch.
- 2026-11-17 22:27 UTC - Claude Code (Opus 5.5) - #2923 (the F5 fix) merged into `develop`; the S1 branch was rebuilt on it with only its own commits (the F20 fix of #2903, the S1 guidance, the Q2-Q7 and D1 answers, the repository tests). S1 continues with `statistics/metrics.rs`.
- 2026-11-18 04:16 UTC - Claude Code (Opus 5.5) - Row 2 (`statistics/metrics.rs`) is done as no change, approved by the maintainer: the repository tests cover it 45 / 45 and kill all six hand-made mutants ([record](test-refactor-plans/statistics-metrics-tests.md)).
- 2026-11-18 04:23 UTC - Claude Code (Opus 5.5) - Row 3 (`statistics/persisted/mod.rs`) done: five tests, 11 / 11 production lines, all eight named mutants killed; they pin that the load is not atomic ([plan](test-refactor-plans/statistics-persisted-mod-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-18 09:10 UTC - Claude Code (Opus 5.5) - Every coverage figure re-measured, at the maintainer's request, with stable Rust 1.100.0 and `cargo-llvm-cov 0.9.1`: after `rustup update` moved `stable` from 1.99.1, `cargo-llvm-cov 0.6.16` reported 0% for every file (it read a stale binary from the old `target/debug/deps/` layout), and the maintainer upgraded it for everyone. Same commits as before: the T1 baseline at `5833cdae9` in five scopes (unit-only now 79.32%, was 80.31%; container-gated 92.67%, was 93.80%), and the unit-only run after rows 1 and 3. [coverage-evidence.md](coverage-evidence.md), the ledger, the baseline section and the row records hold the new figures; the entries above keep the old ones. The new toolchain does not count `#[test]` functions and adds a region per `tracing` call, classified as no decision.
- 2026-11-18 09:37 UTC - Claude Code (Opus 5.5) - Row 4 (`statistics/event/listener.rs`) done: four tests of the public entry points over a real event bus, 538 / 542 lines, all seven named mutants killed; the maintainer approved the plan, the completed file and the listener fixture shape, so checkpoint T2b is done ([plan](test-refactor-plans/statistics-event-listener-tests.md)).
- 2026-11-18 11:09 UTC - Claude Code (Opus 5.5) - Row 5 (`statistics/event/handler.rs`) done: two table tests over the five events that are not a completed download (replacing the two `PeerAdded`-only tests) and a global-save failure test; 311 / 311 lines, all four named mutants killed, one of which survived the old tests ([plan](test-refactor-plans/statistics-event-handler-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-18 13:24 UTC - Claude Code (Opus 5.5) - Row 6 (`statistics/persisted/downloads.rs`) done: coverage was already complete after row 5, but a mutation probe found a stored torrent total could be overwritten with 1 unnoticed; two increment tests kill it ([plan](test-refactor-plans/statistics-persisted-downloads-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-18 13:48 UTC - Claude Code (Opus 5.5) - Row 7 (`statistics/mod.rs`, `statistics/event/mod.rs`) done: one table test pins which downloads totals each statistics setting registers; 60 / 60 lines, all four named mutants killed; `event/mod.rs` no change ([plan](test-refactor-plans/statistics-mod-tests.md)). Plan and completed file approved by the maintainer. All S1 rows are done.
- 2026-11-21 13:24 UTC - Claude Code (Opus 5.5) - S1 closed: the branch was rebased on `develop` `44ce734fe` (one EPIC log conflict, both entries kept) and measured in the four scopes with the base: unit-only lines 79.45% to 84.41%, aggregate 81.27% to 84.41%, so the integration binary no longer reaches any line the unit tests miss ([slice measurements](coverage-evidence.md#slice-measurements)). The EPIC's #2902 rows hold the latest values. Next: the S1 PR.
- 2026-11-21 13:33 UTC - Claude Code (Opus 5.5) - Opened the S1 PR #2988 (`Related to #2902`); it also carries the fix of finding F20 of #2903, whose thread is now resolved.
- 2026-11-22 14:23 UTC - Claude Code (Sonnet 5.5) - S1 merged (#2988). S2 started on `2902-1347-add-tests-tracker-core-sqlite`, cut from `develop` `83f3ecbbc`; S2 baseline in the four scopes (unit-only lines 84.17%, aggregate equal, 191 unit tests, 15 integration). First plan: [`sqlite/auth_key_store.rs`](test-refactor-plans/sqlite-auth-key-store-tests.md); the maintainer approved it with the row mapping extracted too, so Q4's extraction covers `parse_valid_until` and `peer_key_from_row`.
- 2026-11-23 13:03 UTC - Claude Code (Sonnet 5.5) - Row 8 (`sqlite/auth_key_store.rs`) done: `parse_valid_until` and the key-and-expiry parse extracted once into `databases/driver/mod.rs` for the three drivers (finding F2 / Q4), run green against the local MySQL and PostgreSQL containers; 22 tests, 97 / 102 lines, all ten named mutants killed ([plan](test-refactor-plans/sqlite-auth-key-store-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-23 13:16 UTC - Claude Code (Sonnet 5.5) - Row 9 (`sqlite/torrent_metrics_store.rs`) done: 21 tests on a temporary database, 99 / 99 lines, all eleven named mutants killed; the SQLite store test setup moved into a shared fixture of the driver ([plan](test-refactor-plans/sqlite-torrent-metrics-store-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-23 13:34 UTC - Claude Code (Sonnet 5.5) - Row 10 (`sqlite/whitelist_store.rs`) done: 5 tests on the shared fixture, 47 / 54 lines, all five named mutants killed, two groups of lines left by reason ([plan](test-refactor-plans/sqlite-whitelist-store-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-23 13:46 UTC - Claude Code (Sonnet 5.5) - Row 11 (`sqlite/mod.rs`) done: 8 tests of the aggregate-metric helpers, 137 / 139 lines, all six named mutants killed ([plan](test-refactor-plans/sqlite-mod-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-23 14:00 UTC - Claude Code (Sonnet 5.5) - Row 12 (`sqlite/schema_migrator.rs`) done after challenging each uncovered line: three tests (a tampered migration history, a closed pool when creating and when dropping), 175 / 184 lines; one mutant survives as equivalent and the mid-function `?` lines are left with reasons ([plan](test-refactor-plans/sqlite-schema-migrator-tests.md)). The tampered-history test also covers the migration-error conversion planned for row 13. Plan and completed file approved by the maintainer.
- 2026-11-23 14:13 UTC - Claude Code (Sonnet 5.5) - Row 13 (`databases/error.rs`) done: the file was already 35 / 35 by line coverage after rows 8-12, but five of eight hand-made mutants survived every test; tables over the `sqlx` error variants, the migration error and the driver now kill all eight ([plan](test-refactor-plans/databases-error-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-23 15:51 UTC - Claude Code (Sonnet 5.5) - Row 14 (`databases/setup.rs`) done: four tests (the four stores share one migrated database, a database that cannot be opened, the two panics of the legacy factory), 96 / 104 lines, all four named mutants killed; the MySQL and PostgreSQL arms stay with S3 ([plan](test-refactor-plans/databases-setup-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-23 16:03 UTC - Claude Code (Sonnet 5.5) - Row 15 (`error.rs`) done: a four-case table pins the variant and the message of each `From` conversion into `TrackerCoreError`, 69 / 69 lines, all four message mutants killed; the conversions themselves cannot be mutated without breaking the build ([plan](test-refactor-plans/tracker-core-error-tests.md)). Plan and completed file approved by the maintainer.
- 2026-11-23 16:10 UTC - Claude Code (Sonnet 5.5) - Rows 16 and 17 (`databases/driver/mod.rs`, `databases/mod.rs` and the traits) done as no change, approved by the maintainer: the retry loop of a test-only helper waits on Docker, and the traits hold declarations and generated mocks ([record](test-refactor-plans/databases-driver-mod-and-traits-no-change.md)). All S2 ledger rows are done.
- 2026-11-23 16:21 UTC - Claude Code (Sonnet 5.5) - S2 closed: the branch was rebased on `develop` `f73a359f8` (#2916 had removed the source locations of the errors; one test of row 15 was adapted in its own commit) and measured in the four scopes with its base: unit-only lines 84.47% to 87.11%, aggregate 84.47% to 87.11% ([slice measurements](coverage-evidence.md#slice-measurements)). The EPIC's #2902 rows hold the latest values. Next: the S2 PR.
- 2026-11-23 16:27 UTC - Claude Code (Sonnet 5.5) - Opened the S2 PR #3009 (`Related to #2902`).
- 2026-11-24 17:03 UTC - Claude Code (Sonnet 5.5) - S3 (MySQL and PostgreSQL drivers) done on `2902-1347-add-tests-tracker-core-server-drivers`, from `develop` `b81e4512e`: an unreachable endpoint measured at 30.0 s, so only the constructors are tested (Q8): 6 tests, 6 mutants killed on both drivers, unit-only lines 87.13% to 87.36%, aggregate 87.13% to 87.38% ([slice measurements](coverage-evidence.md#slice-measurements)); the README and `packages/AGENTS.md` commands (Q2) corrected. Rows 19-22 and 24-27 are no change. Next: the S3 PR.
- 2026-11-25 12:55 UTC - Claude Code (Sonnet 5.5) - Rows 28 (`authentication/handler.rs`) and 29 (`authentication/key/peer_key.rs`) done on `2902-1347-add-tests-tracker-core-auth-whitelist`, both approved by the maintainer. Row 28: 3 tests (a failed removal and a failed load leave memory untouched; a load replaces the in-memory keys), M1-M5 killed. Row 29: 18 tests, M1-M7 killed. F3 checked: no code deserializes a `Key` or `PeerKey` from untrusted input, so the unvalidated `Deserialize` derive is a latent bypass, not a bug; recorded without change (maintainer decision).
- 2026-11-25 15:53 UTC - Claude Code (Sonnet 5.5) - S4 (authentication and whitelist) done on `2902-1347-add-tests-tracker-core-auth-whitelist`, from `develop` `41f294c9d`, every plan and completed file approved by the maintainer: 47 new unit tests (287 to 334) in the keys handler, key validation and equality, key expiry, the persisted whitelist, the whitelist manager and the in-memory whitelist; rows 31-34, 37 and 39 no change after 19 mutants, all killed; unit-only lines 87.38% to 88.12%, aggregate 87.38% to 88.14% ([slice measurements](coverage-evidence.md#slice-measurements)). The mutation checks found two production bugs, each handed to its own issue and session (a panic when a random expiring key has an overflowing duration; concurrent identical whitelist adds fail with a unique-constraint error, finding F4) and one latent hazard recorded without change (F3, the unvalidated `Deserialize` of `Key`, not reachable). Next: the S4 PR.
- 2026-11-25 16:17 UTC - Claude Code (Sonnet 5.5) - S4 (authentication and whitelist) rebased on `develop` `8f8202582` (#3042, the secrets-redaction fix, had changed `key/mod.rs` and the key errors, texts and length rule): the key tests were adapted in their own commit (the length is counted in characters, the error carries it, the key error-text table was dropped as a duplicate of the one now on `develop`), every mutation set was run again and every mutant is killed, and the slice was measured again: 45 new unit tests (304 to 349), unit-only lines 87.45% to 88.17%, aggregate 87.45% to 88.19% ([slice measurements](coverage-evidence.md#slice-measurements)).
- 2026-11-25 16:50 UTC - Claude Code (Sonnet 5.5) - First review of the S4 pull request (#3056): the rebased slice was measured again from clean builds at the head and at the base ([slice measurements](coverage-evidence.md#slice-measurements)): 45 new unit tests (304 to 349), unit-only lines 87.45% to 88.20%, aggregate 87.45% to 88.20%. The 16:17 entry's figures (88.17%, 88.19%) came from the earlier measurement and are superseded. The review also corrected the S2 and S3 slice rows to `DONE`, the test counts of rows 29 and 30, the plans that still described the pre-rebase tests, and the findings register (the overflow panic is F7, tracked as #3051; F4 is tracked as #3052). The commit body of `test(tracker-core): [#2902] adapt the key tests to keys counted in characters` says it drops the key error-text table, but `test(tracker-core): [#2902] pin the expiry boundary and the generated expiry of authentication keys` is the commit that changes `key/mod.rs`; history is not rewritten. Row 32 gains one assertion in `test(tracker-core): [#2902] pin the clearing of a key reset where it is owned`, and the two in-memory whitelist return-value tests take the `it_should_` prefix.
- 2026-11-25 19:28 UTC - Claude Code (Sonnet 5.5) - S4 merged as #3056 (S1 to S4 are in `develop`). S5 (`torrent/`, handlers, container, lib, test support) started on `2902-1347-add-tests-tracker-core-final` from `develop` `082ad2452`: the baseline was measured again on that base (unit-only lines 88.20%, aggregate 88.20%, equal to the S4 head). The plans of rows 40 and 41 are written and wait for the maintainer's approval; the open CodeRabbit remark on the S4 evidence (the run behind each row) is fixed in the evidence file.
- 2026-11-30 17:28 UTC - Claude Code (Sonnet 5.5) - T4-T6 done on `2902-1347-add-tests-tracker-core-final`, after the maintainer's review of the S5 test increments: final measurement (unit-only lines 88.87%, aggregate 88.87%, 387 unit tests), the bounded mutation run ([mutation evidence](mutation-evidence.md): 92 caught, 2 missed, 34 unviable; one miss led to one more test), the manual scenarios M1-M3 ([evidence](manual-verification-evidence.md)), the reconciliation (the slice table, the findings register with F4 and F7 fixed by #3061 and #3064 and F8 tracked as #3055, the acceptance table, both EPIC tables) and the [retrospective](implementation-retrospective.md). The S5 pull request closes #2902; the spec moves to `docs/issues/closed/` in a separate cleanup pull request.
- 2026-12-01 10:30 UTC - Claude Code (Sonnet 5.5) - S5 merged as #3098 (2026-12-01 10:27 UTC) after one CodeRabbit round (two documentation findings, fixed); the pull request closed #2902. Spec archived to `docs/issues/closed/`, status `done`; slice S5 and AC10 `DONE`; the retrospective's S5 row filled (+2,058 lines, 16 commits, 5 review submissions, 16.9 h from open to merge); EPIC row 14 `DONE`; links repaired in the EPIC, #2583 and #3052.

## Open Design Questions

Each has a recommendation; the maintainer decides.

| ID | Question | Recommendation |
| --- | --- | --- |
| Q1 | May the agent pull the `mysql` and `postgres` Docker images (hundreds of MB) to measure the container-gated scope (T1b)? | ANSWERED: yes (maintainer, 2026-11-17); measured. |
| Q2 | The two database suites skip themselves when their variables are unset (F1). Is a fix in scope here? | ANSWERED (maintainer, 2026-11-17), after reading the code: the skip is by design and `db-compatibility.yaml` runs both suites. Fix the README and `packages/AGENTS.md` commands in S3; open a separate issue for the visible skip and the driver coverage in the published report. |
| Q3 | Scope of S3 for the MySQL and PostgreSQL drivers? | ANSWERED (maintainer, 2026-11-17): Docker-free unit tests only for what needs no server (configuration mapping, an unreachable endpoint gives `ConnectionError`), kept only if fast and not flaky; the happy path stays with `db-compatibility.yaml`, recorded as owner. |
| Q4 | Extract the duplicated `parse_valid_until` and row mapping (F2)? | ANSWERED (maintainer, 2026-11-17): extract `parse_valid_until` in this issue, in S2, and test the shared function once (recommendation was a separate refactor issue). |
| Q5 | Is `quickcheck` acceptable for `Key` and the expiry bounds, as in #2824 and #1348? | ANSWERED (maintainer, 2026-11-17): use it wherever a file has a natural property (for example `parse_valid_until`, the `Key` round trip, the expiry bounds), next to the examples; the dev-dependency is added by the first plan that needs it (recommendation was only when examples leave a surviving mutant). |
| Q6 | Is the six-slice plan (S0-S5) right, or should S4 and S5 merge? | ANSWERED (maintainer, 2026-11-17): keep six. |
| Q7 | The temporary SQLite files the existing tests leave behind (F5): fix them here or hand them off? | ANSWERED (maintainer, 2026-11-17): fix here, package-local, with the package's helpers returning a `TempDir` guard with the configuration; the shared `test-helpers` function and the other packages are #2924 and #2925. Delivered in its own PR, split from S1 on the maintainer's request. |
| Q8 | Which Docker-free tests should S3 keep, given that an unreachable MySQL or PostgreSQL endpoint fails only after 30.0 s (the fixed `sqlx` pool acquire timeout, measured 2026-11-24) while a malformed URL fails at once? | ANSWERED (maintainer, 2026-11-24): instant tests only: the constructor of each driver (a malformed URL, a well-formed one); no unreachable-endpoint test and no production change to the pool options; the rest of the server-driver files stay with `db-compatibility.yaml`. |

Which EPIC row is the "unit-only" baseline? Recommendation: `--all-features --lib` (79.32%), the same
command as the other packages, with the container-gated figure reported separately in
`coverage-evidence.md` and not in the EPIC tables.

## Acceptance Criteria

- [x] AC1: Complete per-file inventory with unit-only coverage, property candidacy and hypothesis.
- [x] AC2: Every row ends in test-added, no-change-with-reason, or deferred-with-owner, with its
      decision record and recorded coverage.
- [x] AC3: Clean, reproducible coverage evidence in all measured scopes with toolchain-qualified
      results.
- [x] AC4: Every highest and high objective is protected by a unit test or has a recorded owner.
- [x] AC5: No-change and deferral decisions enumerate their uncovered lines with per-group reasons.
- [x] AC6: Each added or changed test has a recorded prose-first AAA review.
- [x] AC7: Bounded mutation assessment completed, with no score target or CI gate.
- [x] AC8: Reconciliation confirms records, evidence, slice table and both EPIC tables agree.
- [x] AC9: Every finding needing a production change has an owner, a log entry and a `lessons.md`
      row, and no test pins its reported behavior without a recorded maintainer decision.
- [ ] AC10: Merged through the planned slices; only the last PR closes the issue.
- [x] AC11: `cargo +nightly fmt --all -- --check`, `linter all` and
      `cargo test -p torrust-tracker-core` pass.
- [x] AC12: Manual verification executed and recorded.

## Verification Plan

### Automatic Checks

- `cargo llvm-cov clean --workspace`, then the four commands of
  [coverage-evidence.md](coverage-evidence.md) (stable Rust), each writing to git-ignored `.tmp/`
- `cargo test -p torrust-tracker-core` (stable Rust)
- `cargo +nightly fmt --all -- --check` (nightly rustfmt; the bare stable command is not valid evidence)
- `cargo machete --with-metadata`
- `linter all`
- `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh --format=json`
- Pre-push checks before each slice PR.

Every evidence row names the toolchain that produced it.

### Manual Verification

Human-oriented interaction with the built tracker, run once in S5 with an isolated configuration
(automated tests never satisfy it):

| ID | Scenario | Steps | Expected | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Persisted downloads survive a restart | Start the tracker with SQLite persistence and the persistent completed statistic enabled; announce `completed` for a torrent; stop and start the tracker; scrape the torrent and read the stats endpoint. | The scrape `downloaded` count and the stats endpoint show the persisted value. | DONE | [`manual-verification-evidence.md`](manual-verification-evidence.md) |
| M2 | Private-mode keys | Start in private mode; create a key through the REST API; announce with the key and without it. | The announce with the key succeeds; without it, it is rejected with the authentication error. | DONE | [`manual-verification-evidence.md`](manual-verification-evidence.md) |
| M3 | Whitelist | Start in listed mode; announce an unlisted torrent; add it through the REST API; announce again. | The first announce is rejected as not whitelisted; the second succeeds. | DONE | [`manual-verification-evidence.md`](manual-verification-evidence.md) |

### Acceptance Verification

Reviewed against observed behavior after the last slice, before the issue is closed.

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | DONE | Inventory and T1 hypotheses in `coverage-evidence.md`. |
| AC2 | DONE | All 45 ledger rows are `DONE`, each with its decision record in `test-refactor-plans/` (32 records). |
| AC3 | DONE | `coverage-evidence.md`: the baseline and the slice measurements, the final one on 2026-11-30 with stable Rust 1.100.0 and `cargo-llvm-cov 0.9.1`. |
| AC4 | DONE | The records of the highest and high rows; every survivor of a hand-made mutant either became a test or is recorded with its reason. |
| AC5 | DONE | The no-change records list their uncovered lines with the reason of each group. |
| AC6 | DONE | Prose-First AAA tables in the records of every row with tests. |
| AC7 | DONE | [`mutation-evidence.md`](mutation-evidence.md): 128 mutants, 92 caught, 2 missed (one killed by a new test, one recorded), 34 unviable. |
| AC8 | DONE | This reconciliation: ledger, slice table, records, `coverage-evidence.md` and both EPIC tables carry the final figures (unit-only lines 88.87%, aggregate 88.87%). |
| AC9 | DONE | The findings register (F1-F8), `lessons.md`, and the issues #3051, #3052 and #3055; F3 is recorded without a test by the maintainer's decision. |
| AC10 | DONE | S0 to S5 merged (#2903, #2988, #3009, #3036 and the backfill #3022, #3056, #3098); #3098 closed the issue. |
| AC11 | DONE | On 2026-11-30: `cargo test -p torrust-tracker-core` (385 unit, 15 integration and 18 doc tests pass), `cargo +nightly fmt --all -- --check`, `cargo machete --with-metadata`, and `linter all` and the pre-commit gate on every commit. |
| AC12 | DONE | [`manual-verification-evidence.md`](manual-verification-evidence.md): M1 to M3 met. |

## Risks and Trade-offs

- A green `cargo test --all-features` does not mean the MySQL and PostgreSQL suites ran (F1);
  mitigate by recording the container-gated scope separately and never claiming it from a green run.
- Types and `?` regions produce lines that count as uncovered but carry no decision; mitigate by
  testing behavior, not line totals.
- A test of a suspected defect would pin wrong behavior; mitigate with the findings procedure.
- Failing `Database` fakes can become large; mitigate by reusing the `testing` feature mock and one
  shared fake per slice, justified in its record.
- Tests that need a SQLite file can leak it: `ephemeral_sqlite_database()` has no cleanup owner
  (F5); mitigate by giving every new test a `tempfile::TempDir` it owns, added as a dev-dependency
  under `add-rust-dependency`.
- `develop` moves under the work; mitigate by re-measuring at every slice start.

## Implementation Completion Review

After implementation, compare the result with this specification and create
`implementation-retrospective.md` if there were material discoveries or deviations; otherwise add a
progress-log entry saying none was needed.

## References

- Parent EPIC: https://github.com/torrust/torrust-tracker/issues/1347
- Template sub-issues: #2824, #2637, #1349, #1348 (`docs/issues/closed/`)
- Package: `packages/tracker-core/`

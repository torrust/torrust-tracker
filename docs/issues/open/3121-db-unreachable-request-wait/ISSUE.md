---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3121
spec-path: docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md
branch: "3121-db-unreachable-request-wait-spec"
related-pr: null
last-updated-utc: "2026-12-01 19:47"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - packages/tracker-core/src/databases/driver/mysql/mod.rs
    - packages/tracker-core/src/databases/driver/postgres/mod.rs
    - packages/tracker-core/src/databases/driver/sqlite/mod.rs
    - packages/tracker-core/src/databases/setup.rs
    - packages/tracker-core/src/databases/error.rs
    - packages/configuration/src/v3_0_0/database.rs
---

<!-- skill-link: create-issue -->

# Issue #3121 - Requests That Need the Database Wait Up to 30 Seconds When the Database Is Unreachable

Related: EPIC #2993 and issue #3000 (SI-B), where the manual scenario M4b (database down on MySQL or PostgreSQL) was
left `BLOCKED` and this behaviour was found. Not a subissue of the EPIC.

## Goal

A request that needs the database gets its answer, or a clear failure, within a short and configurable time when the
database server of a MySQL or PostgreSQL tracker is unreachable, on all of HTTP, UDP and the REST API, and the tracker
still waits for a database that is only starting when the tracker itself starts, and for the background writes of
completed-download counts that a short outage would otherwise lose.

## Background

### What happens

1. An operator runs the tracker with MySQL or PostgreSQL, and the database server stops, restarts, or becomes
   unreachable.
2. A client sends a request that needs the database. The cases are listed in "Which requests need the database" below.
3. The tracker builds its database pools with `sqlx` `connect_lazy_with` and sets no pool option
   (`packages/tracker-core/src/databases/driver/{mysql,postgres,sqlite}/mod.rs`). `sqlx-core` 0.8.6 (the version in
   `Cargo.lock`) defaults `acquire_timeout` to 30 seconds, and its pool treats a refused connection as "the database is
   starting": it retries with growing pauses until `acquire_timeout` and then returns `PoolTimedOut`
   (`src/pool/inner.rs`, `src/pool/options.rs`). The whole acquire, including each connect attempt, is inside that
   timeout, so a server that accepts the TCP connection and never answers waits the same 30 seconds.
4. `databases::error::Error` maps `PoolTimedOut` and I/O errors to `ConnectionError`. The protocol layers turn it into
   the fixed internal-failure sentence of the client error text ADR.
5. What the client sees depends on the protocol, because the HTTP tracker and the REST API have their own 5 second
   timeout layer (`DEFAULT_REQUEST_TIMEOUT` in `axum-http-server/src/v1/routes.rs` and
   `axum-rest-api-server/src/routes.rs`) and the UDP server has none:
   - **UDP:** the client waits 30 seconds, then receives
     `Internal tracker error: the announce could not be completed, try again later (request id: <id>)`. A BEP 15
     client retransmits after 15 seconds, so it adds a second request while the first still waits.
   - **HTTP tracker and REST API:** after 5 seconds the timeout layer drops the request and the client receives
     `408` with an **empty body**. The ADR sentence is never sent, no `failure reason` reaches a BitTorrent client, the
     log holds the `request` line but no `response` line and no `ERROR`, and the operator cannot tell why.

### Which requests need the database

Verified by reading the code (the subagent trace is summarized in
[`manual-verification-evidence.md`](manual-verification-evidence.md)):

- HTTP and UDP **announce and scrape of a torrent that is not in memory**, only with
  `core.tracker_policy.persistent_torrent_completed_stat = true`. Nothing loads persisted counts at startup, so the
  first request for each torrent after a restart, and after the cleanup job removes a peerless torrent, reads the
  database inline (`AnnounceHandler::load_downloads_metric_if_needed`, `ScrapeHandler::handle_scrape`).
- REST **key add, generate, delete, reload** (private mode) and **whitelist add, remove, reload** (listed mode). The
  database is written first and memory second.
- Not at request time: key checks (private mode) and whitelist checks (listed mode) are in memory, the health check and
  REST stats and torrents do not touch the database, and `event=completed` does not wait because a background listener
  writes the count.
- At startup: `create_database_tables()` and the loads of keys, whitelist and global counts use the same pool.

### Impact

- During any database outage, UDP clients that hit the cases above wait 30 seconds, and HTTP and REST clients get an
  empty 408 after 5 seconds. The operator sees nothing for HTTP and REST.
- When many UDP requests wait at once the server aborts the oldest ones (a ring of 50 active requests): in the
  measurement 6 of 120 simultaneous announces got no reply at all.
- Requests that do not need the database were not slowed in any measurement.
- A completed-download count written during an outage longer than 30 seconds is dropped with an `ERROR` and no retry
  (in memory 3, persisted 2 after the test). This issue does not change that; see "Out of Scope".
- The tracker recovers by itself when the database returns. No restart is needed.

### The startup wait is a feature today

`initialize_database_from_configuration` runs `create_database_tables()` on the same pool. The same 30 second retry
therefore makes the tracker wait for a database that is still starting, for example in a compose stack where the
tracker starts first. Measured: the tracker launched at 18:13:41 with MySQL stopped, MySQL was started 14 seconds later
and the tracker came up at 18:13:57. A request-time timeout set on the pool without care would make that startup fail
after the new, shorter timeout. The fix must keep the startup wait.

### Violated expectation

The client error text ADR says a failed request gets one fixed sentence "try again later" with a request id, and the
operator finds the detail in the log. A UDP client gets it after 30 seconds, an HTTP or REST client does not get it,
and the log does not hold the detail for those two. No document promises 30 seconds, and the HTTP and REST layers
already assume a request is cheap enough to fit in 5 seconds.

## Design

The maintainer chose the timeout design on 2026-12-01: **configurable, default 3 seconds**. The other points are the
drafter's recommendations, for review.

### 1. A configurable acquire timeout, default 3 seconds, network drivers only

- New optional key in `[core.database]` for the `mysql` and `postgresql` drivers, in whole seconds, named in the style
  of the existing `*_in_secs` keys. Proposed name: `acquire_timeout_in_secs` (naming is open for the maintainer).
  The value `0` is rejected, so the key is a typed newtype, as `packages/configuration/AGENTS.md` and ADR
  `20260721100000_use_newtypes_for_constrained_configuration_field_types.md` require for constrained fields (the model
  is `ShutdownBudgetInSecs`, like the other `*_in_secs` keys). SQLite rejects the key the way it rejects the other
  network fields, because a file has no server to wait for and SQLite keeps the `sqlx` default.
- It is added to `ConnectionInfo` in `packages/configuration/src/v3_0_0/database.rs`, deserialized with its default,
  and serialized with the rest of the connection settings. An absent key means 3 seconds, so existing configuration
  files keep working and the schema version does not change.
- The drivers receive it when they are built and call `acquire_timeout` on the pool options.
- Why 3 seconds: below the 5 second HTTP and REST timeout, so those clients receive the ADR sentence instead of an
  empty 408 and the log gets an `ERROR` with the request id, as long as the rest of the request, before the database
  call and while sending the reply, takes under about 2 seconds (about a millisecond in the measurements). It is also far
  below the 15 second BEP 15 retransmit, and still long enough for a healthy pool to hand out a connection.
- The documentation says what the value covers: the wait for a connection, including the connect attempts, and a wait
  for a free pooled connection when all are busy. It also says that a value of 5 or more brings back the empty 408 for
  HTTP and REST, because the tracker's own request timeout fires first, and that a value close to 5 can too, because
  that timeout covers the whole request.

### 2. Keep the existing 30 second wait at startup and for the background completed-count writes

Two paths wait today, by accident of the pool default, for a database that is not ready yet, and both must keep doing
so, because the pool timeout of point 1 would shorten them to 3 seconds:

- **Startup.** `create_database_tables()` in `initialize_database_from_configuration`
  (`packages/tracker-core/src/databases/setup.rs`) keeps waiting up to 30 seconds, as today. The key, whitelist and
  global-download loads run later in `src/app.rs` (through `map_initial_persistence_load`), only after
  `create_database_tables()` has succeeded, so the deadline loop around it covers them: they start against a database
  that has just answered. A tracker started with the database still down after that period fails as it does today.
- **Completed-download writes.** The listener that persists `event=completed` counts is a background task with no
  client waiting on it, and today a write issued during an outage shorter than 30 seconds is applied (R8: count 1 to 2
  after a short outage). With a 3 second pool timeout such a write would fail at 3 seconds and, because the listener
  does not retry, be lost: the fix would turn a recoverable short outage into lost counts. These writes keep the 30
  second wait. A write that is still failing after it is dropped with an `ERROR`, as today.

Both repeat the connection attempt until a fixed 30 second deadline, counted from the first attempt, not once: each
attempt is bounded by the pool timeout of point 1 (3 seconds by default), so a database that returns after 10 seconds
is still reached. The deadline is a constant in this issue (not a new key) that a test can inject. The pool timeout of
point 1 then applies only to requests. The implementer chooses the mechanism (a loop around the startup calls and around
the writer's calls is the expected one). A repeat must be limited to failures that happen before a statement has run (a
connection that cannot be acquired), so a statement is never applied twice, and must not repeat migration or
legacy-schema errors.

### 3. The reply text stays

The ADR sentence stays. Naming the database (the second option the ADR rejected, "could not read the database") is not done: the
client can do nothing different, and the text would tie the reply to an implementation detail. The sentence already says
"try again later", and the request id lets the operator find the cause. The shorter timeout is what makes HTTP and REST
clients receive it. No ADR is amended. If the maintainer prefers a database-specific text, that is an ADR amendment
first, in its own issue.

### 4. Tests

- A regression test at the driver constructor seam that needs no container: a driver built through today's
  constructor (`Mysql::new(url)` and `Postgres::new(url)` take only the URL) for a closed local port (nothing listens
  on it, as the existing `it_should_build_a_lazy_pool_without_connecting_when_the_url_is_well_formed` test already
  does) must return `ConnectionError` within the default bound, 3 seconds plus a margin of 2 seconds. On `develop`
  that test compiles and fails after about 30 seconds, which is the red result of T1; it passes once T3 applies the
  default timeout. A test that passes a short timeout to the constructor is added in T3, when the constructor takes it.
  Both run in the normal test suite for MySQL and PostgreSQL.
- Under `db-compatibility-tests`, a container test that stops the database, asserts the bounded `ConnectionError`,
  starts it again and asserts the next call succeeds. Docker may map a different host port after a restart; if the
  `testcontainers` helper cannot keep the port, the recovery assertion is dropped and recorded as a limitation, and the
  manual scenario covers recovery.
- Configuration tests for the key (default, explicit value, `0` rejected, SQLite rejects it, round trip).
- A test for the startup wait with an injected short period: a database that becomes reachable within it succeeds, one
  that does not fails.
- The end-to-end behaviour with the real binary is verified manually (below), not by a maintained test.

## Scope

### In Scope

- The `acquire_timeout_in_secs` key for MySQL and PostgreSQL, its default, validation and documentation, including the
  example and container configuration files where the database section is shown.
- Applying it to the MySQL and PostgreSQL pools.
- Keeping the 30 second wait at startup and for the background completed-count writes.
- The tests above and the manual verification of M4b of #3000 on MySQL and PostgreSQL.

### Out of Scope

Each of these is a candidate follow-up issue; none is decided here.

- Retrying or queueing the completed-download writes that fail during an outage (they are dropped today).
- The UDP server aborting the oldest request when 50 are active.
- Logging a `response` line, or any detail, for a request that the 5 second timeout layer cancels, and answering a
  cancelled HTTP tracker request with a `failure reason` instead of an empty 408.
- A circuit breaker that fails fast after repeated connection failures.
- Loading persisted counts at startup, so fewer requests need the database.
- Changing the reply text or the ADR.
- `max_connections` and the other pool options.
- A bound on a query that is already running, for example when the database freezes after a connection was acquired.
  The acquire timeout does not cover it, the HTTP and REST timeout layers still do (the empty `408`), and the UDP
  server has no per-request timeout, so a UDP request can wait for such a query without limit. This was true before
  this issue and is not changed by it; a UDP request timeout or a statement timeout is a separate design.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
  (the fixed sentence stays), `docs/adrs/20261118045443_errors_do_not_record_source_locations.md`.
- ADRs to create: `None known`.

## Design and Ownership Review

This work involves asynchronous I/O and network readiness, so:

- **Responsibilities.** The configuration crate owns the key and its validation. The drivers own the pool and apply the
  timeout. `initialize_database_from_configuration` (`packages/tracker-core/src/databases/setup.rs`) owns the startup wait, and
  the completed-count writer (`packages/tracker-core/src/statistics/event/handler.rs`) owns the write wait, so T4
  changes both places. The protocol layers are unchanged.
- **Lifetimes.** A request holds no connection while it waits for one; the pool timeout drops the wait. The startup
  retry owns no resource across attempts: each attempt fails or succeeds before the next.
- **Deadlines.** Every awaited database operation at request time is bounded by the configured acquire timeout; the
  startup path and the background completed-count writes are bounded by the 30 second retry period. None of them
  bounds the duration of a query that is already running (see "Out of Scope").
- **Checkpoint.** After the first passing vertical slice (the MySQL driver with its test), record a design review in
  the progress log before extending to PostgreSQL.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. **Analysis.** Done: see Background. Hypothesis: the pool's 30 second default is the only wait; the tracker sets no
   option.
2. **Reproduction.** **Reproduced** on a real tracker binary with MySQL and PostgreSQL (R1 to R9 of
   `manual-verification-evidence.md`).
3. **Regression boundary.** A driver-level test with a closed port (see "Regression Test Strategy").
4. **Red.** Run that test, written against today's constructor and the default bound, on the unchanged drivers and
   record the 30 second wait.
5. **Fix.** Config key, pool option, the kept 30 second wait at startup and for the completed-count writes.
6. **Green and recheck.** Rerun the test, then repeat R1 to R8 like for like on the final build as V1 to V9, after the
   last production change including review fixes.

## Regression Test Strategy

The smallest deterministic boundary is the driver constructor with a closed local port: no container, no clock mocking,
no network. It fails today (the call returns after about 30 seconds) and passes when the default timeout is applied.
The assertion uses a margin of 2 seconds over the default bound to stay stable on a loaded CI machine. The container test
under `db-compatibility-tests` adds the real stopped-server case and recovery. The full-binary case is manual because it
needs the protocols, the timeout layers and a real database together, which no maintained test in the repository
starts. Red and green output go to `manual-verification-evidence.md`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                          | Notes / Expected Output                                                                                                      |
| --- | ------ | --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| T1  | TODO   | Failing driver tests (MySQL, PostgreSQL)      | Closed-port test per driver through today's constructor, asserting the default bound; fails after about 30 s on `develop`.  |
| T2  | TODO   | Configuration key                             | Newtype `ConnectionInfo` field, default 3, `0` rejected, SQLite rejects it, serialization, tests.                            |
| T3  | TODO   | Apply the timeout in the drivers              | Drivers take the timeout and set `acquire_timeout`; T1 tests green; vertical-slice design review after MySQL.                |
| T4  | TODO   | Startup and background-write wait             | Bounded 30 second retry for the startup path and the completed-count writer, injectable period, tests for both.            |
| T5  | TODO   | Container test under `db-compatibility-tests` | Stop, bounded error, start, recovery (or recorded limitation).                                                               |
| T6  | TODO   | Documentation                                 | Key documented where the database configuration is documented and in the default and container configuration examples.      |
| T7  | TODO   | Manual verification and evidence              | M1 to M9 on MySQL and PostgreSQL, like-for-like recheck on the final build.                                                  |
| T8  | TODO   | Close-out of #3000 M4b                        | Coordinate with the EPIC #2993 coordinator before editing the archived #3000 spec; point its M4b row at this issue.          |

## Commit Points

| Task | Coherent change set                                        | Commit policy                                        |
| ---- | ---------------------------------------------------------- | ---------------------------------------------------- |
| T1   | The two failing closed-port tests                          | Commit after focused validation and required review. |
| T2   | The configuration key with its tests                       | Commit after focused validation and required review. |
| T3   | The drivers apply the timeout (T1 tests turn green)        | Commit after focused validation and required review. |
| T4   | The startup and background-write wait with its tests       | Commit after focused validation and required review. |
| T5   | The container test                                         | Commit after focused validation and required review. |
| T6   | The documentation and configuration examples               | Commit after focused validation and required review. |
| T7   | The verification evidence                                  | Commit after the final recheck.                      |
| T8   | The pointer in the archived #3000 spec (separate, agreed)  | Commit only after the coordinator agrees.            |

Use the `write-unit-test` skill for T1, T2, T4 and T5, with the prose-first Arrange-Act-Assert design review after each
passing increment. Complete and record that review (in the task evidence or the progress log) for every test-producing
subtask before starting the next one, and stop for maintainer review after the final test increment, before final
verification, the commit and the pull request. Use Conventional Commit messages with the narrow scope, signed with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-01 18:08 UTC - Claude Code (Claude Fable 5.2) - Read-only investigation and measurements on MySQL and
  PostgreSQL; code trace of the database call sites - `manual-verification-evidence.md`.
- 2026-12-01 18:18 UTC - Claude Code (Claude Sonnet 5.5) - Drafted this specification after the maintainer chose
  "configurable, default 3 seconds"; measured the startup baseline - `manual-verification-evidence.md` R6.
- 2026-12-01 19:47 UTC - Claude Code (Claude Sonnet 5.5) - The maintainer approved the draft; created issue #3121 as josecelano-bot
  (the Type field could not be set by the bot); moved the spec to `docs/issues/open/`.

## Acceptance Criteria

- [ ] AC1: With MySQL or PostgreSQL stopped, a UDP announce or scrape that needs the database receives the ADR sentence
      within the configured timeout plus 2 seconds (about 3 seconds by default), instead of after 30 seconds.
- [ ] AC2: In the same situation, with the default timeout (3 seconds) or 1 second, an HTTP tracker announce or scrape
      receives a `failure reason` with the ADR sentence (HTTP `200`, as every HTTP tracker failure) within the same
      bound, not an empty `408`, and the log holds an `ERROR` with the same request id. The 5 second request timeout of
      the HTTP tracker covers the whole request, so the guarantee holds only while the time before the database call
      and the time to send the reply fit in what the configured value leaves: a value of 4 seconds leaves about 1
      second and is not guaranteed, and with a value of 5 seconds or more the tracker's own timeout fires first and the
      client receives the empty `408` after 5 seconds, as today (documented, see AC4).
- [ ] AC3: In the same situation, with the default timeout or 1 second, a REST key request (private mode) receives its
      `500` reply with the ADR reason and a request id within the same bound, not an empty `408`. The same whole-request
      limit applies: a value of 4 seconds is not guaranteed, and with a value of 5 seconds or more it receives the empty
      `408` after 5 seconds, as today.
- [ ] AC4: `acquire_timeout_in_secs` (or the name the maintainer picks) is an optional key of `[core.database]` for
      MySQL and PostgreSQL with default 3, rejects `0`, is rejected for SQLite, and is documented, including the
      effect of a value of 4 or more, and that any value leaves only the rest of the 5 second request timeout for the
      other work of the request, so a request that spends more than that before or after the database call can still
      receive the empty `408`.
- [ ] AC5: A tracker started while its database is still down starts normally when the database becomes reachable
      within 30 seconds, and fails as today when it does not.
- [ ] AC6: After the database returns, the next request succeeds without restarting the tracker.
- [ ] AC7: Requests that do not need the database are unchanged: in-memory announce and scrape, REST stats, health
      check.
- [ ] AC8: A maintained test fails on the unchanged drivers (a wait of about 30 seconds) and passes after the fix, for
      MySQL and PostgreSQL.
- [ ] AC9: A completed-download write issued while the database is unreachable is still persisted when the database
      returns within 30 seconds (the behaviour of R8 on `develop`), and is dropped with an `ERROR` only after that
      period, as today.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-core` and `cargo test -p torrust-tracker-configuration`
- `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_mysql_driver_tests`
  and the PostgreSQL equivalent
- Pre-push checks

### Manual Verification Scenarios

Run on MySQL 8.0 and PostgreSQL 16 in containers, with `persistent_torrent_completed_stat = true`, a tracker started
from the binary, and the outage made with `docker stop` (and once with `docker pause`). M1 to M6, M8 and M9 repeat the
reproduction R1 to R8 of the evidence file after the fix; M7 is new.

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                                                         | Human-oriented command/steps                                                                          | Expected Result                                                                  | Status | Evidence                                        |
| --- | -------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- | ------ | ----------------------------------------------- |
| M1  | UDP announce and scrape, database stopped (the M4b of #3000, UDP)                | Stop the database, send a BEP 15 announce and scrape for torrents not in memory                       | ADR sentence with request id within about 3 s; `ERROR` with the same id          | TODO   | `manual-verification-evidence.md` section V1    |
| M2  | HTTP announce and scrape, database stopped                                       | Same outage, `curl` announce and scrape for torrents not in memory                                    | `failure reason` with the ADR sentence within about 3 s; `ERROR` with request id | TODO   | `manual-verification-evidence.md` section V2    |
| M3  | REST key requests, database stopped (private mode)                               | Same outage, generate, add, delete and reload a key                                                   | `500` with the ADR reason and request id within about 3 s                        | TODO   | `manual-verification-evidence.md` section V3    |
| M4  | Requests that need no database, database stopped                                 | Announce and scrape an in-memory torrent, REST stats, health check                                    | Unchanged and fast                                                               | TODO   | `manual-verification-evidence.md` section V4    |
| M5  | Recovery                                                                         | Start the database again, send the same requests                                                      | Next request succeeds, no restart                                                | TODO   | `manual-verification-evidence.md` section V5    |
| M6  | Startup before the database                                                      | Stop the database, start the tracker, start the database 10 s later; then repeat with no database     | Starts when the database is up within 30 s; fails after that as today           | TODO   | `manual-verification-evidence.md` section V6    |
| M7  | The configured value is honored                                                  | Set the key to 1, and to 8; repeat M1 and M2                                                          | UDP answers after 1 s and 8 s; HTTP answers after 1 s and `408` after 5 s       | TODO   | `manual-verification-evidence.md` section V7    |
| M8  | Frozen database (`docker pause`)                                                 | Pause the container, repeat M1 and M2, unpause, repeat M5                                              | Same bounds as M1 and M2; recovers                                               | TODO   | `manual-verification-evidence.md` section V8    |
| M9  | Short outage during a completed event                                            | Stop the database, send `started` then `completed` with one peer id (see Notes), start it within 15 s| Persisted completed count increases after recovery (R8 baseline: 1 to 2)         | TODO   | `manual-verification-evidence.md` section V9    |

Notes:

- M9 sends the `started` and the `completed` announce with the same peer id, for example through the HTTP helper of R2.
  The registry counts a completion only for a peer it already knows, and `evidence/udp.py` draws a new peer id on every
  run, so a pair sent with it would show no count change and read as the lost write AC9 guards against.
- Manual verification is mandatory even when the automatic tests pass. M1 to M3 and M5 close the M4b scenario of the
  archived #3000 specification for MySQL and PostgreSQL.
- Record the toolchain and the container image tags with every result.
- Run the final recheck after the last production change, including review fixes, and name the commit subject it ran on.
- A host that silently drops SYN packets needs firewall rules with `sudo`; it is not a planned scenario. The pool bounds
  it by the same timeout (M8 covers an accepted connection that never answers).

### Disposable Verification Scripts

The reproduction used a small Python BEP 15 client (connect, then announce or scrape) because the repository has no
command that sends a UDP announce and prints the reply timing (the tracker client has a fixed 5 second UDP timeout).
The script is kept issue-local as `evidence/udp.py`; it is not an automatic test, and the implementer of this issue
owns its removal when the issue is archived to `docs/issues/closed/`. Python is used only because the client is twenty
lines of socket code that the manual run needs once; the maintained tests are Rust.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |
| AC7   | TODO                   |          |
| AC8   | TODO                   |          |
| AC9   | TODO                   |          |

## Risks and Trade-offs

- **Pool saturation reads as an outage.** The acquire timeout also bounds the wait for a free pooled connection (default
  10). Under heavy load with slow queries a request can now fail with `ConnectionError` after 3 seconds instead of
  waiting. Mitigation: 3 seconds is long for the tracker's short queries, the key lets the operator raise it, and the
  log line says the pool timed out. The reply cannot tell the two causes apart, by design (ADR).
- **A value of 4 or more can hide the reply on HTTP and REST.** Documented, not enforced. Rejecting values at or above the
  5 second request timeout would couple the database configuration to the server timeouts; this issue does not.
- **Startup and background-write wait implemented outside the pool.** The repeated attempts must only retry connection
  failures, never a migration or legacy-schema error, or it would hide real startup problems for 30 seconds. For the
  completed-count writes it must also retry only a failure that happens before a statement has run, so a write is never
  applied twice. Tests cover both. While a write waits, the single sequential listener is busy for up to 30 seconds per
  event, as today; this issue does not change that.
- **Scope the spec does not fix.** The UDP ring aborts, the missing 408 log line and a completed-count write that is
  still failing after 30 seconds remain. They are named so the maintainer can open follow-ups. For requests, the fix
  shortens the wait from 30 to about 3 seconds, which reduces but does not remove the ring aborts; the background
  completed-count writes keep their 30 second wait (section 2 of the Design), so the 3 seconds does not apply to them.
- **Assumption.** `sqlx` 0.8.6 keeps its retry semantics. A `sqlx` upgrade can change the default or the loop; the
  closed-port test would catch it.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this
  folder. Otherwise add a progress-log entry explaining why none was needed.

## References

- Related issues: #2993 (EPIC), #3000 (SI-B, scenario M4b), #1166 (log levels for client errors)
- Related ADRs: `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
- `sqlx-core` 0.8.6, `src/pool/inner.rs` and `src/pool/options.rs`
- [BEP 15](https://www.bittorrent.org/beps/bep_0015.html), UDP tracker protocol (retransmission after 15 seconds)

---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3451
spec-path: docs/issues/open/3451-running-query-time-bound/ISSUE.md
branch: "3451-running-query-time-bound-spec"
related-pr: null
last-updated-utc: "2026-12-31 10:49"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md
    - docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md
    - packages/tracker-core/src/databases/driver/mysql/mod.rs
    - packages/tracker-core/src/databases/driver/postgres/mod.rs
    - packages/tracker-core/src/databases/error.rs
    - packages/tracker-core/src/statistics/event/handler.rs
    - packages/configuration/src/v3_0_0/database.rs
---

<!-- skill-link: create-issue -->

# Issue #3451 - A Running Database Query Has No Time Bound

Related: issue #3121, which bounds the wait for a database connection. This issue bounds the statement that runs on it.
Found in the review of pull request #3123. Issue #3364 changes the removal of an authentication key, which design
point 5 of this issue leaves as it is.

## Goal

A statement that a MySQL or PostgreSQL tracker is waiting on is abandoned after a short, configurable time, so a UDP
request cannot wait without limit for a database that accepted the connection and then stopped answering.

## Background

### What happens

1. An operator runs the tracker with MySQL or PostgreSQL.
2. A request needs the database and gets a connection from the pool.
3. The database does not answer the statement: it waits for a table or row lock, runs a very slow query, or the server
   or the network stops responding after the connection was acquired.
4. The tracker waits for the answer. The drivers set no deadline on any statement
   (`packages/tracker-core/src/databases/driver/{mysql,postgres}/`).

What the client sees depends on the protocol:

- **UDP:** no reply for as long as the database does not answer. The UDP server has no per-request timeout; it only
  aborts the oldest request when its ring of 50 active requests is full.
- **HTTP tracker and REST API:** their 5 second timeout layer answers an empty `408`. The statement keeps running on the
  database server.

The acquire timeout of #3121 does not cover this: the connection is already acquired.

### Reproduction

**Reproduced** on MySQL 8.0 and PostgreSQL 16 with a table lock held by a second session
([`manual-verification-evidence.md`](manual-verification-evidence.md)):

- A UDP announce for a torrent that is not in memory got no reply within 40 seconds, on both databases.
- An HTTP announce got `408` with an empty body after 5.0 seconds, and its statement was still waiting on the server.
- 12 simultaneous UDP announces: 10 held all 10 pooled connections until the lock was released (about 43 seconds), and
  the other 2 failed at the 30 second acquire timeout.
- Announces for torrents already in memory were answered as usual.

A database-side limit is not enough on its own: with MySQL frozen (`docker pause`), a `SELECT` with a 3 second
`max_execution_time` was still waiting 20 seconds later.

### Which statements can be waited on

The same requests as in #3121 (announce and scrape of a torrent not in memory, only with
`persistent_torrent_completed_stat = true`; REST key and whitelist writes and reloads), plus two paths with no client:

- the listener that persists completed-download counts, which runs one statement at a time, so one unanswered statement
  stops all later count writes;
- startup (table creation, migrations and the initial loads).

### Violated expectation

The client error text ADR says a failed request gets one fixed sentence "try again later" with a request id, and the
operator finds the detail in the log. A UDP client gets no reply and the log holds no `ERROR`.

### Impact

- While the database does not answer, UDP clients that need it get nothing and retransmit, adding requests.
- Each waiting statement holds a pooled connection, so after 10 (the `sqlx` default) every other request that needs the
  database fails at the acquire timeout.
- This needs a database fault or a long lock. A client cannot cause it on its own.

## Design

The maintainer chose this design on 2026-12-28: a **deadline on the client side, in the drivers, configurable, default
3 seconds**, that the deadline covers the statement only (point 1), which statements have none (point 3), and that a
timed-out statement keeps its pool slot (point 4), and what happens to a write that times out (point 5). "Alternatives
considered" records the discarded options of each decision.

### 1. A deadline on each statement

- One helper in the MySQL and PostgreSQL drivers runs a statement under `tokio::time::timeout`. Every statement a driver
  runs goes through it, except the ones listed in point 3.
- The deadline starts after the connection is acquired. The acquire keeps its own timeout (#3121), so the two errors
  stay distinct: an acquire failure means the statement never ran, a statement timeout means its outcome is unknown.
- A statement that passes the deadline returns a new `databases::error::Error` variant, for example `QueryTimedOut`,
  whose text says that the statement may still be running on the server. The protocol layers already turn a database
  error into the fixed sentence of the client error text ADR, and the request writes one `ERROR` line with its request
  id. No reply text changes.

### 2. A configuration key

- New optional key `query_timeout_in_secs` in `[core.database]` for the `mysql` and `postgresql` drivers, in whole
  seconds, default 3, typed as a newtype that rejects `0`. SQLite rejects it, as it rejects the other network fields. An
  absent key means 3, so existing configuration files keep working and the schema version does not change.
- Why 3 seconds: below the 5 second HTTP and REST timeout, so with a free pooled connection those clients receive the
  fixed sentence instead of an empty `408`; far below the 15 second BEP 15 retransmit; and far above the time of the
  tracker's request-time statements, which are lookups and writes by key.
- The acquire and the statement each have their own limit, so a request can take up to their sum, when the pool is busy
  and the statement then hangs: 6 seconds with the defaults of #3121 and of this issue. While #3121 is not implemented
  the acquire keeps the 30 second `sqlx` default, so the sum is 33 seconds. Such an HTTP or REST request still ends in
  the empty `408`. The documentation says so.

### 3. Statements without the deadline

Their duration grows with the size of the database, so a short fixed deadline is wrong for them:

- table creation and migrations, including the legacy schema bootstrap, and dropping the tables;
- the reads of a whole table: keys, whitelist and the download counts of all torrents.

Startup therefore behaves as today. A REST reload of keys or whitelist reads a whole table too and stays bounded only by
the 5 second REST timeout.

The single-row read of the global download count has the deadline, at startup too.

### 4. The abandoned statement

The deadline stops the tracker from waiting. It does not cancel the statement on the database server.

- The request gets its answer at the deadline.
- `sqlx` returns the connection to the pool only after the server has answered the abandoned statement, so the pool slot
  stays taken until then, or until the connection fails (measured in R5 of the evidence). Further requests fail at the acquire timeout instead of
  piling new statements on a server that is not answering. The tracker recovers by itself when the server answers.
- One exception, read in `sqlx` 0.8.6 and not measured: a connection older than the maximum lifetime, 30 minutes by
  default, is closed when its statement is abandoned, without waiting for the server, and its slot is free at once. The
  server does not notice while the statement waits (decision 4), so each such connection can leave one more statement
  on the server.
- A write that timed out may still be applied later.

### 5. A write that times out

The outcome of a write that passes the deadline is unknown: the server may still apply it later.

- **Completed-download counts.** The write is logged with `ERROR` and dropped. It is not retried, also not by the 30
  second retry of #3121, which repeats only statements that never ran: repeating an increment that may have been
  applied would count it twice. The listener then continues: it still writes the global count of the same event,
  which is a statement of its own with its own deadline, and then takes the next event.
- **REST key and whitelist changes.** The request returns the error, as for any database error, and the `ERROR` line
  says that the outcome is unknown. This issue changes nothing else in the key and whitelist services: what memory holds
  after such an error is what the service leaves after any database error.

Today the database is written first and memory second, so after a write of unknown outcome the two can disagree: a
deleted key or torrent can stay allowed, and an added one can stay refused. The state is not new. It happens today when
the 5 second REST timeout cancels a request or the connection is lost, and two requests at the same time can cause it
with no database fault.

The deadline makes this state easier to reach. A key or whitelist write that the database answers after 3 to 5 seconds
completes today, in the database and in memory. With the default deadline the same request fails after 3 seconds, before
memory is changed, and the server still applies the write. So a slow removal that works today leaves the key or the
torrent allowed until a reload or restart, and a slow addition leaves it refused until then. Repeating the removal of a
key does not repair it (decision 5). A deadline above 5 seconds has no such window, because the REST timeout then ends
the request first, as today.

Two other pieces of work fix the disagreement, and this issue waits for neither:

- **Issue #3364** fixes the removal of a key. The maintainer approved there, on 2026-12-25, that
  `KeysHandler::remove_peer_key` removes the key from memory first and from the database second (its Q1), and left the
  whitelist out (its Q3). Once it is implemented, a removed key is refused before the statement runs, so a timeout alone,
  of this deadline or of the REST layer, cannot leave the running tracker accepting it. A reload can still put the key
  back: at the next reload or restart when the database never applies the delete, which #3364 records as the cost of
  that order, and when a reload runs while the delete still waits in the database, which is one of the concurrent
  orders that #3364 lists for its T3.
- **A separate EPIC** about the in-memory copy of keys and whitelist owns the rest: the removal of a torrent from the
  whitelist, additions, and changes that run at the same time (decision 5). The maintainer decided on 2026-12-28 that
  it will exist; it has no issue and no draft yet.

Until #3364 is implemented, the window above applies to the removal of a key. For the removal of a torrent from the
whitelist it applies until the EPIC, but there repeating the request repairs it, because a delete that finds no row is
not an error and memory is then changed.

### Alternatives considered

Each decision lists the option that was chosen first, then the options that were discarded, with what speaks for and
against each. Decision 5 also lists one option that is not decided yet and one that belongs to another issue.

#### Decision 1: which layer bounds the statement

Chosen by the maintainer on 2026-12-28.

- **Chosen: a deadline on the client side, in the drivers.**
  - For: it covers every caller (UDP, HTTP, REST and the completed-count writer); it fires when the server is frozen or
    unreachable; the error says that the database caused it.
  - Against: it does not cancel the statement on the database server, so the server and one pool slot stay busy until
    the server answers (design point 4).
- **Discarded: a per-request timeout in the UDP server only**, like the 5 second layer of HTTP and REST.
  - For: the smallest change; it bounds a UDP request whatever the cause, not only a database statement.
  - Against: the completed-count writer has no request and keeps waiting without limit; the pool still fills with
    waiting statements; the error cannot say that the database caused it; the operator gets no line that names the
    statement.
- **Discarded: a statement timeout on the database server only**, set on each new connection (`after_connect`).
  - For: the server cancels the statement, so the server and the pool slot are freed at once.
  - Against: it cannot fire when the server is frozen or unreachable (R4 of the evidence). On MySQL it is partial:
    `max_execution_time` interrupted a waiting `SELECT` but not an `INSERT`, and `lock_wait_timeout`, which covers the
    lock wait of a write, defaults to one year. It needs different settings per engine, and MariaDB compatibility is
    not checked.
- **Discarded for now: both, client and server side.**
  - For: the client side bounds the wait in every case and the server side frees the server and the pool slot when the
    server is alive.
  - Against: the per-engine settings and the MariaDB check of the option above, for a benefit that only matters while
    the pool is full. A possible follow-up issue.

#### Decision 2: when the deadline starts

A database call has two phases: getting a connection from the pool, bounded by the acquire timeout (3 seconds with #3121,
and the 30 second `sqlx` default while #3121 is not implemented), and running the statement on it. Chosen by the maintainer on 2026-12-28.

- **Chosen: the deadline covers the statement only** (design point 1). The two limits run one after the other.
  - For: each key bounds one thing and the two keys are independent; a timeout always tells whether the statement ran,
    which the retry of #3121 needs (it repeats only a statement that never ran) and which tells the operator whether to
    look for a database that is down or for a lock or a slow query; #3121 is not changed.
  - Against: a call can take the sum of the two, 6 seconds with the defaults of both issues. An HTTP or REST request
    then still ends in the empty `408` after 5 seconds, and a UDP client waits 6 seconds. This needs an acquire that
    waits more than 2 seconds and succeeds, followed by a statement that is not answered. Neither usual case does that:
    with a free connection the reply comes at about 3 seconds, and with a pool full of waiting statements the acquire
    fails at 3 seconds. While #3121 is not implemented these figures are 33 seconds for the sum and 30 seconds for the
    failed acquire.
- **Discarded: one timeout around the whole call**, acquire and statement together.
  - For: the simplest code (one wrapper, no explicit acquire in the drivers); a call never takes more than one limit, so
    HTTP and REST always receive the fixed sentence.
  - Against: when it fires nothing tells whether the statement ran. With both limits at 3 seconds it is a race whether
    the acquire timeout or this one reports the failure, so the retry of #3121 would sometimes see "may have run" for a
    write that never ran, not repeat it, and lose a count that #3121 promises to keep. The operator's log would not
    separate the two causes either.
- **Discarded: a shared budget.** The drivers acquire the connection explicitly and the statement gets what the acquire
  left of one total.
  - For: a call never takes more than the total, and a timeout still tells whether the statement ran.
  - Against: the two keys depend on each other: the acquire timeout must not exceed the total, which needs validation
    across keys and is harder to document; a statement that follows a slow acquire gets almost no time and fails although
    the database answers. It is the option to take if the empty `408` must never follow a database problem.
- **Discarded: the chosen option with a lower default**, for example 1 second, so the sum (4 seconds) stays under the 5
  second HTTP and REST limit.
  - For: no change of design, and with the defaults HTTP and REST always receive the fixed sentence.
  - Against: 1 second is tight for a loaded database: statements that are slow but answered would fail. An operator
    who wants this can set the key to 1.

#### Decision 3: which statements have no deadline

Most statements are lookups and writes by key, whose duration does not depend on the size of the database. Two kinds grow
with it: the schema statements (table creation, migrations, the legacy schema bootstrap, dropping the tables), which run
at startup, and the reads of a whole table (keys, whitelist, and the download counts of all torrents, which no
production code calls today), which run at startup and in the REST reload requests. Chosen by the maintainer on
2026-12-28.

- **Chosen: both kinds have no deadline** (design point 3).
  - For: startup and upgrades behave exactly as today, whatever the size of the database; the bug is a request that
    waits without limit, and a slow start or reload is an operator action whose wait is legitimate and visible.
  - Against: these statements can still wait without limit. A lock held during startup hangs the start, as today. A REST
    reload whose statement is not answered ends in the empty `408` after 5 seconds and keeps a pool slot until the
    server answers, with the exception of design point 4.
- **Discarded: the deadline on every statement.**
  - For: one rule, and no statement can wait without limit.
  - Against: a migration or the load of a big table that takes more than the deadline makes the tracker fail to start.
    The deadline does not cancel a migration: it keeps running on the server while the tracker exits. The operator would
    have to raise the key to start at all, which also loosens the bound of the requests.
- **Discarded: only the schema statements have no deadline.**
  - For: migrations are safe, and a REST reload that is not answered receives the fixed sentence instead of the empty
    `408`.
  - Against: a tracker with a big keys or whitelist table fails to start after 3 seconds.
- **Discarded: a second, longer limit for these statements**, a constant such as 60 seconds or a second key.
  - For: no statement is unbounded.
  - Against: any constant is wrong for some database size; abandoning a migration is still unsafe; a second key is more
    configuration for a rare case.
- **Discarded: no deadline by caller instead of by statement**, so every statement of startup is unbounded and every
  statement of a request is bounded.
  - For: the rule follows what the operator sees: startup waits, requests do not.
  - Against: every driver call needs a bounded and an unbounded mode, which is more plumbing through the store traits;
    a REST reload of a big table would fail after 3 seconds.

Inside the chosen option, the single-row read of the global download count keeps the deadline at startup too: when it is
not answered, the tracker fails to start instead of waiting.

#### Decision 4: the connection of a statement that timed out

At the deadline the tracker stops waiting, but the statement still runs on the database server and its connection has an
answer pending. R5 of the evidence shows what `sqlx` does with such a connection today: it keeps the pool slot until the
server answers. Chosen by the maintainer on 2026-12-28.

- **Chosen: keep the slot** (design point 4), which is what `sqlx` does and needs no code.
  - For: at most as many statements as the pool has connections (10) wait on a server that does not answer, plus one
    for each connection that had passed its maximum lifetime (design point 4);
    further requests fail at the acquire timeout and add no statement; the tracker recovers by itself when the server
    answers (R5).
  - Against: once the pool is full, a lock on one table also fails the requests that need another table. A connection
    whose server disappeared can keep its slot for good (see "Risks and Trade-offs").
- **Discarded: close the connection at the deadline.**
  - For: the slot is free at once, so requests that need another table keep working.
  - Against: the database server does not notice that the connection was closed while the statement waits, so every
    timed-out request leaves one more statement on the server. They add up at the rate of the requests, up to the
    connection limit of the server (151 on MySQL and 100 on PostgreSQL by default), which then refuses every client.
- **Discarded: keep the slot for a grace period and then close the connection**, for example after 30 seconds.
  - For: no slot is lost for good, also when the server disappeared.
  - Against: more code and one more constant; statements still add up on a server that does not answer, only more
    slowly (one pool of them per grace period). A possible follow-up issue if lost slots are seen in practice.
- **Discarded for now: cancel the statement on the server** at the deadline (`KILL QUERY` on MySQL, `pg_cancel_backend`
  on PostgreSQL).
  - For: it frees the server and the slot.
  - Against: it needs a spare connection to send the cancel, code per engine, and it does nothing when the server is
    frozen. It belongs to the server-side follow-up of decision 1.

#### Decision 5: a write that times out

The maintainer first chose, on 2026-12-28, to report the error, leave memory unchanged and document a reload, with a
separate issue for a complete fix. He then asked for research before approving. The research found that the first
choice is unsafe (see "document the reload" below) and that the disagreement between memory and the database has causes
that do not need the deadline. On 2026-12-28 he decided that an EPIC fixes these problems for keys and whitelist, one
feature after the other. So this issue only reports the error.

- **Chosen: report the error and change nothing else in the key and whitelist services** (design point 5). Issue #3364
  fixes the removal of a key, and the EPIC decides how memory and the database are kept in agreement in the other
  cases. On 2026-12-29 the maintainer chose, in the session, that
  the EPIC first measures an announce with and without the in-memory copy, and decides after that whether to keep it.
  - For: the bound on the wait is not delayed by a larger design; the EPIC can choose its design, including not keeping
    a copy in memory, without undoing work done here.
  - Against: a delete of unknown outcome can leave the entry allowed, as today: a key until #3364 is implemented, a
    whitelisted torrent until the EPIC is done.
    The deadline adds the writes that the database answers after 3 to 5 seconds, which complete today (design point 5).
- **Discarded: document that the administrator reloads after such an error.**
  - For: no code, and a reload replaces what memory holds with what the database holds.
  - Against: the advice can be wrong. A reload can read the table before the abandoned statement is applied, and nobody
    can tell when a reload is late enough. When the 5 second REST timeout fires first, the administrator receives an
    empty `408` and does not learn that a reload is needed. Sending a key delete again does not help either: a delete
    that finds no row returns an error before memory is changed (today; #3364 changes the order).
- **Discarded: no deadline on writes.**
  - For: the deadline never leaves a write with an unknown outcome.
  - Against: the completed-count writer could wait without limit again, and it is the one path that nothing else
    bounds. When this option was discarded, the specification also said that nothing is gained for a REST write, which
    is still cancelled after 5 seconds with the same unknown outcome. That is wrong for a write answered after 3 to 5
    seconds (design point 5); the next option records it.
- **Not decided: no deadline on the REST key and whitelist writes only.** The review of pull request #3454 showed the
  window of design point 5, and this option removes it. The maintainer was asked in the session on 2026-12-30; until he
  answers, the chosen option stands.
  - For: these writes behave exactly as today, so this issue adds no way to leave memory and the database in
    disagreement; the completed-count writer keeps its deadline.
  - Against: a REST key or whitelist request whose statement is not answered keeps ending in the empty `408` after 5
    seconds, with no line that names the statement. The exemption would follow the statement, as in design point 3,
    because the four writes are driver methods of their own (`add_key_to_keys`, `remove_key_from_keys`,
    `add_info_hash_to_whitelist`, `remove_info_hash_from_whitelist`); but its reason is not the one of point 3, how
    the duration grows.
  - What it would change here: design point 3; the window of design point 5 and the first risk, which would go; AC3
    and M3, which would go; AC4 and AC11, which would no longer cover these writes; and the tasks T3, T4 and T6.
- **Not part of this issue: a delete changes memory first**, so a deleted key or torrent stops working even when the
  database write fails. Issue #3364 does this for the removal of a key (its Q1, approved on 2026-12-25). For the
  removal of a torrent from the whitelist it stays with the EPIC (#3364 left it out, its Q3).
  - For: a revocation takes effect at once, and any interruption leaves the entry refused.
  - Against, as a change of this issue: it changes the order of an existing operation for every database error, not
    only a timeout, and it has to deal with a reload or another change that runs at the same time. #3364 specifies
    that for keys; doing it here would give one fix two owners.
- **Discarded: reload the whole table automatically after a write that timed out.**
  - For: memory follows the database without the administrator.
  - Against: the reload can only run once the server answers, so it needs a background task with its own failure
    handling, and one reload can still read the table too early.
- **Discarded: run the change detached from the request, deny the entry in memory on an unknown outcome, and let a
  background task read that entry back from the database.**
  - For: a cancelled request cannot stop the change between the two writes, and memory converges without the
    administrator.
  - Against: the read-back is not safe. It can run before the abandoned statement is applied, find the row that a
    pending delete is about to remove, and allow the key again for good. It also adds an owned background task with
    its own state for a rare case.
- **Discarded: make the completed-count write repeatable**, for example by writing the absolute count, so a later write
  heals a lost one.
  - For: no count is lost for good.
  - Against: `docs/adrs/20261215153316_accept_losing_statistics_events_under_high_load.md` accepts losing counts, and
    issue #2418 already plans how these writes handle a retry and an unknown outcome.

## Scope

### In Scope

- The `query_timeout_in_secs` key for MySQL and PostgreSQL, its default, validation and documentation, including the
  configuration examples that show the database section.
- The deadline on the statements of the MySQL and PostgreSQL drivers, and the new error variant.
- The behaviour of the completed-count writer on a timed-out write.
- The tests of "Regression Test Strategy" and of the implementation plan, and the manual verification on MySQL and
  PostgreSQL.

### Out of Scope

- The wait for a connection (#3121).
- Cancelling the statement on the database server.
- A per-request timeout in the UDP server, and its ring of 50 active requests.
- The empty `408` and the missing log line of the HTTP and REST timeout layers.
- Retrying or queueing completed-count writes that fail.
- Keeping the in-memory copy of keys and whitelist in agreement with the database. It is the work of #3364 for the
  removal of a key, and of a separate EPIC for the rest (design point 5, decision 5).
- Bounding migrations, startup loads or REST reloads.
- SQLite: the database is a local file and `sqlx` already sets a 5 second `busy_timeout` for lock waits.
- `max_connections` and the other pool options.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`,
  `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md`,
  `docs/adrs/20261215153316_accept_losing_statistics_events_under_high_load.md` (the persisted totals are statistics).
- ADRs to create: bounding database statements on the client side, in `docs/adrs/`, with the alternatives above.

## Design and Ownership Review

This work involves asynchronous I/O.

- **Responsibilities.** The configuration crate owns the key and its validation. The drivers own the deadline and report
  it as a database error. The completed-count writer (`packages/tracker-core/src/statistics/event/handler.rs`) owns what
  happens to a timed-out write. The protocol layers do not change.
- **Lifetimes.** At the deadline the statement's future is dropped and the pooled connection goes back to `sqlx`, which
  keeps its slot until the server answers or the connection fails, or closes it at once when it is past its maximum
  lifetime (design point 4). No tracker task is left waiting for it.
- **Deadlines.** Acquire: the acquire timeout. Statement: the query timeout, except for the statements of design point 3,
  which have none.
- **Checkpoint.** After the first passing vertical slice (the MySQL driver with its tests), record a design review in the
  progress log before extending to PostgreSQL.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. **Analysis.** Done: see Background. No statement has a deadline on either side.
2. **Reproduction.** **Reproduced** on a real tracker binary with MySQL and PostgreSQL.
3. **Regression boundary.** A driver-level test with a table lock (see "Regression Test Strategy").
4. **Red.** Run it on the unchanged drivers and record that the call is still waiting after the default deadline.
5. **Fix.** The key, the deadline, the error variant and the writer behaviour.
6. **Green and recheck.** Rerun the test, then repeat the reproduction like for like on the final build, after the last
   production change including review fixes.

## Regression Test Strategy

A test per driver under `db-compatibility-tests`, which the database compatibility workflow runs: a second connection
locks the `torrents` table, and a read of one torrent through the driver must return an error within the default deadline
plus 2 seconds. On `develop` it keeps waiting until the lock is released, so it fails. It needs a real database: the
behaviour under test is a server that holds a statement, and a fake server would have to speak both wire protocols.

The deadline helper also gets a unit test with a future that never completes and a paused clock, which needs no container
and runs in the normal test suite.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                           | Notes / Expected Output                                                                                                      |
| --- | ------ | ---------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| T1  | TODO   | Failing driver tests (MySQL, PostgreSQL)       | Locked-table test per driver through today's constructor; red output recorded.                                               |
| T2  | TODO   | Configuration key                              | Newtype field, default 3, `0` rejected, SQLite rejects it, serialization, tests.                                             |
| T3  | TODO   | Deadline and error variant in the MySQL driver | Helper with its unit test; MySQL statements use it; MySQL test green; vertical-slice design review.                          |
| T4  | TODO   | Deadline in the PostgreSQL driver              | PostgreSQL statements use it; PostgreSQL test green; recovery after more timed-out calls than pooled connections covered per driver. |
| T5  | TODO   | Completed-count writer                         | A write that times out after its read answered is logged once, not retried, and the listener continues; test.                |
| T6  | TODO   | ADR and documentation                          | ADR; the key, the sum with the acquire timeout, and the unknown outcome of a write documented; examples updated.             |
| T7  | TODO   | Manual verification and evidence               | M1 to M7 on MySQL and PostgreSQL.                                                                                            |

This issue does not need #3121 to be implemented first. Whichever of the two is implemented second adapts to the first:
in particular the #3121 retry must not repeat a statement that timed out. If this issue is implemented first, the
acquire still has the 30 second `sqlx` default, so a request can take up to 33 seconds (design point 2), and T6
documents that figure.

The same holds for #3364, in either order. It changes `KeysHandler::remove_peer_key`, which this issue does not touch;
this issue changes the drivers below it.

## Commit Points

| Task | Coherent change set                                  | Commit policy                                        |
| ---- | ---------------------------------------------------- | ---------------------------------------------------- |
| T1   | The two failing locked-table tests                   | Commit after focused validation and required review. |
| T2   | The configuration key with its tests                 | Commit after focused validation and required review. |
| T3   | The MySQL driver applies the deadline                | Commit after focused validation and required review. |
| T4   | The PostgreSQL driver applies the deadline           | Commit after focused validation and required review. |
| T5   | The writer behaviour with its test                   | Commit after focused validation and required review. |
| T6   | The ADR, documentation and configuration examples    | Commit after focused validation and required review. |
| T7   | The verification evidence                            | Commit after the final recheck.                      |

Use the `write-unit-test` skill for the test-producing tasks (T1 to T5), with the prose-first Arrange-Act-Assert design
review after each passing increment. Record that review before starting the next task, and stop for maintainer review
after the final test increment, before final verification, the commit and the pull request. Use Conventional Commit
messages with the narrow scope, signed with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/running-query-time-bound/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received
      this specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-28 12:21 UTC - Claude Code (Claude Sonnet 5.6) - Reproduced on `develop` at `bd4d189bf` with MySQL and
  PostgreSQL, and drafted this specification after the maintainer chose the client-side deadline, default 3 seconds, as a
  bug - [evidence](manual-verification-evidence.md)
- 2026-12-28 12:47 UTC - Claude Code (Claude Fable 5.2) - The maintainer confirmed that the deadline covers the statement
  only (the two limits run one after the other) and asked to record every discarded alternative with what speaks for
  and against it - "Alternatives considered"
- 2026-12-28 13:25 UTC - Claude Code (Claude Fable 5.2) - The maintainer confirmed that schema statements and whole-table
  reads have no deadline - "Alternatives considered", decision 3
- 2026-12-28 13:39 UTC - Claude Code (Claude Fable 5.2) - Measured that a statement abandoned by its caller keeps its pool
  slot (R5); the maintainer confirmed keeping the slot; corrected the risk of a connection whose server disappeared -
  [evidence](manual-verification-evidence.md), "Alternatives considered", decision 4
- 2026-12-28 13:49 UTC - Claude Code (Claude Fable 5.2) - The maintainer chose the smallest fix for a write that times out
  (report the error, document the reload) and a separate issue for keeping memory in agreement with the database - design
  point 5, "Alternatives considered", decision 5
- 2026-12-28 18:25 UTC - Claude Code (Claude Fable 5.2) - The maintainer asked for research on keeping the in-memory copy
  and the database in agreement before approving, put decision 5 back under discussion, and decided in the session that
  the findings about a delete that leaves a key or a torrent allowed can be written in a public issue - decision 5 is
  not final
- 2026-12-28 18:44 UTC - Claude Code (Claude Fable 5.2) - The maintainer decided in the session that an EPIC fixes the
  disagreement between the in-memory copy and the database for keys and whitelist, one feature after the other; this
  issue only reports the error and no longer documents a reload - design point 5, "Alternatives considered", decision 5,
  AC11
- 2026-12-29 13:25 UTC - Claude Code (Claude Fable 5.2) - The maintainer chose in the session that the EPIC measures first: an
  announce with and without the in-memory copy, before it decides whether to keep the copy; nothing changes in the scope
  of this issue - "Alternatives considered", decision 5
- 2026-12-30 17:49 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved this specification in the session. Compared with
  `develop` at `6093bf78d`: the database TLS settings added since the reproduction change neither the reproduction nor
  the design (corrected on 2026-12-31: the configuration of the reproduction needs a `[core.database.tls]` table to
  load on that commit, which the evidence now records)
- 2026-12-30 17:50 UTC - Claude Code (Claude Fable 5.2) - Created GitHub issue #3451 and moved this specification from
  `docs/issues/drafts/running-query-time-bound/` to `docs/issues/open/3451-running-query-time-bound/`. GitHub did not
  store the issue type `Bug`, because the account that created the issue has no push access; a maintainer sets it
- 2026-12-30 17:57 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only pull request #3454
- 2026-12-30 18:03 UTC - Claude Code (Claude Fable 5.2) - Changed M4 from a table lock to a row lock, and the note of T5, after
  finding F1 of the review of pull request #3454: under a table lock the writer's read times out and its write never
  runs. Checked on MySQL 8.0.46 and PostgreSQL 16.16 with a stand-in `torrents` table: while a second session held the
  row with `SELECT ... FOR UPDATE`, a plain `SELECT` of the row answered in under 0.1 seconds and the `UPDATE` waited
  until that session committed - Manual Verification Scenarios, T5
- 2026-12-31 09:52 UTC - Claude Code (Claude Fable 5.2) - Changed the specification after the reviews of pull request #3454 by
  CodeRabbit and da2ce7. Corrected the claim that the deadline makes the disagreement between memory and the database
  no worse: it adds the key and whitelist writes that the database answers after 3 to 5 seconds. The option that removes
  that window is recorded as not decided, because the maintainer was asked in the session on 2026-12-30 and has not
  answered. Named #3364 as the owner of the key removal order. Added the reproduction rows R1 to R3, changed M4 and M7,
  and recorded the TLS table that the configuration of the reproduction now needs. The decisions of 2026-12-28 are
  unchanged - design points 4 and 5, decisions 2, 4 and 5, AC6, AC11, Manual Verification Scenarios,
  [evidence](manual-verification-evidence.md)
- 2026-12-31 10:04 UTC - Claude Code (Claude Fable 5.2) - Qualified AC6 and the lifetimes note with the maximum lifetime
  exception of design point 4, after finding F17 of the review of pull request #3454 - AC6, Design and Ownership Review
- 2026-12-31 10:49 UTC - Claude Code (Claude Fable 5.2) - Changed the specification after the second review of pull request #3454
  by da2ce7: M4 says which announces make a counted completed event, M7 also locks the migration history, the option
  that is not decided lists everything it would change, and three sentences are made exact - design point 5, decisions
  3 and 5, Manual Verification Scenarios

## Acceptance Criteria

"Unanswered" below means a statement held by a table lock, with a pooled connection free at the time of the request.

- [ ] AC1: A UDP announce or scrape whose statement is unanswered receives the fixed sentence with a request id within the
      query timeout plus 2 seconds, on MySQL and PostgreSQL, instead of no reply.
- [ ] AC2: In the same situation with the default, an HTTP announce or scrape receives a `failure reason` with the fixed
      sentence, not an empty `408`.
- [ ] AC3: In the same situation with the default, a REST key request receives its `500` reply with the fixed reason and a
      request id, not an empty `408`.
- [ ] AC4: Each such request writes one `ERROR` line with its request id, and the line says the statement timed out, not
      that the connection failed.
- [ ] AC5: A frozen database server (`docker pause` after the connection was acquired) gives the same reply within the
      same time.
- [ ] AC6: After the database answers again the next request succeeds without restarting the tracker, also after more
      timed-out requests than pooled connections. A timed-out statement keeps its slot while its connection is below
      the maximum lifetime (design point 4). With such connections, at most as many statements as the pool has
      connections time out, and the requests after them fail at the acquire timeout. A connection past its maximum
      lifetime frees its slot instead, which is also correct.
- [ ] AC7: A completed-count write that times out is logged, is not retried, and later events are still processed.
- [ ] AC8: Table creation, migrations and whole-table loads are not limited by the key.
- [ ] AC9: `query_timeout_in_secs` is optional for MySQL and PostgreSQL with default 3, rejects `0`, is rejected for
      SQLite, and is documented.
- [ ] AC10: A maintained test per driver fails on the unchanged drivers and passes after the fix.
- [ ] AC11: A REST key or whitelist change whose statement times out returns its error reply and writes an `ERROR` line
      that says the outcome is unknown. This issue does not change the key and whitelist services: what memory holds
      after the error is what the service leaves after any other database error, in the code this issue is implemented
      on. If #3364 is implemented first, that means a removed key is already out of memory.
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

Run on MySQL 8.0 and PostgreSQL 16 in containers, with `persistent_torrent_completed_stat = true` and a tracker started
from the binary. A statement is left unanswered with a table lock, in M4 with a row lock, and in M5 with `docker pause`.

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                              | Human-oriented command/steps                                                               | Expected Result                                          | Status | Evidence                                     |
| --- | ------------------------------------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------------- | ------ | -------------------------------------------- |
| R1  | Reproduction: one statement, MySQL    | Unchanged build. Lock `torrents`, send a UDP and an HTTP announce for torrents not in memory | **Reproduced**: no UDP reply within 40 s; empty `408` after 5 s | DONE   | `manual-verification-evidence.md` section R1 |
| R2  | Reproduction: pool full, MySQL        | Unchanged build. Lock `torrents`, send 12 UDP announces for torrents not in memory          | **Reproduced**: 10 wait until the release; 2 fail at the 30 s acquire timeout | DONE   | `manual-verification-evidence.md` section R2 |
| R3  | Reproduction: the same on PostgreSQL  | Unchanged build. The steps of R1 and R2                                                     | **Reproduced**: as R1 and R2                             | DONE   | `manual-verification-evidence.md` section R3 |
| M1  | UDP announce and scrape, table locked; recheck of R1 and R3 | Lock `torrents`, send a BEP 15 announce and scrape for torrents not in memory | Fixed sentence within about 3 s; `ERROR` with the same id | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | HTTP announce and scrape; recheck of R1 and R3 | Same lock, `curl` announce and scrape for torrents not in memory                  | `failure reason` within about 3 s                        | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | REST key request                      | Private mode, lock `keys`, generate a key                                                  | `500` with the fixed reason within about 3 s             | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | Completed-count write                 | Lock the row of a torrent with a persisted count, send a counted completed event for it (see below), commit after 10 s | One `ERROR` for the write; after the commit the stored count is exactly 1 higher; a completed event sent after the commit is persisted | TODO   | `manual-verification-evidence.md` section V4 |
| M5  | Frozen server                         | Lock `torrents`, send an announce, `docker pause` the database before the deadline         | Fixed sentence within about 3 s                          | TODO   | `manual-verification-evidence.md` section V5 |
| M6  | Pool full of abandoned statements; recheck of R2 and R3 | Lock `torrents`, send 12 announces, then release the lock and send another | Every announce gets a reply; after release it succeeds   | TODO   | `manual-verification-evidence.md` section V6 |
| M7  | Startup                               | Private mode with keys stored: lock `keys` for 10 s and start the tracker. Then listed mode with torrents stored and `whitelist` locked. Then `_sqlx_migrations` locked | Each time the tracker waits and starts when the lock is released, with no `ERROR`; the stored keys and torrents are accepted | TODO   | `manual-verification-evidence.md` section V7 |

R1 to R3 are the reproduction, run before the fix on the unchanged build. M1, M2 and M6 are its like-for-like recheck on
the final build: M1 and M2 repeat the single statement of R1 and R3, and M6 repeats the full pool of R2 and R3. M3, M4,
M5 and M7 check the fix and have no run before it.

M7 locks a table that startup reads in full, for longer than the deadline. On a database that is already migrated,
startup reads the migration history, `keys` in private mode, `whitelist` in listed mode, and one row of
`torrent_aggregate_metrics`. It does not read `torrents`, so a lock on that table would delay nothing and the scenario
would pass even with the deadline applied to the loads by mistake. The third run locks `_sqlx_migrations`, the
migration history that the schema step reads at every start, so M7 also delays a schema statement of AC8. That the
schema step reads this table was read in the drivers' `schema_migrator.rs` and in `sqlx` 0.8.6; it has not been run.

M4 uses a row lock, not a table lock. The writer reads the row of the torrent before it writes it
(`packages/tracker-core/src/statistics/persisted/downloads.rs`), so under a table lock the read times out and the write
never runs. A second session that holds the row with `SELECT ... FOR UPDATE` in an open transaction lets the read answer
and holds only the `UPDATE`. The row must exist, so the torrent needs a persisted count before the lock. Before the
deadline passes, check on the database server that the `UPDATE` is waiting (the process list on MySQL,
`pg_stat_activity` on PostgreSQL), so the scenario is known to hold a write. After the commit of the second session,
read the stored count: it must be exactly 1 higher than before the event. That shows both that the abandoned `UPDATE`
was applied late and that the tracker did not repeat it.

Each counted event of M4 is two announces from the same address and port: a `started` and then a `completed`. The
tracker counts a download only when a peer that it already holds changes to completed
(`packages/swarm-coordination-registry/src/swarm/coordinator.rs`). A first announce with `event=completed` only adds the
peer, and a second `completed` of a peer that has already completed counts nothing, so neither produces a write. M4
therefore needs three peers: one that completes before the lock and creates the persisted count, one whose `started` is
sent before the lock and whose `completed` is the timed-out event, and one for the event after the commit.

### Disposable Verification Scripts

None planned.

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
| AC10  | TODO                   |          |
| AC11  | TODO                   |          |

## Risks and Trade-offs

- **A timed-out write may be applied later.** For a REST key or whitelist change the database is written first and memory
  second, so after an error the database may change while memory does not, until a reload or restart: a deleted key can
  still authenticate. The same can happen today when the 5 second REST timeout cancels the request. With the default
  deadline it also happens to a write that the database answers after 3 to 5 seconds, which completes today (design
  point 5). This issue does not fix it: #3364 does for the removal of a key, and a separate EPIC for the rest (design
  point 5).
- **A legitimately slow statement now fails.** An overloaded database or a long maintenance lock turns slow answers into
  errors after 3 seconds. The operator can raise the value.
- **A connection whose server disappeared can keep its pool slot for good.** `sqlx` does not enable TCP keep-alive probes. When
  the database host goes away without closing the connection, a statement that it had not yet acknowledged fails when
  the operating system gives up resending it, which can take many minutes. A statement that it had acknowledged but not
  answered never fails, and its slot comes back only when the tracker restarts. Only the statements in flight at that
  moment are affected, normally one or two, because later requests fail at the acquire timeout and send nothing. Today
  the same request waits without limit and holds the same connection. The grace period of decision 4 is the possible
  follow-up.
- **The server keeps running abandoned statements.** Server-side statement timeouts are the possible follow-up.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design
changes, unexpected validation findings and reusable lessons.

- Retrospective: `Not yet assessed`

## References

- Related issues: #3121, #3364
- Related PRs: #3123 (finding F2 of its review); #3454 (this specification)
- Related ADRs: see Architectural Decisions

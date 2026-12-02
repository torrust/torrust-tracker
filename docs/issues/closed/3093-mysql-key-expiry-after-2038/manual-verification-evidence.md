---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3093-mysql-key-expiry-after-2038/ISSUE.md
last-updated-utc: "2026-12-01 18:56"
---

<!-- cspell:ignore ptest -->

# Manual Verification Evidence

## Purpose

Evidence of the bug before the fix: at the store seam (V1) and through a real tracker on MySQL (V2). Then the red
and green runs of the regression tests (V3) and the like-for-like recheck after the fix (V4).

## Environment and Prerequisites

- Date and time (UTC): 2026-11-30, 17:14 to 17:16
- Artifact under test: `torrust/develop` at `58155c853` (Merge #3082), unchanged, plus the temporary code in V1
- Operating system: Linux 7.0.0-44-generic
- Toolchain: stable Rust, `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`
- Database: the Docker image `mysql:8.0`
  (`mysql@sha256:7dcddc01f13bab2f15cde676d44d01f61fc9f99fe7785e86196dfc07d358ae2b`, server version `8.0.46`),
  Docker `28.3.3`
- Setup for V2: `cargo build --bin torrust-tracker`; configuration
  [`evidence/tracker.repro.mysql.toml`](evidence/tracker.repro.mysql.toml) (private tracker, REST API on
  `127.0.0.1:41293`, admin token `MyAccessToken` and database password `test`, both throw-away values)

## Verification Processes

### V1 - Store seam, before the fix

- Goal: find the first expiry the MySQL driver cannot store, calling `add_key_to_keys` directly.
- Initial state: a fresh `mysql:8.0` container started by `run_mysql_driver_tests`, with the schema created by the
  embedded migrations.
- Status: `DONE` (outcome: **Reproduced**)

#### Steps Performed

1. Added this temporary code to `run_mysql_driver_tests` in
   `packages/tracker-core/src/databases/driver/mysql/mod.rs`, right after `run_tests(&driver).await;`. It was not
   committed, and `git checkout packages/tracker-core/src/databases/driver/mysql/mod.rs` removed it after the run
   (`git status --short` then listed no change in that file):

   ```rust
   // TEMPORARY reproduction for issue #3093 (not committed).
   let column_type: Vec<u8> = ::sqlx::query_scalar(
       "SELECT COLUMN_TYPE FROM INFORMATION_SCHEMA.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'keys' AND COLUMN_NAME = 'valid_until'",
   )
   .fetch_one(
       &::sqlx::mysql::MySqlPoolOptions::new()
           .connect(&config.database.as_ref().unwrap().connection_url())
           .await
           .unwrap(),
   )
   .await
   .unwrap();
   println!("REPRO-3093 keys.valid_until COLUMN_TYPE = {}", String::from_utf8_lossy(&column_type));
   for seconds in [2_147_483_647_u64, 2_147_483_648, 4_294_967_296] {
       let mut peer_key = crate::authentication::key::generate_permanent_key();
       peer_key.valid_until = Some(std::time::Duration::from_secs(seconds));
       let inserted = driver.add_key_to_keys(&peer_key).await;
       let loaded = driver
           .get_key_from_keys(&peer_key.key())
           .await
           .map(|maybe_key| maybe_key.map(|key| key.valid_until));
       println!("REPRO-3093 valid_until={seconds} insert={inserted:?} load={loaded:?}");
   }
   ```

2. 17:14:42 to 17:15:28, stable Rust toolchain:
   `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_mysql_driver_tests -- --nocapture`

#### Observed Result

```text
running 1 test
REPRO-3093 keys.valid_until COLUMN_TYPE = int
REPRO-3093 valid_until=2147483647 insert=Ok(1) load=Ok(Some(Some(2147483647s)))
REPRO-3093 valid_until=2147483648 insert=Err(InvalidQuery { source: StatementRejected { kind: "Other", code: Some("22003") }, driver: MySQL }) load=Ok(None)
REPRO-3093 valid_until=4294967296 insert=Err(InvalidQuery { source: StatementRejected { kind: "Other", code: Some("22003") }, driver: MySQL }) load=Ok(None)
test databases::driver::mysql::tests::run_mysql_driver_tests ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 353 filtered out; finished in 10.56s
```

#### Conclusion

The column is a signed 32-bit `int`. The last second it stores is 2147483647 (2038-01-19 03:14:07 UTC). From
2147483648 on, MySQL rejects the insert with SQL state `22003` (numeric value out of range) and no row is stored. The
test passes because the temporary code only prints.

### V2 - Real tracker on MySQL, before the fix

- Goal: observe what an API client gets when it asks for a key that expires after 2038-01-19.
- Initial state: a fresh container, started with
  `docker run -d --name i3093-mysql -e MYSQL_ROOT_PASSWORD=test -e MYSQL_DATABASE=torrust_tracker_i3093 -e MYSQL_ROOT_HOST=% -p 127.0.0.1::3306 mysql:8.0`
  (Docker chose host port `32768`, which the configuration file names). The tracker was started in the background
  with
  `./target/debug/torrust-tracker --config-toml-path <scratch directory>/tracker.i3093.mysql.toml > <scratch directory>/tracker-before.log 2>&1`;
  the configuration is the one in the `evidence/` folder, and the relevant log lines are below.
- Status: `DONE` (outcome: **Reproduced**)

#### Steps Performed

Run one at a time, in this order, in one shell script that printed the UTC time before and after each request. The
clock at the start was `2026-11-30 17:16:24`, epoch second 1796058984, so an expiry fits the column only when
`seconds_valid` is at most 351424663 (about 11.1 years).

1. Control, a key valid for one minute:
   `curl -s -w '\nHTTP %{http_code}\n' -X POST 'http://127.0.0.1:41293/api/v1/keys?token=MyAccessToken' -H 'Content-Type: application/json' -d '{"key":null,"seconds_valid":60}'`
2. A key valid for 400000000 seconds (about 12.7 years, until 2039):
   `curl -s -w '\nHTTP %{http_code}\n' -X POST 'http://127.0.0.1:41293/api/v1/keys?token=MyAccessToken' -H 'Content-Type: application/json' -d '{"key":null,"seconds_valid":400000000}'`
3. The same duration through the generate-key endpoint:
   `curl -s -w '\nHTTP %{http_code}\n' -X POST 'http://127.0.0.1:41293/api/v1/key/400000000?token=MyAccessToken'`
4. Control, a permanent key (stored as `NULL`):
   `curl -s -w '\nHTTP %{http_code}\n' -X POST 'http://127.0.0.1:41293/api/v1/keys?token=MyAccessToken' -H 'Content-Type: application/json' -d '{"key":null,"seconds_valid":null}'`
5. After request 4 ended, the database state:
   ``docker exec i3093-mysql mysql -uroot -ptest torrust_tracker_i3093 -e "SELECT id, valid_until FROM `keys`; SELECT COLUMN_TYPE, IS_NULLABLE FROM information_schema.columns WHERE table_schema=DATABASE() AND table_name='keys' AND column_name='valid_until'; SELECT version, description, success FROM _sqlx_migrations; SELECT VERSION();"``

#### Observed Result

The 32-character keys in the two `200` bodies are replaced by `<redacted>`.

```text
## 1 POST /keys seconds_valid=60  [17:16:24.837]
{"key":"<redacted>","valid_until":1796059044,"expiry_time":"2026-11-30 17:17:24 UTC"}
HTTP 200
   [17:16:24.854]
## 2 POST /keys seconds_valid=400000000  [17:16:24.857]
Unhandled rejection: Err { reason: "failed to add key: The MySQL query was malformed: the database rejected the statement (kind: Other, code: 22003)" }
HTTP 500
   [17:16:24.867]
## 3 POST /key/400000000  [17:16:24.870]
Unhandled rejection: Err { reason: "failed to generate key: The MySQL query was malformed: the database rejected the statement (kind: Other, code: 22003)" }
HTTP 500
   [17:16:24.880]
## 4 POST /keys permanent  [17:16:24.883]
{"key":"<redacted>","valid_until":null,"expiry_time":null}
HTTP 200
   [17:16:24.893]
```

Database state (step 5):

```text
id      valid_until
1       1796059044
2       NULL
COLUMN_TYPE     IS_NULLABLE
int     YES
version description     success
20240730183000  torrust tracker create all tables       1
20240730183500  torrust tracker keys valid until nullable       1
20250527093000  torrust tracker new torrent aggregate metrics table     1
20260409120000  torrust tracker widen download counters 1
VERSION()
8.0.46
```

Tracker log for requests 2 and 3 (colour codes removed):

```text
2026-11-30T17:16:24.863950Z ERROR request{method=POST uri=/api/v1/keys?token=*** version=HTTP/1.1}: API: response latency_ms=1 status_code=500 Internal Server Error server_socket_addr=127.0.0.1:41293 service_binding=http://127.0.0.1:41293/ request_id=b3fce845-8ae1-47ca-a451-5369bb3e3416
2026-11-30T17:16:24.877392Z ERROR request{method=POST uri=/api/v1/key/***?token=*** version=HTTP/1.1}: API: response latency_ms=0 status_code=500 Internal Server Error server_socket_addr=127.0.0.1:41293 service_binding=http://127.0.0.1:41293/ request_id=4d2a73f8-b45a-4228-ae9a-6aac54ff0ce8
```

#### Conclusion

Both endpoints answer `500` for a key that expires after 2038-01-19: `failed to add key` on `POST /api/v1/keys` and
`failed to generate key` on the generate-key endpoint, each with the MySQL code `22003`. The two controls are stored.
The table holds one expiring row and one `NULL` row, which is the state the recheck (V4) starts from to show that the
migration keeps existing rows.

### V3 - Regression tests, red before the fix and green after it

- Goal: show that each regression test fails for the defect and passes for the fix, on the databases it targets.
- Initial state: branch `3093-mysql-key-expiry-after-2038`, cut from `torrust/develop` at `162e74007`. Red runs on
  the test code of the commit `test(tracker-core): [#3093] cover authentication keys that expire after 2038`, checked
  out into the working tree with the MySQL migration file removed (neither is committed again; see step 1). Green
  runs on the commit `fix(tracker-core): [#3093] widen the MySQL keys.valid_until column to BIGINT`, and for MySQL
  again on the commit `test(tracker-core): [#3093] name the largest expiry of the legacy MySQL key column` (round 1 of the review of the pull request) and on the merged tree (below).
- Status: `DONE` (outcome: **Verified**)

#### Steps Performed

All with the stable Rust toolchain (`rustc 1.100.0`, `cargo 1.100.0`), Docker `28.3.3`, `mysql:8.0`
(server `8.0.46`) and `postgres:16`.

1. Red, shared scenario (2026-12-01). First run, made on a draft of the tests, replaced in review round 1 (the
   reviewer found its line numbers did not match the commit): `git checkout <the test commit> -- packages/tracker-core/src/databases/driver/mod.rs packages/tracker-core/src/databases/driver/mysql/mod.rs`,
   the file `packages/tracker-core/migrations/mysql/20261201100729_torrust_tracker_widen_keys_valid_until.sql`
   moved out of the tree and removed from the index, then
   `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_mysql_driver_tests`
2. Red, upgrade test: same tree and command. The shared scenario sits earlier in the same test function and stops the
   run, so for this one run the call to it was commented out and the dead-code lint was silenced on the function.
   Afterwards `git checkout HEAD --` of the three files restored the head; `git status --short` listed nothing.
3. Green, on the fix commit: the same MySQL command (image tag `8.0`), then
   `TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_postgres_driver_tests`
   and `cargo test -p torrust-tracker-core` (the SQLite scenarios run there).
4. MySQL 8.4 was started the same way with `TORRUST_TRACKER_CORE_MYSQL_DRIVER_IMAGE_TAG=8.4`.

#### Observed Result

Red, step 1 (the first key that does not fit; the insert is rejected):

```text
thread 'databases::driver::mysql::tests::run_mysql_driver_tests' (2887320) panicked at packages/tracker-core/src/databases/driver/mod.rs:312:45:
a key expiring at 2147483648 s should be stored: The MySQL database server returned an error: the database rejected the statement (kind: Other, code: 22003)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 354 filtered out; finished in 6.69s
```

Red, step 2 (the first assertion of the upgrade helper, the column type, which is still `int`):

```text
thread 'databases::driver::mysql::tests::run_mysql_driver_tests' (2893275) panicked at packages/tracker-core/src/databases/driver/mysql/mod.rs:417:9:
assertion `left == right` failed: keys.valid_until should be bigint
  left: "int"
 right: "bigint"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 354 filtered out; finished in 7.87s
```

Green, step 3 (the MySQL row is the run on the commit `test(tracker-core): [#3093] name the largest expiry of the legacy MySQL key column`; the PostgreSQL and default rows were run on the fix commit, and the commits after it up to then change only the MySQL test; the merged tree is below):

| Run                                         | Result                                                              |
| ------------------------------------------- | ------------------------------------------------------------------- |
| `run_mysql_driver_tests`, `mysql:8.0`       | `test result: ok. 1 passed; 0 failed`, finished in 10.71s           |
| `run_postgres_driver_tests`, `postgres:16`  | `test result: ok. 1 passed; 0 failed`, finished in 3.70s            |
| `cargo test -p torrust-tracker-core`        | `test result: ok. 353 passed; 0 failed` (SQLite scenarios included) |

After merging `torrust/develop` into the branch (it added `run_maximum_key_expiry_test`, which the MySQL driver test could not call while the column was an `INT`), the MySQL driver test calls it too. On the merged tree `run_mysql_driver_tests` on `mysql:8.0` passed (`1 passed; 0 failed`, finished in 11.36s), so the column now holds the domain maximum of 8210266876799 seconds; `run_postgres_driver_tests` (3.51s) and `cargo test -p torrust-tracker-core` (399 passed) passed too.

MySQL 8.4 (step 4) did not run: Docker could not pull the image, with `Head "https://registry-1.docker.io/v2/library/mysql/manifests/8.4": unauthorized: incorrect username or password`
(a stale Docker Hub credential on this machine; the pull of `8.0` worked from the local cache). The Database
Compatibility workflow runs the test on 8.4 for this PR. Its `Database Compatibility MySQL (8.4)` job passed at the
first head of the PR (job `142567836321`, completed 2026-12-01 10:38 UTC, before the test commits of review round 1)
and on the commit `docs(pr-reviews): [#3093] record the second review round of PR 3106 in the audit record` (job `142624742084`, completed 2026-12-01 12:07 UTC), which
was the last one before the merge of `develop` and the call of the maximum key expiry test on MySQL, and on the
commit `docs(issues): [#3093] record the merge of develop and the maximum key expiry run on MySQL` (job `142791421357`, completed 2026-12-01 16:18 UTC), which has both. The
`MySQL (8.0)` job passed on the three too (jobs `142567836317`, `142624742642` and `142791421489`).

#### Conclusion

The shared scenario fails at the insert for the reason of the bug (`22003`), and the upgrade test fails at the column
type, both before the migration exists. With the migration, both pass on MySQL 8.0, and the shared scenario passes on
PostgreSQL (a comment-only migration is accepted) and on SQLite. MySQL 8.4 was not run locally; its Database Compatibility job passed in CI (see above).

### V4 - Like-for-like recheck on a real tracker, after the fix

- Goal: repeat V2 on the database that the unfixed tracker created, with the fixed tracker.
- Initial state: the container of V2 (`i3093-mysql`, `mysql:8.0`, server `8.0.46`), restarted; Docker gave it host
  port `32769` this time, so the configuration is the one of V2 with that port. The database was exactly the V2
  state: column `int`, rows `1 / 1796059044` and `2 / NULL`, four migrations recorded. The unfixed tracker had
  created and filled it in V2; this is the same database, not a new one.
- Status: `DONE` (outcome: **Verified**)

#### Steps Performed

1. `cargo build --bin torrust-tracker` on the commit `fix(tracker-core): [#3093] widen the MySQL keys.valid_until column to BIGINT`, the last production change of the branch.
2. At 10:12:27 UTC, clock epoch second 1796119947:
   `./target/debug/torrust-tracker --config-toml-path <scratch directory>/tracker.i3093.mysql.recheck.toml`, in the
   background, then the four requests of V2 in the same order, with the same commands.
3. The table queries of V2 step 5.

#### Observed Result

The keys in the `200` bodies are replaced by `<redacted>`. The shell printed a time stamp after each request title; in
the first version of this record they were out of order (request 3 before request 2), so they are left out. The
order is the one of the steps, and the tracker log lines below give the times.

```text
## 1 POST /keys seconds_valid=60
{"key":"<redacted>","valid_until":1796120007,"expiry_time":"2026-12-01 10:13:27 UTC"}
HTTP 200
## 2 POST /keys seconds_valid=400000000
{"key":"<redacted>","valid_until":2196119947,"expiry_time":"2039-08-05 01:19:07 UTC"}
HTTP 200
## 3 POST /key/400000000
{"key":"<redacted>","valid_until":2196119947,"expiry_time":"2039-08-05 01:19:07 UTC"}
HTTP 200
## 4 POST /keys permanent
{"key":"<redacted>","valid_until":null,"expiry_time":null}
HTTP 200
```

```text
id      valid_until
1       1796059044
2       NULL
3       1796120007
4       2196119947
5       2196119947
6       NULL
COLUMN_TYPE     IS_NULLABLE
bigint  YES
version description     success
20240730183000  torrust tracker create all tables       1
20240730183500  torrust tracker keys valid until nullable       1
20250527093000  torrust tracker new torrent aggregate metrics table     1
20260409120000  torrust tracker widen download counters 1
20261201100729  torrust tracker widen keys valid until  1
VERSION()
8.0.46
```

The tracker log has no `ERROR` line, and four `API: response ... status_code=200 OK` lines, in the order of the
requests (colour codes removed, the lines quoted whole):

```text
2026-12-01T10:12:27.089172Z  INFO request{method=POST uri=/api/v1/keys?token=*** version=HTTP/1.1 request_id="0942187a-e087-4cc0-8190-d35c11f00fd0"}: API: response latency_ms=1 status_code=200 OK server_socket_addr=127.0.0.1:41293 service_binding=http://127.0.0.1:41293/ request_id=0942187a-e087-4cc0-8190-d35c11f00fd0
2026-12-01T10:12:27.097430Z  INFO request{method=POST uri=/api/v1/keys?token=*** version=HTTP/1.1 request_id="7e79865b-72eb-442c-a5cc-285eb2b5426c"}: API: response latency_ms=1 status_code=200 OK server_socket_addr=127.0.0.1:41293 service_binding=http://127.0.0.1:41293/ request_id=7e79865b-72eb-442c-a5cc-285eb2b5426c
2026-12-01T10:12:27.106612Z  INFO request{method=POST uri=/api/v1/key/***?token=*** version=HTTP/1.1 request_id="61818b43-6020-4322-bc55-ee54d0744a96"}: API: response latency_ms=1 status_code=200 OK server_socket_addr=127.0.0.1:41293 service_binding=http://127.0.0.1:41293/ request_id=61818b43-6020-4322-bc55-ee54d0744a96
2026-12-01T10:12:27.114552Z  INFO request{method=POST uri=/api/v1/keys?token=*** version=HTTP/1.1 request_id="08552c29-29c5-4740-af3e-4e333893c916"}: API: response latency_ms=1 status_code=200 OK server_socket_addr=127.0.0.1:41293 service_binding=http://127.0.0.1:41293/ request_id=08552c29-29c5-4740-af3e-4e333893c916
```

#### Conclusion

The fixed tracker applied the new migration at startup. Rows 1 and 2, stored by the unfixed tracker, are unchanged,
including the `NULL`. The two requests that answered `500` in V2 (2 and 3) answer `200` and store
2196119947, which is 2039-08-05. The column is now `bigint` and still nullable.

## Failures and Follow-up

- MySQL 8.4 could not be run locally (Docker Hub rejected the stored credentials when pulling `mysql:8.4`); the
  Database Compatibility workflow of the PR covers it (its 8.4 job passed on the first head, before the merge of `develop`, and after it on the commit `docs(issues): [#3093] record the merge of develop and the maximum key expiry run on MySQL`; see V3).

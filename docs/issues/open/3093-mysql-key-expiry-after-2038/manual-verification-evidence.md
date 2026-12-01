---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3093-mysql-key-expiry-after-2038/ISSUE.md
last-updated-utc: "2026-11-30 17:16"
---

<!-- cspell:ignore ptest -->

# Manual Verification Evidence

## Purpose

Evidence of the bug before the fix: at the store seam (V1) and through a real tracker on MySQL (V2). The red and
green runs of the regression tests (V3) and the like-for-like recheck after the fix (V4) are added by the
implementation.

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

## Failures and Follow-up

None so far.

---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3055-key-expiry-beyond-domain-maximum/ISSUE.md
last-updated-utc: "2026-12-01 14:12"
---

# Manual Verification Evidence

## Purpose

Evidence of the bug before the fix (V1, V2), of the regression tests failing against it (V2b) and passing after
the fix, with the mutations that prove the tests added with the fix (V2c). The like-for-like recheck is V3.

## Environment and Prerequisites

- Date and time (UTC): 2026-11-30, 16:40 to 17:14
- Artifact under test: `torrust/develop` at `faf291a82` (Merge #3068), unchanged, plus the temporary test in V2
- Operating system: Linux 7.0.0-44-generic
- Toolchain: stable Rust, `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- Setup: `cargo build --bin torrust-tracker`; configuration
  [`evidence/tracker.repro.toml`](evidence/tracker.repro.toml) (private tracker, SQLite database in `./.tmp/`,
  REST API on `127.0.0.1:18212`, admin token `ReproToken`, a throw-away value)

## Verification Processes

### V1 - Real tracker, before the fix

- Goal: observe what a client gets, on each of the three paths, for the two kinds of expiry that the domain
  accepts today but cannot handle: one beyond the largest calendar date (`seconds_valid` 10^13), and one beyond
  what the stores hold (`seconds_valid` 2^63).
- Initial state: fresh SQLite database; the tracker started in the background with
  `./target/debug/torrust-tracker --config-toml-path docs/issues/open/3055-key-expiry-beyond-domain-maximum/evidence/tracker.repro.toml > .tmp/tracker-3055.log 2>&1`,
  so `.tmp/tracker-3055.log` holds its output (stdout and stderr).
- Status: `DONE` (outcome: **Reproduced**)

#### Steps Performed

All eight requests ran in one terminal command, in this order; each printed `17:13:48` as its start time.

1. Control, a valid random key:
   `curl -sS -i -X POST 'http://127.0.0.1:18212/api/v1/keys?token=ReproToken' -H 'content-type: application/json' -d '{"key":null,"seconds_valid":3600}'`
2. Random key, 10^13 seconds:
   `curl -sS -i -X POST 'http://127.0.0.1:18212/api/v1/keys?token=ReproToken' -H 'content-type: application/json' -d '{"key":null,"seconds_valid":10000000000000}'`
3. Pre-generated key, 10^13 seconds:
   `curl -sS -i -X POST 'http://127.0.0.1:18212/api/v1/keys?token=ReproToken' -H 'content-type: application/json' -d '{"key":"YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ","seconds_valid":10000000000000}'`
4. Generate-key endpoint, 10^13 seconds:
   `curl -sS -i -X POST 'http://127.0.0.1:18212/api/v1/key/10000000000000?token=ReproToken'`
5. Random key, 2^63 seconds:
   `curl -sS -i -X POST 'http://127.0.0.1:18212/api/v1/keys?token=ReproToken' -H 'content-type: application/json' -d '{"key":null,"seconds_valid":9223372036854775808}'`
6. Pre-generated key, 2^63 seconds:
   `curl -sS -i -X POST 'http://127.0.0.1:18212/api/v1/keys?token=ReproToken' -H 'content-type: application/json' -d '{"key":"ZZSl4lMZupRuOpSRC3krIKR5BPB14nrJ","seconds_valid":9223372036854775808}'`
7. Generate-key endpoint, 2^63 seconds:
   `curl -sS -i -X POST 'http://127.0.0.1:18212/api/v1/key/9223372036854775808?token=ReproToken'`
8. The tracker still serves:
   `curl -sS -o /dev/null -w '%{http_code}' 'http://127.0.0.1:18212/api/v1/stats?token=ReproToken'`
9. What was stored:
   `sqlite3 .tmp/repro-3055.db "select count(*), min(valid_until), max(valid_until) from keys where valid_until > 8210266876799; select count(*) from keys;"`
10. At 17:13:58, after stopping the tracker: start it again on the same database, request the stats and
    `GET /api/v1/keys/reload`, and count the panics in the new log (`grep -c panicked`).

#### Observed Result

```text
1. HTTP/1.1 200 OK
   {"key":"<32-character random key, redacted>","valid_until":1796062428,"expiry_time":"2026-11-30 18:13:48 UTC"}
2. curl: (52) Empty reply from server
3. curl: (52) Empty reply from server
4. curl: (52) Empty reply from server
5. HTTP/1.1 500 Internal Server Error
   Unhandled rejection: Err { reason: "failed to add key: Malformed Sqlite3 database record: number too large to fit in target type" }
6. HTTP/1.1 500 Internal Server Error
   Unhandled rejection: Err { reason: "failed to add key: Malformed Sqlite3 database record: number too large to fit in target type" }
7. HTTP/1.1 500 Internal Server Error
   Unhandled rejection: Err { reason: "failed to generate key: Malformed Sqlite3 database record: number too large to fit in target type" }
8. 200
9. 3|10001796058828|10001796058828
   4
10. stats 200, reload 200, 0 panics
```

The tracker log has one panic for each of the requests 2, 3 and 4.
[`evidence/tracker-panic-before-fix.log`](evidence/tracker-panic-before-fix.log) is an extract made with
`sed 's/\x1b\[[0-9;]*m//g' .tmp/tracker-3055.log | grep -A1 "panicked" | cut -c1-250` (ANSI colors removed; the
matches are separated by `--`). One of them:

```text
thread 'tokio-rt-worker' (1124527) panicked at /home/josecelano/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/torrust-clock-3.0.0/src/conv/mod.rs:48:6:
called `Option::unwrap()` on a `None` value
```

#### Conclusion

Both wrong outcomes were observed on all three paths.

- 10^13 seconds: the connection is dropped and the request task panics, and the key **is stored** before the
  panic (step 9: three keys with an expiry of 10001796058828, the fourth row is the control). The client never
  learns the random key that was created.
- 2^63 seconds: `500` with the store's error text, nothing stored.

The tracker keeps serving, and it restarts and reloads the stored keys without a panic (step 10): loading does
not format the expiry as a date.

### V2 - Unit seam, before the fix

- Goal: find the exact value where `PeerKey::expiry_time()` starts to panic.
- Status: `DONE`

The temporary test module, appended to `packages/tracker-core/src/authentication/key/peer_key.rs` and reverted
afterwards:

```rust
#[cfg(test)]
mod temp_repro_3055 {
    use std::time::Duration;

    #[test]
    fn repro_expiry_time_limit() {
        for secs in [8_210_266_876_799_u64, 8_210_266_876_800, 10_000_000_000_000] {
            let mut k = crate::authentication::key::generate_permanent_key();
            k.valid_until = Some(Duration::from_secs(secs));
            let r = std::panic::catch_unwind(|| k.expiry_time().map(|t| t.to_string()));
            println!("REPRO-CHRONO valid_until={secs} expiry_time={r:?}");
        }
    }
}
```

Command (stable toolchain): `cargo test -p torrust-tracker-core --lib repro_expiry_time_limit -- --nocapture`

```text
REPRO-CHRONO valid_until=8210266876799 expiry_time=Ok(Some("+262142-12-31 23:59:59 UTC"))
thread '...temp_repro_3055::repro_expiry_time_limit' (928760) panicked at .../torrust-clock-3.0.0/src/conv/mod.rs:48:6:
REPRO-CHRONO valid_until=8210266876800 expiry_time=Err(Any { .. })
thread '...temp_repro_3055::repro_expiry_time_limit' (928760) panicked at .../torrust-clock-3.0.0/src/conv/mod.rs:48:6:
REPRO-CHRONO valid_until=10000000000000 expiry_time=Err(Any { .. })
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 352 filtered out; finished in 0.00s
```

#### Conclusion

The largest expiry that has a date is 8210266876799 seconds since the Unix epoch
(`+262142-12-31 23:59:59 UTC`, the maximum of `chrono::DateTime<Utc>`). One second more panics.

### V2b - Regression tests, red before the fix

- Goal: see the maintained regression tests fail against the unfixed code, for the reason the bug gives.
- Date and time (UTC): 2026-12-01, 09:43 to 09:46
- Code state: the commit `test(tracker-core): [#3055] add failing tests for a key that would expire after the
  maximum key expiry` on top of `torrust/develop` at `11aa80281` (Merge #3096). It changes test code only, plus the
  test-only `InMemoryKeyRepository::is_empty`.
- Toolchain: stable Rust, `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- Status: `DONE` (12 of 12 fail)

The tests, two cases each (an expiry one second above the maximum or 10^13 seconds, and 2^63 seconds):

| Boundary                    | Test                                                                                                      |
| --------------------------- | --------------------------------------------------------------------------------------------------------- |
| `KeysHandler` (unit)        | `when_the_key_would_expire_after_the_maximum_key_expiry::it_should_not_add_a_randomly_generated_key`       |
| `KeysHandler` (unit)        | `when_the_key_would_expire_after_the_maximum_key_expiry::it_should_not_add_a_pre_generated_key`            |
| `KeysHandler` (unit)        | `when_the_key_would_expire_after_the_maximum_key_expiry::it_should_not_generate_an_expiring_key`           |
| REST contract (`POST keys`) | `should_fail_adding_a_random_auth_key_that_would_expire_after_the_maximum_key_expiry`                      |
| REST contract (`POST keys`) | `should_fail_uploading_an_auth_key_that_would_expire_after_the_maximum_key_expiry`                         |
| REST contract (`POST key/`) | `deprecated_generate_key_endpoint::should_fail_generating_an_auth_key_that_would_expire_after_the_maximum_key_expiry` |

Each test asserts the duration error (`PeerKeyError::DurationOverflow`, or `400` with "invalid auth key duration")
and that the database holds no key. The `KeysHandler` tests also assert that the in-memory repository is empty.
In these tests the clock is stopped at the Unix epoch, so the lifetime in seconds is the expiry.

Commands:

```sh
cargo test -p torrust-tracker-core --lib when_the_key_would_expire_after
cargo test -p torrust-tracker-axum-rest-api-server --test integration would_expire_after_the_maximum_key_expiry
```

Full output, without the compiler lines and with the checkout path removed:
[`evidence/red-keys-handler-tests.log`](evidence/red-keys-handler-tests.log) and
[`evidence/red-rest-contract-tests.log`](evidence/red-rest-contract-tests.log). The failures, one line per kind:

```text
KeysHandler, one second above the maximum (3 tests):
expected a duration overflow error for 8210266876800 seconds, got: Ok(PeerKey { key: Key([REDACTED]), valid_until: Some(8210266876800s) })

KeysHandler, 2^63 seconds (3 tests):
expected a duration overflow error for 9223372036854775808 seconds, got: Err(DatabaseError { source: MalformedDatabaseRecord { message: "number too large to fit in target type", driver: Sqlite3 } })

test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 353 filtered out

REST contract, 10^13 seconds (3 tests):
panicked at ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/torrust-clock-3.0.0/src/conv/mod.rs:48:6:
called `Option::unwrap()` on a `None` value
the tracker should answer the request: TransportError(reqwest::Error { kind: Request, source: hyper_util::client::legacy::Error(SendRequest, hyper::Error(IncompleteMessage)) })

REST contract, 2^63 seconds (3 tests):
assertion `left == right` failed
  left: 500
 right: 400

test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 63 filtered out
```

#### Conclusion

The twelve cases fail with the outcomes of V1: a key is created (and the response panics) above the largest
calendar date, and the store's conversion error surfaces above `i64::MAX`.

### V2c - Regression tests, green after the fix, and mutations

- Date and time (UTC): 2026-12-01, 09:47 to 09:50
- Code state: the commit `fix(tracker-core): [#3055] reject a key that would expire after the maximum key expiry`.
- Toolchain: stable Rust, `rustc 1.100.0 (0ef1bc386 2026-11-09)`; Docker for the PostgreSQL and MySQL containers.
- Status: `DONE`

#### Green run

```sh
cargo test -p torrust-tracker-core -p torrust-tracker-rest-api-runtime-adapter -p torrust-tracker-axum-rest-api-server
TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_postgres_driver_tests
TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_mysql_driver_tests
```

```text
torrust-tracker-axum-rest-api-server  unit: 179 passed; database_failure: 2 passed; integration: 69 passed; request_logging: 1 passed
torrust-tracker-core                  unit: 366 passed; integration: 15 passed; doctests: 16 passed, 2 passed
torrust-tracker-rest-api-runtime-adapter  unit: 5 passed
test databases::driver::postgres::tests::run_postgres_driver_tests ... ok   (1 passed; 367 filtered out)
test databases::driver::mysql::tests::run_mysql_driver_tests ... ok         (1 passed; 367 filtered out)
```

No test failed. The twelve cases of V2b pass. The SQLite suite (in the unit run) and the PostgreSQL suite include
the new `it_should_save_and_load_a_key_that_expires_at_the_maximum_key_expiry`. The MySQL suite does not run it:
the MySQL column cannot hold that expiry until #3093.

#### Mutations

The tests of `generate_key` and of the constant need `MAX_KEY_EXPIRY`, so they were written with the fix. Each
clause of the rule "a key expires at or before the maximum, counted in whole seconds, on every path" got one
mutation of the fixed code. Every mutation compiled (each log has a `test result:` line and no compiler error), was
run with `cargo test -p torrust-tracker-core --lib`, and was reverted from a saved copy of the file; the two files
were compared with the copy afterwards.

| ID  | Mutation of `key::expiry_from_now` (M1 to M5) or of its caller (M6)             | Clause it breaks                     | Result            | Tests that failed                                                                                                    |
| --- | -------------------------------------------------------------------------------- | ------------------------------------ | ----------------- | -------------------------------------------------------------------------------------------------------------------- |
| M1  | no comparison with the maximum (the code before the fix)                         | there is a maximum                   | 357 passed, 9 failed | the two `generate_key` rejection cases, `it_should_compare_the_expiry_with_the_maximum_and_not_the_lifetime`, and the six `KeysHandler` cases |
| M2  | compares the lifetime, not the expiry, with the maximum                          | the expiry is what is limited        | 365 passed, 1 failed | `it_should_compare_the_expiry_with_the_maximum_and_not_the_lifetime`                                                |
| M3  | `<` in place of `<=`                                                             | the maximum itself is allowed        | 362 passed, 4 failed | `it_should_generate_a_key_that_expires_exactly_at_the_maximum`, `it_should_give_a_key_that_expires_at_the_maximum_an_expiry_date`, `it_should_compare_the_expiry_...`, `it_should_ignore_the_fraction_of_a_second_which_no_store_keeps` |
| M4  | compares the whole `Duration`, with its fraction of a second                     | whole seconds count                  | 365 passed, 1 failed | `it_should_ignore_the_fraction_of_a_second_which_no_store_keeps`                                                    |
| M5  | `MAX_KEY_EXPIRY` one second larger (8210266876800)                               | the maximum is the last calendar date | 363 passed, 3 failed | `it_should_pin_the_maximum_key_expiry_to_the_last_second_that_has_a_calendar_date`, `it_should_give_a_key_that_expires_at_the_maximum_an_expiry_date` (panic in the date conversion), `it_should_ignore_the_fraction_...` |
| M6  | the pre-generated branch of `add_peer_key` uses its own `now_add` check again    | every path uses the one rule         | 364 passed, 2 failed | the two cases of `it_should_not_add_a_pre_generated_key`                                                            |

The table names the constant's test by its current name,
`it_should_pin_the_maximum_key_expiry_to_the_last_second_that_has_a_calendar_date`. When the mutations ran it was
called `the_maximum_key_expiry_should_be_the_last_second_that_has_a_calendar_date`; a review of PR 3104 asked for
the `it_should_` prefix and only the name changed.

M1 is the bug itself: with it the six `KeysHandler` cases fail as in V2b. M6 shows that the random-key tests alone
would not have caught a fix that forgot the pre-generated branch.

## Regression-Test Boundary

See "Regression Test Strategy" in [`ISSUE.md`](ISSUE.md). The red run is V2b. The green run and the
mutate-then-restore proof of the tests added with the fix are V2c.

## Final Recheck

### V3 - Real tracker, after the fix

- Goal: repeat V1 like for like on the fixed build.
- Date and time (UTC): 2026-12-01, 09:51
- Code state: `cargo build --bin torrust-tracker` at the commit `fix(tracker-core): [#3055] reject a key that would
  expire after the maximum key expiry`, the last production change. No production code changed after this run.
- Environment: as V1 (same configuration file, fresh SQLite database, stable Rust `rustc 1.100.0`).
- Status: `DONE` (outcome: the symptom is gone)

The same ten steps as V1, with the same commands. Output (the headers other than the status line are left out and
the random key is redacted):

```text
1. [09:51:50]
HTTP/1.1 200 OK
{"key":"<redacted>","valid_until":1796122310,"expiry_time":"2026-12-01 10:51:50 UTC"}
2. [09:51:50]
HTTP/1.1 400 Bad Request
Invalid URL: invalid auth key duration: 10000000000000 seconds is too long
3. [09:51:50]
HTTP/1.1 400 Bad Request
Invalid URL: invalid auth key duration: 10000000000000 seconds is too long
4. [09:51:50]
HTTP/1.1 400 Bad Request
Invalid URL: invalid auth key duration: 10000000000000 seconds is too long
5. [09:51:50]
HTTP/1.1 400 Bad Request
Invalid URL: invalid auth key duration: 9223372036854775808 seconds is too long
6. [09:51:50]
HTTP/1.1 400 Bad Request
Invalid URL: invalid auth key duration: 9223372036854775808 seconds is too long
7. [09:51:50]
HTTP/1.1 400 Bad Request
Invalid URL: invalid auth key duration: 9223372036854775808 seconds is too long
8. 200
9.
0||
1
panics in the log of steps 1 to 8: 0
10. [09:51:52] stats 200, reload 200, panics 0
```

#### Conclusion

| Step                                   | Before the fix (V1)                       | After the fix (V3)                         |
| -------------------------------------- | ----------------------------------------- | ------------------------------------------ |
| 1, control                             | `200`                                     | `200`                                      |
| 2 to 4, 10^13 seconds, the three paths | empty reply, panic, key stored            | `400` "invalid auth key duration"          |
| 5 to 7, 2^63 seconds, the three paths  | `500` with the store's error text         | `400` "invalid auth key duration"          |
| 8, stats                               | `200`                                     | `200`                                      |
| 9, keys stored above the maximum       | 3 (4 keys in all)                         | 0 (1 key in all, the control)              |
| Panics in the log                      | 3                                         | 0                                          |
| 10, restart and reload                 | `200`, `200`, 0 panics                    | `200`, `200`, 0 panics                     |

---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3095-peerkey-expiry-by-construction/ISSUE.md
last-updated-utc: "2026-12-09 18:06"
---

# Manual Verification Evidence - Issue #3095

## Purpose

Evidence for the reproduction of the defect and for the analysis the specification rests on. The after-fix
scenarios (M2 and M3 of the specification, sections V4 and V5) are filled in during implementation.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-02 18:04 (V1 run); V2 and V3 read from the code the same day.
- Artifact under test: `torrust/develop` at `7db78c6a5` (a commit on `develop`).
- Operating system / environment: Ubuntu 26.04.1 LTS, Linux 7.0.0-44-generic.
- Toolchain: stable Rust, the repository default: `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0`.
- Prerequisites and setup performed: a clean worktree of `develop`; the temporary test module below, appended to
  `packages/tracker-core/src/authentication/key/peer_key.rs`, then removed with `git checkout` (nothing of it is committed).

## V1 - Reproduction: the panic and the unvalidated `Deserialize`

- Goal: show that a `PeerKey` above `MAX_KEY_EXPIRY` can be built, and that it panics when its expiry is read.
- Initial state: `develop`, no stored data involved.
- Status: `DONE`

Why a unit test and not a run of the real tracker: the defect needs a `PeerKey` built by a struct literal or by
`Deserialize`, and no running tracker builds one that way. A stored row above the maximum (a path a real tracker has)
does not panic today, so it cannot reproduce the panic; it is the subject of M2 and M3.

### Steps Performed

1. Appended the module shown after this list verbatim to `peer_key.rs`.
2. Ran `cargo test -p torrust-tracker-core --lib tmp_repro_3095 -- --nocapture`.
3. Removed the module with `git checkout packages/tracker-core/src/authentication/key/peer_key.rs`.

```rust
#[cfg(test)]
mod tmp_repro_3095 {
    use super::*;
    #[test]
    fn expiry_time_above_the_maximum_panics() {
        let key = PeerKey { key: Key::random(), valid_until: Some(Duration::from_secs(8_210_266_876_800)) };
        let _ = key.expiry_time();
    }
    #[test]
    fn display_above_the_maximum_panics() {
        let key = PeerKey { key: Key::random(), valid_until: Some(Duration::from_secs(8_210_266_876_800)) };
        drop(key.to_string());
    }
    #[test]
    fn deserialize_skips_every_check() {
        let json = r#"{"key":"short","valid_until":{"secs":8210266876800,"nanos":0}}"#;
        let key: PeerKey = serde_json::from_str(json).unwrap();
        println!("deserialized: {:?}", key.valid_until);
    }
}
```

`8210266876800` is `MAX_KEY_EXPIRY` plus one second. A first attempt used `let _ = key.to_string();` and was
refused by the workspace lint `let-underscore-drop`; the block above is the version that ran.

### Observed Result

```text
deserialized: Some(8210266876800s)
test authentication::key::peer_key::tmp_repro_3095::deserialize_skips_every_check ... ok

thread '...::display_above_the_maximum_panics' panicked at torrust-clock-3.0.0/src/conv/mod.rs:48:6:
called `Option::unwrap()` on a `None` value
thread '...::expiry_time_above_the_maximum_panics' panicked at torrust-clock-3.0.0/src/conv/mod.rs:48:6:
called `Option::unwrap()` on a `None` value
test ...::expiry_time_above_the_maximum_panics ... FAILED
test ...::display_above_the_maximum_panics ... FAILED
test result: FAILED. 1 passed; 2 failed
```

### Conclusion

**Reproduced.** A struct literal builds a `PeerKey` above `MAX_KEY_EXPIRY`; `expiry_time()` and `Display` panic. The
derived `Deserialize` accepts both an invalid key (`"short"`) and the late expiry.

## V2 - Where a `PeerKey` is built on `develop`

Read from the code with `grep -rnE "PeerKey \{" packages console src tests`, production code only:

| Site                                              | Source of the expiry                             | Checked against the maximum today |
| ------------------------------------------------- | ------------------------------------------------ | --------------------------------- |
| `key::generate_key`                               | `key::expiry_from_now`                           | Yes (#3055)                       |
| `KeysHandler::add_expiring_peer_key`              | its caller's `expiry_from_now`                   | Yes (#3055), by the caller        |
| `databases::driver::peer_key_from_row` (SQLite, PostgreSQL, MySQL `load_keys` and `get_key_from_keys`) | the stored `valid_until`, via `parse_valid_until` (rejects only negative values) | **No** |

Outside `torrust-tracker-core`, only the REST adapter (`peer_key_to_auth_key`) and one contract test
(`stored_auth_keys`) use `PeerKey`, and they read it; none builds one. Other `PeerKey` names in the
workspace are the unrelated UDP protocol type (`PeerKey::new(0)` in `udp-*`).
No code in the workspace deserializes a `PeerKey` (the `Deserialize` derive is unused; see finding F3 of
`docs/issues/closed/2902-1347-add-tests-tracker-core/`).

## V3 - A stored row above the maximum would abort the startup of a private tracker (proposed, not today)

Read from the code, not run. Today the loader accepts a positive expiry above the maximum, so such a row does not abort the startup; this section describes what the validating loader of Q3 does. `load_keys` collects `peer_key_from_row` over every row, so one row that returns an
error fails the whole load. `load_peer_keys` in `src/app.rs` skips the key load when `core.private` is false, so
only a **private** tracker reaches line 378, which maps the error to `Error::InitialPersistenceLoad` (the tracker
does not start). The REST `reload_keys` has no such condition and fails on any tracker. This is already the behavior
for a negative `valid_until`. A validating loader would do the same to a row above the maximum; the decision is Q3 of
the specification. M2 and M3 run it on a real tracker.

## T2 - Red run of the loader and store regression tests

Run on 2026-12-09 08:07 UTC, on `develop` `e15b11cd0` plus the new tests (no production change), with
`cargo test -p torrust-tracker-core --lib databases::driver`. Four tests fail, each because the loader returns `Ok`
for an expiry above `MAX_KEY_EXPIRY` where the Q3 decision expects `Error::MalformedDatabaseRecord`:

```text
databases::driver::stored_key_tests::it_should_reject_a_stored_expiry_above_the_maximum_key_expiry_as_a_malformed_record_that_names_the_maximum::case_1_one_second_above_the_maximum
    called `Result::unwrap_err()` on an `Ok` value: PeerKey { key: Key([REDACTED]), valid_until: Some(8210266876800s) }
databases::driver::stored_key_tests::it_should_reject_a_stored_expiry_above_the_maximum_key_expiry_as_a_malformed_record_that_names_the_maximum::case_2_the_largest_stored_value
    called `Result::unwrap_err()` on an `Ok` value: PeerKey { key: Key([REDACTED]), valid_until: Some(9223372036854775807s) }
databases::driver::sqlite::auth_key_store::tests::it_should_report_a_corrupted_row_as_a_malformed_record_when_loading_the_keys::case_1_a_valid_until_above_the_maximum_key_expiry
    got Ok([PeerKey { key: Key([REDACTED]), valid_until: Some(8210266876800s) }])
databases::driver::sqlite::auth_key_store::tests::it_should_report_a_corrupted_row_as_a_malformed_record_when_getting_a_key::case_1_a_valid_until_above_the_maximum_key_expiry
    got Ok(Some(PeerKey { key: Key([REDACTED]), valid_until: Some(8210266876800s) }))
```

Result: `71 passed; 4 failed`. The guard `it_should_build_a_peer_key_that_expires_at_the_maximum_key_expiry` passes, as it
must. The failures are the defect, not a test mistake.

The PostgreSQL and MySQL driver suites have no raw-SQL entry point on the `Database` trait, and after T4 a
`PeerKey` above the maximum cannot be built, so their tests write the row with raw SQL through their own pools (see
"T4 green run"). They could not be run red against the old code: the new test needs the shared check added in the same
commit, which is not written against the old API.

## T4 green run (automatic tests)

Run on 2026-12-09, on the head of the branch after the commit `refactor(tracker-core)!: [#3095] hold the key expiry as a KeyExpiry in PeerKey`:

```text
cargo test -p torrust-tracker-core                       -> lib 419 passed, 0 failed; integration and doc tests pass
cargo test -p torrust-tracker-rest-api-runtime-adapter -p torrust-tracker-axum-rest-api-server -p torrust-tracker-rest-api-protocol
                                                         -> all pass, no change to the REST tests
TORRUST_TRACKER_CORE_RUN_POSTGRES_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_postgres_driver_tests
                                                         -> run_postgres_driver_tests ... ok (PostgreSQL in a container)
TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_mysql_driver_tests
                                                         -> run_mysql_driver_tests ... ok (MySQL in a container)
```

The two container tests insert a row with `valid_until` 8210266876800 by raw SQL, then check that `load_keys` and
`get_key_from_keys` both return `MalformedDatabaseRecord` that names 8210266876799 and 8210266876800 and holds no key.

Mutate-then-restore: replacing the range check of `KeyExpiry::new` with `if false && ...` fails 19 tests, among them all
the T2 tests (`stored_key_tests`, the two SQLite store tests), the `PeerKey` deserialization test and the handler tests
for a lifetime after the maximum. The check was restored; no production file differs from the commit.

## V4 - Before the change, a stored row above the maximum on a private tracker

Status: `DONE` (M2, outcome: the startup and the reload accept the row, as the specification says).

- Build: the commit of the merged specification, `develop` code without the change
  (`docs(issues): add issue specification for #3095` and its review fixes; no production change), built with
  `cargo build --bin torrust-tracker` in a detached worktree of that commit.
- Configuration: [`evidence/tracker.private-sqlite.toml`](evidence/tracker.private-sqlite.toml) (private tracker,
  SQLite in `./.tmp/repro-3095.db`, REST API on `127.0.0.1:18213`, throw-away admin token `ReproToken`).
- Run at 2026-12-09 09:04 UTC. `$BASE` is that build, `$CFG` the configuration above.

```text
$BASE --config-toml-path $CFG &        (fresh database: creates the schema; stopped after the first request)
sqlite3 .tmp/repro-3095.db "INSERT INTO keys (key, valid_until) VALUES ('YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ', 8210266876800); SELECT key IS NOT NULL, valid_until FROM keys;"
1|8210266876800
$BASE --config-toml-path $CFG &        (start again on the database that holds the row)
stats:  200
reload: {"status":"ok"} 200
tracker still running
panics: 0
```

Conclusion: the old build loads the row (an expiry one second after the largest date that exists), serves, and
`reload` succeeds. The row is a latent defect: any caller that formats the key panics (V1).

## V5 - After the change, the same steps

Status: `DONE` (M3, three runs; outcome: as the specification says).

Build: the head of the branch at commit `refactor(tracker-core): [#3095] derive only what KeyExpiry needs and reflow a doc comment`,
the last commit that changes production code or tests (later commits change documents only; if review changes
production code, this section is repeated). Built with `cargo build --bin torrust-tracker`, rustc 1.100.0, same
configuration and database path as V4. Run at 2026-12-09 09:25 UTC (a first run of the same three steps at 09:04 UTC on
the previous commit gave the same results). `$BIN` is `target/debug/torrust-tracker`.

Run 1, startup with the row present (the row of V4 is still in the database):

```text
$BIN --config-toml-path $CFG
exit code: 1
API port answered: 000
panics: 0
key in log: 0
{"level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"Could not load initial tracker data from persistence. Verify that the configured database is available and valid: Malformed Sqlite3 database record: stored valid_until: the expiry of 8210266876800 seconds since the Unix epoch is after the maximum key expiry of 8210266876799 seconds","exit_code":1}
```

The tracker refuses to start before any listener opens (nothing answers on the API port), the error names the
maximum and the stored value, and the key appears nowhere in the log ([`evidence/tracker-after-run1.log`](evidence/tracker-after-run1.log)).

Run 2, reload (database emptied of keys, tracker started, row inserted while it runs):

Commands, with `$BIN` and `$CFG` as above and the tracker running in the background:

```text
sqlite3 .tmp/repro-3095.db "DELETE FROM keys;"
curl -s -o /dev/null -w '%{http_code}' 'http://127.0.0.1:18213/api/v1/stats?token=ReproToken'
curl -s -w ' %{http_code}' 'http://127.0.0.1:18213/api/v1/keys/reload?token=ReproToken'
sqlite3 .tmp/repro-3095.db "INSERT INTO keys (key, valid_until) VALUES ('YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ', 8210266876800);"
curl -s -w ' %{http_code}' 'http://127.0.0.1:18213/api/v1/keys/reload?token=ReproToken'
curl -s -o /dev/null -w '%{http_code}' 'http://127.0.0.1:18213/api/v1/stats?token=ReproToken'
```

Output:

```text
stats: 200
reload before the row: {"status":"ok"} 200
(the sqlite3 INSERT above)
reload after inserting the row: Unhandled rejection: Err { reason: "failed to reload keys: internal tracker error (request id: 61e15e22-9ae6-46ad-9a63-e689ba00f4c7)" } 500
stats after: 200
tracker still running
panics: 0
key in log: 0
ERROR request{method=GET uri=/api/v1/keys/reload?token=*** ...}: API: the request failed inside the tracker request_id=61e15e22-9ae6-46ad-9a63-e689ba00f4c7 operation="reload keys" error=Malformed Sqlite3 database record: stored valid_until: the expiry of 8210266876800 seconds since the Unix epoch is after the maximum key expiry of 8210266876799 seconds
```

`reload` returns a failure response whose body names no detail (the REST API keeps failure detail on the server,
ADR `20261125175726`), the log carries the detail
([`evidence/tracker-after-run2.log`](evidence/tracker-after-run2.log)), and the tracker keeps serving.

Run 3, repair and start again:

```text
sqlite3 .tmp/repro-3095.db "UPDATE keys SET valid_until = 4102444800 WHERE key = 'YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ'; SELECT valid_until FROM keys;"
4102444800
$BIN --config-toml-path $CFG
stats:  200
reload: {"status":"ok"} 200
panics: 0
```

Conclusion: like for like with V4, the same row is now rejected explicitly at the two places that load keys, with the
maximum named and no key in the output, and the repair of the upgrade note (set the expiry to a valid one) makes the
tracker start again.

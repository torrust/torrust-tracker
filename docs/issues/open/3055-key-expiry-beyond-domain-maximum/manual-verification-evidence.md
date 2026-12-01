---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3055-key-expiry-beyond-domain-maximum/ISSUE.md
last-updated-utc: "2026-11-30 17:14"
---

# Manual Verification Evidence

## Purpose

Evidence of the bug before the fix (V1, V2). The regression-test runs and the like-for-like recheck after the fix
are added by the implementation (V2b, V2c, V3).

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

## Regression-Test Boundary

See "Regression Test Strategy" in [`ISSUE.md`](ISSUE.md). The red and green runs are recorded here by the
implementation (V2b, V2c).

## Final Recheck

Pending: the same ten steps as V1 on the fixed build (V3), after the last production change.

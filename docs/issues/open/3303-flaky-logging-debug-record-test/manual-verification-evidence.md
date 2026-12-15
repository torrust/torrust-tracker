---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3303-flaky-logging-debug-record-test/ISSUE.md
last-updated-utc: "2026-12-15 19:11"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date (UTC): 2026-12-15
- Artifact under test: `develop` at `20f3f71ff` (merge of #3302), unmodified.
- Toolchain: `cargo 1.100.1 (2026-11-05)`, `rustc 1.100.1 (2026-11-25)`, Linux, 32 CPUs,
  other sessions' loops running at the same time.
- Dependency versions (`Cargo.lock`): `tracing` 0.1.44, `tracing-subscriber` 0.3.23, `tracing-core` 0.1.36.

## V1 - The race in isolation

- Goal: show that concurrent subscribers that reload their level can leave the global maximum level
  below `debug`, so a `debug!` record is dropped.
- Status: `DONE`. Outcome: **Reproduced** (the wrong outcome, a missing record, was observed).

### Steps Performed

1. Read the source (`tracing-core` 0.1.36 and 0.1.37 have the same code): `callsite.rs`,
   `Callsites::rebuild_interest` computes `max_level` from the dispatchers, then calls
   `LevelFilter::set_max(max_level)` at the end (lines 407-422), with no lock that covers both.
   `tracing-subscriber-0.3.23/src/reload.rs`, `modify`, calls `callsite::rebuild_interest_cache()`
   after every `reload` (line 319).
2. Copied `evidence/stress-repro-Cargo.toml.txt` to `Cargo.toml` and `evidence/stress-repro-main.rs.txt`
   to `src/main.rs` of a new cargo project (it pins the `Cargo.lock` versions: `tracing-core` 0.1.36).
   16 threads, 20 000 iterations each. Each iteration builds a registry with a reload layer (starting
   at `info`) and a capturing fmt layer, runs inside `with_default`, and odd threads first reload to
   `off` or `error`; then every thread reloads to `debug`, reads `LevelFilter::current()`, emits
   `tracing::debug!` and checks the capture. The iteration holds a process-wide lock only when the
   environment variable `WITH_LOCK` is set.
3. Ran `cargo build --release --offline`, then `./target/release/repro` twice (no lock), then
   `WITH_LOCK=1 ./target/release/repro`.

### Observed Result

```text
no lock run 1: total=320000 misses=36 of which global max level was below DEBUG at the call: 36
no lock run 2: total=320000 misses=29 of which global max level was below DEBUG at the call: 29
with lock:     total=320000 misses=0 of which global max level was below DEBUG at the call: 0
```

An earlier run with `tracing-core` 0.1.37 (before the pin was corrected after review): 41 misses of 320 000
without the lock, all with the maximum level below `debug`; 0 with the lock.

A variant whose extra threads only created subscribers without a level hint (as the tests of other
modules do) gave 0 misses in 20 000 attempts: such a subscriber's hint is `trace`, so the maximum
cannot be lowered while it exists.

### Conclusion

The cause is a lost update of the process-global maximum level between concurrent rebuilds of the
callsite cache. Serializing the iterations removes the failure in this program.

## V2 - Whole lib binary, before the fix

- Status: `DONE`
- Procedure (a failure is a run whose exit status is not 0; count them and keep the output of each):

  ```bash
  cargo --version
  # default features
  BIN=$(cargo test -p torrust-tracker --lib --no-run --message-format=json \
    | jq -r 'select(.executable != null and .target.kind[0] == "lib") | .executable' | tail -1)
  # all features
  BIN_ALL=$(cargo test --workspace --all-features -p torrust-tracker --lib --no-run --message-format=json \
    | jq -r 'select(.executable != null and .target.kind[0] == "lib") | .executable' | tail -1)
  test -x "$BIN" && test -x "$BIN_ALL"
  # one loop: LOOP names it (default_a, all_b, ...) so that parallel loops never share a file
  run_loop() { # usage: run_loop <binary> <loop-name> <runs>
    local fails=0
    for i in $(seq 1 "$3"); do
      "$1" > "run_$2.txt" 2>&1 || { fails=$((fails+1)); cp "run_$2.txt" "fail_$2_$i.txt"; }
    done
    echo "$2: fails=$fails of $3"
  }
  run_loop "$BIN" default_a 1000
  ```

  Repeat with `$BIN_ALL`. To save time, start several loops in parallel with different loop names
  (for example four loops of 250 runs); each writes only its own `run_<name>.txt` and
  `fail_<name>_<i>.txt` files. Expected before the fix: about 2 failing runs in 1000, each failing
  `bootstrap::logging::tests::it_should_write_the_debug_records_when_the_configuration_asks_for_them`
  at its assertion. Expected after the fix: 0.
- Observed (default features, unfixed `develop` `20f3f71ff`, 4 parallel loops of 400 runs): 1 failing
  run in 1600. It fails the target test at `src/bootstrap/logging.rs:435`; the capture holds only the
  `info` record "Logging initialized" and no `debug` record, as a stale global maximum level
  predicts. Output: `evidence/v2-failing-run-default-features.txt`. The all-features rate before the
  fix is the one the issue reports from PR 3289 (2 in 1000); it was not rerun on unfixed code.

## V3 - Red proof of the stress test (lock removed)

- Status: `DONE`
- Procedure: temporarily replaced the lock line of `with_exclusive_subscriber` so that nothing is
  held, built the lib test binary and ran it 30 times.
- Observed: the stress test fails in 30 of 30 runs, missing 54 to 82 of 80000 debug records each
  time; the whole `bootstrap::logging` module also fails in 30 of 30 runs. Record:
  `evidence/red-proof-without-lock.txt`. The lock was then restored.

## V4 - Whole lib binary, after the fix

- Status: `DONE`
- Procedure: as V2, with the lock, as 4 parallel loops of 250 consecutive runs per feature set (1000 runs per feature set in total; the loops ran in parallel to save time).
- Observed: default features 0 failures in 1000 runs; `--workspace --all-features` 0 failures in
  1000 runs. The stress test and the 40 other module tests pass.

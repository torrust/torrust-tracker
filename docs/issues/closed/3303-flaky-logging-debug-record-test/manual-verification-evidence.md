---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3303-flaky-logging-debug-record-test/ISSUE.md
last-updated-utc: "2026-12-25 12:51"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Dates (UTC): V1 and V2 on 2026-12-15; V3, V4 and V5 on 2026-12-22. Same machine and toolchain
  for all. Other sessions' work shares the machine; the load was not measured on either day.
- Artifact under test: V1 and V2 use `develop` at `20f3f71ff` (merge of #3302), unmodified. V3 and
  V4 name their code in their own sections.
- Toolchain: `cargo 1.100.1 (2026-11-05)`, `rustc 1.100.1 (2026-11-25)`, Linux, 32 CPUs.
- Dependency versions of the runs of 2026-12-15 and 2026-12-22 (the `Cargo.lock` of those days):
  `tracing` 0.1.44, `tracing-subscriber` 0.3.23, `tracing-core` 0.1.36. The rebase onto a newer
  `develop` moved `Cargo.lock` to 0.1.45, 0.3.24 and 0.1.37. V3 was repeated with these.

## V1 - The race in isolation

- Goal: show that concurrent subscribers that reload their level can leave the global maximum level
  below `debug`, so a `debug!` record is dropped.
- Status: `DONE`. Outcome: **Reproduced** (the wrong outcome, a missing record, was observed).

### Steps Performed

1. Read the source (`tracing-core` 0.1.36 and 0.1.37 have the same code): `callsite.rs`,
   `Callsites::rebuild_interest` computes `max_level` from the dispatchers, then calls
   `LevelFilter::set_max(max_level)` at the end (lines 407-422), with no exclusive lock over the two
   steps (V5 says which lock each caller holds).
   `tracing-subscriber-0.3.23/src/reload.rs`, `modify`, calls `callsite::rebuild_interest_cache()`
   after every `reload` (line 319).
2. Copied `evidence/stress-repro-Cargo.toml.txt` to `Cargo.toml` and `evidence/stress-repro-main.rs.txt`
   to `src/main.rs` of a new cargo project (it pins the versions then in `Cargo.lock`: `tracing-core` 0.1.36).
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
modules do) gave 0 misses in 20 000 attempts. That does not show that such a subscriber is safe: at
the rate of V5, a run of that size has no miss about half of the time, and V5 shows that a reload can
store a lower maximum after such a subscriber was installed.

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
- Code: the build of the commit "test(logging): [#3303] take the subscriber lock in every test that
  installs one", with one line of `src/bootstrap/logging/test_support.rs` replaced and not committed:

  ```diff
  -    let _held = SUBSCRIBER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
  +    let _held = &SUBSCRIBER_LOCK; let _ = PoisonError::<()>::into_inner;
  ```

- Commands (`BIN` is obtained as in V2, default features), each run 30 times, then the line restored:

  ```bash
  "$BIN" --exact bootstrap::logging::tests::it_should_write_every_debug_record_while_other_threads_change_the_level
  "$BIN" bootstrap::logging
  ```

- Observed: the stress test alone fails in 30 of 30 runs, missing 57 to 96 of 80000 debug records
  each time. This proves the case of two tests that both reload their level only: the stress test
  would stay green if `record.rs` or `app.rs` stopped using the helper. V5 shows that other case. The
  `bootstrap::logging` module fails in 30 of 30 runs, and in every one the only failed
  test is the stress test (40 of 41 pass). Record: `evidence/red-proof-without-lock.txt`.
- The same proof on the first version of the fix, with the lock inside `logging.rs`, also failed 30
  of 30 runs, missing 54 to 86 records.
- Repeated on 2026-12-23 after the rebase, with `tracing` 0.1.45, `tracing-subscriber` 0.3.24 and
  `tracing-core` 0.1.37, the same commit (as rebased) and the same replaced line: the stress test
  alone fails in 30 of 30 runs, missing 46 to 80 of 80000 records, and the `bootstrap::logging`
  module fails in 30 of 30 runs with only the stress test failing (40 of 41 pass).

## V4 - Whole lib binary, after the fix

- Status: `DONE`
- Code: the unmodified build of the commit "test(logging): [#3303] take the subscriber lock in every
  test that installs one".
- Procedure: the `run_loop` of V2, as 4 parallel loops of 250 consecutive runs per feature set
  (1000 runs per feature set in total; the loops ran in parallel to save time), default features
  first, then `--workspace --all-features`.
- Observed: default features 0 failures in 1000 runs; `--workspace --all-features` 0 failures in
  1000 runs. Each run passes all 248 tests of the lib binary.
- What this shows: little by itself. At the V2 rate (1 in 1600), 1000 runs without the fix are all
  clean about 54% of the time. The proof is V3 for two tests that both reload their level, and V5
  for a test whose subscriber has no level hint.

## V5 - A reload against a subscriber without a level hint

- Status: `DONE`. Outcome: **Reproduced**. Added after the review of PR 3309.
- Goal: show that a test that reloads its level can also drop a record of a test whose subscriber
  has no level hint, such as the tests of `record.rs`.
- Why it can happen: `tracing-core` 0.1.36 `callsite.rs` rebuilds under a lock of the dispatcher
  list: a new subscriber rebuilds under its write lock, a reload under its shared read lock, so two
  reloads can overlap. When the process has at most one registered dispatcher, a reload takes no
  lock and reads only the current thread's default subscriber. A reload of the only subscriber
  can therefore compute `off`, and store it after another thread has installed its subscriber and
  stored `trace`.
- Steps: copy `evidence/stress-repro-Cargo.toml.txt` to `Cargo.toml` and
  `evidence/cross-module-repro-main.rs.txt` to `src/main.rs` of a new cargo project. One thread
  builds a subscriber with a reload layer and reloads it to `off`, 200 000 times; a second thread
  installs a subscriber without a level hint, emits `tracing::info!` and checks its capture,
  200 000 times. Then `cargo build --release --offline`, `./target/release/repro` three times, and
  `WITH_LOCK=1 ./target/release/repro` three times.
- Observed:

```text
no lock:   misses=4, 5 and 9 of 200000
with lock: misses=0, 0 and 0 of 200000
```

---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3303-flaky-logging-debug-record-test/ISSUE.md
last-updated-utc: "2026-12-15 18:56"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date (UTC): 2026-12-15
- Artifact under test: `develop` at `20f3f71ff` (merge of #3302), unmodified.
- Toolchain: `cargo 1.100.1 (2026-11-05)`, `rustc 1.100.1 (2026-11-25)`, Linux, 32 CPUs,
  other sessions' loops running at the same time.
- Dependency versions (`Cargo.lock`): `tracing` 0.1.44, `tracing-subscriber` 0.3.23, `tracing-core` 0.1.37.

## V1 - The race in isolation

- Goal: show that concurrent subscribers that reload their level can leave the global maximum level
  below `debug`, so a `debug!` record is dropped.
- Status: `DONE`. Outcome: **Reproduced** (the wrong outcome, a missing record, was observed).

### Steps Performed

1. Read the source: `tracing-core-0.1.37/src/callsite.rs`, `Callsites::rebuild_interest` computes
   `max_level` from the dispatchers, then calls `LevelFilter::set_max(max_level)` at the end (lines
   407-422), with no lock that covers both. `tracing-subscriber-0.3.23/src/reload.rs`, `modify`, calls
   `callsite::rebuild_interest_cache()` after every `reload` (line 319).
2. Built `evidence/stress-repro-main.rs.txt` (with `evidence/stress-repro-Cargo.toml.txt`) as its own
   cargo project: 16 threads, 20 000 iterations each. Each iteration builds a registry with a reload
   layer (starting at `info`) and a capturing fmt layer, runs inside `with_default`, and odd threads
   first reload to `off` or `error`; then every thread reloads to `debug`, reads
   `LevelFilter::current()`, emits `tracing::debug!` and checks the capture.
3. Ran it with `cargo run --release --offline`, then again with one process-wide lock held for the
   whole iteration (`static L: Mutex<()>`).

### Observed Result

```text
without the lock: total=320000 misses=41 of which global max level was below DEBUG at the call: 41
with the lock:    total=320000 misses=0 of which global max level was below DEBUG at the call: 0
```

A variant whose extra threads only created subscribers without a level hint (as the tests of other
modules do) gave 0 misses in 20 000 attempts: such a subscriber's hint is `trace`, so the maximum
cannot be lowered while it exists.

### Conclusion

The cause is a lost update of the process-global maximum level between concurrent rebuilds of the
callsite cache. Serializing the iterations removes the failure in this program.

## V2 - Whole lib binary, before the fix

- Status: `IN_PROGRESS`

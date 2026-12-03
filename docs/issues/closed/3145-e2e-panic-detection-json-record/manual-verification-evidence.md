---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3145-e2e-panic-detection-json-record/ISSUE.md
last-updated-utc: "2026-12-03 11:41"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): V1 on 2026-12-02 at 18:05; V2 on 2026-12-03 at 09:19
- Artifact under test: the PR commit `fix(e2e): [#3145] detect the JSON panic record in the tracker logs`
- Operating system / environment: Linux, stable Rust toolchain, no Docker needed (the check is a pure function over the log text)
- Setup: three temporary tests, removed afterwards (`git status` showed only the intended changes). V1 used two of them: the first installed the real `panic_record` of `src/bootstrap/logging/report.rs` as the panic hook and wrote the record of a real panic to a file, and the second fed that file to the old text check and to the new check. V2 used the third, and a run of the tracker binary with the development configuration and an existing SQLite folder; its setup is in the V2 section.

## Verification Processes

### V1 - Real panic record caught (M1)

The record written by the real panic hook (stable Rust toolchain):

```json
{"timestamp":"2026-12-02T18:05:49.628232Z","level":"ERROR","kind":"panic","target":"torrust_tracker","message":"manual verification panic","location":"src/bootstrap/logging/report.rs:170","thread":"bootstrap::logging::report::tests::tmp_capture_real_panic_record"}
```

Result:

```text
OLD check on panic record says panic: false
NEW check on panic record says panic: true
```

The temporary test that wrote the record, in the tests module of `src/bootstrap/logging/report.rs`, installed the real `panic_record` as the hook and panicked inside `catch_unwind`:

```rust
std::panic::set_hook(Box::new(|info| {
    std::fs::write("panic.log", format!("{}\n", super::panic_record(info))).unwrap();
}));
drop(std::panic::catch_unwind(|| panic!("manual verification panic")));
```

It ran with `cargo test --lib -p torrust-tracker tmp_capture_real` on the stable toolchain. A second temporary test read `panic.log` and printed the two lines above; the old check is `contains(" panicked at ") || contains("RUST_BACKTRACE=1")` and the new one is `logs_hold_a_panic`.

The old check does not see the panic (the bug); the new one does. Status: DONE.

### V2 - Clean run passes (M2)

Run on 2026-12-03 at 09:19 UTC, stable Rust toolchain, on the head of the branch. The tracker ran for 10 seconds with the development configuration and its standard error went to a file. The first attempt, at 09:19:00, ended with a `startup_failure` record because the SQLite folder did not exist, so the folder was created first:

```bash
mkdir -p storage/tracker/lib/database
TORRUST_TRACKER_CONFIG_TOML_PATH=share/default/config/tracker.development.sqlite3.toml \
  timeout -s INT 10 ./target/debug/torrust-tracker > .tmp/clean.stdout 2> .tmp/clean.log
```

Standard output was empty, and the log, kept as [`evidence/clean-run.log`](evidence/clean-run.log) (the run wrote it to `.tmp/clean.log`), held 133 lines, every one a record with `"kind":"log"`. A temporary test (removed afterwards) read that file and called the check:

```rust
let logs = std::fs::read_to_string(".tmp/clean.log").unwrap();
let panic = r#"{"timestamp":"2026-12-03T09:20:00.000000Z","level":"ERROR","kind":"panic","target":"torrust_tracker","message":"injected","location":"src/x.rs:1","thread":"main"}"#;
println!("lines: {}", logs.lines().count());
println!("clean run says panic: {}", logs_hold_a_panic(&logs));
println!("clean run plus a panic record says panic: {}", logs_hold_a_panic(&format!("{logs}{panic}\n")));
```

```text
lines: 133
clean run says panic: false
clean run plus a panic record says panic: true
```

Status: DONE. This does not run `e2e_tests_runner` against a container: the check is the pure function that the runner calls on the output of `docker logs`. In CI the `Docker E2E` job of `testing.yaml` skips itself on a pull request that targets `develop`, and the `Test (Docker) (release)` job of `container.yaml` runs `e2e_tests_runner` (it passed on the first head of this pull request), but neither job makes the tracker panic, so CI covers the clean path only. The detection of a panic rests on the unit tests and on V1.

### Regression test, red then green

`cargo test --lib -p torrust-tracker tracker_container` with the decision extracted but still the old text check: `3 passed; 3 failed` (the three tests that feed a `{"kind":"panic"}` record, with the kind first, last and behind a collector prefix). With the fix: `6 passed; 0 failed`.

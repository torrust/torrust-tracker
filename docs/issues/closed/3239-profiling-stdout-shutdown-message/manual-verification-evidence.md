---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3239-profiling-stdout-shutdown-message/ISSUE.md
last-updated-utc: "2026-12-14 09:30"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11, about 14:07
- Artifact under test: `develop` at the merge of #3218 (`docs(issues): [#2183] shorten the MSRV window to three months`), unmodified; `cargo build -p torrust-tracker-e2e-tools --bin profiling` (dev profile, stable Rust toolchain).
- Operating system: Linux 7.0 (Ubuntu), bash.
- Setup: a copy of `share/default/config/tracker.udp.benchmarking.toml` as `cfg.toml` in an empty directory, `TORRUST_TRACKER_CONFIG_TOML_PATH=./cfg.toml`.

## Verification Processes

### V1 - Baseline: the profiling binary writes its shutdown message on stdout

Status: baseline recorded (before the fix). The recheck after the fix is V3.

Command: `profiling 2 >out.txt 2>err.txt`, then `cat out.txt` and `cat err.txt`.

With the profiling configuration (`trace_filter = "error"`): exit code `0`.

```text
---stdout
Torrust successfully shutdown.
---stderr
{"timestamp":"2026-12-11T14:06:55.613862Z","level":"INFO","kind":"log","target":"torrust_tracker_configuration","message":"Loading extra configuration from file: `./cfg.toml` ..."}
```

With `trace_filter = "info"` (the same file edited), a second run at 16:45 UTC: exit code `0`; stdout is again exactly
`Torrust successfully shutdown.`; stderr has 80 JSON lines. The records with "shutdown" in the message, and the last
one, are, verbatim:

```text
{"timestamp":"2026-12-11T16:45:52.269874Z","level":"INFO","kind":"log","target":"torrust_tracker_lib::console::profiling","message":"Torrust timed shutdown."}
{"timestamp":"2026-12-11T16:45:52.279402Z","level":"INFO","kind":"log","target":"torrust_tracker_lib::bootstrap::jobs::manager","message":"Waiting for job to finish under the shared shutdown deadline","timeout_seconds":10}
{"timestamp":"2026-12-11T16:45:52.279594Z","level":"INFO","kind":"log","target":"torrust_tracker_lib::bootstrap::jobs::manager","message":"Job completed after cooperative cancellation","job":"health_check_api"}
```

No stderr record says `successfully shutdown`: the message is only on stdout.

Result: the message is not a log record. The binary is out of the output contract's scope, so this is an
inconsistency, not a violation (see the spec). The example output in `src/console/profiling.rs` still shows a
`Loading configuration file` line that is not printed any more.

### V2 - Regression tests are red before the production change

Command (stable Rust toolchain), run on the commit `test(e2e-tools): [#3239] add executable tests of the profiling binary's output streams`, before the commit that fixes the production code: `cargo test -p torrust-tracker-e2e-tools --test profiling_output`.

```text
running 2 tests
test it_should_write_the_shutdown_message_as_a_log_record_on_stderr_and_nothing_on_stdout ... FAILED
test it_should_write_nothing_on_stdout_and_hide_the_shutdown_message_when_the_filter_is_error ... FAILED

---- it_should_write_the_shutdown_message_as_a_log_record_on_stderr_and_nothing_on_stdout stdout ----
assertion `left == right` failed: the profiling binary must write nothing on stdout
  left: "Torrust successfully shutdown.\n"
 right: ""

---- it_should_write_nothing_on_stdout_and_hide_the_shutdown_message_when_the_filter_is_error stdout ----
assertion `left == right` failed: the profiling binary must write nothing on stdout
  left: "Torrust successfully shutdown.\n"
 right: ""

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.05s
```

Both tests fail on the stdout assertion, the defect itself.

### V3 - Final like-for-like recheck after the fix

Run after the last production change, on the build of the commit `fix(profiling): [#3239] log the shutdown message as a record instead of printing it on stdout` (the later commit only changes documentation), `cargo build -p torrust-tracker-e2e-tools --bin profiling`, stable Rust toolchain, at 19:24 UTC. Same setup as V1 (a copy of `tracker.udp.benchmarking.toml` as `cfg.toml`, `profiling 2 >o.txt 2>e.txt`).

- With the profiling configuration (`trace_filter = "error"`): exit `0`, stdout is 0 bytes, stderr has the single record `Loading extra configuration from file: ./cfg.toml ...` (it is written before the filter applies), the same as V1, and no shutdown record.
- With `trace_filter = "info"`: exit `0`, stdout is 0 bytes, stderr has 81 lines and none is non-JSON. The records with "shutdown" in the message and the last record are (the first, long record is the configuration dump):

```text
{"timestamp":"2026-12-11T19:24:45.650866Z","level":"INFO","kind":"log","target":"torrust_tracker_lib::console::profiling","message":"Torrust timed shutdown."}
{"timestamp":"2026-12-11T19:24:45.650938Z","level":"INFO","kind":"log","target":"torrust_tracker_lib::bootstrap::jobs::manager","message":"Waiting for job to finish under the shared shutdown deadline","timeout_seconds":10}
{"timestamp":"2026-12-11T19:24:45.651165Z","level":"INFO","kind":"log","target":"torrust_tracker_lib::console::profiling","message":"Torrust successfully shutdown."}
```

The last record of the run is the third one: `Torrust successfully shutdown.` is an `INFO` `log` record with the default module target, on stderr.

Green test run (same command as V2, after the fix): `test result: ok. 2 passed; 0 failed`.

### V4 - Test placement

The regression tests are in `packages/e2e-tools/tests/profiling_output.rs`, not under the root crate's `tests/`. `CARGO_BIN_EXE_profiling` is defined only for tests of the package that owns the binary (`torrust-tracker-e2e-tools`), and the `tests/common/native_tracker` helpers of the root crate are not reachable from another package. Reusing them would also bring a tracker workspace, a health-check probe and signal-based shutdown that a one-second self-terminating run does not need, so the test has its own spawn code with a 60 s deadline.

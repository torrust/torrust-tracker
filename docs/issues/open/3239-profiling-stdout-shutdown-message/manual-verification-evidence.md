---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3239-profiling-stdout-shutdown-message/ISSUE.md
last-updated-utc: "2026-12-11 17:53"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11, about 14:07
- Artifact under test: `develop` at the merge of #3218 (`docs(issues): [#2183] shorten the MSRV window to three months`), unmodified; `cargo build -p torrust-tracker-e2e-tools --bin profiling` (dev profile, stable Rust toolchain).
- Operating system: Linux 7.0 (Ubuntu), bash.
- Setup: a copy of `share/default/config/tracker.udp.benchmarking.toml` as `cfg.toml` in an empty directory, `TORRUST_TRACKER_CONFIG_TOML_PATH=./cfg.toml`.

## Verification Processes

### V1 - Baseline: the profiling binary writes its shutdown message on stdout

Status: baseline recorded (before the fix). The recheck after the fix is TODO.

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

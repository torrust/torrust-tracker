---
doc-type: manual-verification-evidence
issue-spec: docs/issues/drafts/profiling-stdout-shutdown-message/ISSUE.md
last-updated-utc: "2026-12-11 14:07"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11, about 14:07
- Artifact under test: `develop` at the merge of #3218 (`docs(issues): [#2183] shorten the MSRV window to three months`), unmodified; `cargo build -p torrust-tracker-e2e-tools --bin profiling` (dev profile, stable Rust toolchain).
- Operating system: Linux 7.0 (Ubuntu), bash.
- Setup: a copy of `share/default/config/tracker.udp.benchmarking.toml` as `cfg.toml` in an empty directory, `TORRUST_TRACKER_CONFIG_TOML_PATH=./cfg.toml`.

## Verification Processes

### V1 - Reproduction: the profiling binary writes on stdout

Status: **Reproduced** (before the fix). The recheck after the fix is TODO.

Command: `profiling 2 >out.txt 2>err.txt`, then `cat out.txt` and `cat err.txt`.

With the profiling configuration (`trace_filter = "error"`): exit code `0`.

```text
---stdout
Torrust successfully shutdown.
---stderr
{"timestamp":"2026-12-11T14:06:55.613862Z","level":"INFO","kind":"log","target":"torrust_tracker_configuration","message":"Loading extra configuration from file: `./cfg.toml` ..."}
```

With `trace_filter = "info"` (the same file edited): exit code `0`, stdout again exactly `Torrust successfully shutdown.`; stderr ends with JSON records of the jobs stopping (for example `"message":"Job completed after cooperative cancellation","job":"health_check_api"`) and has no shutdown message record.

Result: stdout is not empty, against the ADR; the message is not a log record. The `Loading configuration file` line shown in `docs/profiling.md` is not printed any more (it is a JSON record on stderr, "Loading extra configuration from file").

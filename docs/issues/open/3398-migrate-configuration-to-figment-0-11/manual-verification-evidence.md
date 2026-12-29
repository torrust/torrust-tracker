---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3398-migrate-configuration-to-figment-0-11/ISSUE.md
last-updated-utc: "2026-12-28 18:15"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the behavior this issue changes. This is evidence from
commands actually performed against the artifact.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-28 18:12
- Artifact under test: the `torrust-tracker` binary (debug profile) built from `develop` at
  `2bd1ef710741106fcd99987457353079d4c07afe`. The specification branch adds only files under `docs/`, so the binary is the one of
  that commit. `Cargo.lock` has `figment` 0.10.19.
- Operating system / environment: Linux 7.0.0-56-generic, `rustc 1.100.1 (20ddd0171 2026-11-25)`
  (stable Rust toolchain).
- Prerequisites and setup performed: `cargo build -q --bin torrust-tracker` from the repository
  root. The password in the configuration below is a test value made up for this run.

## Verification Processes

### V0 - Reproduction before the fix: `core.database` written as an array

This is the reproduction that the bug-fix process asks for while the specification is drafted. It
is the "before" half of scenario M3; the "after" half is recorded in V3 when the fix exists.

- Goal: observe that the tracker prints an element of `core.database`, when the option is written
  as an array, in its configuration error.
- Initial state: no tracker running; `TORRUST_TRACKER_CONFIG_TOML` unset.
- Status: `DONE`
- Reproduction outcome: **Reproduced**. The wrong outcome itself was observed.

#### Steps Performed

1. Set `TORRUST_TRACKER_CONFIG_TOML` to this configuration:

   ```toml
   [metadata]
   schema_version = "3.0.0"

   [logging]
   trace_filter = "info"

   [core]
   listed = false
   private = false
   database = ["mysql://db_user:TestPasswordInTheDsn01@127.0.0.1:3306/torrust"]
   ```

2. Ran `./target/debug/torrust-tracker > .tmp/v1.out 2>&1` from the repository root. It started at
   18:12:55.577 UTC and ended at 18:12:55.583 UTC (`date -u +%T.%3N` before and after), with exit
   code 2.
3. Read `.tmp/v1.out`.

#### Observed Result

The last line of the output (the two lines before it are `INFO` records about the configuration
source):

```text
{"timestamp":"2026-12-28T18:12:55.581234Z","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"Tracker setup failed. Correct the reported configuration or dependency problem and restart: Tracker configuration could not be loaded. Correct the configuration source and restart: Could not load the tracker configuration. Fix the configured TOML source and try again: Failed processing the configuration: unknown variant: found `mysql://db_user:TestPasswordInTheDsn01@127.0.0.1:3306/torrust`, expected `one of `sqlite3`, `mysql`, `postgresql`` for key \"default.core.database.0\" in TOML source string","exit_code":2}
```

#### Conclusion

The error holds the whole string, with the test password. The key is `core.database.0`, which is
not a secret path. This is the defect that task T3 fixes.

## Failures and Follow-up

None.

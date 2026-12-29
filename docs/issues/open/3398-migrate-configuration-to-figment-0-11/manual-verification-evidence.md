---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3398-migrate-configuration-to-figment-0-11/ISSUE.md
last-updated-utc: "2026-12-29 12:15"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the behavior this issue changes. This is evidence from
commands actually performed against the artifact.

## Environment and Prerequisites

V0 ran on the code before the change:

- Date and time (UTC): 2026-12-28 18:12
- Artifact under test: the `torrust-tracker` binary (debug profile) built from `develop` at
  `2bd1ef710741106fcd99987457353079d4c07afe`. The specification branch adds only files under `docs/`, so the binary is the one of
  that commit. `Cargo.lock` has `figment` 0.10.19.
- Operating system / environment: Linux 7.0.0-56-generic, `rustc 1.100.1 (20ddd0171 2026-11-25)`
  (stable Rust toolchain).
- Prerequisites and setup performed: `cargo build -q --bin torrust-tracker` from the repository
  root. The password in the configuration below is a test value made up for this run.

V1 to V4 ran on the finished code:

- Date and time (UTC): 2026-12-29 12:14
- Artifact under test: the `torrust-tracker` binary (debug profile) built from the implementation
  branch, with the commit "test(configuration): pin how the loader reads values with figment 0.11"
  as its last one. `Cargo.lock` has `figment` 0.11.0. The commit after it changes only the module
  documentation of `secret_options.rs` and this issue folder.
- Operating system / environment: the same machine and toolchain as V0.
- Prerequisites and setup performed: `cargo build -q --bin torrust-tracker`. The secrets are test
  values made up for these runs. V1 to V4 ran one after another. V1 to V3 use this base
  configuration in `TORRUST_TRACKER_CONFIG_TOML`, followed by the lines each one shows:

  ```toml
  [metadata]
  schema_version = "3.0.0"

  [logging]
  trace_filter = "info"

  [core]
  listed = false
  private = false
  ```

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

### V1 - Numeric database password in TOML

- Scenario: M1
- Goal: the error names the option and does not show the value.
- Status: `DONE`

#### Steps Performed

1. Added these lines to the base configuration:

   ```toml
   [core.database]
   driver = "mysql"
   host = "127.0.0.1"
   port = 3306
   user = "db_user"
   database = "torrust"
   password = 987654321
   ```

2. Ran `./target/debug/torrust-tracker > .tmp/M1.out 2>&1`, from 12:14:20.662 to 12:14:20.670 UTC.
   Exit code 2.
3. Ran `grep -c -- 987654321 .tmp/M1.out`: `0`.

#### Observed Result

The last line of the output:

```text
{"timestamp":"2026-12-29T12:14:20.668077Z","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"Tracker setup failed. Correct the reported configuration or dependency problem and restart: Tracker configuration could not be loaded. Correct the configuration source and restart: Could not load the tracker configuration. Fix the configured TOML source and try again: Failed processing the configuration: invalid type: found a value of another type (not shown: the option is a secret), expected a string for key \"core\" > \"database\" > \"password\"\n  from TOML source string (profile \"default\", key \"default.core.database.password\")","exit_code":2}
```

#### Conclusion

The error names `core.database.password`, the expected type and the source. The value is absent.

### V2 - Numeric access token from an environment override

- Scenario: M2
- Goal: the error names the option and its source and does not show the value.
- Status: `DONE`

#### Steps Performed

1. Used the base configuration alone, with
   `TORRUST_TRACKER_CONFIG_OVERRIDE_HTTP_API__ACCESS_TOKENS__ADMIN=424242`.
2. Ran `./target/debug/torrust-tracker > .tmp/M2.out 2>&1`, from 12:14:20.677 to 12:14:20.685 UTC.
   Exit code 2.
3. Ran `grep -c -- 424242 .tmp/M2.out`: `0`.

#### Observed Result

The last line of the output:

```text
{"timestamp":"2026-12-29T12:14:20.682641Z","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"Tracker setup failed. Correct the reported configuration or dependency problem and restart: Tracker configuration could not be loaded. Correct the configuration source and restart: Could not load the tracker configuration. Fix the configured TOML source and try again: Failed processing the configuration: invalid type: found a value of another type (not shown: the option is a secret), expected a string for key \"http_api\" > \"access_tokens\" > \"admin\"\n  from `TORRUST_TRACKER_CONFIG_OVERRIDE_` environment variable(s) (profile \"default\", key \"HTTP_API.ACCESS_TOKENS.ADMIN\")","exit_code":2}
```

#### Conclusion

The error names the option and the environment source. The value is absent.

### V3 - Final recheck: `core.database` written as an array

- Scenario: M3 (the "after" half; V0 is the "before" half)
- Goal: the configuration of V0 no longer shows the array element.
- Status: `DONE`

#### Steps Performed

1. Used the same configuration as V0, with
   `database = ["mysql://db_user:TestPasswordInTheDsn01@127.0.0.1:3306/torrust"]`.
2. Ran `./target/debug/torrust-tracker > .tmp/M3.out 2>&1`, from 12:14:20.692 to 12:14:20.700 UTC.
   Exit code 2.
3. Ran `grep -c -- TestPasswordInTheDsn01 .tmp/M3.out`: `0`.

#### Observed Result

The last line of the output:

```text
{"timestamp":"2026-12-29T12:14:20.697676Z","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"Tracker setup failed. Correct the reported configuration or dependency problem and restart: Tracker configuration could not be loaded. Correct the configuration source and restart: Could not load the tracker configuration. Fix the configured TOML source and try again: Failed processing the configuration: unknown variant: found `a value of another type (not shown: the option is a secret)`, expected `one of `sqlite3`, `mysql`, `postgresql`` for key \"core\" > \"database\" > \"0\"\n  from TOML source string (profile \"default\", key \"default.core.database.0\")","exit_code":2}
```

#### Conclusion

Fixed. The run is like for like with V0: the same configuration and the same command. The string is
absent, and the error still names the path and the drivers it expected.

### V4 - Valid configuration with one override

- Scenario: M4
- Goal: the tracker starts and uses the overridden address.
- Status: `DONE`

#### Steps Performed

1. A first run failed with `unable to open database file`: the checkout was new and had no
   `storage/` folder. Created the file as the README says: `mkdir -p ./storage/tracker/lib/database/`
   and `touch ./storage/tracker/lib/database/sqlite3.db`.
2. With no `TORRUST_TRACKER_*` variable set, ran
   `TORRUST_TRACKER_CONFIG_OVERRIDE_HEALTH_CHECK_API__BIND_ADDRESS=127.0.0.1:1399 ./target/debug/torrust-tracker > .tmp/M4.out 2>&1`
   in the background at 12:14:32.385 UTC. It loads the default development configuration.
3. Ran `curl -si --max-time 10 http://127.0.0.1:1399/health_check` at 12:14:36.390 UTC.
4. Stopped the tracker with `kill -INT`. It had ended at 12:14:36.414 UTC, with exit code 0.

#### Observed Result

The log line of the health check API:

```text
{"timestamp":"2026-12-29T12:14:32.425838Z","level":"INFO","kind":"log","target":"HEALTH CHECK API","message":"Started on: http://127.0.0.1:1399"}
```

The status line of the response, and the start of its body:

```text
HTTP/1.1 200 OK

{"status":"Ok","message":"","details":[{"service_binding":"udp://0.0.0.0:6868", ...
```

The body lists the two UDP trackers, the two HTTP trackers and the REST API, each with an `Ok` result.
`grep -c '"level":"ERROR"' .tmp/M4.out` printed `0`.

#### Conclusion

The default configuration loads with `figment` 0.11 and the override is applied.

## Failures and Follow-up

The first run of V4 failed because of the missing database file, not because of the change; see its
step 1. No follow-up.

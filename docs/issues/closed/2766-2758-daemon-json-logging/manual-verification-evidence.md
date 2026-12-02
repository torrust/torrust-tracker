---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/2766-2758-daemon-json-logging/ISSUE.md
last-updated-utc: "2026-11-27 11:20"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-11-09 12:11 to 12:13
- Artifact under test: the unchanged tool, built from the tree of the commit `Merge torrust/develop into 2758-cli-output-contract-tools-migration-spec` (develop with the EPIC specs; no code of this issue yet)
- Operating system / environment: Linux; stable Rust toolchain 1.99.1 (`rustc 1.99.1`, `cargo 1.99.1`); binaries built with `cargo build` (debug) and run directly from `target/debug/`, stdout and stderr redirected to files (stdout is not a terminal)
- Prerequisites and setup performed: none beyond the build
- Second session (R0b and R0c, task T3): 2026-11-27 06:29 UTC; the unchanged tool built from the `develop` merge commit `786b46fee` (the merge of the spec pull request, no code of this issue yet) with `rustc 1.100.0` and `cargo 1.100.0`; binary `target/debug/torrust-tracker` built with `cargo build --bin torrust-tracker` and run with stdout and stderr redirected to files; configuration: one HTTP tracker and the health check API on `127.0.0.1` ports, `trace_filter = "info"`, an SQLite database in a scratch directory

### Setup of R0b, R0c and R1

A scratch directory with two subdirectories, `ok` and `busy`, each with a `tracker.toml` (below, with `<SCRATCH>` standing for the scratch directory; no secret is involved), and a variant `off.toml` of the first with `trace_filter = "off"` and the ports `17072` and `17315`.

```toml
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "info"

[core]
listed = false
private = false

[core.database]
driver = "sqlite3"
path = "<SCRATCH>/ok/sqlite3.db"

[[http_trackers]]
bind_address = "127.0.0.1:17070"
tracker_usage_statistics = false

[health_check_api]
bind_address = "127.0.0.1:17313"
```

The file of `busy` is the same with the database path in `busy` and the ports `17071` (HTTP tracker) and `17314` (health check API). The commands, from the scratch directory, with `B` the absolute path of `target/debug/torrust-tracker`. The directory is changed in its own command, not in the list that starts the tracker: in `cd ok && $B … &` the `&` applies to the whole list, `$!` is the shell that runs it, and the `kill` stops that shell and leaves the tracker running (this happened with the first run of R0b, which had to be stopped by its process id).

```text
$ cd ok
$ $B -c tracker.toml > out 2> err & P=$!
$ sleep 3; curl -s -o /dev/null -w "health=%{http_code}\n" http://127.0.0.1:17313/health_check
$ kill -TERM $P; wait $P; echo "exit=$?"          # only in R1; R0b did not record the exit code

# R0c: a listener holds the port of the HTTP tracker of `busy` for 8 seconds, then the tracker starts
$ cd ../busy
$ python3 -c 'import socket,time; s=socket.socket(); s.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1); s.bind(("127.0.0.1",17071)); s.listen(); time.sleep(8)' &
$ sleep 1                                          # what the runs used to let the listener bind
$ timeout 20 $B -c tracker.toml > out 2> err; echo "exit=$?"
```

The one-second pause is not a readiness check, and the 8-second listener of the recorded runs can end before a reader who types the commands one by one starts the tracker. To repeat R0c without either problem, one script binds the port first, runs the tracker while it holds the port, and prints the exit code; there is nothing to wait for and nothing to time. It was not the way the recorded runs were made:

```text
$ cd ../busy
$ B=<absolute path of target/debug/torrust-tracker> python3 - <<'PY'
import os, socket, subprocess
listener = socket.socket()
listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
listener.bind(("127.0.0.1", 17071))
listener.listen()
with open("out", "w") as out, open("err", "w") as err:
    result = subprocess.run([os.environ["B"], "-c", "tracker.toml"], stdout=out, stderr=err, timeout=20)
print("exit=%d" % result.returncode)
PY
```

The script fails with an error, and does not start the tracker, if the port cannot be bound; the tracker is stopped by the timeout if it does not exit within 20 seconds.

Nothing needs to be cleaned up: the listener of the recorded runs ends by itself after 8 seconds, the script above ends its listener when it exits, and the tracker of R0b and R1 is stopped by the `SIGTERM`.

## Verification Processes

### R0 - Reproduction of the deviation before the change (torrust-tracker daemon)

- Goal: show the current behavior that the issue changes, as `fix-bug` requires, before the code changes.
- Status: `DONE` (reproduction only; the red regression test, the fix and the final like-for-like recheck are recorded when the issue is implemented)

#### Steps Performed

```text
$ target/debug/torrust-tracker --config-toml-path /nonexistent.toml > out 2> err
exit=1
stdout (0 bytes):
(empty)
stderr (458 bytes):
Tracker startup failed: Tracker setup failed. Correct the reported configuration or dependency problem and restart: Tracker configuration could not be loaded. Correct the configuration source and restart: Could not prepare the tracker configuration source. Check `--config-toml-path`, `TORRUST_TRACKER_CONFIG_TOML_PATH`, or `TORRUST_TRACKER_CONFIG_TOML`: Unable to load explicit configuration file `/nonexistent.toml`: No such file or directory (os error 2)
```

```text
$ target/debug/torrust-tracker --unknown > out 2> err
exit=2
stdout (0 bytes):
(empty)
stderr (116 bytes):
error: unexpected argument '--unknown' found

Usage: torrust-tracker [OPTIONS]

For more information, try '--help'.
```

```text
$ target/debug/torrust-tracker --help > out 2> err
exit=0
stdout (247 bytes):
Command-line arguments accepted by the tracker executable

Usage: torrust-tracker [OPTIONS]

Options:
  -c, --config-toml-path <CONFIG_TOML_PATH>  Path to the TOML configuration file to load
  -h, --help                                 Print help
stderr (0 bytes):
(empty)
```

#### Observed Result

A configuration failure prints one plain-text line on stderr (`Tracker startup failed: ...`) and exits `1`; the contract says a configuration error is a usage error (exit `2`) and the line must be JSON. clap's argument error is plain text on stderr with exit `2`, and `--help` prints plain text on stdout: both are outside the JSON contract (Copilot's `Cli::parse()` finding). These first three cases were run on 2026-11-09. A normal run and a bind failure, which need a configuration with ports, were run later, in the second session (R0b and R0c below).

### R0b - Normal run (torrust-tracker daemon)

- Goal: show where the daemon writes its logs and in which format when it runs normally.
- Status: `DONE` (reproduction only)

#### Steps Performed

```text
$ target/debug/torrust-tracker -c tracker.toml > out 2> err &
$ curl -s -o /dev/null -w "health=%{http_code}\n" http://127.0.0.1:17313/health_check
health=200
$ kill -TERM <pid of the tracker>
stdout: 17778 bytes at the time of the check (before the stop)
stderr: 0 bytes
```

The stdout lines, with the ANSI colour codes removed and the long lines cut (the `Configuration:` record spans many lines, because it carries the indented JSON of the configuration):

```text
2026-11-27T06:29:20.573733Z  INFO torrust_tracker_configuration::v3_0_0::logging: Logging initialized
2026-11-27T06:29:20.573757Z  INFO torrust_tracker_lib::bootstrap::app: Configuration:
2026-11-27T06:29:20.578664Z  INFO initialize: METRICS: type="counter" name="swarm_coordination_registry_torrents_added_total" ...
2026-11-27T06:29:20.596891Z  INFO torrust_tracker: Tracker shutdown signal handlers installed.
2026-11-27T06:29:24.604220Z  INFO request{method=GET uri=/health_check version=HTTP/1.1}: HTTP TRACKER: request server_socket_addr=127.0.0.1:17070 service_binding=http://127.0.0.1:17070/ method=GET ur...
2026-11-27T06:29:38.873328Z  INFO torrust_tracker: Torrust tracker shutting down (SIGTERM) ...
2026-11-27T06:29:38.873395Z  INFO torrust_tracker_lib::bootstrap::jobs::manager: Waiting for job to finish under the shared shutdown deadline timeout_seconds=25
2026-11-27T06:29:38.875257Z  INFO torrust_tracker: Torrust tracker successfully shutdown.
```

#### Observed Result

Every log record goes to stdout (17778 bytes) and none to stderr (0 bytes), in the `full` text style with colour codes. The first record is `Logging initialized`: nothing before it is logged, so the records of the configuration loading are not written. The process stopped after the `SIGTERM` with the "successfully shutdown" record; its exit code was not recorded, because the process was started in the background and stopped from another shell command. The contract wants nothing on stdout, and JSON records on stderr.

### R0c - Runtime startup failure (torrust-tracker daemon)

- Goal: show how the daemon reports a failure that happens after the logging started, and its exit code.
- Status: `DONE` (reproduction only)

#### Steps Performed

```text
(a script listens on 127.0.0.1:17071, and tracker.toml has the HTTP tracker on that address)
$ target/debug/torrust-tracker -c tracker.toml > out 2> err
exit=1
stdout: 17118 bytes; its last line, with the colour codes removed and cut:
2026-11-27T06:29:28.653056Z ERROR torrust_tracker: Tracker startup failed error=Configured HTTP tracker startup failed. Correct its configuration or make its listener address available: Could not start the HTTP tracker l...
stderr: 290 bytes:
Tracker startup failed: Configured HTTP tracker startup failed. Correct its configuration or make its listener address available: Could not start the HTTP tracker listener. Check that its bind address is available: could not bind HTTP tracker listener: Address already in use (os error 98)
```

#### Observed Result

The failure is reported twice: as an `ERROR` record on stdout, after the startup records, and as a plain-text line on stderr. The exit code is `1`, which fits a runtime failure (decision D5 keeps `1` for it). The stderr line is plain text, not JSON, and the stdout record is not JSON either.

### R1 - Logging installed first: red and green tests, and the recheck of R0b and R0c (first pull request)

- Goal: show that the tests of the new `bootstrap::logging` module and of the instrumentation fail before the change and pass after it, and that the real binary writes the same lines as in R0b and R0c, plus the records of the configuration loading.
- Status: `DONE` for the first pull request (tasks T2 to T4). The other scenarios of this file belong to the later pull requests.

#### Red

The module was first written as a stub that builds a subscriber without formatters and ignores the configuration (`cargo test --lib bootstrap::logging`):

```text
test result: FAILED. 4 passed; 9 failed; 0 ignored; 0 measured; 180 filtered out
```

The four that passed are the ones that expect nothing to be written (no debug record before the configuration, nothing when the filter is off), the mapping of the thresholds and the call of `configure` without an installed logging; the nine failures are the ones that expect a record. After the implementation, one test still failed, because the ANSI colour codes split `answer=42` in the captured text; the test helper now removes them. With the field formatter of the `compact` style temporarily replaced by the one of the `full` style, the test of the fields of a span fails (`left: 2`, `right: 1`: the fields are written twice), which is the reason for the separate field formatter in the module.

The two tests that guard the instrumentation, with the instrumentation as it was (`cargo test --lib bootstrap::app::tests`):

```text
a span records the configuration: [("initialize_global_services", ["configuration"]), ("initialize_static", []), ("initialize_static", [])]
a span records the path: [("setup", ["explicit_config_toml_path"])]
test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 197 filtered out
```

This is what the committed tests print, taken on 2026-11-27 by putting `#[tracing::instrument(skip())]` back on the two functions. The first red run of these tests, before their assertions were reworded, printed `the span records the fields ["configuration"]` and `the span records the fields ["explicit_config_toml_path"]`.

The configuration appeared as a span field because the logging, now installed first, records the span of `initialize_global_services`: a real run showed the record `Logging initialized` prefixed with `setup{explicit_config_toml_path=Some("tracker.toml")}:initialize_global_services{configuration=Configuration { metadata: …`, the `Debug` form of the whole configuration, which holds the API access tokens.

#### Green

```text
$ cargo test --lib bootstrap
test result: ok. 101 passed; 0 failed
$ cargo test -p torrust-tracker-configuration -p torrust-tracker-udp-server -p torrust-tracker-axum-http-server -p torrust-tracker-axum-rest-api-server -p torrust-tracker-test-helpers -p torrust-tracker-http-core -p torrust-tracker-udp-core
(every test result: ok, 0 failed)
$ cargo test --test lifecycle-signals --test lifecycle-shutdown-policy --test lifecycle-fixture-shutdown-assertion --test cli-configuration --test metrics-statistics-disabled-logs --test metrics-port-zero
test result: ok. (35, 1, 35, 30, 1 and 27 tests) 0 failed
$ cargo clippy --workspace --all-targets   (no warning)
$ cargo machete   (nothing unused)
```

The six root test binaries start the real binary and read its output; they ran with the first code commit and again, with the same results, on the final tree of this pull request (2026-11-27 06:46 UTC).

#### Recheck of the real binary

Same configuration and commands as R0b and R0c, with the binary built from the final tree of this pull request (2026-11-27 06:45 UTC):

```text
normal run (stopped with SIGTERM, started with `& P=$!` so the exit code is known):
health=200
exit=0, stdout 27232 bytes, stderr 0 bytes
2026-11-27T06:45:04.694309Z  INFO torrust_tracker_configuration: Loading base configuration from explicit configuration file path="tracker.toml"
2026-11-27T06:45:04.694495Z  INFO torrust_tracker_lib::bootstrap::logging: Logging initialized
2026-11-27T06:45:04.694512Z  INFO torrust_tracker_lib::bootstrap::app: Configuration:
2026-11-27T06:45:07.701890Z  INFO torrust_tracker: Torrust tracker shutting down (SIGTERM) ...
2026-11-27T06:45:07.702096Z  INFO torrust_tracker: Torrust tracker successfully shutdown.

bind failure (127.0.0.1:17071 in use):
exit=1, stdout 17305 bytes, stderr 290 bytes
ERROR torrust_tracker: Tracker startup failed error=Configured HTTP tracker startup failed. …
stderr: Tracker startup failed: Configured HTTP tracker startup failed. …

trace_filter = "off":
exit=0, stdout 190 bytes, stderr 0 bytes
2026-11-27T06:45:08.765914Z  INFO torrust_tracker_configuration: Loading base configuration from explicit configuration file path="off.toml"
```

#### Observed Result

In the `full` style the lines are those of R0b and R0c, with two differences (the first record, described below, and the target of `Logging initialized`, which is now `torrust_tracker_lib::bootstrap::logging` instead of `torrust_tracker_configuration::v3_0_0::logging`): same stream (stdout), no span prefix on the records written during the setup (`Logging initialized`, `Configuration:`), the same exit code for the bind failure (`1` in R0c and in the recheck) and the same double report of the failure. The exit code of the normal run was not recorded in R0b, so this comparison does not cover it; the recheck records `0` after `SIGTERM`, and the lifecycle test `lifecycle-signals`, which asserts exit code `0` after `SIGTERM` and passes on the final tree, covers the same behavior. The difference is the first record, `Loading base configuration from explicit configuration file`, which was lost before. With `trace_filter = "off"` that one record is still written, because the level is `info` until the configuration is applied (decision D2); before this change the tracker wrote nothing in that case. Nothing of the configuration, secrets included, appears in a span.

The other styles were not rechecked in this first run, and the claim did not hold for them as it was first written ("the lines of every style are the same"); section R1b below records them.

### R1b - The four styles after the review of the first pull request

- Goal: record what each `trace_style` writes with the logging installed first, which the recheck of R1 covered for `full` only.
- Status: `DONE`

#### Steps Performed

The setup of R0b with one more line in `[logging]`, `trace_style = "<style>"`, for each of the four styles, with the binary built from the tree that has the review fixes (runs of 2026-11-27 11:14 UTC, as the timestamps of the lines show; started with `& P=$!`, stopped with `SIGTERM` after three seconds). The first two lines of each run, with the colour codes removed:

```text
full: exit=0, stdout 25599 bytes, stderr 0 bytes
2026-11-27T11:14:46.476739Z  INFO torrust_tracker_configuration: Loading base configuration from explicit configuration file path="full.toml"
2026-11-27T11:14:46.476976Z  INFO torrust_tracker_lib::bootstrap::logging: Logging initialized

json: exit=0, stdout 27147 bytes, stderr 0 bytes
2026-11-27T11:14:49.498550Z  INFO torrust_tracker_configuration: Loading base configuration from explicit configuration file path="json.toml"
{"timestamp":"2026-11-27T11:14:49.498748Z","level":"INFO","fields":{"message":"Logging initialized"},"target":"torrust_tracker_lib::bootstrap::logging"}

pretty: exit=0, stdout 29362 bytes, stderr 0 bytes
2026-11-27T11:14:52.520160Z  INFO torrust_tracker_configuration: Loading base configuration from explicit configuration file path="pretty.toml"
  2026-11-27T11:14:52.520365Z  INFO torrust_tracker_lib::bootstrap::logging:200: Logging initialized

compact: exit=0, stdout 25062 bytes, stderr 0 bytes
2026-11-27T11:14:55.544933Z  INFO torrust_tracker_configuration: Loading base configuration from explicit configuration file path="compact.toml"
2026-11-27T11:14:55.545160Z  INFO torrust_tracker_lib::bootstrap::logging: Logging initialized
```

#### Observed Result

The records written before the configuration is applied are in the `full` style, with colour codes, whatever `trace_style` says, because the style is not known yet. So a `json` stream, which was JSON only before this pull request, now opens with one text line, and the `pretty` and `compact` streams open with one line in the `full` layout. From `Logging initialized` on, each run is in its own style. This lasts until the second pull request of the issue, which writes these first records as JSON in every style (decision D1). No reader in the repository reads a JSON-only stream of the tracker today: the default style is `full`, and the end-to-end parser and the test harness read text.

A run of the same four configurations less than a minute earlier, with the binary before the correction, showed a defect of the review fixes: a `WARN` record "The trace style was already applied and cannot change while the process runs" on every start. The comparison that detects a second, different style treated the first application as one. It was corrected before any commit, a unit test now fails on the wrong comparison, and the runs above have no such record (`grep -c "already applied"` on each stdout prints 0).

### R0d: records of the third pull request (T6, T7)

- Goal: record what the real binary writes for `--help`, an unknown argument and a missing configuration file.
- Status: `DONE`

#### Steps Performed

Binary built with `cargo build --bin torrust-tracker` from the tree of the third pull request; each run as `target/debug/torrust-tracker <args> >o.txt 2>e.txt` (run of 2026-12-01 17:08 UTC; long lines cut):

```text
$ target/debug/torrust-tracker --help
exit=0 stdout_bytes=0
{"timestamp":"2026-12-01T17:08:36.578678Z","level":"INFO","kind":"help","target":"torrust_tracker","message":"Command-line arguments accepted by the tracker executable\n\nUsage: torrust-tracker [OPTIONS]\n\nOptions:\n  -c, --config-toml-path <CONFIG_TOML_PATH>  ..."}

$ target/debug/torrust-tracker --unknown
exit=2 stdout_bytes=0
{"timestamp":"2026-12-01T17:08:36.586247Z","level":"ERROR","kind":"usage_error","target":"torrust_tracker","message":"error: unexpected argument '--unknown' found\n\nUsage: torrust-tracker [OPTIONS]\n\nFor more information, try '--help'.","exit_code":2}

$ target/debug/torrust-tracker -c .tmp/missing.toml
exit=2 stdout_bytes=0
{"timestamp":"2026-12-01T17:08:36.593369Z","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"Tracker setup failed. ...","exit_code":2}
```

#### Observed Result

Each case writes one record on stderr, stdout is empty, and the exit codes are 0, 2 and 2. A bind failure (exit 1) was not run by hand. The panic hook and `panic_record` are checked by neither a test nor a run: the unit tests cover the message, the fields and the shape of a `panic` record, and `exit_code_after`, but nothing installs the hook or panics through it.

## Verification of the finished change (T9)

Binary built with `cargo build --bin torrust-tracker` from the tree of the fourth pull request (all code of #2766 is merged). Every run is `target/debug/torrust-tracker -c <file>.toml >x.out 2>x.err`, with port-zero listeners in a workspace under `.tmp/v/` (not tracked). Runs of 2026-12-01 19:51 to 19:52 UTC.

### Setup, commands and toolchain

Toolchain: `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0`, `Docker version 28.3.3`; Linux.

Configurations are written by this function (`name style filter http-bind`), run from `.tmp/v/` with the binary at `../../target/debug/torrust-tracker`; an empty `style` leaves `trace_style` out, so the default applies:

```bash
mk(){
cat > $1.toml <<EOF
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "$3"
$( [ -n "$2" ] && echo "trace_style = \"$2\"" )

[core]
listed = false
private = false
tracker_usage_statistics = false

[[http_trackers]]
bind_address = "$4"

[http_api]
bind_address = "127.0.0.1:0"

[health_check_api]
bind_address = "127.0.0.1:0"
EOF
}
```

The port in use (V2b, V2d) is held by a Python socket while the run happens, and the normal run and the text styles are stopped with `SIGINT` after three seconds:

```bash
python3 -c "import socket,time; s=socket.socket(); s.bind(('127.0.0.1',0)); s.listen(); print(s.getsockname()[1],flush=True); time.sleep(60)" > port.txt &
mk m2b "" info 127.0.0.1:$(cat port.txt)
../../target/debug/torrust-tracker -c m2b.toml > m2b.out 2> m2b.err
../../target/debug/torrust-tracker -c m1.toml > m1.out 2> m1.err & P=$!; sleep 3; kill -INT $P; wait $P
```

The container run (V3) used `docker build --target release -t torrust-tracker-m3 -f Containerfile .` and `docker run -d --name tracker-m3 -e USER_ID=$(id -u) torrust-tracker-m3`, then `docker logs`, `docker stop` and `docker rm`.

### V1: Normal run (M1)

- Status: `DONE`

Started, left running for three seconds, stopped with `SIGINT`:

```text
exit=0 stdout_bytes=0 stderr_lines=73
$ jq . m1.err > /dev/null          # parses every line: exit 0
$ jq -r .kind m1.err | sort | uniq -c
     73 log
```

Stdout is empty, every stderr line is a JSON `log` record, and a clean stop exits `0`.

### V2: Configuration error (M2)

- Status: `DONE`

```text
$ torrust-tracker -c missing.toml          exit=2 stdout_bytes=0 stderr_lines=1
{"kind":"startup_failure","exit_code":2}   (jq -c '{kind,exit_code}')
```

### V2b: Runtime startup failure (M2b)

- Status: `DONE`

An HTTP tracker bound to a port held open by another process (`python3` socket):

```text
exit=1 stdout_bytes=0 stderr_lines=43
     42 log
      1 startup_failure
{"exit_code":1,"error":" HTTP tracker listener: Address already in use (os error 98)"}   (error cut to its end)
```

Exactly one `startup_failure` record, exit `1`.

### V2c: Argument errors and help (M2c)

- Status: `DONE`

```text
$ torrust-tracker -c "" > m2c.out 2> m2c.err; echo "exit=$?"
exit=2
$ wc -c < m2c.out; jq -c '{kind,exit_code}' m2c.err
0
{"kind":"usage_error","exit_code":2}
```

`--help` and `--unknown` are recorded in R0d above (exit `0` with a `help` record, exit `2` with a `usage_error` record, stdout empty).

### V2d: Failure with the filter off (M2d)

- Status: `DONE`

The same two failures with `trace_filter = "off"`:

```text
bind failure (port in use): exit=1 stdout_bytes=0 stderr_lines=2   1 log + 1 startup_failure
unknown trace_style "fancy": exit=2 stdout_bytes=0 stderr_lines=2   1 log + 1 startup_failure
$ jq -r 'select(.kind=="log")|.message' m2d.err
Loading base configuration from explicit configuration file
```

The `startup_failure` record is written although the filter is off. The only `log` record is the one written before the configuration was loaded and applied; no `log` record follows it.

### V3: Container (M3)

- Status: `FAILED`: the tracker's records are JSON, but the whole stream is not (see the deviation below; #3125)

The release image, built with `docker build --target release -t torrust-tracker-m3 -f Containerfile .` from the tree of this pull request, run with the default configuration of the image and read with `docker logs` (stdout and stderr to separate files; run of 2026-12-01 19:5x UTC):

```text
$ docker run -d --name tracker-m3 -e USER_ID=$(id -u) torrust-tracker-m3
$ docker logs tracker-m3 > d.out 2> d.err
stdout_bytes=0 stderr_lines=120
54 lines parse as JSON records (the tracker); 66 lines start with "+ " (shell trace)
$ docker stop tracker-m3        exit=0
```

`docker logs` returns the logs on its standard error stream and nothing on stdout, and the three services print their `Started on:` records. The deviation: `share/container/entry_script_sh` starts with `set -x`, so 66 shell-trace lines (`+ adduser ...`) share the stream with the tracker's records. The readers of the container logs skip non-JSON lines, so the e2e parser still finds the services (it panics only when none of the lines is a JSON record), but "every line is JSON" does not hold in a container. The entry script is outside this issue's files; it is filed as #3125.

### V4: Text styles (M4)

- Status: `DONE`

With `trace_style` set to each text style (three seconds, `SIGINT`):

```text
full    exit=0 stdout=0 ansi_codes=0 stderr_lines=139
pretty  exit=0 stdout=0 ansi_codes=0 stderr_lines=271
compact exit=0 stdout=0 ansi_codes=0 stderr_lines=139
first lines (full):
{"timestamp":"…","level":"INFO","kind":"log","target":"torrust_tracker_configuration","message":"Loading base configuration from explicit configuration file", …}
2026-12-01T19:51:53.945167Z  INFO torrust_tracker_lib::bootstrap::logging: Logging initialized
2026-12-01T19:51:53.945191Z  INFO torrust_tracker_lib::bootstrap::app: Configuration:
```

The first record is JSON in each style, the rest is text without colour codes, and stdout is empty. With `full`, a bind failure exits `1` and ends with the JSON `startup_failure` record among the text lines, and a configuration error exits `2` with one `startup_failure` record (`jq -c '{kind,exit_code}'` prints `{"kind":"startup_failure","exit_code":2}`).

### V5: Panic (M5)

- Status: `BLOCKED`: the shipped binary has no way to panic, so the hook was run with a disposable program

No test-only trigger exists in the shipped binary, and none was added. A throwaway example (`examples/panic_check.rs`, removed after the run, never committed) installed the logging and the hook, then called `unwrap()` on a `None`:

```text
$ target/debug/examples/panic_check > p.out 2> p.err
exit=101 stdout=0 stderr_lines=1
{"timestamp":"2026-12-01T19:52:17.786122Z","level":"ERROR","kind":"panic","target":"torrust_tracker","message":"called `Option::unwrap()` on a `None` value","location":"examples/panic_check.rs:7","thread":"main"}
$ RUST_BACKTRACE=1 target/debug/examples/panic_check 2>&1 >/dev/null | jq -c '{kind,has_backtrace:(.backtrace!=null)}'
{"kind":"panic","has_backtrace":true}
```

One `panic` record and no plain text, with a `backtrace` field when `RUST_BACKTRACE` is set. The exit code is `101` here because this program panics directly out of `main`; the tracker runs the application in its own task, so a panic there exits `1` (unit tests of `exit_code_after` cover that mapping). This run checks the hook; it does not run a panic through the tracker binary.

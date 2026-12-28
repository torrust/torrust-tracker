# Logging

The tracker writes its logs on **standard error**, one JSON object per line. Standard output stays
empty. This page describes the format, how to read it and how to change it. The decision behind it
is the ADR
[Write the daemon logs as JSON on stderr by default](adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md)
and the
[global CLI output contract](adrs/20260519000000_define_global_cli_output_contract.md).

## Where the logs go

| Stream | Content |
| ------ | ------- |
| standard output | Nothing, in every run and every style |
| standard error | Every record: logs, the startup failure, usage errors, `--help` and panics |

How to get them:

```bash
# Direct run: the records appear in the terminal.
torrust-tracker

# Redirect to a file.
torrust-tracker 2> tracker.log

# Both streams in one file (a deployment that used to redirect stdout only needs this).
torrust-tracker > tracker.log 2>&1

# Container: docker and podman capture both streams.
docker logs <container>
```

Run the built binary to keep the stream clean: `cargo run` writes its own status lines (`Compiling`,
`Finished`, `Running`) on standard error before the first record. In a container, the entry script
writes a shell trace (lines that start with a plus sign) on the same stream before the tracker starts
(issue #3125). To read such a stream, let `jq` skip the lines that are not JSON:
`jq -cR 'fromjson?' <file>`.

journald, the logging drivers of a container runtime and `docker logs` capture both streams, so most deployments see no difference.

## Record shape

Every line is a flat JSON object. The keys come in this order:

| Key | Meaning |
| --- | ------- |
| `timestamp` | UTC time, RFC 3339, microseconds |
| `level` | `ERROR`, `WARN`, `INFO`, `DEBUG` or `TRACE` |
| `kind` | What the record is (see below) |
| `target` | The component that wrote it |
| `message` | The text |
| other keys | The fields of the event, for example `path` or `exit_code` |

A field whose name is already taken by one of the keys above gets the prefix `field_`.

### Kinds

| `kind` | When | Extra keys |
| ------ | ---- | ---------- |
| `log` | Every ordinary log event | the event's fields |
| `startup_failure` | The tracker could not start | `error`, `exit_code` |
| `usage_error` | A wrong command-line argument | `exit_code` |
| `help` | `--help` | none |
| `panic` | A panic | `location`, `thread`, and `backtrace` when `RUST_BACKTRACE` is set |

The last four kinds are always JSON, whatever `trace_style` says, and they are written even when
`trace_filter` is `off`.

### Example

```text
{"timestamp":"2026-12-01T17:08:36.586247Z","level":"ERROR","kind":"usage_error","target":"torrust_tracker","message":"error: unexpected argument '--unknown' found\n\nUsage: torrust-tracker [OPTIONS]\n\nFor more information, try '--help'.","exit_code":2}
```

## Reading the logs

The records are line-oriented, so `jq` reads them directly:

```bash
# Every record must parse (use `jq -cR 'fromjson?'` when the file has other lines).
jq . tracker.log > /dev/null

# Only the warnings and errors.
jq -c 'select(.level == "WARN" or .level == "ERROR")' tracker.log

# Why did the tracker not start?
jq -c 'select(.kind == "startup_failure")' tracker.log

# The address of every started service, with the service name.
jq -r 'select(.message | startswith("Started on")) | "\(.target): \(.message)"' tracker.log
```

## Exit codes

| Code | Meaning |
| ---- | ------- |
| `0` | A clean stop, or `--help` |
| `1` | A runtime failure (an address already in use, a database that is not available) or a panic |
| `2` | A usage or configuration error: the operator must correct it |

The `startup_failure` and `usage_error` records repeat the code in `exit_code`.

## Configuration

The `[logging]` section of the configuration has two keys:

```toml
[logging]
trace_filter = "info"   # off, error, warn, info, debug or trace
trace_style = "json"    # json (the default), full, pretty or compact
```

`trace_filter` decides which `log` records are written. `trace_style` decides how they look.

### Text styles

`full`, `pretty` and `compact` write the log records as text, without colour codes and on standard
error. A run with a text style mixes text and JSON on the same stream:

- the records written before the configuration is loaded are JSON, because the style is not known
  yet;
- the `startup_failure`, `usage_error`, `help` and `panic` records are JSON.

A program that reads a text style must therefore accept both. `pretty` writes one event over several
lines, so it cannot be read line by line. The text styles are for a person reading a terminal; the
default is for everything else.

```text
{"timestamp":"…","level":"INFO","kind":"log","target":"torrust_tracker_configuration","message":"Loading base configuration from explicit configuration file","path":"\"tracker.toml\""}
2026-11-26T10:00:00.123456Z  INFO HTTP TRACKER: Started on: http://0.0.0.0:7070
```

## The lifecycle logging convention

The lines the tracker logs while it starts and stops follow one convention. The decisions and their
reasons are in the ADR
[Define the lifecycle logging convention](adrs/20261214173840_define_the_lifecycle_logging_convention.md);
this section is the reference. A contributor who adds or changes a lifecycle line follows the skill
`structured-runtime-logging`, updates the catalogue below and adds an entry to
[Changes in 4.0.0](#changes-in-400) in the same pull request. Tests that match log text follow the ADR
[Use explicit identifiers for test log assertions](adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md).

The convention describes the **target state**. A line or a name that the code does not log yet is
marked with the sub-issue of [EPIC #2387](https://github.com/torrust/torrust-tracker/issues/2387)
that implements it, written `SI-n`. Until that sub-issue merges, the code logs what the marked
column "Today" says. The sub-issue that closes the EPIC (SI-23) removes the marks.

Four rules apply to everything below:

1. A value a tool may read is an event field, never only words in the message. A tool may match the
   message of a catalogued line to select the line, never to read a value.
2. Do not merge two lines when something can fail between the two moments they report: a crash
   leaves the last reached state in the log.
3. The better design is done before 4.0.0 even when it costs more.
4. A decision keeps its alternatives where contributors find them (the ADR).

### The four addresses

A listener has four related values. They have one name each.

| Value | Where it comes from | Example | Field | Can the port be `0`? |
| ----- | ------------------- | ------- | ----- | -------------------- |
| Configured bind address | `bind_address` in the configuration file | `0.0.0.0:0` | `bind_address` | yes |
| Bound socket address | the operating system, after the bind | `0.0.0.0:41237` | none: it is inside `service_binding` | no |
| Service binding | protocol and bound socket address, as a URL | `udp://0.0.0.0:41237` | `service_binding` | no |
| Public URL | `public_url`, optional, in the configuration file | `https://tracker.example.com` | `public_url` | does not apply |

`service_binding` is the only name for a bound listener, and it is logged with `service_role` and
`instance_index`. `bind_address` appears only on lines logged before the bind. The health check API
returns `service_binding`, `binding` and `public_url` for every service; that JSON is a public API
and keeps its form.

### Targets

The `target` of a record names the component that wrote it. Lifecycle lines use a named target in
uppercase with underscores, so an operator can list and filter on a short vocabulary instead of Rust
module names.

| Target | Used for | Today |
| ------ | -------- | ----- |
| `APPLICATION` | process lines: logging initialized, configuration loaded, signal handlers installed, shutting down, stopped | the module path of the source, or `torrust_tracker` (SI-5, SI-6) |
| `JOB_MANAGER` | the job manager: jobs asked to stop, completed, failed or aborted | `torrust_tracker_lib::bootstrap::jobs::manager` (SI-5) |
| `UDP_TRACKER` | UDP tracker services, their event listeners and the IP-ban cleanup job | `UDP TRACKER` (SI-6) |
| `HTTP_TRACKER` | HTTP tracker services and their event listener | `HTTP TRACKER` (SI-6) |
| `REST_API` | the REST API | `API` (SI-6) |
| `HEALTH_CHECK_API` | the health check API | `HEALTH CHECK API` (SI-6) |
| `UDP_CLIENT` | the UDP probes of the health check | `UDP CLIENT` (SI-6) |
| `TRACKER_CORE` | the tracker core statistics listeners | `TRACKER_CORE` |
| `SWARM_COORDINATION_REGISTRY` | the swarm coordination registry listener | `SWARM_COORDINATION_REGISTRY` |
| `METRICS` | metrics registration (from the crate `torrust-metrics`) | `METRICS` |
| one name for each periodic job (torrent cleanup, peers activity update) | the start, the stop and the work of the job | the module path of the source (SI-5) |

Shared HTTP shutdown code (`torrust_tracker_axum_server::signals`) logs under the target of the
service it stops. The records of kind `startup_failure`, `usage_error`, `help` and `panic` have the
target `torrust_tracker` today; SI-6 decides whether they follow the rename to `APPLICATION` or are
excluded explicitly. The string `torrust_tracker` is written by two constants, `PROCESS_LOG_TARGET`
(`src/app.rs`) and `STANDALONE_TARGET` (`src/bootstrap/logging/record.rs`), and the rename must
cover both.

### Fields

The canonical field names of lifecycle lines:

| Field | Meaning |
| ----- | ------- |
| `service_role` | the kind of service: `udp_tracker`, `http_tracker`, `tracker_rest_api`, `health_check_api` |
| `instance_index` | the position of the service in the configuration, starting at `0` |
| `service_binding` | the URL of a bound listener, for example `udp://0.0.0.0:6969`, without a trailing slash and not quoted |
| `bind_address` | the configured bind address, only on lines logged before the bind |
| `public_url` | the public URL, when configured |
| `job` | the name of a job, `<role>_<index>` for a service job (for example `udp_tracker_0`) |
| `elapsed_in_ms` | a measured duration, an integer number of milliseconds |
| `<key>_in_secs`, `<key>_in_ms` | a configured duration, under the name of its configuration key |
| `exit_code`, `signal` | the exit code and the signal that ended the process (not reserved keys) |

Today a few of these differ: `service_binding` carries a trailing slash on HTTP services (SI-7), the
listener address is also logged as `local_addr`, `address` and `bind_addr` (SI-8), `service_role`
and `service_binding` are quoted on some lines (SI-8), job names hold the configured address
(SI-13), and `timeout_seconds`, `drain_timeout` and `latency_ms` are not in the `_in_<unit>` form
(SI-9, SI-19).

### Values

- An address or a URL is an event field with its `Display` form, never `Debug` (no `Some(…)`, no
  `{ … }` wrappers).
- `service_binding` has no trailing slash, in every log line, request logs included.
- A duration is a number and its unit is in the name: `_in_secs`, `_in_ms`. A measured duration is
  `elapsed_in_ms`. Never `Debug` of a `Duration` (`15s`) and never only in the message.
- A setting is logged once, as a field of the `Starting` line of its service.
- A secret is masked (`***`).

A field whose name clashes with a key of the record is renamed `field_<name>` (see
[Record shape](#record-shape)); the formatter repeats the prefix until the key is free. The keys
`timestamp`, `level`, `kind` and `target` are reserved, and the event's own `message` field is the
record's `message`.

### Spans

A lifecycle span carries only the service identity, `service_role` and `instance_index`; every other
argument is skipped (SI-12). **Known limitation:** the JSON record has no span fields, so an identity
that only a span carries is not in the default output. The lifecycle lines therefore log
`service_role` and `instance_index` as event fields. How the identity reaches lines logged by shared
code inside a span is an open point of SI-12.

### Levels

| Level | Meaning for a lifecycle line |
| ----- | ---------------------------- |
| `ERROR` | something failed and the outcome is wrong: the process exits with a non-zero code, or a configured service is not running |
| `WARN` | the tracker continues correctly, but the operator should know |
| `INFO` | a state change, at most once for each component and transition |
| `DEBUG` | how a transition happened |
| `TRACE` | one line per event |

A clean start and a clean stop log no `WARN` and no `ERROR`, except the warnings of the next list.
The level of a line caused by a request is in [Levels of request lines](#levels-of-request-lines).

Warnings a clean run may log, because the configuration asks for them:

| Warning | Target | Why it is allowed |
| ------- | ------ | ----------------- |
| `No services enabled in configuration` | `APPLICATION` (today the module path of `src/app.rs`) | the configuration enables no service, so the tracker idles |
| `UDP connection ID validation is DISABLED for this listener. …` | `UDP_TRACKER` (today `UDP TRACKER`) | the operator set `connection_id_validation` to `Disabled` |
| `TLS 1.2 connections are accepted on this listener because its min_tls_version is "1.2". …` | `HTTP_TRACKER` or `REST_API` (today `HTTP TRACKER` or `API`), with `service_role`, `instance_index` and `min_tls_version` | the operator set `min_tls_version = "1.2"` in the `tls_config` of that listener; one line for each such listener |
| `Could not start UDP trackers while in private mode. UDP is not safe for private trackers!` | module path | a temporary entry: SI-3 rejects this configuration at startup and removes the line |

The `WARN` that a tracker with usage statistics disabled used to log for every ignored event
(`Ignoring … event from an unknown or metrics-disabled listener …`) no longer exists (issue #3031): a
disabled listener is silent, and an unknown one is an `ERROR`.

### Where the convention stops

- **The empty-stdout rule applies to the tracker binary.** The `profiling` binary is outside the
  output contract: the contract ADR says it "is a developer-only diagnostic harness and is excluded
  from the normative scope of this contract", and the scope ADR says the contract "does not apply to
  developer-only diagnostics: `profiling`, benchmarks, examples and tests". Moving its shutdown line
  to tracing is a related consistency task (PR 3225), not an exception to a rule.
- Open follow-ups that touch the log output and are not part of this convention: the container entry
  script writes a `set -x` trace on stderr (#3125), the record shape of `tracker_client` (#3122) and a
  crate shared by every program that writes the output contract (#3124).
- The end-to-end run fails when the tracker container logs a `panic` record
  (`logs_hold_a_panic` in `src/console/ci/e2e/tracker_container.rs`).

## Catalogue of lifecycle lines

The lines of a start and of a stop, as they are in the target state. All have `kind` `log`. "SI-n"
marks a line or a change that the code does not have yet; the full map from the lines of today to
these lines, with the source of each, is the inventory
[lifecycle-log-inventory.md](issues/open/2387-review-tracker-lifecycle-logs/lifecycle-log-inventory.md)
(it moves to `docs/issues/closed/` when the EPIC closes).

### Start

| Target | Level | Message | Fields | When | Status |
| ------ | ----- | ------- | ------ | ---- | ------ |
| `APPLICATION` | INFO | `Starting Torrust Tracker` | `version`, `git_commit`, `build_profile`, `pid`, `run_id` | the first line | SI-16 |
| `APPLICATION` | INFO | `Logging initialized` | none | the logging is installed | logged today with the module path as target (SI-5) |
| `APPLICATION` | INFO | `Loading base configuration from explicit configuration file` and the two `Loading extra configuration …` lines | `path` | the configuration is read | today, with the module path as target (SI-5) |
| `APPLICATION` | INFO | `Loaded configuration` | `configuration` (compact JSON, secrets masked) | the configuration is valid | SI-15 (today `Configuration:` and about 110 lines of JSON) |
| `APPLICATION` | INFO | `Enabled services` | `udp_trackers`, `http_trackers`, `rest_api`, `health_check_api`, `database_driver`, `private`, `listed` | after the configuration line | SI-15 |
| `METRICS` | INFO | `Registered metrics` | `counters`, `gauges` | the metrics are registered | SI-21 (today 28 lines from `torrust-metrics`) |
| `SWARM_COORDINATION_REGISTRY`, `TRACKER_CORE`, `UDP_TRACKER`, `HTTP_TRACKER` | INFO | `Starting … event listener` | `enabled_instances`, `disabled_instances` on the statistics listeners | each listener starts | logged today |
| `UDP_TRACKER`, `HTTP_TRACKER`, `REST_API`, `HEALTH_CHECK_API` | INFO | `Starting <service>` | `service_role`, `instance_index`, `bind_address`, the service's settings | before the bind | SI-10 |
| the same four | INFO | `Bound <service> socket` | `service_role`, `instance_index`, `service_binding` | the bind succeeded | SI-10 |
| the same four | INFO | `Started <service>` | `service_role`, `instance_index`, `service_binding`, `public_url` when configured | the service is registered in the `Registar` and visible to the health check | today logged before the registration, with `Starting on:` and `Started on:` text lines (SI-10, SI-11) |
| `UDP_TRACKER`, `HTTP_TRACKER`, `REST_API`, `HEALTH_CHECK_API` | WARN | the allowed warnings above | | when the configuration asks for them | logged today |
| the periodic jobs | INFO | `Starting <job>` | the interval in `_in_secs` | each job starts | SI-5, SI-10 |
| `APPLICATION` | INFO | `Tracker shutdown signal handlers installed.` | none | the handlers are installed | logged today (target SI-6) |
| `APPLICATION` | INFO | `Tracker started` | `services`, `jobs`, `elapsed_in_ms` | every job has started | SI-17 |

### Stop

| Target | Level | Message | Fields | When | Status |
| ------ | ----- | ------- | ------ | ---- | ------ |
| `APPLICATION` | INFO | `Torrust tracker shutting down` | `signal` | a shutdown signal arrived | today the signal is inside the message and the target is `torrust_tracker` (SI-6) |
| `JOB_MANAGER` | INFO | `Waiting for job to finish under the shared shutdown deadline` | `shutdown_deadline_in_secs` | the stop begins | today `timeout_seconds` (SI-9) |
| `JOB_MANAGER` | INFO | `Requested the job to stop: it waits for no other job` | `job` | a job is asked to stop | logged today (SI-13 for the job name) |
| `JOB_MANAGER` | DEBUG | `Job will be asked to stop after the jobs it waits for have completed`, `Requested the job to stop: every job it waited for has completed` | `job`, `waiting_for`, `last_completed_job` | how the stop is ordered | today INFO (SI-14) |
| `UDP_TRACKER`, `HTTP_TRACKER`, `REST_API`, `HEALTH_CHECK_API` | INFO | the draining and closing lines of each service | `service_binding`, counts, `elapsed_in_ms` | each service stops | logged today; the `!! … !!` sentences and the `Debug` durations change with SI-9 and SI-14 |
| listeners | INFO | `Received cancellation request, draining …` and `Event listener drained its queue after cancellation` | `listener`, `outcome`, `processed`, `lost_to_lag` | each listener stops | logged today |
| `JOB_MANAGER` | INFO | `Job completed after cooperative cancellation` | `job`, `elapsed_in_ms` | a job ended | logged today without the duration (SI-18) |
| `JOB_MANAGER` | ERROR | `Job reported a failure`, `Job panicked`, `Job was aborted after the shutdown deadline` | `job`, `error` or `message`, `elapsed_in_ms` | a job ended wrongly: the process exits `1` | today WARN (SI-14, SI-18) |
| `APPLICATION` | INFO | `Tracker stopped` | `outcome`, `signal`, `jobs_completed`, `jobs_failed`, `jobs_aborted`, `elapsed_in_ms`, `exit_code` | the last line of a clean stop | SI-18 (today `Torrust tracker successfully shutdown.`) |
| `APPLICATION` | ERROR | `Tracker stopped` with `outcome=incomplete` and the names of the jobs that failed or were aborted | as above | the last line of an incomplete stop | SI-18 (today `Torrust tracker shutdown was incomplete: …` with `incomplete_components`) |

A startup that fails reports the failure itself with a `startup_failure` record and exits with `1` or
`2` (see [Exit codes](#exit-codes)). The lifecycle lines logged before the failure stay in the log: a
UDP bind failure follows the `Starting` line of that service.

## Levels of request lines

The level of a line that a request causes says who has to act. The rules, their reasons and the level
of each line are in the ADR
[Choose the Log Level of a Request by Who Has to Act](adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md).

| Level | Meaning for a request |
| ----- | --------------------- |
| `ERROR` | the tracker failed: look at it. One line per failure, with the request id the client was told. A health check poll can have several: one for each probe job that panicked or was cancelled |
| `WARN` | the tracker continues correctly, but the operator should know, for example a health check that cannot reach its service. Never one refused request |
| `INFO` | the access lines of an authenticated REST API request: the record of an administrative action |
| `DEBUG` | the detail of one request: why it was refused, and the access lines of the other services |
| `TRACE` | the detail inside one request, and packets discarded without a reply |

**This is the target state.** The code does not follow it yet: today a refused UDP request, a
whitelist refusal and a REST API call with no token write `WARN` or `ERROR` lines, and every HTTP
request writes two `INFO` lines. The draft EPIC `request-log-levels` (under `docs/issues/`) changes
them for 4.0.0. Each of its pull requests adds the lines it moves to
[Changes in 4.0.0](#changes-in-400), and the last one removes this paragraph.

### See why a request was refused

When the reply is an error, it tells the client the reason. Some refusals are silent: a scrape of a
torrent that is not whitelisted succeeds with zeroed data, and so does an HTTP scrape without a valid
key on a private tracker; a UDP packet that is discarded or comes from a banned address gets no reply.
To see the reason on the server, set the threshold to `debug` and restart the tracker:

```toml
[logging]
trace_filter = "debug"
```

Then select the records by a value you know, such as the request id, the info hash or the client
address. The command needs the default `trace_style`, `json`. With `full` or `compact`, use the `grep`
alone. `pretty` writes one event over several lines, so add lines of context (`grep -C 3`) or change the
style:

```bash
grep -F '<value>' tracker.log | jq -c .
```

The command does not filter by level: today many refusals are at `WARN` or `ERROR`, and in the target
state a refused request of an authenticated REST API caller stays at `INFO`.

Two cases need more. A UDP packet that is discarded because its source port is `0` shows only at
`trace`. The HTTP scrape without a valid key has no line at any level today; the draft EPIC adds one
at `DEBUG`.

`trace_filter` is one level for the whole process, so `debug` turns on every other `DEBUG` line too.
On a busy tracker that is a large volume: go back to `info` when you have finished.

For the number of refused requests, only UDP has a counter today:
`udp_tracker_server_errors_total`, which also counts the failures of the tracker. The counters for
refusals by reason, on UDP, HTTP and the REST API, are planned for after 4.0.0.

## Changes in 4.0.0

Operators upgrading from 3.x should check these points:

1. **The logs go to stderr, not stdout.** A deployment that redirects only stdout
   (`torrust-tracker > tracker.log`) gets an empty file. Redirect standard error, or both
   (`2>&1`).
2. **The default `trace_style` is `json`**, not `full`. The records are JSON lines.
   `trace_style = "full"` with `2>&1` gives back the old text lines, without colour codes. It is not
   a text-only stream: see [Text styles](#text-styles).
3. **No colour codes** in any style.
4. **A configuration error exits with `2`.** The 3.0.0 release panicked on one (exit `101`); the development line before 4.0.0 exited `1`. A runtime failure exits with `1`.
5. **Usage errors, `--help` and a startup failure are JSON records on stderr.** The 3.0.0 release parsed no arguments at all; the development line before 4.0.0 printed these as plain text.
6. **A panic is one `panic` record**, and a panic that ends the application exits with `1`.
7. **The tracker installs its logging before it loads the configuration**, so the records of the
   configuration loading are visible. A third-party project that called the removed
   `logging::setup` of the configuration crate must install its own subscriber; see the
   section "The configuration crate no longer installs a subscriber" of
   `packages/configuration/docs/migrate-v2-to-v3.md`.
8. **A tracker with usage statistics disabled no longer logs a `WARN` for every event** (issue
   #3031). The statistics listeners of the UDP and HTTP trackers ignore the events of a listener
   whose `tracker_usage_statistics` is `false` without a log line (`TRACE` at most). An event from a
   listener the policy does not know is an `ERROR` with `service_role` and `instance_index`. The
   start lines of the listeners carry `enabled_instances` and `disabled_instances`, and the
   `Starting` lines of the services carry `tracker_usage_statistics`. A filter or an alert on the
   old warning matches nothing.
9. **The `DEBUG` lines of the UDP core announce and scrape services have the target `UDP TRACKER`**
   (issue #3060). They had the module path of their source; a filter on `UDP TRACKER` now shows
   them at `debug`.
10. **A TLS listener that accepts TLS 1.2 logs a `WARN` at startup** (issue #3357). The HTTP
    tracker and the REST API require TLS 1.3 by default. A listener whose `tls_config` sets
    `min_tls_version = "1.2"` logs `TLS 1.2 connections are accepted on this listener because its
    min_tls_version is "1.2". They cannot use post-quantum key exchange. Remove min_tls_version
    from its tls_config to require TLS 1.3.` once, with the fields `service_role`, `instance_index`
    and `min_tls_version`. A listener with the default logs no such line. A clean-start check that
    fails on any `WARN` must allow this one, or the listener must require TLS 1.3.

### Changes announced for later in 4.0.0

The [convention](#the-lifecycle-logging-convention) describes names and lines that the code does
not log yet. Each sub-issue of EPIC #2387 adds its entries here, in the pull request that changes the
line, with the exact old and new text. The planned changes are:

- targets: named targets on every lifecycle line (SI-5), then `UDP TRACKER`, `HTTP TRACKER`,
  `HEALTH CHECK API`, `UDP CLIENT`, `API` and `torrust_tracker` renamed to `UDP_TRACKER`,
  `HTTP_TRACKER`, `HEALTH_CHECK_API`, `UDP_CLIENT`, `REST_API` and `APPLICATION` (SI-6);
- fields: `service_binding` without a trailing slash (SI-7), one listener identity field and no
  `local_addr`, `address` or `bind_addr` (SI-8), durations as numbers with the unit in the name
  (SI-9, SI-19), job names by role and index (SI-13);
- lines: three state lines per service and no `Starting on:` or `Started on:` text (SI-10, SI-11),
  identity-only spans (SI-12), one-line configuration and an `Enabled services` line (SI-15), a
  build and run identity line (SI-16), `Tracker started` (SI-17), job stop durations and
  `Tracker stopped` (SI-18), one metrics summary line (SI-21), `run_id` on every record (SI-22);
- levels: failed, panicked and aborted jobs are `ERROR`, and the lines that say how the stop is
  ordered are `DEBUG` (SI-14);
- configuration: UDP trackers in private mode are rejected at startup (SI-3), and three duration
  keys get a unit in their name (SI-4).

There is no deprecation period: the old and the new names are never logged together (ADR
[Define the lifecycle logging convention](adrs/20261214173840_define_the_lifecycle_logging_convention.md)).

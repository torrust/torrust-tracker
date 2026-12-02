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

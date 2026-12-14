---
semantic-links:
  skill-links:
    - create-adr
    - structured-runtime-logging
  related-artifacts:
    - .claude/skills/create-adr/SKILL.md
    - .claude/skills/structured-runtime-logging/SKILL.md
    - docs/logging.md
    - docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md
    - docs/adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md
---

<!-- skill-link: create-adr -->

# Define the Lifecycle Logging Convention

## Scope

Repository-level decision: the lines the tracker logs while it starts and stops are written by the
application layer and by several packages (the job manager, the UDP and HTTP trackers, the REST
API, the health check API, the event listeners, the periodic jobs and the shared HTTP server code).
The rules below bind all of them, so the ADR lives in the root collection, `docs/adrs/`. It builds on
[Write the Daemon Logs as JSON on Stderr by Default](20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md),
which decided the format and the stream; this ADR decides the content of the lifecycle lines.

## Description

A review of the logs of a start and a stop (EPIC #2387; the captures are in its folder) found that
the lines were written one at a time, by different authors, and do not form one vocabulary:

- targets are a mix of named targets (`UDP TRACKER`, `API`, `TRACKER_CORE`) and Rust module paths,
  with spaces in some names and underscores in others;
- the address of a listener appears under five field names and in three forms, and the same fact is
  printed twice in two lines, one of them before the bind it describes;
- spans repeat internal types (`cancellation_token=CancellationToken { … }`) in front of every line
  of a job;
- the same kind of value is `timeout_seconds=25`, `drain_timeout=15s` and `in 15s` inside a
  message;
- the level of a line was whatever the author chose: a failed job is a `WARN` while the process
  exits `1`;
- the tools of the repository (the end-to-end runner, the native test fixture, the lifecycle tests)
  read values out of message text.

The maintainer decided the convention on 2026-11-21, 2026-11-23 and 2026-11-24, one question at a
time, with the alternatives, pros and cons recorded in the specification of the EPIC. This ADR keeps
the rules and the reasons in a place that outlives that specification. The reference for readers
and contributors is [`docs/logging.md`](../logging.md); the workflow is the skill
`structured-runtime-logging`.

Four rules apply to every decision below:

1. **Prefer structured fields.** A value a tool may read is an event field, never only words in the
   message. A tool may match the message of a catalogued line to select that line or to detect that
   a state was reached; it never reads a value from the message.
2. **The log maps what happens inside the application.** Do not merge two lines when something can
   fail between the two moments they report. A crash must leave the last reached state in the log.
3. **Effort is not a reason to choose the smaller design.** When the better design costs more work,
   it is done before 4.0.0 and split into small steps.
4. **Record the alternatives.** Every decision keeps its alternatives and reason, and the rules that
   result live where contributors look: this ADR, `docs/logging.md`, the skill, and the rustdoc at
   the code.

## Agreement

### 1. Targets

Every lifecycle line has a **named target**, in **uppercase with underscores** (`UDP_TRACKER`,
`HTTP_TRACKER`, `HEALTH_CHECK_API`, `REST_API`, `TRACKER_CORE`, `SWARM_COORDINATION_REGISTRY`,
`JOB_MANAGER`, `APPLICATION`, and one name for each periodic job). A name without spaces needs no
quotes in a filter or a JSON query. `APPLICATION` is the target of process-level lines (logging
initialized, configuration loaded, signal handlers installed, shutting down, stopped, startup
failed); `TRACKER` was rejected because everything in the tracker is "tracker". Shared code (the
HTTP shutdown code of `torrust_tracker_axum_server::signals`) logs under the target of the service
it stops, not under its own module path.

The rename of the existing targets (`UDP TRACKER` to `UDP_TRACKER`, `HTTP TRACKER`, `HEALTH CHECK
API`, `UDP CLIENT`, and `API` to `REST_API`; `torrust_tracker` to `APPLICATION`) breaks every reader
that matches the old name, so it is done separately from adding the missing targets, and each pull
request updates its readers.

*Alternatives rejected:* keeping the mix (an operator must know Rust module names, and moving a
function changes a filter key) and adding named targets only where missing without renaming (keeps
`UDP TRACKER` next to `TRACKER_CORE`, and the ambiguous `API`).

### 2. The identity of a listener

The address of a listener has four values and four names:

| Value | Field | Can the port be `0`? |
| --- | --- | --- |
| Configured bind address | `bind_address` | yes |
| Bound socket address | no field of its own | no |
| Service binding (protocol and bound socket address, as a URL) | `service_binding` | no |
| Public URL | `public_url`, when configured | does not apply |

- `service_binding` is the only name for a bound listener. Its value is the URL, not quoted, in one
  form, and it is an event field on every line about a bound listener. It is always logged together
  with `service_role` and `instance_index`.
- `bind_address` appears only on lines logged before the bind, with the configured value.
- `local_addr`, `address` and `bind_addr` are removed.
- `public_url` is on the `Started` line when it is configured.
- **No trailing slash in any log line.** `http://0.0.0.0:7070/` and `udp://0.0.0.0:6969` are two
  forms of one field; the log prints the form without the slash, request logs included. The health
  check JSON API keeps its slash, because it is a public API. The slash is removed at the log sites
  by a display helper, kept until the type `ServiceBinding` of `torrust-net-primitives` prints
  without the slash, and an issue on that crate asks for it at once.
- **A service job is named by role and index** (`udp_tracker_0`, `http_tracker_1`), not by index and
  configured address (`udp_instance_0_0.0.0.0:6868`, which may differ from the real listener when
  the port is `0`), and the job manager lines of a service job carry `service_role` and
  `instance_index`.

*Alternatives rejected:* a field with the socket address only (loses the protocol), both a socket
address and a URL field (two fields for one fact), keeping the slash, and keeping the helper for
good (about 25 log sites call it for something the type should do).

### 3. The start lines of a service

A service logs **three state lines**, each when its state is reached:

| Line | When | Fields |
| --- | --- | --- |
| `Starting <service>` | before the bind | `service_role`, `instance_index`, `bind_address`, the service's settings |
| `Bound <service> socket` | after the bind succeeds | `service_role`, `instance_index`, `service_binding` |
| `Started <service>` | after the registration in the `Registar` succeeds | `service_role`, `instance_index`, `service_binding`, `public_url` when configured |

`Started` is after the registration because only then can the health check see the service. The
text `Started on:` is removed: readers take `service_binding` from the `Started` line that has the
wanted `service_role`. The model fits all four services (UDP tracker, HTTP tracker, REST API, health
check API); the start sequences were traced in the code, line by line, in the inventory of the
EPIC.

*Alternatives rejected:* the four lines of today (`Starting on:` is printed after the bind, two
lines print the same URL in text, and `Started` is printed before the registration) and a single
`Started` line (a process that dies between the bind and the end of the start leaves nothing in the
log; rule 2).

### 4. Spans

A lifecycle span carries **only the service identity** (`service_role`, `instance_index`). Every
other argument is skipped. A setting is logged once, as a field of the `Starting` line (for
example `connection_id_validation`, `cookie_lifetime_in_secs`, `udp_request_drain_in_secs`). A
nested span does not repeat the identity, and a span without identity carries no fields. One span
per service job stays; `#[instrument]` is removed from the inner functions.

A span is context for every line inside it, so it holds only what identifies the work; a setting is
a fact about one moment, the start.

**Known limitation.** The JSON record of the daemon carries no span fields (the formatter writes the
event's fields only). An identity that only a span carries is therefore not in the default output.
The lifecycle lines log `service_role` and `instance_index` as event fields (decision 2 and 3), so
they do not depend on the span. How the identity reaches the lines logged by shared code inside a
span is an open point, decided by its own sub-issue of the EPIC.

*Alternatives rejected:* keeping the spans (internal types and repeated settings in every line) and
removing every lifecycle span (lines logged by shared code lose the service identity).

### 5. Durations

A duration is a **number, and its unit is in the field name**: `_in_secs`, `_in_ms`. A configured
duration is logged under the name of its configuration key (`shutdown_deadline_in_secs`,
`udp_request_drain_in_secs`, `cookie_lifetime_in_secs`), with the section as prefix when the key
alone is ambiguous. A measured duration is `elapsed_in_ms`, an integer. Never `Debug` of
`Duration` (`15s`, `250ms`), and never only in the message. Request logs follow the same rule
(`latency_in_ms`), and the three configuration keys that lack a unit are renamed to carry one; the
log uses the name the key will have until then.

*Alternatives rejected:* `Debug` of `Duration` (the unit changes with the value, so a tool must
parse it, and it is not a number in JSON) and a fixed unit for every field (`deadline=25000` is
unlike the configuration value `25`).

### 6. Levels

| Level | Meaning for a lifecycle line |
| --- | --- |
| `ERROR` | Something failed and the outcome is wrong: the process exits with a non-zero code, or a configured service is not running |
| `WARN` | The tracker continues correctly, but the operator should know |
| `INFO` | A state change, at most once for each component and transition |
| `DEBUG` | How a transition happened |
| `TRACE` | One line per event |

The test for a line is "what does the operator have to do?". **A clean start and a clean stop have
no `WARN` and no `ERROR`**, except warnings about a deliberate configuration, which
`docs/logging.md` lists one by one. A job that panics, reports a failure or is aborted at the
deadline is an `ERROR`; the lines that say how the stop is ordered are `DEBUG`. The level policy for
request-handling logs is outside this ADR (issue #1166). A configuration that asks for a service
that cannot run (UDP trackers in private mode) is rejected at startup instead of logged, by its own
ADR.

*Alternative rejected:* leaving each author's choice (the same kind of event is `WARN` in one place
and `INFO` in another).

### 7. Where the rules live

One ADR (this one) for the decisions and reasons; `docs/logging.md` for the reference and the
catalogue of lifecycle lines, extended by every pull request that changes a line; the skill
`structured-runtime-logging` for the workflow, linking to both instead of copying them; rustdoc on
the target constants and the display helper; and an automated check that starts the tracker, stops
it and asserts the convention (no `WARN` or `ERROR` on a clean run, no `Debug` patterns, a named
target on every lifecycle line). Tests that match log text follow
[Use Explicit Identifiers for Test Log Assertions](20260826124959_use_explicit_identifiers_for_test_log_assertions.md).

*Alternatives rejected:* the rules only in the EPIC specification (a closed specification is history
and nobody reads it before adding a log line) and an ADR only (it has no list of lines and fields to
look up).

### 8. Compatibility

**A clean break in 4.0.0**, with no deprecation period and no option to select the old format. Old
and new names logged together would double the lines this work exists to clean and need a removal
inside the 4.x line, which would itself be a break; a second format would have to be tested and kept
for ever. The cost for operators is paid once, with a document that says what changed: the section
"Changes in 4.0.0" of `docs/logging.md`, extended by every pull request that changes a line.

## Consequences

- A contributor adding a lifecycle line has one place to look for the target, the fields, the
  level and the form of a value, and a check that fails when the line breaks the convention.
- Operators get one vocabulary to filter on and a list of what changed; the price is that they
  update filters and parsers of the old names when they upgrade to 4.0.0.
- The convention speaks about targets, message text, field names and levels only, so it does not
  depend on the output format of the daemon.
- The documents describe lines the code does not log yet. `docs/logging.md` marks each of them with
  the sub-issue of the EPIC that implements it, and the final sub-issue removes the marks.
- Readers of the log text (tests, runners, skills, documents) break with each change of a line;
  each pull request that changes a line updates its readers.

## Date

2026-12-14

## References

- Issue #3268: this ADR, `docs/logging.md`, the inventory and the skill.
- EPIC #2387: make tracker startup and shutdown logs coherent for operators.
- [`docs/logging.md`](../logging.md)
- [Write the Daemon Logs as JSON on Stderr by Default](20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md)
- [Define the Global CLI Output Contract](20260519000000_define_global_cli_output_contract.md)
- [Use Explicit Identifiers for Test Log Assertions](20260826124959_use_explicit_identifiers_for_test_log_assertions.md)

---
semantic-links:
  skill-links:
    - create-adr
    - structured-runtime-logging
    - handle-errors-in-code
  related-artifacts:
    - .claude/skills/create-adr/SKILL.md
    - .claude/skills/structured-runtime-logging/SKILL.md
    - .claude/skills/handle-errors-in-code/SKILL.md
    - docs/logging.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md
    - "issue #1166"
---

<!-- skill-link: create-adr -->

# Choose the Log Level of a Request by Who Has to Act

## Scope

Repository-level. The decision sets the level of every log line that a request can cause on the
four servers: the UDP tracker (`udp-server`, `udp-core`), the HTTP tracker (`axum-http-server`), the
REST API (`axum-rest-api-server`) and the health check API (`axum-health-check-api-server`), in
`tracker-core`, which they share, and in the UDP health probe of `tracker-client`. Lines about starting and stopping follow
[Define the Lifecycle Logging Convention](20261214173840_define_the_lifecycle_logging_convention.md).

## Description

The default threshold is `info`, so a line at `INFO` or above is in the log of every tracker that
does not change it. Issue #1166 listed the lines a request can cause (at `develop` `8d788161f`) and
checked the ones a plain request can reach on a running tracker. It found:

- **A client controls the volume of the log.** A good UDP request writes nothing at `INFO`. A
  malformed packet of 16 bytes writes an `ERROR` record of 471 bytes, and an announce for a torrent
  that is not whitelisted writes two records. UDP needs no handshake for this and the source address
  can be forged.
- **`ERROR` does not mean that the tracker failed.** On UDP, a client's mistake and a failure of the
  tracker share one line. API v1 answers `500` to a caller with no token, and the health check API
  answers `503` while the tracker shuts down; each writes two `ERROR` lines, because the level comes
  from the status code.
- **The HTTP services write two `INFO` lines for every request.** One poll of the health check
  writes six, because it probes the HTTP tracker and the REST API over HTTP.

An operator who looks for `ERROR` therefore finds noise that strangers can produce, and can miss a
real failure in it.

The maintainer's principle (2026-12-14): logs are for operators to detect evident problems easily,
and data is read from the metrics. Capturing data in logs costs performance and opens the door to
spam. Observability must not be reduced: the data of a line that leaves the default log has, or
gets, a metric.

## Agreement

### 1. The level says who has to act

| Level | Meaning for a line caused by a request |
| --- | --- |
| `ERROR` | the tracker failed: the operator has to look |
| `WARN` | the tracker continues correctly, but the operator should know. It is about a state, never about one refused request |
| `INFO` | the record of an administrative action: the access lines of an authenticated REST API request |
| `DEBUG` | the detail of one request: a refusal, an access line |
| `TRACE` | the detail inside one request, and packets discarded without a reply |

It is the level table of the lifecycle convention applied to requests: the test is the same, "what
does the operator have to do?".

### 2. The cause decides, not the form of the reply

Each server classifies a failed request in one place: caused by the client, by the tracker, or by an
expected state. The classes are those of rule 1 of
[Tell clients what they can act on](20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md):
a *bad request* and a *refused* request are caused by the client, an *internal failure* by the
tracker. An HTTP status code or a UDP error packet is not that classification.

*Alternative rejected:* the level from the status code, as the three Axum servers do today. It is
wrong for the `500` of API v1 and for the `503` of a shutdown.

### 3. A request refused because of the client is logged at `DEBUG`

This covers a malformed request, a wrong or expired credential (connection id, key, API token) and a
refusal by policy (a torrent that is not whitelisted, a feature the configuration disables). The one
exception is rule 5: an authenticated REST API request keeps its `INFO` access lines.

The `DEBUG` line keeps what a person needs to investigate: the request id where the server has one,
the client address where the line has it today, and the reason. It never holds a secret or the
payload of a packet. The response line of the HTTP tracker says that the request was refused and
why, with a value of a closed list and not the client's text: a refused request answers `200`, so
without it the line looks like that of a good request.

An `#[instrument(err)]` is not put on a function whose `Err` can be a refusal, because `tracing`
logs that `Err` at `ERROR`.

This reverses issue #1447, which moved the UDP connection-id error to `WARN` because the log was then
the main way to see it. Two counters show it now:
`udp_tracker_server_errors_total`, by request kind, and
`udp_tracker_server_connection_id_errors_total`, by client software and for announces only. The ban
counters are not named because issue #3295 removes the UDP IP ban in 4.0.0 and leaves them at `0`.

*Alternatives rejected:*

- *Keep today's levels:* a client fills the log and `ERROR` stays noise.
- *`WARN` or `INFO`:* `ERROR` becomes clean, but there is still one line per packet in the default
  log, so the flood does not change.
- *No line at all:* it saves nothing over `DEBUG`, and a developer who reproduces a client's problem
  has nothing to read.
- *A rate-limited or summary line:* it needs new state and a timer in every server, forged addresses
  defeat a limit per client, and a global limit lets an attacker's lines push out the real ones. A
  later decision may add one for a named case that a counter cannot carry.
- *A configurable level:* a key for something that has one right answer.

### 4. Access lines are at `DEBUG`

The `request` and `response` lines of the HTTP tracker and of the health check API are at `DEBUG`,
whatever the status. So are those of a REST API request that did not pass authentication, and those
of its public health route, which monitoring systems call all the time. A monitor reads the status
code, not the log.

*Alternative rejected:* keeping an access log at `INFO`. It is data, one poll or announce at a time,
and belongs in the metrics.

### 5. An authenticated REST API request keeps its access lines at `INFO`

They are the record of what an administrator did, which no counter can carry. They stay at `INFO`
whatever the status, also when the request is refused (for example the `500` of API v1 for a key that
already exists). When the tracker failed they stay at `INFO` too, next to the one `ERROR` line of
rule 6: that line has the operation and the request id, but not the method or the path, so without
the access lines nobody could see which torrent an administrator tried to whitelist. Only the repeated
`ERROR` lines go.

*Alternative rejected:* `DEBUG` for every server, for uniformity. The default log would lose the only
record of administrative actions.

### 6. A failure inside the tracker writes exactly one `ERROR` line

It is the event of rule 7 of
[Tell clients what they can act on](20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md),
with the request id. A request layer does not repeat it at `ERROR`. A `5xx` or an error that the
code does not classify is treated as a failure of the tracker and writes one `ERROR` line too: the
rules lower only what the code recognizes, so an unknown failure stays loud.

The count is per failure, not per request or per layer. A health check request runs one probe job for
each service, and each job that panics or is cancelled is a failure of its own: each writes its own
`ERROR` line, with its service and the request id of the poll. A job that panics also writes the `panic`
record of the process, as any panic does ([`docs/logging.md`](../logging.md)): that record says where
the code failed and is not the line of the request, so this ADR does not change it.

*Alternative rejected:* one line per layer. Three `ERROR` lines for one failure make three problems
of one, and only some of them have the request id.

### 7. An expected state is not an error

The operator has nothing to do about it, so an `ERROR` would be a false alarm. The `503` of the health
check API while the tracker shuts down is logged like any other response.

### 8. A condition that repeats per request is a state and a counter

When load or the network makes many requests end the same way, a line per request is written at the
rate of the traffic, at the moment the tracker can least afford it. The line of one request goes to
`DEBUG`, and the condition is shown by a counter. A change of state (the condition starts, the
condition ends) may be logged once, as `WARN` and `INFO`. This covers a full ring of active UDP
requests, a UDP reply that could not be sent, and a request over the handler timeout.

- **One timeout** writes one record with the status `408` and the request id, at `DEBUG`, or at
  `INFO` when rule 5 applies. It is not an `ERROR`, because one timeout does not say what is wrong.
  Many in a short time can mean load, but also a fault, such as slow queries on a table without an
  index while the server is idle. Detecting that is a future improvement, after 4.0.0 (draft
  `repeated-request-timeout-warning`).
- **Rule 6 wins over this rule.** While a database is down, every request that needs it writes its
  `ERROR` line. The client is told a request id to report, and the operator has to find it in the
  log. The lines also help to investigate what was attempted while the database was inconsistent or
  down. They are not a record to rebuild it from: they do not hold the body of a request, and keys are
  redacted.
- **The warning of a failed probe stays** (`WARN`, when a health check cannot reach its service). It
  repeats with each poll, but only while a service of the tracker does not answer, which the operator
  has to know. It also covers a UDP tracker that does not reply to its probe in time, which writes no
  line today.

*Alternative rejected:* keeping the `WARN` per request. It says nothing after the first line and
floods the log during the incident.

### 9. The level does not wait for the metric

A line may leave the default log before its metric exists: the flood is a defect today, and an
operator who needs the data sets `trace_filter = "debug"` for a time. The counters come after 4.0.0,
because they need a contract for error events first. Each missing metric has a follow-up that owns
it:

| Data | Lines that carry it | Metric today | Owner (draft specification) |
| --- | --- | --- | --- |
| The reason of a refused UDP request | the UDP error lines | `udp_tracker_server_errors_total`, with no reason label | `request-refusal-counters` |
| A refused HTTP tracker request, by reason | the `response` line, once it has the reason | none | `request-refusal-counters` |
| A refusal by policy (whitelist, key, API token) | the whitelist line, the UDP error lines, the REST API access lines | none | `request-refusal-counters` |
| A UDP reply that could not be sent | the failed-send line | none | `request-refusal-counters` |
| HTTP tracker requests by status, and latency | the access lines | a count of requests only | `http-request-metrics` |
| Health check API requests by status, and latency | the access lines | none | `http-request-metrics` |
| REST API requests by status, and latency | the access lines | none | `http-request-metrics` |

*Alternative rejected:* counters first. The levels would wait for a contract that does not exist yet.

### What the rules do to each line

The identifiers are those of the inventory in the specification of issue #1166. "Before" is the code
at `develop` `8d788161f`.

| Row | Line | Before | Level | Rule |
| --- | --- | --- | --- | --- |
| U1 | UDP: wrong or expired connection id | `WARN` | `DEBUG` | 3 |
| U2 | UDP: malformed request, invalid announce, torrent not whitelisted | `ERROR` | `DEBUG` | 3 |
| U3 | UDP: failure inside the tracker | `ERROR`, the same line as U2 | one `ERROR` with the request id | 6 |
| U4, H2 | `tracker-core`: an announce for a torrent that is not whitelisted | `ERROR`, from `instrument(err)` | `DEBUG` | 3 |
| U11 | `tracker-core`: the same refusal in a scrape, once per info hash | `ERROR`, from `instrument(err)` | `DEBUG` | 3 |
| U5 | UDP: source port `0`, packet discarded | `TRACE` | unchanged | 1 |
| U6 | UDP: banned address, packet dropped | `DEBUG` | unchanged; issue #3295 removes the line with the ban | 3 |
| U7 | UDP: the ring is full and a request is aborted | `WARN` | `DEBUG` | 8 |
| U8 | UDP: the reply could not be sent | `WARN`, with the payload | `DEBUG`, without the payload and with the client address and the request id | 8 |
| U9 | UDP: the reply could not be encoded | `ERROR` | `ERROR`, and it gains the client address and the request id | 6 |
| U10 | UDP: the receive loop was interrupted, failed or ran dry | `WARN`, `ERROR`, `ERROR` | outside this ADR: it is about the listener, not about a request. An interrupted receive is a dropped datagram at `DEBUG` since then ([ADR](../../packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md)) | - |
| H1 | HTTP tracker: access lines | `INFO`, two | `DEBUG`, with the reason of a refusal | 3, 4 |
| H3 | HTTP tracker: failure inside the tracker | `ERROR` | unchanged | 6 |
| H4 | HTTP tracker: a `5xx` that no handler built | `ERROR`, two | one `ERROR` | 6 |
| H5 | HTTP tracker: unknown path; request over the timeout | `INFO` | `DEBUG`; one `408` record at `DEBUG` | 4, 8 |
| A1 | REST API: access lines | `INFO`, two | `INFO` after authentication, `DEBUG` otherwise | 4, 5 |
| A2 | REST API: a `500` for the caller's mistake | `ERROR`, two | access lines only: `DEBUG` without a valid token, `INFO` with one | 3, 5 |
| A3 | REST API: a `500` for a whitelist route while the whitelist is disabled | `ERROR`, two | `INFO` access lines (the caller is authenticated) | 5 |
| A4 | REST API: failure inside the tracker | `ERROR`, three | one `ERROR`, and the `INFO` access lines of the authenticated request | 5, 6 |
| A5 | `tracker-core` key stores: a delete that does not remove exactly one row, an insert that affects no rows | `WARN`, and then the `ERROR` lines of A4 | the `WARN` goes to `DEBUG`. Deleting a key that does not exist is the caller's mistake: `INFO` access lines and no `ERROR`. The other cases are failures of the tracker: one `ERROR` | 3, 5, 6 |
| C1 | Health check API: access lines | `INFO`, two | `DEBUG` | 4 |
| C2 | Health check API: `503` during shutdown | `ERROR`, two | `DEBUG` access lines | 4, 7 |
| C3 | Health check API: a probe job panicked or was cancelled | `ERROR`, without the request id | `ERROR`, one for each failed job, and it gains the request id | 6 |
| C4 | A probe could not reach its service | `WARN`; no line when a UDP tracker does not reply in time | `WARN`, also when a UDP tracker does not reply in time | 8 |
| C5 | The access lines that a health check poll causes on the servers it probes | `INFO`, two per server | `DEBUG` | 4 |

**Not in the inventory:** the `Handling Packets` line of the UDP server, which writes every raw packet
with its payload at `DEBUG`. It is a developer's line about every packet and reports no refusal or
failure, so it stays as it is. It makes `debug` verbose on a busy tracker. *Alternative rejected:*
`TRACE`, one more change in the code for a line that the default log does not show.

## Consequences

- Positive: at the default threshold a client without a valid API token cannot make the tracker
  write a line by sending bad requests, and `ERROR` means that the operator has to look.
- Positive: `level == "ERROR"` becomes a query, or an alert, an operator can use.
- Negative: until the counters exist, the default configuration does not show why requests are
  refused. The client is told the reason when the reply is an error. Some refusals are silent: a
  scrape of a torrent that is not whitelisted, and on a private tracker an HTTP scrape without a valid
  key, succeed with zeroed data, and a discarded or banned packet gets no reply. After issue #3295 an invalid connection id gets none either, under `strict`
  validation.
- Negative: `trace_filter` is one level for the whole process, so reading refusals also turns on
  every other `DEBUG` line.
- Negative: an attack and a series of timeouts are quieter in the log. The first shows in the
  counters that exist; the second has no signal until its follow-up.
- Negative: while the tracker is failing, the number of `ERROR` lines still follows the traffic
  (rule 8).
- Operators who match today's lines have to change their filters. "Changes in 4.0.0" of
  [`docs/logging.md`](../logging.md) gets an entry for every line that moves.
- The code does not follow the rules yet. The draft EPIC `request-log-levels` changes it, for 4.0.0.
  Tests match the new lines by explicit identifiers
  ([ADR](20260826124959_use_explicit_identifiers_for_test_log_assertions.md)).
- Rule 5 of
  [Reject malformed inbound protocol values](20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
  (count rejections; a rate-limited log only where a metric is not feasible) is unchanged.

## Affected Code

The change that implements the rules adds a comment in these files that points here:

- UDP tracker: `packages/udp-server/src/handlers/error.rs`,
  `packages/udp-server/src/server/processor.rs`, `packages/udp-server/src/server/request_buffer.rs`.
- `tracker-core`: `packages/tracker-core/src/whitelist/authorization.rs` and the three
  `auth_key_store.rs` under `packages/tracker-core/src/databases/driver/`.
- HTTP tracker: `packages/axum-http-server/src/v1/routes.rs`.
- REST API: `packages/axum-rest-api-server/src/routes.rs`,
  `packages/axum-rest-api-server/src/v1/responses.rs`.
- Health check API: `packages/axum-health-check-api-server/src/server.rs`,
  `packages/axum-health-check-api-server/src/handlers.rs`, and its UDP probe in
  `packages/tracker-client/src/udp/client.rs`.

## Date

2026-12-22

## References

- Issue [#1166](https://github.com/torrust/torrust-tracker/issues/1166) and its specification, found
  by the issue number under `docs/issues/`: the inventory, the runtime evidence, the options, the
  maintainer's decisions with their dates, and how opentracker, chihaya and aquatic log a refused
  request.
- The draft specifications named here (`request-log-levels`, `request-refusal-counters`,
  `http-request-metrics`, `repeated-request-timeout-warning`), found by name under `docs/issues/`.
- Issue [#1447](https://github.com/torrust/torrust-tracker/issues/1447), reversed by rule 3, and
  issue [#1448](https://github.com/torrust/torrust-tracker/issues/1448), the noise in real logs.
- Issue [#3295](https://github.com/torrust/torrust-tracker/issues/3295), which removes the UDP IP ban.
- EPIC [#2411](https://github.com/torrust/torrust-tracker/issues/2411), case A9 (log flooding).

---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 1166
spec-path: docs/issues/closed/1166-review-tracing-levels/ISSUE.md
branch: "1166-request-log-levels-adr"
related-pr: 3331
last-updated-utc: "2026-12-24 12:18"
semantic-links:
  skill-links:
    - create-issue
    - create-adr
    - structured-runtime-logging
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/create-adr/SKILL.md
    - .claude/skills/structured-runtime-logging/SKILL.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md
    - docs/adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md
    - docs/adrs/20260727000000_events_are_objective_facts.md
    - docs/issues/closed/1447-change-logging-threshold-connection-id-error/ISSUE.md
    - docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
    - docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md
    - docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md
    - docs/issues/drafts/inbound-rejection-counter/ISSUE.md
    - docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md
    - docs/logging.md
    - packages/udp-server/src/handlers/error.rs
    - packages/tracker-core/src/whitelist/authorization.rs
    - packages/axum-http-server/src/v1/routes.rs
    - packages/axum-rest-api-server/src/routes.rs
    - packages/axum-health-check-api-server/src/server.rs
---

<!-- skill-link: create-issue -->

# Issue #1166 - Review how we use tracing levels

> **Legacy issue.** Issue #1166 was opened on GitHub on 2024-12-26, before the repository became the
> source of truth for specifications. Its original text is copied in
> [Original issue text](#original-issue-text). Unlike a plain legacy copy, this specification **was**
> analysed against the code, at `develop` `8d788161f` on 2026-12-14, because work on the issue
> starts with it. The analysis read the code; it did not run the tracker (see
> [Review basis](#review-basis)).
>
> **Decided on 2026-12-14.** The maintainer answered the nine open questions; his answers are in
> [Maintainer Decisions](#maintainer-decisions-2026-12-14). The options, the recommendation and the
> open questions below are kept as they were written before he answered. Where a decision differs
> from the recommendation, the decision holds.

## Goal

Settle, in an ADR, at which log level the four servers (UDP tracker, HTTP tracker, REST API, health
check API) log a request they refuse or fail, and whether they log a refusal caused by the client
at all, so that a client cannot fill the server's log and `ERROR` means "the operator has to look".

## Background

### The position in the issue

The issue states the maintainer's position (2024-12-26): reserve `ERROR` for things the sysadmin
should investigate; do not use it when the user used the application wrongly or when the behaviour
is expected; detect bad use through metrics and not through logs. It gives two cases: the UDP
connection-id error, and the REST API logging a `500` that is the expected behaviour of API v1. It
asks `da2ce7` for his view. The issue has no comment and no decision.

On 2026-12-14, in the session of issue #3205, the maintainer recalled having decided not to log
errors caused by clients that misuse the protocol, because that lets clients spam the logs. A search
of the repository and of GitHub that day found no record of that decision. It exists only as the
position above and as one narrow fix:

- Issue #1447 (closed; specification
  [`1447-change-logging-threshold-connection-id-error`](../1447-change-logging-threshold-connection-id-error/ISSUE.md))
  moved UDP connection-cookie errors from `ERROR` to `WARN`. Its scope left out every other error.

Several documents already lean on a decision that does not exist (see
[Documents that defer to this issue](#documents-that-defer-to-this-issue)). The maintainer agreed on
2026-12-14 that #1166 is settled as an ADR, with this specification first.

### Review basis

- Code: `develop` at `8d788161f` (2026-12-14). Every row of the inventory was read in the file and
  line it names. When the specification was written nothing had been run (the runtime check came
  later the same day: rows U1, U2, U4, H1, H2, A1, A2, C1 and C2 were confirmed and row C5 was
  found, see [manual-verification-evidence.md](manual-verification-evidence.md)): the levels of two rows are confirmed by existing tests that assert
  on the log line (named in the rows), the others are read from the code only.
- The default threshold is `info` (`packages/configuration/src/v3_0_0/logging.rs`,
  `default_trace_filter`), so a line at `INFO` or above is written by a tracker with the default
  configuration, and a line at `DEBUG` or `TRACE` is not.
- The demo tracker is shut down, so no live traffic was read. The only real-traffic evidence is the
  2025 capture in issue #1448 (`Invalid announce event` and `Invalid action` at `ERROR`).
- External evidence: see [External Evidence](#external-evidence).

### Inventory

"Cause" says who has to act: the **client** (it sent something wrong, or it asked for something the
tracker's policy refuses), the **operator** (configuration), the **tracker** (a failure inside it,
its host or its database), or **lifecycle** (an expected state of the tracker). "Counted" names the
metric that already counts the case, if any.

#### UDP tracker

A good UDP request writes no line at `INFO`: everything on the success path is `DEBUG` or `TRACE`.
So every line below is extra output that only a refused or failed request produces.

| ID | Location | Level | Case | Cause | Counted |
| --- | --- | --- | --- | --- | --- |
| U1 | `packages/udp-server/src/handlers/error.rs:103` and `:105` (`log_connection_cookie_error`) | `WARN` | Connection id expired, from the future or not a normal number. One line per packet. Confirmed by `packages/udp-server/tests/server/contract.rs:498` | client | `udp_tracker_server_connection_id_errors_total`, `udp_tracker_server_errors_total`; the ban service counts them per IP |
| U2 | `packages/udp-server/src/handlers/error.rs:119` and `:121` (`log_non_cookie_error`) | `ERROR` | Every other `Error`, one line per packet: a packet that does not parse (`InvalidRequest`: short packet, `Invalid action`, `Invalid announce event`, ...); an announce the conversion refuses (`InvalidAnnounceRequest`: negative byte count, `num_want` below -1, port `0`); a torrent that is not whitelisted | client | `udp_tracker_server_errors_total` (labels: listener and `request_kind`; no reason) |
| U3 | Same lines as U2 | `ERROR` | A failure inside the tracker (`TrackerCoreAnnounceError` or `TrackerCoreScrapeError` that is not a whitelist refusal, `Internal`) | tracker | Same counter as U2: it does not tell U2 from U3 |
| U4 | `packages/tracker-core/src/whitelist/authorization.rs:48` (`#[instrument(skip(self, info_hash), err)]`) | `ERROR` (the default level of `err`) | `TorrentNotWhitelisted`. The line is written by `tracing` when `authorize` returns `Err`, so a refused UDP announce writes U4 and U2: two `ERROR` lines for one packet | client | None of its own |
| U5 | `packages/udp-server/src/server/launcher.rs:370`, `packages/udp-server/src/server/processor.rs:88` | `TRACE` | Source port `0`: the packet is discarded without a reply | client | `udp_tracker_server_requests_discarded_total` |
| U6 | `packages/udp-server/src/server/launcher.rs:397` | `DEBUG` | The source IP is banned: the packet is dropped without a reply | client | `udp_tracker_server_requests_banned_total` |
| U7 | `packages/udp-server/src/server/request_buffer.rs:113` | `WARN` | The active-request ring is full: the oldest unfinished request is aborted. One line per aborted request | tracker (load) | `udp_tracker_server_requests_aborted_total` |
| U8 | `packages/udp-server/src/server/processor.rs:166` | `WARN` | The reply could not be sent (`send_to` failed). The line carries the whole payload (`?payload`) | tracker or network | None |
| U9 | `packages/udp-server/src/server/processor.rs:156` | `ERROR` | The reply could not be encoded | tracker | None |
| U10 | `packages/udp-server/src/server/launcher.rs:446`, `:450`, `:454` | `WARN`, `ERROR`, `ERROR` | The receive loop was interrupted, got an error, or ran dry | tracker | None |

Notes:

- `Error::AuthRequired` (`packages/udp-server/src/error.rs:42`) is never built outside tests: no
  production code constructs it. It would take the U2 path.
- U5 and U6 already follow the position of the issue: no line at the default threshold, and a
  counter. The comment at `processor.rs:76` gives the reason in the code: "without filling the log
  with noise".

#### HTTP tracker

Every request, good or refused, writes two `INFO` lines from the request layers. A refused request
answers `200` with a bencoded `failure reason`, so its lines are the same as those of a good
request and do not say that it was refused.

| ID | Location | Level | Case | Cause | Counted |
| --- | --- | --- | --- | --- | --- |
| H1 | `packages/axum-http-server/src/v1/routes.rs:97` (`request`), `:128` (`response`) | `INFO` | Every request. A refusal is built with `StatusCode::OK` (`v1/extractors/announce_request.rs:56`, `v1/extractors/scrape_request.rs:56`, `v1/extractors/authentication_key.rs:98`, `v1/handlers/mod.rs:32`): a missing or invalid parameter, a missing, malformed, unknown or expired key, a torrent that is not whitelisted. No dedicated line for the refusal was found, except H2 | client | `http_tracker_core_requests_received_total` counts requests; nothing counts refusals |
| H2 | `packages/tracker-core/src/whitelist/authorization.rs:48` (the same `err` as U4) | `ERROR` | `TorrentNotWhitelisted`. Confirmed by `packages/axum-http-server/tests/server/v1/contract/configured_as_whitelisted.rs:42` and `:132` | client | None |
| H3 | `packages/axum-http-server/src/v1/handlers/mod.rs:26` | `ERROR` | "the request failed inside the tracker", with the request id (rule 7 of the client error text ADR) | tracker | None |
| H4 | `packages/axum-http-server/src/v1/routes.rs:117` (`response`) and `:144` (`response failed`) | `ERROR`, twice | A response with a `5xx` status. No handler of the HTTP tracker builds one (the only statuses in `src/` are `200` and the `408` of the timeout layer, `routes.rs:159`), so these lines need a failure outside the handlers | tracker | None |
| H5 | The H1 lines of a `404`; only the `request` line of a `408` | `INFO` | An unknown path; a request over the 5 s handler timeout. The timeout layer is outside the trace layer (`routes.rs:155-161`), so its `408` never gets a `response` line and nothing says that the request timed out (corrected on 2026-12-22, read in the code) | client; tracker (load or a fault, such as a slow query) | None |

#### REST API

The API is for the operator's own tools, but its port answers anybody who reaches it.

| ID | Location | Level | Case | Cause | Counted |
| --- | --- | --- | --- | --- | --- |
| A1 | `packages/axum-rest-api-server/src/routes.rs:91` (`request`), `:122` (`response`) | `INFO` | Every request with a status below `500`, including `400`, `404`, `409`, `415` and `422` | client | None |
| A2 | `packages/axum-rest-api-server/src/routes.rs:111` (`response`) and `:138` (`response failed`) | `ERROR`, twice | Every `500`. API v1 answers `500` for mistakes of the caller: no token, a wrong token, a malformed `Authorization` header (`v1/middlewares/auth.rs:173`, `:179`, `:188`), a key that already exists (`v1/context/auth_key/responses.rs:43`). **This is Case 2 of the issue and it is unchanged.** A caller with no token writes two `ERROR` lines per request. 29 assertions in its contract tests match the line (see [Tests](#tests-that-assert-on-log-lines)) | client | None |
| A3 | Same lines as A2 | `ERROR`, twice | `500` for a whitelist route while the whitelist is disabled by configuration (`v1/context/whitelist/responses.rs:30`) | client (asks for what the operator's configuration refuses) | None |
| A4 | `packages/axum-rest-api-server/src/v1/responses.rs:99` | `ERROR` | "the request failed inside the tracker", with the operation and the request id (rule 7). The `500` it returns then also writes the two A2 lines: three `ERROR` lines for one failure | tracker | None |

#### Health check API

It reads nothing from the client but the path, so it has no client-caused refusal of its own.

| ID | Location | Level | Case | Cause | Counted |
| --- | --- | --- | --- | --- | --- |
| C1 | `packages/axum-health-check-api-server/src/server.rs:166` (`request`), `:183` (`response`) | `INFO` | Every request. A report with a failed probe is still `200` | client; tracker | None |
| C2 | `packages/axum-health-check-api-server/src/server.rs:179` (`response`) and `:192` (`response failed`) | `ERROR`, twice | `503` while the tracker shuts down (`handlers.rs:30`), the only `5xx` it builds. It is the expected reply of a tracker that is stopping (issue #2697), and an orchestrator that polls it writes two `ERROR` lines per poll | lifecycle | None |
| C3 | `packages/axum-health-check-api-server/src/handlers.rs:65` | `ERROR` | A probe job panicked or was cancelled | tracker | None |
| C4 | `packages/axum-http-server/src/server.rs:334`, `packages/axum-rest-api-server/src/server.rs:273`, `packages/tracker-client/src/udp/client.rs:257` (no socket) and `:290` (the reply could not be read) | `WARN` | A probe could not reach its service. A UDP tracker that does not reply within two seconds (`client.rs:278`) writes no line: only the report says so | tracker or operator | None |

Added by the runtime check of 2026-12-14 ([evidence](manual-verification-evidence.md)):

| ID | Location | Level | Case | Cause | Counted |
| --- | --- | --- | --- | --- | --- |
| C5 | The access lines H1 and A1 of the probed servers | `INFO`, two per probed server | The health check API probes the HTTP tracker and the REST API over HTTP, so one poll of the health check writes six `INFO` records: two of its own and two on each probed server | lifecycle (the tracker's own probe) | None |

Added by the review of pull request 3276 on 2026-12-14 (read in the code, not run):

| ID | Location | Level | Case | Cause | Counted |
| --- | --- | --- | --- | --- | --- |
| U11 | `packages/tracker-core/src/whitelist/authorization.rs:48`, called by `packages/tracker-core/src/scrape_handler.rs:171` | `ERROR`, one per info hash | A scrape, on UDP or HTTP, with info hashes that are not whitelisted. The scrape succeeds with zeroed data, and the `err` of `authorize` still logs each refusal | client | None |

Added by the review of pull request 3331 on 2026-12-22 (read in the code, not run):

| ID | Location | Level | Case | Cause | Counted |
| --- | --- | --- | --- | --- | --- |
| A5 | `packages/tracker-core/src/databases/driver/{sqlite,mysql,postgres}/auth_key_store.rs` (the delete at `:87`, `:86`, `:86`; the insert at `:65`) | `WARN`, and then the `ERROR` lines of A4 | A REST API request deletes a key and not exactly one row is removed, or adds a key and no row is inserted | client when the key to delete does not exist; tracker otherwise | None |

#### Not in the inventory

Lifecycle lines (start, stop, drain) belong to EPIC #2387. The lines of the statistics listeners
(`Failed to increase the counter`, a lagging receiver) are failures of the tracker and are not
about a request; they are listed only as a risk (one `ERROR` per event if a counter fails).

### What the inventory shows

1. **UDP is where a client can flood the log.** A good packet writes nothing; a bad packet of 16
   bytes or more writes one `ERROR` line (two when the torrent is not whitelisted), with the client
   address, the request id and the error text. UDP needs no handshake for this path and the source
   address can be forged, so the IP ban of the connection-id path does not bound it. The line is
   many times longer than the packet. The size of the effect on a disk was not measured.
2. **On UDP, `ERROR` does not tell a client's mistake from a failure of the tracker** (U2 and U3
   share the line and the counter). This is the "noise" of the issue: issue #1448 shows it in real
   logs.
3. **The HTTP tracker is nearly right already.** The client error text ADR made its handler log
   `ERROR` only for a failure inside the tracker (H3). What is left is one `ERROR` for a torrent
   that is not whitelisted (H2), which comes from an `#[instrument(err)]` in `tracker-core` and not
   from the server.
4. **In the three Axum servers the status code picks the level**, and the status code is the wrong
   signal twice: API v1 answers `500` to the caller's mistake (A2), and the health check answers
   `503` for an expected state (C2). Both also write the line twice (`response` and
   `response failed`).
5. **The HTTP servers write two `INFO` lines for every request**, good or bad. A refusal adds
   nothing to that, so a bad request is no cheaper way to fill the log than a good one. Whether an
   access log at `INFO` is wanted is a different question (Open Question 5).
6. **Where the code was written with log noise in mind, it already follows the issue**: U5 and U6
   count and log at `TRACE` or `DEBUG`, and decision D8 of EPIC #2387
   ([decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md)) says "a log line per request
   for a normal state is a defect in production, not a style issue".

## Decision Options

The question is what a server does, in its log, when it refuses a request because of the client.
All options keep the reply to the client as it is, keep the rule-7 `ERROR` event for a failure
inside the tracker, and keep the counters that exist.

| Option | What changes | For | Against |
| --- | --- | --- | --- |
| A. Keep as is | Nothing | No work; every refusal is visible with its reason | A client fills the log (finding 1). `ERROR` is noise, so a real failure is easy to miss (finding 2). The documents that defer to #1166 stay open. Contradicts the position of the issue |
| B. `WARN` | U2, U4/H2 and the client-caused part of A2 go to `WARN` (what #1447 did for U1) | `ERROR` becomes clean. One-line change per site | Still one line per packet at the default threshold: the flood is unchanged. `WARN` then means "a client did something", so it stops meaning "the operator should know" (D9 of EPIC #2387) |
| C. `INFO` | The same lines go to `INFO` | `ERROR` and `WARN` are clean | Still one line per packet at the default threshold. UDP would log bad packets at the level at which it logs no good one |
| D. `DEBUG`, and count | The same lines go to `DEBUG`. A refusal is seen through a counter | No line at the default threshold: the flood is closed. The full line, with the request id and the reason, is one configuration change away. Matches U5, U6, D8 of #2387 and the three other trackers read | At the default threshold the operator sees a number and no reason. `trace_filter` is one level for the whole process, so `debug` also turns on every other `DEBUG` line. The HTTP tracker counts no refusal today |
| E. No line, count only | The lines are removed | Nothing to flood at any level. Least code | A developer who reproduces a client's problem has no line to read even at `TRACE`. Saves nothing over D: a `tracing` event below the threshold costs one check |
| F. Rate-limited or summary line | Keep a line above `DEBUG`, but at most N per interval (per listener, or per client address), or one summary line per interval ("413 requests refused in the last 60 s") | The operator sees the reasons of a sample without changing configuration. Bounded volume | New state and a timer in every server, and a rule for what the sample keeps. A per-address limit is defeated by forged addresses; a global limit lets an attacker's lines push out the real ones. The summary line repeats what a counter gives. `tracing` has no built-in rate limit, so it is code to write and test |
| G. Configurable level | A configuration key picks the level of refusals | Each operator chooses | A key for something that has one right answer; the default still has to be decided |

### How the options fit the existing decisions

- **Rule 5 of the inbound-values ADR**
  ([`20261111170611`](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)):
  rejections are counted with a metric labeled by protocol, field and a bounded client family, "or,
  where a metric is not feasible, a rate-limited log". Options D and E are the first half of that
  rule. Option F is its second half: the ADR allows it only where a metric is not feasible, and it
  is feasible here (UDP already counts). So D needs no change to that ADR, and F as the general
  mechanism would turn its exception into the rule.
- **The JSON logging ADR**
  ([`20261127063102`](../../../adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md)):
  the log is a stream of JSON records on stderr that tools and collectors read, and a record is
  longer than the old text line (every field is a named key). A line per refused packet costs more
  per line than before, and a collector that alerts on `level == "ERROR"`, the query `docs/logging.md`
  itself suggests, fires on client noise. Options A to C keep that; D and E end it. None of the
  options changes the record shape, so that ADR is not amended.
- **The client error text ADR**
  ([`20261125175726`](../../../adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md)),
  rule 7: the detail of an internal failure goes to one `ERROR` event with the request id. All
  options keep it. It also already holds the classification this decision needs (a reply is a
  refusal, a bad request or an internal failure: `is_internal()` in `http-protocol`,
  `Error::client_message` in `udp-server`), so no new classification has to be invented.
- **Events are objective facts**
  ([`20260727000000`](../../../adrs/20260727000000_events_are_objective_facts.md)): the UDP
  error event keeps its full text whatever the log level is, so a counter with a reason can be
  built from the event without the log.

### What the operator loses with D, and what replaces it

| Today | With D |
| --- | --- |
| Sees each refused UDP packet with its reason, the client address and the request id | Sees `udp_tracker_server_errors_total` rise (by listener and request kind) and, for connection ids, the per-client-software counter and the ban counters. The reason is in the `DEBUG` line, which needs `trace_filter = "debug"` |
| Can answer "why does client X get an error?" from the log | The client is told why in the reply (the client error text ADR made the replies actionable). For a reproduction, `debug` gives the line |
| Sees a caller with a wrong API token as `ERROR` | Sees the `INFO` response line with `status_code=500` and the request id. An attack on the token is not counted today (EPIC #2411, "REST API token check": no attempt limit) |
| Nothing counts a refused HTTP announce | Unchanged by this decision: the draft [`inbound-rejection-counter`](../../drafts/inbound-rejection-counter/ISSUE.md) and the draft EPIC [`generalize-error-events`](../../drafts/generalize-error-events/EPIC.md) are where that counter comes from |

Two gaps follow from the table and are named as risks: `debug` is all-or-nothing, and the UDP
counter has no reason label.

### Recommendation

**Option D**, written as an ADR whose rule is about the cause and not about the server:

1. **The level says who has to act.** `ERROR`: the tracker failed and the operator has to look.
   `WARN`: the tracker continues correctly but the operator should know; it is about a state, not
   about one request of a client. `INFO`: a state change, and the access line of a server that has
   one. `DEBUG`: detail of one request. `TRACE`: one line per packet. This is the table of D9 of
   EPIC #2387 extended to request handling.
2. **The cause decides, not the shape of the reply.** Each server classifies a failed request in
   one place as caused by the client, by the tracker, or by an expected state. An HTTP status code
   or a UDP error packet is not that classification.
3. **A request refused because of the client writes no line above `DEBUG`.** That covers a
   malformed request, a wrong or expired credential (connection id, key, token) and a refusal by
   policy (whitelist, a feature the configuration disables). The `DEBUG` line keeps the fields of
   today's line.
4. **A refusal is counted.** Bad use is detected through metrics, as the issue says. Where no
   counter exists yet, the level still goes down: a missing counter is not a reason to keep a line a
   client controls.
5. **A failure inside the tracker writes exactly one `ERROR` event**, the rule-7 event. A request
   layer does not repeat it.
6. **An expected state is not an error.** A `503` while shutting down is logged at the level of
   any other response.
7. **An `#[instrument(err)]` is not put on a function whose `Err` is a refusal.**
8. **A `5xx` whose cause the server does not know stays `ERROR`.** The rules lower only what the
   code classifies; an unclassified failure keeps the loud default.

Option F is not recommended now, and the ADR should say that it may be added later for one named
case if operators miss a reason that a counter cannot carry. Option E is D without the `DEBUG`
line; D costs nothing more and keeps the developer's line.

What the recommendation would change, by inventory row (for the maintainer to see the size; the
code is not part of this issue, see [Scope](#scope)):

| Row | Today | Under the recommendation |
| --- | --- | --- |
| U1 | `WARN` | `DEBUG` (Open Question 2: this reverses #1447) |
| U2 | `ERROR` | `DEBUG` |
| U3 | `ERROR`, same line as U2 | `ERROR`, one event with the request id (rule 7 already asks for it) |
| U4, H2 | `ERROR` from `instrument(err)` | No `err` on `authorize`; the refusal is logged by the server, at `DEBUG` |
| U5, U6 | `TRACE`, `DEBUG` | Unchanged |
| U7, U8 | `WARN` per request | Not client-caused refusals. Open Question 6 |
| H1, A1, C1 | Two `INFO` lines per request | Unchanged (Open Question 5) |
| H3, A4, C3 | `ERROR` | Unchanged |
| A2, A3 | Two `ERROR` lines | The `INFO` response line; no `ERROR` |
| A4 plus A2 | Three `ERROR` lines | One |
| C2 | Two `ERROR` lines per poll | The `INFO` response line |
| H4 | Two `ERROR` lines | One `ERROR` line (rule 8) |

## Maintainer Decisions (2026-12-14)

The maintainer answered the open questions one at a time in the session of this issue on
2026-12-14. The numbers are those of [Open Questions](#open-questions-for-the-maintainer).

### The principle

Stated by the maintainer while answering question 5, condensed from his words:

- The project does not promote using logs to capture data, at least by default: it has a
  performance cost and a security cost (spam).
- Logs are for operators to detect evident problems easily. Data is read from the metrics
  endpoint; the deployer demo ships sample configurations for Prometheus and Grafana.
- The information present in the logs must also be available in the metrics. Removing a log
  record whose data is not available by other means reduces observability, which is crucial in
  this project.
- A line can move to `DEBUG` before its metric exists: an operator who needs the data changes the
  level, and returns to a less verbose level once the metric is added.

### The answers

| Q | Decision | Differs from the recommendation? |
| --- | --- | --- |
| 1 | **Option D**: a client-caused refusal is logged at `DEBUG` and counted | No |
| 2 | **Yes**: the UDP connection-id error (U1) goes from `WARN` to `DEBUG`. This reverses #1447 | No |
| 3 | **Now**: the level goes down before the counters carry the reason. The missing metrics are listed in the ADR and covered by the follow-up drafts, and `docs/logging.md` ("Changes in 4.0.0") names the lines that moved and how to get them back | No |
| 4 | **Yes**: a refusal by policy (torrent not whitelisted, key, API token) is logged at `DEBUG` like a malformed request. Reason: a visible line adds noise for operators and opens the door to spam. **Added requirement:** policy refusals get their own counters, because they help maintainers find bugs in the application | Adds the counters |
| 5 | The access lines of the **HTTP tracker and the health check API go to `DEBUG` now**; their metrics (requests by status, latency) follow. The **REST API keeps its access lines at `INFO` only for a request that passed authentication**: they are the record of admin actions, which no counter can carry. A request with no token or a wrong token is a policy refusal (question 4) | **Yes.** The recommendation kept all three at `INFO` |
| 6 | **Yes**: the per-request `WARN` lines that are not refusals (U7, U8) are in the ADR and are fixed in the UDP follow-up. Rule: a condition that repeats per request is reported as a state and a counter, not as a line per request. U7 goes to `DEBUG` (its counter exists); U8 goes to `DEBUG`, loses the payload and gets a counter. Whether one `WARN` at the state change (the ring first fills) replaces them is for the follow-up draft | No |
| 7 | **Yes**: EPIC #2411 gets an inventory entry for log flooding (A9), added by this issue together with these answers | No |
| 8 | This issue delivers **the plan and the ADR, not the code**, in this order: these answers; the runtime check M1; a draft EPIC with its sub-issue drafts; the ADR last. All code and counters go in the new EPIC. This issue is not the EPIC | **Yes.** The recommendation wrote the ADR before the drafts and named two follow-up issues |
| 9 | **Yes, proceed** without waiting for `da2ce7`. He can review the pull requests | No |

### Later decision (2026-12-15): the counters are split out

Given by the maintainer in the session of this issue on 2026-12-15, as the answer to Open Question 1
of the draft EPIC [`request-log-levels`](../../drafts/request-log-levels/EPIC.md) (do the refusal
counters wait for the error-event contract?).

- **The work is split.** The new EPIC changes log levels only. The counters are created in
  follow-up issues, after the error-event contract is defined (draft EPIC
  [`generalize-error-events`](../../drafts/generalize-error-events/EPIC.md)).
- **The counters are not planned for 4.0.0.** His reason: the release of 4.0.0 is taking too long,
  so he limits what enters it. Bugs go before new features. A new feature enters only when it is
  easy to implement and leaving it out would need a breaking change later. The counters may need a
  breaking change later, but they are not easy to implement.
- This narrows decisions 1, 4 and 6 for the EPIC: the lines move to `DEBUG` now, and "counted" is
  the follow-up. Decision 3 and the principle already allow a line to leave the default log before
  its metric exists.
- It differs from the draft's recommendation, which was to write the contract together with the
  refusal counters inside the EPIC.

The session applied it like this, for his review in pull request 3276: the two metric sub-issues
became the follow-up drafts
[`request-refusal-counters`](../../drafts/request-refusal-counters/ISSUE.md) and
[`http-request-metrics`](../../drafts/http-request-metrics/ISSUE.md); the failed-send counter of
row U8 moved to the first of them, because it also needs a new event; the HTTP request metrics do
not need the contract but are a new feature, so they are left out of 4.0.0 as well.

### What the decisions change in the recommendation

- **Rule 1** ("`INFO`: ... the access line of a server that has one") now holds only for the REST
  API, and only for an authenticated request.
- **Rule 4** ("a refusal is counted") gains policy refusals as counters of their own.
- **A new rule** comes from question 6: a condition that repeats per request is a state and a
  counter.
- **A new rule** comes from the principle: a line leaves the default output only if its data is,
  or is planned to be, in the metrics; the ADR lists each metric still missing.
- In the table "What the recommendation would change": rows H1 and C1 go to `DEBUG`; row A1 stays
  `INFO` only after authentication; rows U7 and U8 go to `DEBUG`.
- In "Tests that assert on log lines": tests that match an access line of the HTTP tracker or the
  health check API were not counted there and have to be found by the Axum sub-issue.

### Metrics that are missing today

Each line that moves to `DEBUG` names the metric that carries its data. These do not exist yet:

| Data | Lines that carry it today | Metric today |
| --- | --- | --- |
| The reason of a refused UDP request | U1, U2 | `udp_tracker_server_errors_total` has no reason label |
| A refused HTTP tracker request, by reason | H1 (not visible there either) | None |
| A policy refusal (not whitelisted, key, API token) | U2, U4, H2, A2 | None |
| HTTP tracker requests by status, and latency | H1 | A request count only |
| Health check API requests by status, and latency | C1 | None |
| REST API requests by status, and latency | A1 | None |
| A reply that could not be sent | U8 | None |

The draft [`inbound-rejection-counter`](../../drafts/inbound-rejection-counter/ISSUE.md) covers
malformed values only, so the new EPIC has to say which of these it owns and which that draft owns.

Since the decision of 2026-12-15 the new EPIC owns none of them: the follow-up drafts
`request-refusal-counters` (rows 1 to 3 and the last) and `http-request-metrics` (rows 4 to 6) do.

## Effects on Existing Documents and Tests

### Documents that defer to this issue

| Document | What it says | Effect of the recommended decision |
| --- | --- | --- |
| ADR [`20261125175726`](../../../adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md), rule 7 | "Bad requests and refusals keep their current logging. Their log levels are issue #1166." | Amended in place (per [`20261211161701`](../../../adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md)): the sentence points to the new ADR. Rule 7 itself is kept and reused |
| ADR [`20261111170611`](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md), rule 5 | Count rejections; "a rate-limited log" where a metric is not feasible | No change. The new ADR links it |
| Draft [`inbound-rejection-counter`](../../drafts/inbound-rejection-counter/ISSUE.md) | "Logging changes" are out of scope. Its client-family design says "a maintainer who needs the version has the existing request logs" | Stays out of scope. That sentence has to be rechecked when the draft is completed: after the decision the UDP line is at `DEBUG` |
| EPIC [#2387](../../open/2387-review-tracker-lifecycle-logs/EPIC.md) and its drafts SI-2, SI-14 and SI-19 | "Levels of request-handling logs ... Issue #1166 covers them"; D9 covers lifecycle lines only | No conflict: the new ADR takes D9's table as its base. The level table that SI-2 planned for `docs/logging.md` is on `develop` (checked on 2026-12-22), so this issue adds the request levels next to it |
| Issue #3205, specification [`3205-announce-event-paused-bep-21`](../../open/3205-announce-event-paused-bep-21/ISSUE.md) | Carries the refused UDP event number in the error value, adds no line, leaves the level to #1166 | The number is then in a `DEBUG` line and in the error event. Its Open Question about reading the number from logs needs `debug` or a counter; its owner is told when the decision is made |
| Issue #1448 (GitHub only; EPIC #3194 plans its copied spec) | `Invalid announce event` and `Invalid action` noise at `ERROR` | The decision is its answer. It can close with the code change, not with the ADR |
| Specification [`1447`](../1447-change-logging-threshold-connection-id-error/ISSUE.md) (closed) | Connection-id errors at `WARN`, because "the log remains the primary observability channel" | Reversed for U1 if Open Question 2 is answered "yes". The closed spec is history and is not edited; the new ADR says so |
| EPIC [#3194](../../open/3194-sync-missing-issue-specs/EPIC.md), batch 7 | Lists #1166 for a copied, not reviewed spec | This specification is that spec. The batch session skips #1166 by the EPIC's own rule ("does not write a duplicate spec"). No edit to the EPIC by this issue |
| Specification [`3121`](../../open/3121-db-unreachable-request-wait/ISSUE.md), closed [`3000`](../3000-2993-si-b-client-error-text-policy/ISSUE.md) | Name #1166 as related or out of scope | No change |
| `docs/logging.md` | Suggests `select(.level == "WARN" or .level == "ERROR")` to read the log | Gains a short section on request levels, and that query becomes useful |

EPIC [#2411](../../open/2411-spam-and-abuse-resistance/EPIC.md) (spam and abuse resistance) has no
inventory entry for log flooding. **It should get one** (for example "A9: a refused request writes a
log line, so a client controls the volume of the log", affected: UDP tracker mainly; status:
confirmed by code reading at `8d788161f`, effect on disk not measured; mitigation: this issue). When
this was written it was Open Question 7; the maintainer said yes on 2026-12-14 and the entry was
added as A9.

### Tests that assert on log lines

The tests follow the explicit-identifier ADR
([`20260826124959`](../../../adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md);
issues #1150, #1152 and #1164, all closed): each one matches a line by a value the test chose (a
request id, a transaction id, an info hash) plus the level and the target. That ADR is not changed.
What changes is which level they expect:

| Test location | Asserts today | Under the recommendation |
| --- | --- | --- |
| `packages/udp-server/tests/server/contract.rs:498` | `WARN`, `UDP TRACKER`, the transaction id, for a bad connection id | No line at `WARN` or above for that transaction id (if Open Question 2 is "yes") |
| `packages/axum-http-server/tests/server/v1/contract/configured_as_whitelisted.rs:42`, `:132` | `ERROR`, the info hash, "is not whitelisted" | No `ERROR` line with that info hash |
| `packages/axum-rest-api-server/tests/server/v1/contract/authentication.rs` (5 assertions), `context/auth_key.rs` (11), `context/whitelist.rs` (7), `context/torrent.rs` (4), `context/stats.rs` (2) | `ERROR`, `API`, the request id. Each has to be read to see whether its `500` is the caller's mistake or a failure inside the tracker | For a caller's mistake: no `ERROR` line with that request id. For an internal failure: exactly the rule-7 line |

Two limits of the test helper matter for the implementation, and belong in its specification:

- The helper (`packages/test-helpers/src/logging.rs`) answers "is there a line with these words",
  over a bounded shared buffer. "There is **no** `ERROR` line for this request id" is a new kind of
  assertion: it can pass because the line was pushed out of the buffer. It needs a design (for
  example asserting the `INFO` response line of the same request first).
- The buffer holds what the test subscriber's threshold lets through. A test that wants to assert
  the `DEBUG` line needs that threshold checked.

## External Evidence

Read from source on 2026-12-14 at the commits named; nothing was built or run. The three trackers
were read by a research agent from shallow clones; three of its claims (marked ✔) were read a
second time from the raw files at the same commits.

| Tracker | Commit | Log line per refused client request | Counted | Bad UDP packet |
| --- | --- | --- | --- | --- |
| [opentracker](https://erdgeist.org/gitweb/opentracker/) (C) | `952da5949f677e932f2a48a5474210df571472fb` | None in a default build. The only one is a debug print to stderr behind the build flag `_DEBUG_HTTPERROR`, which the `Makefile` leaves commented out (`src/ot_http.c`, `http_issue_error`) | Yes: HTTP failures per status code (`EVENT_FAILED`), UDP connection-id mismatches (its own event), both in `src/ot_stats.c` | Short packet, unknown action, bad connect: dropped with no reply (`src/ot_udp.c`, `handle_udp6`). It does not validate the announce event |
| [chihaya](https://github.com/chihaya/chihaya/tree/878b42edf8e8702dee3c7f21a5eeb3a08cbdd4f2) (Go) | `878b42edf8e8702dee3c7f21a5eeb3a08cbdd4f2` | None. A `ClientError` is a type of its own (`bittorrent/bittorrent.go`); `WriteError` sends its text to the client and logs nothing, and logs any other error with `slog.Error("http: internal error", ...)` ✔ ([`frontend/http/writer.go`](https://github.com/chihaya/chihaya/blob/878b42edf8e8702dee3c7f21a5eeb3a08cbdd4f2/frontend/http/writer.go)) | Yes: the response-duration histogram has an `error` label with the client error text (`frontend/http/prometheus.go`, `frontend/udp/prometheus.go`) | A packet under 16 bytes gets no reply; the comment says "We explicitly return nothing in case this is a DoS attempt." ✔ ([`frontend/udp/frontend.go`](https://github.com/chihaya/chihaya/blob/878b42edf8e8702dee3c7f21a5eeb3a08cbdd4f2/frontend/udp/frontend.go)) |
| [aquatic](https://github.com/greatest-ape/aquatic/tree/a2ddc4b323c5aaf844ce32b655b0ffc8c4836cde) (Rust) | `a2ddc4b323c5aaf844ce32b655b0ffc8c4836cde` | At `debug` only: `::log::debug!("request parse error (sent error response): ...")`, and the same for "didn't send error response" and for source port zero ✔ ([`crates/udp/src/workers/socket/mio/socket.rs`](https://github.com/greatest-ape/aquatic/blob/a2ddc4b323c5aaf844ce32b655b0ffc8c4836cde/crates/udp/src/workers/socket/mio/socket.rs)); HTTP parse failure at `debug` (`crates/http/src/workers/socket/connection.rs`) | Partly: error responses sent (`aquatic_responses_total{type="error"}`), no counter for packets that do not parse | A parsed announce or scrape with an invalid connection id gets no reply and no log (`crates/udp/src/workers/socket/mio/mod.rs`, `handle_request`) |

None of the three rate-limits a log line on these paths.

Two references outside trackers:

- nginx logs "client sent invalid request" at `info`
  ([`src/http/ngx_http_request.c`](https://github.com/nginx/nginx/blob/400586369b5553e3139a6cc5e7da6dff48d54ddb/src/http/ngx_http_request.c#L1239)),
  and its `error_log` level defaults to `error`
  ([documentation](https://nginx.org/en/docs/ngx_core_module.html#error_log)), so the line is off by
  default.
- The OpenTelemetry HTTP conventions leave the status of a server span unset for a `4xx`
  ([HTTP spans](https://opentelemetry.io/docs/specs/semconv/http/http-spans/)): a client error is
  not a server error.

What could not be verified:

- Line numbers in opentracker (its web view was not opened per line) and whether its UDP path
  replies to a torrent that is not on its access list.
- aquatic's default log level, and whether its HTTP side counts error responses.
- Whether chihaya's optional middleware logs a rejection (only its main paths were read).
- What any of them does in production deployments: this is source reading, not operator practice.
- What other trackers' tolerance or silence means for clients. Under the inbound-values ADR,
  another tracker's behaviour is not evidence about clients; here it is evidence only that
  "count, do not log above debug" is the common practice.

## Scope

### In Scope

Set by decision 8. In this order:

- This specification: the inventory, the options, the recommendation and the decisions.
- The inventory entry for log flooding in EPIC #2411 (decision 7).
- The runtime check of the inventory (scenario M1).
- A draft EPIC in `docs/issues/drafts/` with its sub-issue drafts, for all the code and the
  counters the decisions ask for. The GitHub issues are created after the maintainer approves the
  drafts.
- Last, a root ADR in `docs/adrs/` with the decisions as rules, its index row, the amendment of
  the one sentence in rule 7 of the client error text ADR, and a section on request levels in
  `docs/logging.md`. It is written after the drafts because writing them may change a rule; once
  merged it is amended in place
  ([`20261211161701`](../../../adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md)).

### Out of Scope

- **Any code change, in this issue.** The level changes, the removal of `err` on `authorize`, the
  counters and the test changes belong to the new EPIC.
- Being the EPIC: this issue closes when the ADR and the drafts are delivered.
- The status codes of the REST API (`500` for the caller's mistake): issue #144, API v2.
- Lifecycle lines: EPIC #2387.
- A per-target log threshold (`trace_filter` is one level for the process).
- Rate limiting of requests and banning: EPIC #2411.
- Editing EPIC #3194 or the specification of #3205.

## Architectural Decisions

- Related ADRs: the four linked in [How the options fit](#how-the-options-fit-the-existing-decisions),
  and the explicit-identifier ADR for tests.
- ADR created: [`20261222181317`](../../../adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md), "Choose the Log Level of a Request by Who Has to
  Act" (the working title was "Log a refused request by its cause: client-caused refusals are counted
  and logged at debug"; the decisions also cover access lines and failures), root placement in `docs/adrs/` because it binds four server packages
  and `tracker-core`.
- ADR amended: `20261125175726`, one sentence of rule 7.

## Design and Ownership Review

Not applicable: the issue delivers documents.

## Bug-Fix Process

Not applicable to this issue: it records a decision. Finding 1 (a client controls the volume of the
log) and Case 2 of the issue (`ERROR` for expected API behaviour) are defects in substance; the
follow-up specifications of T4 that change the code carry the `fix-bug` sections.

## Regression Test Strategy

Not applicable to this issue. For the follow-ups: one test per server that sends a client-caused
bad request with a chosen identifier and asserts that no line at `WARN` or `ERROR` carries it, with
the helper limits named in [Tests](#tests-that-assert-on-log-lines).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Write this specification | Inventory read at `8d788161f`; spec-only pull request 3262 |
| T2 | DONE | Maintainer answers the open questions | Answered on 2026-12-14; recorded in [Maintainer Decisions](#maintainer-decisions-2026-12-14) and Decision History, with the A9 entry in EPIC #2411, in one pull request |
| T3 | DONE | Run the inventory check (M1) | Run on 2026-12-14: [manual-verification-evidence.md](manual-verification-evidence.md). Nine rows confirmed, none wrong, one row added (C5). Rows that need a fault or a load were not run |
| T4 | DONE | Draft the EPIC and its sub-issues | Drafted on 2026-12-14, waiting for the maintainer's review: the draft EPIC [`request-log-levels`](../../drafts/request-log-levels/EPIC.md) with eight sub-issue drafts beside it (`request-log-levels-si-1` to `si-8`): the whitelist refusal in `tracker-core` (U4, H2); the UDP error handler (U1 to U3); the UDP per-request warnings and the failed-send counter (U7, U8); the access lines of the HTTP tracker and the health check API (H1, H4, H5, C1, C2, C5); the REST API (A1 to A4); the refusal counters; the request metrics of the three HTTP services; the close-out. The EPIC has seven open questions for the maintainer. On 2026-12-15 he answered the first: the counters are split out, so the EPIC has six sub-issues (levels only, `si-1` to `si-6`) and the two metric drafts are follow-ups (`request-refusal-counters`, `http-request-metrics`). On 2026-12-22 a third follow-up was added (`repeated-request-timeout-warning`), and pull request 3276 merged the drafts. Depends on T3 |
| T5 | DONE | Write the ADR | The ADR file, its index row, the amended sentence in `20261125175726`, the `docs/logging.md` section; `linter all`. Reviewed together with the drafts of T4. Verified by reading each rule against the inventory rows. Depends on T4 |
| T6 | DONE | Tell the owners of the documents that defer | A line to the session or the specification of #3205, #1448 and the `inbound-rejection-counter` draft. Depends on T5 |

Strategy: progressive, because each step needs the maintainer's word on the one before it (the
decision, then the ADR text, then the follow-up scopes).

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | This specification | One signed commit; review fixes in later commits |
| T2 | The decisions in this specification; the A9 entry in EPIC #2411 | One commit for each file |
| T3 | `manual-verification-evidence.md`, and inventory corrections if any | One commit for the evidence; one for corrections |
| T4 | Each draft specification | One commit per draft |
| T5 | The ADR, the index row, the amended sentence, the `docs/logging.md` section | One commit for the ADR and index; one for each other document |
| T6 | One progress-log line in the specification of #3205 and one in the `inbound-rejection-counter` draft (planned as no file change) | One commit |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec written in `docs/issues/open/1166-review-tracing-levels/ISSUE.md` (the issue exists, so it did not pass through `drafts/`)
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue exists (#1166, 2024-12-26)
- [x] Spec-only PR merged into `develop` before the ADR (pull request 3262, 2026-12-14)
- [x] Open questions answered and recorded
- [x] Inventory checked on a running tracker (M1)
- [x] EPIC and sub-issue specifications drafted (pull request 3276, merged on 2026-12-22)
- [x] ADR written and merged (pull request 3331, merged on 2026-12-24)
- [x] Automatic verification completed (`linter all`)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-14 11:40 UTC - Claude Code (Claude Fable 5.2) - Wrote the specification: inventory of the four servers read at `develop` `8d788161f` (not run), seven options with a recommendation (D), effects on the documents that defer to #1166 and on the log tests, external evidence from opentracker, chihaya and aquatic, and the open questions. Found one log site the brief did not name: `#[instrument(err)]` on `WhitelistAuthorization::authorize`, which logs a whitelist refusal at `ERROR` for UDP and HTTP. - `packages/tracker-core/src/whitelist/authorization.rs:48`
- 2026-12-14 11:53 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only pull request 3262 from `josecelano-bot:1166-review-tracing-levels-spec`, with `Related to` issue 1166 and no closing keyword. - PR 3262
- 2026-12-14 15:54 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's answers to the nine open questions (given one at a time in this session on 2026-12-14) in Maintainer Decisions and Decision History; changed the scope and the plan to decision 8 (runtime check, draft EPIC with sub-issues, ADR last); added entry A9 to EPIC 2411 (decision 7). The spec pull request 3262 has the maintainer's `ACK` on its head, so these changes are in a second pull request. - `docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md`
- 2026-12-14 15:58 UTC - Claude Code (Claude Fable 5.2) - Ran M1 on a tracker built from `develop` `8d788161f` with the default threshold: rows U1, U2, U4, H1, H2, A1, A2, C1 and C2 behave as the inventory says. Found row C5: one health check poll writes six `INFO` records, because its probes go through the access lines of the HTTP tracker and the REST API. T3 done. - `manual-verification-evidence.md` section V1
- 2026-12-14 16:27 UTC - Claude Code (Claude Fable 5.2) - Correction to the entry of 15:54: the decisions, the EPIC 2411 entry and the M1 evidence are not in a second pull request. The maintainer chose to have them pushed to pull request 3262, which makes his `ACK` on its earlier head stale. - PR 3262
- 2026-12-14 18:03 UTC - Claude Code (Claude Fable 5.2) - Pull request 3262 was merged (17:53 UTC) and a comment on issue 1166 points to this specification. Drafted the EPIC `request-log-levels` and its eight sub-issue drafts in `docs/issues/drafts/` (T4). Not approved yet; no GitHub issue created. - `docs/issues/drafts/request-log-levels/EPIC.md`, <https://github.com/torrust/torrust-tracker/issues/1166#issuecomment-7708725285>
- 2026-12-14 18:20 UTC - Claude Code (Claude Fable 5.2) - Review round 1 of pull request 3276 (CodeRabbit): the commands of section V1 of the evidence file are now complete (the full `info_hash`, the committed script path, the `curl` flags written out). What was run is unchanged. - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-14 18:41 UTC - Claude Code (Claude Fable 5.2) - Review round 2 of pull request 3276 (CodeRabbit) found a case the inventory missed: a scrape calls `authorize` once per info hash, so a scrape with N info hashes that are not whitelisted writes N `ERROR` lines although it succeeds. Added as row U11 (read in the code, not run); the draft SI-1 covers it. Also: the evidence file says the UDP script runs from the repository root. - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-15 12:51 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's decision of 2026-12-15 (given in this session): the counters are split out of the draft EPIC and are not planned for 4.0.0. Changed the drafts to match: six sub-issues for the levels, two follow-up drafts for the metrics. Six of the EPIC's open questions remain: three moved to the follow-up drafts, three are still to answer. - `docs/issues/drafts/request-log-levels/EPIC.md`
- 2026-12-15 13:04 UTC - Claude Code (Claude Opus 5.5) - Review round 3 of pull request 3276 (CodeRabbit, finding F16): AC6 accepts the two follow-up drafts as the owners of the missing metrics, after the decision of 2026-12-15. - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-15 16:19 UTC - Claude Code (Claude Opus 5.5) - Recorded the maintainer's answer to Open Question 6 of the draft EPIC (given in this session): the access lines of the public health route of the REST API go to `DEBUG`. Question 7 is still to answer. - `docs/issues/drafts/request-log-levels/EPIC.md`
- 2026-12-15 16:54 UTC - Claude Code (Claude Opus 5.5) - Recorded the maintainer's answer to Open Question 7 of the draft EPIC (given in this session): the `DEBUG` response line of the HTTP tracker gets the reason of a refusal (SI-4). No question of the draft EPIC is open. - `docs/issues/drafts/request-log-levels/EPIC.md`
- 2026-12-22 16:21 UTC - Claude Code (Claude Opus 5.6) - Review round 6 of pull request 3276 (da2ce7, finding F19) corrected row H5: a request over the handler timeout has no `response` line, because the timeout layer is outside the trace layer. Read in the code, not run. The drafts SI-1 to SI-5 now carry the `fix-bug` sections that this specification promises (finding F23). - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-22 16:51 UTC - Claude Code (Claude Opus 5.6) - The maintainer pointed out that many timeouts in a short time can be a malfunction and not only load, and decided that detecting it is a future improvement that must not hold back 4.0.0. Recorded in the Decision History; new draft. - `docs/issues/drafts/repeated-request-timeout-warning/ISSUE.md`
- 2026-12-22 16:54 UTC - Claude Code (Claude Opus 5.6) - Recorded that the maintainer confirmed three points of review round 6 of pull request 3276 (Decision History). The entry of 16:21 did not say that the row about EPIC #2387 in "Documents that defer to this issue" also changed on 2026-12-22: the level table of `docs/logging.md` is on `develop` (finding F37 of review round 7).
- 2026-12-22 18:13 UTC - Claude Code (Claude Opus 5.6) - Pull request 3276 was merged (18:10 UTC), so T4 is done. Wrote the ADR (T5) with its index row, the amended sentence in `20261125175726`, the section "Levels of request lines" in `docs/logging.md` and a pointer in the skill `structured-runtime-logging`. Two points the decisions did not settle are proposed in the ADR for the maintainer to review: a failure inside the tracker keeps one `ERROR` line per request even when it repeats (rule 8), and the `Handling Packets` line keeps the raw packet at `DEBUG` (the question SI-3 left to the ADR). AC8 was done on 2026-12-14 and is now ticked. AC3 waits for scenario M2, and T6 for the merge of the ADR. - `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md`
- 2026-12-22 18:58 UTC - Claude Code (Claude Opus 5.6) - Review round 1 of pull request 3331 (da2ce7, approved, nine findings). Added inventory row A5. The author had ticked AC2, AC4, AC5, AC6, AC8 and AC9, which is for a reviewer to do; da2ce7 checked the six and found them met, and the evidence rows now say so. The answers to the points the ADR proposes are still to come from the maintainer.
- 2026-12-22 20:13 UTC - Claude Code (Claude Opus 5.6) - The maintainer answered, in the session of this issue, the two points the ADR proposed and a third one that the review of pull request 3331 raised. They are three new rows of the Decision History, and the ADR no longer leaves the `Handling Packets` line undecided. Finding 3 of the review is fixed with this.
- 2026-12-22 20:42 UTC - Claude Code (Claude Opus 5.6) - Review round 2 of pull request 3331 (da2ce7, a comment, four findings): `docs/logging.md` says which refusals `debug` does not show, the ADR names the HTTP scrape without a valid key, and the draft SI-5 is corrected.
- 2026-12-23 09:13 UTC - Claude Code (Claude Opus 5.6) - Review round 3 of pull request 3331 (Greptile, one finding): rule 6 of the ADR states its exception for the probe jobs of a health check, which keeps what the code does.
- 2026-12-23 09:32 UTC - Claude Code (Claude Opus 5.6) - Review round 4 of pull request 3331 (CodeRabbit, seven findings): the ADR names the `panic` record of a probe job, `docs/logging.md` has the health check exception and the style its command needs, and the drafts SI-4 and SI-5 are completed.
- 2026-12-23 16:26 UTC - Claude Code (Claude Opus 5.6) - Review round 5 of pull request 3331 (da2ce7, approved, five findings; the maintainer asked in the session to fix them in the same pull request): inventory row C4 names the two warnings of the UDP probe and its silent timeout, which gets a `WARN` by rule 8 in the draft SI-4; rule 6 of the ADR counts per failure, so the probe jobs are not an exception, which corrects the two entries before this one; `docs/logging.md` says how to search a `pretty` log.
- 2026-12-23 20:55 UTC - Claude Code (Claude Opus 5.6) - Review round 6 of pull request 3331 (CodeRabbit, one finding; da2ce7, approved, four findings). The maintainer confirmed the `WARN` of a UDP tracker that does not reply to its health probe in time (Decision History), so the ADR and the draft SI-4 no longer disagree on whether it is settled. The scope and the affected code of the ADR name the UDP probe, and the drafts SI-4, SI-6 and the draft EPIC are corrected.
- 2026-12-24 12:12 UTC - Claude Code (Claude Opus 5.6) - Pull request 3331 was merged (12:11 UTC), which closed this issue. Ran M2: the ADR names each of the 26 inventory rows (AC3). T6 (AC7): the decision is now in the progress log of the specification of #3205 and of the draft `inbound-rejection-counter`. Issue #1448 has no specification; its author and assignee is the maintainer, who took the decision, so nothing was posted there, and the draft SI-6 of the EPIC `request-log-levels` handles its closing. No retrospective: see Implementation Completion Review. Moved this folder to `docs/issues/closed/`. - `manual-verification-evidence.md` section V2
- 2026-12-24 12:18 UTC - Claude Code (Claude Opus 5.6) - Correction to the entry of 12:12: issue #1448 closes with the draft SI-2 (table of sub-issues of the draft EPIC), not SI-6. - `docs/issues/drafts/request-log-levels/EPIC.md`

## Acceptance Criteria

The boxes of AC3 and AC7 are open because no reviewer check of them is recorded. The table in
Acceptance Verification has the author's evidence.

- [x] AC1: The maintainer's answer to each open question is recorded in Decision History with its date.
- [x] AC2: A root ADR states, for a request refused because of the client, for a failure inside the tracker and for an expected state, at which level each of the four servers logs it and whether it logs it at all; each rule names its reason and the alternatives of this specification it rejects.
- [ ] AC3: Every row of the inventory (U1 to U11, H1 to H5, A1 to A5, C1 to C5) is either changed by a rule of the ADR, kept by a rule of the ADR, or named in the ADR as outside it.
- [x] AC4: Rule 7 of ADR `20261125175726` no longer defers to issue #1166: its sentence links the new ADR, with an amendment entry.
- [x] AC5: `docs/logging.md` says what each level means for a request and how to see the line of a refused request.
- [x] AC6: A draft EPIC exists with a draft sub-issue for each code change the decisions ask for, with the tests each one changes, and each missing metric has a draft that owns it: since the decision of 2026-12-15, the follow-up drafts `request-refusal-counters` and `http-request-metrics`.
- [ ] AC7: The owners of #3205, #1448 and the `inbound-rejection-counter` draft were told the decision, and the progress log records it.
- [x] AC8: EPIC #2411 has an inventory entry for log flooding.
- [x] AC9: The ADR lists every metric that is still missing for a line it moves out of the default output.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all` (markdown, cspell, links). No Rust code changes, so no test run is required by this
  issue.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | The inventory matches the running tracker, before the ADR is written | Run the tracker from `develop` with the default configuration plus a listed (whitelist) mode; send with the tracker client or `nc`/`curl`: a UDP packet with an invalid action, a UDP announce with a zero connection id, a UDP and an HTTP announce for a torrent that is not whitelisted, an HTTP announce without `info_hash`, a REST API request without a token, a health check request while the tracker stops; read the JSON records | The level and the number of lines of rows U1, U2, U4, H1, H2, A2 and C2 are as the inventory says. A difference is recorded and the inventory corrected before T3 | DONE | `manual-verification-evidence.md` section V1 |
| M2 | The ADR covers the inventory | Read the merged ADR beside the inventory tables | Each row is changed, kept or excluded by name (AC3) | DONE | `manual-verification-evidence.md` section V2 |

Notes:

- M1 exists because this specification read the code and did not run it. It is task T3, before
  the drafts and the ADR.
- Record the toolchain (`rustc --version`) with the M1 commands.

### Disposable Verification Scripts

One, written for M1: `evidence/m1-send-udp.py`, 20 lines of Python that send five UDP packets
(an invalid action, a zero connection id, a connect, an announce for a torrent that is not
whitelisted, an invalid announce event) and print the replies.

- Why temporary automation and not a maintained Rust test: M1 checks what a running tracker writes
  to its log today, once, before a decision; the maintained tests come with the code changes of the
  new EPIC, which assert the new levels.
- Why Python and not Rust: the tracker client builds only well-formed requests, so it cannot send
  these packets; a Rust sender would need a crate and a build for 20 lines used once.
- Owner and removal: this issue keeps it as evidence of the run; it is not run by any check and is
  not to be reused as a test.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | DONE | [Maintainer Decisions](#maintainer-decisions-2026-12-14); Decision History row of 2026-12-14 |
| AC2 | DONE | Rules 1 to 9 of the ADR, each with its reason and, where this specification has one, the alternative it rejects. Verified by da2ce7 in review 6466529890 of pull request 3331 |
| AC3 | DONE | Scenario M2: section V2 of [manual-verification-evidence.md](manual-verification-evidence.md). Read by the author; no reviewer check is recorded |
| AC4 | DONE | Rule 7 and the Amendments section of `20261125175726`. Verified by da2ce7 in the same review |
| AC5 | DONE | "Levels of request lines" in `docs/logging.md`. Verified by da2ce7 in the same review |
| AC6 | DONE | Pull request 3276: the draft EPIC `request-log-levels`, its six sub-issue drafts and the follow-up drafts. Verified by da2ce7 in the same review |
| AC7 | DONE | Progress Log, entries of 2026-12-24. No reviewer check is recorded |
| AC8 | DONE | Row A9 of `docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md`. Verified by da2ce7 in the same review |
| AC9 | DONE | Table of rule 9 of the ADR. Verified by da2ce7 in the same review |

## Risks and Trade-offs

- **The inventory was read, not run.** A span or a layer may add or hide a line that the code
  reading missed (U4 was found that way: it is an attribute, not a log call). Mitigation: M1 before
  the ADR. M1 ran on 2026-12-14 and confirmed the rows a plain request can reach; the rows that need
  a fault or a load (U3, U5 to U10, H3 to H5, A3, A4, C3, C4) are still read-only.
- **The operator loses the reason of a refusal at the default threshold.** The UDP counter has no
  reason label and the HTTP tracker counts no refusal. Mitigation: the reply tells the client the
  reason; the `DEBUG` line keeps everything; the counter drafts add the labels. The maintainer may
  prefer to order the work so the counters land first (Open Question 3).
- **`debug` is all-or-nothing.** Turning it on to see refusals also turns on every other `DEBUG`
  line, on a busy tracker a large volume. Mitigation: none in this issue; a per-target threshold is
  named as out of scope and could become its own issue.
- **An attack becomes quieter in the log.** A flood of bad packets or of wrong API tokens no longer
  shows as lines. Mitigation: it shows in the counters, which is where the issue wants it; the API
  token case has no counter today and is named in EPIC #2411.
- **A real failure classified as the client's is hidden.** Rule 8 keeps `ERROR` for anything the
  code does not classify, and the classification reuses the one the client error text ADR already
  tests.
- **Operators who alert on today's lines.** Someone may count `WARN` connection-id lines or `ERROR`
  API lines. Mitigation: the change is listed under "Changes in 4.0.0" in `docs/logging.md`.
- **Two EPICs touch the same lines.** #2387 SI-19 renames `latency_ms` in the same three
  `TraceLayer` blocks the Axum follow-up changes. Mitigation: T4 names the order in its drafts.
- **The interim at `DEBUG` becomes permanent.** Decision 3 lets a line leave the default output
  before its metric exists. If the counters are never built, operators keep a tracker that needs
  `debug` to show why requests are refused, and `debug` is all-or-nothing. Mitigation: the ADR lists
  each missing metric (AC9) and each has a follow-up draft that owns it (decision of 2026-12-15:
  after 4.0.0, so the interim is longer than this specification first assumed).
- **Assumption (confirmed on 2026-12-14):** the maintainer's position of 2024 still holds. The recommendation follows it; if
  he now prefers a visible line (option B or F), the inventory and the effects tables still apply
  and only the rules change.

## Decision History

| Date | Where | Decision | Reason given | Status |
| --- | --- | --- | --- | --- |
| 2024-12-26 | Issue #1166 | None. Position of the maintainer: `ERROR` only for what the sysadmin should investigate; bad use detected by metrics; `WARN` at most for the UDP connection-id case | Noise in the logs | Position, not a decision |
| 2025-04-14 | Issues #1447 and #1448 | #1447: connection-id errors go to `WARN`. #1448: other UDP parse errors reported at `ERROR`, no decision | The demo tracker's log was flooded; `WARN` kept because the log was the main way to observe connection-id problems | #1447 done; #1448 open |
| 2026-11-25 | ADR `20261125175726`, rule 7 | A failure inside the tracker writes one `ERROR` event with the request id; "bad requests and refusals keep their current logging. Their log levels are issue #1166" | Out of that ADR's scope | In force |
| 2026-12-14 | Session of issue #3205 | The maintainer recalled a decision not to log client-caused errors; none was found recorded. He agreed that #1166 is settled as an ADR, specification first, in its own session, with no implementation | The decision exists only as a position; documents lean on it | This specification |
| 2026-12-14 | Session of this issue, answers given one at a time | Option D for client-caused refusals, policy refusals included, with their own counters; the UDP connection-id error goes to `DEBUG`; levels go down now and the metrics follow; the access lines of the HTTP tracker and the health check API go to `DEBUG`, the REST API keeps `INFO` for authenticated requests only; U7 and U8 are in the ADR; EPIC #2411 gets entry A9; this issue delivers the plan (a draft EPIC with sub-issues) and the ADR last, no code; no wait for `da2ce7` | Logs are for detecting evident problems and metrics are for data; a line per request is noise for operators and an opening for spam; observability must not be reduced, so each moved line has, or gets, a metric | Decided. Details in [Maintainer Decisions](#maintainer-decisions-2026-12-14) |
| 2026-12-15 | Session of this issue, answer to Open Question 1 of the draft EPIC | The counters are split out of the new EPIC: it changes log levels only, and the counters are follow-up issues after the error-event contract, not planned for 4.0.0 | 4.0.0 is taking too long; bugs go before features; a feature enters only if it is easy and would need a breaking change later, and the counters are not easy | Decided. Details in [Later decision](#later-decision-2026-12-15-the-counters-are-split-out) |
| 2026-12-15 | Session of this issue, answer to Open Question 5 of the draft EPIC | The EPIC of the level changes is in 4.0.0; its sub-issues keep `p2` | It should be an easy change | Decided. Recorded in the draft EPIC, Open Questions |
| 2026-12-15 | Session of this issue, answer to Open Question 6 of the draft EPIC | The access lines of the public health route of the REST API go to `DEBUG` | The route needs no token (decision 5), and the health check API and external monitoring systems call it all the time (the old demo's hosting provider did it every minute), which is noise in the log | Decided. Recorded in the draft EPIC, Open Questions |
| 2026-12-15 | Session of this issue, answer to Open Question 7 of the draft EPIC | The `DEBUG` response line of the HTTP tracker says that a request was refused and why | A refused request answers `200`, so its lines look like those of a good request; without the reason, the detail of a refusal is not at `DEBUG` either | Decided. Recorded in the draft EPIC, Open Questions |
| 2026-12-22 | Session of this issue, on three points of review round 6 of pull request 3276 | Confirmed: a timed-out request writes one record below `WARN` (`DEBUG`, or `INFO` for an authenticated REST API request); an authenticated REST API request keeps its `INFO` lines whatever its status, unless the tracker failed; the UDP reply lines (U8, U9) gain the request id | He agreed with the three points as the session explained them | Decided. Recorded in the drafts SI-2 to SI-5 |
| 2026-12-22 | Session of this issue, about the level of a request timeout in the drafts | One timeout stays below `WARN`. A line that detects many timeouts in a short time is a future improvement, after 4.0.0, with its own draft [`repeated-request-timeout-warning`](../../drafts/repeated-request-timeout-warning/ISSUE.md) | Many timeouts in a short time can mean that something is not working, and not only high load (his example: new tables without indexes give slow queries on an idle server); but the improvement must not stop the release of 4.0.0 | Decided. Recorded in the draft EPIC, follow-up section |
| 2026-12-22 | Session of this issue, on three points of the ADR (review round 1 of pull request 3331) | While the database is down, every request that fails because of it writes its `ERROR` line (rule 8 of the ADR) | It may help to rebuild an inconsistent database, by knowing what was attempted. The session answered that the lines help to investigate but do not hold enough to rebuild from | Decided. Recorded in the ADR |
| 2026-12-22 | Session of this issue, on three points of the ADR (review round 1 of pull request 3331) | The `Handling Packets` line of the UDP server stays at `DEBUG` with the raw packet | He agreed with the proposal of the ADR | Decided. Recorded in the ADR |
| 2026-12-22 | Session of this issue, on three points of the ADR (review round 1 of pull request 3331) | An authenticated REST API request keeps its `INFO` access lines also when the tracker failed, next to the one `ERROR` line. This replaces "unless the tracker failed" in the row about review round 6 above | He chose it after seeing an example: the `ERROR` line has neither the method nor the path, so the access lines are the only record of what was attempted | Decided. Recorded in rule 5 of the ADR, the draft EPIC and the draft SI-5 |
| 2026-12-23 | Session of this issue, about the health probe of the UDP tracker (review rounds 5 and 6 of pull request 3331) | A UDP tracker that does not reply to its health probe in time writes a `WARN` line. Today it writes none | The session recommended it: the operator has to know, and the HTTP probes already warn when they cannot reach their service. His words: "Fix, WARN confirmed" | Decided. Recorded in rule 8 and row C4 of the ADR and in the draft SI-4 |

## Open Questions for the Maintainer

All nine were answered on 2026-12-14: see [Maintainer Decisions](#maintainer-decisions-2026-12-14).
The questions and their recommendations are kept as asked.

1. **Which option?** Recommended: D (`DEBUG` and count). The alternatives are in
   [Decision Options](#decision-options).
2. **Does the UDP connection-id error (U1) follow the same rule, going from `WARN` to `DEBUG`?**
   This reverses #1447. Recommended: yes. #1447 kept `WARN` because nothing else observed the case;
   the counter by client software and the ban counters exist now, and `WARN` per packet is the flood
   of finding 1 at a lower level.
3. **May the level go down before the counters carry the reason?** Recommended: yes (rule 4): the
   flood is a defect today, and the counters are separate drafts with their own dependencies
   (`inbound-rejection-counter` waits for the error-events contract).
4. **Is a refusal by policy (torrent not whitelisted, wrong key or token) a client-caused refusal
   like a malformed request?** Recommended: yes for the log level. An operator of a private tracker
   may want to see failed keys; that is a counter, and the API token case is already in EPIC #2411.
5. **Do the two `INFO` lines per request of the HTTP servers (H1, A1, C1) stay?** Recommended: yes
   for now, and say so in the ADR. They are an access log, they do not depend on the request being
   bad, and EPIC #2387 SI-19 already works on their fields. Their volume on a busy HTTP tracker is a
   fair question but a different one.
6. **Do the per-request `WARN` lines that are not refusals (U7 aborted request, U8 failed send)
   belong in this ADR?** Recommended: name them in the ADR as load and network cases, and decide
   them with the UDP follow-up (U7 has a counter; U8 prints the whole payload).
7. **Should EPIC #2411 get an inventory entry for log flooding**, and who adds it? Recommended:
   yes, added by that EPIC's coordinator or by T5 of this issue on the maintainer's word.
8. **Does #1166 deliver only the ADR and the drafts, with the code in follow-up issues** (as #2842
   did)? Recommended: yes, two follow-ups (UDP with `tracker-core`; the Axum request layers).
9. **Is `da2ce7`'s view still wanted before the ADR?** The issue asked him in 2024 and has no
   answer.

## Original Issue Text

Copied from GitHub issue #1166 (author `josecelano`, 2024-12-26, label "Question / Discussion", no
comments), unchanged except for Markdown layout and two typos in headings.

> Relates to: issue #1150
>
> I want to discuss how we use tracking levels, especially the `ERROR` level. I will explain 2
> cases, but this could be applied everywhere in the software.
>
> **Case 1.** Relates to: issue #1164
>
> When a BitTorrent clients send a wrong connection ID to the UDP tracker, we write an error into
> the logs:
>
> ```text
> 2024-12-26T16:36:47.110017Z ERROR UDP TRACKER: response error error=cookie value is expired: -0.00000000000000000004989914643359549, expected > 1735230886.1099956 remote_addr=127.0.0.1:34493 local_addr=127.0.0.1:34443 request_id=37145179-19a4-4dee-8de4-38bf78adb947 transaction_id=-1197696568
> ```
>
> **Case 2.** Relates to: issue #1152
>
> The tracker API returns a 500 in some cases, but that does not mean there was a server error.
> It's the expected API behavior. We want to fix that in the new major API version (issue #144).
>
> The logged line is like the following:
>
> ```text
> 2024-12-23T16:17:24.085791Z ERROR API: response failed classification=Status code: 500 Internal Server Error latency=0 ms
> ```
>
> That line is generated here: (the issue quotes the `on_response` and `on_failure` closures of the
> API's `TraceLayer`, which log at `ERROR` when `status_code.is_server_error()` and on a failure
> classification; today they are `packages/axum-rest-api-server/src/routes.rs:102` to `:148`.)
>
> I think we should NOT use the `ERROR` logging level in these two cases because:
>
> - It's the expected application behaviour.
> - Or the user did not use the application correctly.
>
> I would reserve the `ERROR` level for things the SysAdmin should investigate. Otherwise, we will
> add a lot of noise to the logs.
>
> There could be errors if the reason is there was something wrong in the code even when the
> request was well-formed.
>
> I would use the `WARNING` level only for the UDP case if we want to detect "bad" application use.
> However, I would do it via metrics instead of logs. For example, we might detect a non-normal
> number of "error with connection ID" responses and investigate it, but we first should assume
> it's just a harmful use of the application.
>
> In conclusion, reserve "ERROR" levels only for unexpected things the SysAdmin should investigate.
>
> What do you think @da2ce7?

The code block of the issue is summarized and not copied, because the code it quotes has changed;
the full text stays in the GitHub issue.

## Implementation Completion Review

After the ADR and the drafts are delivered, compare the result with this specification. Record
invalidated assumptions (M1 first), material changes to the rules, and reusable lessons.

- Retrospective: `Not needed`
- Review (2026-12-24 12:12 UTC): the issue delivered what decision 8 asks for, documents only: the decisions, the
  runtime check, the drafts and the ADR.
  - Assumptions that did not hold: the inventory of 2026-12-14 was not complete. The runtime check
    added row C5, and the reviews of pull requests 3276 and 3331 added U11 and A5 and corrected H5
    and C4. The rows the check ran were as written.
  - Changes to the plan: the counters are not in the EPIC (decision of 2026-12-15), and detecting
    repeated timeouts is a later improvement (decision of 2026-12-22).
  - No retrospective, because the reasons for each change are in the Decision History and in the review
    records of the two pull requests.

## References

- Related issues: #1166 (this issue), #1447 (connection-id errors to `WARN`, closed), #1448 (UDP
  parse-error noise, open), #1150, #1152 and #1164 (log assertions, closed), #144 (API v2), #2387
  (lifecycle logs EPIC), #2411 (spam and abuse EPIC), #2842 (inbound-values ADR), #2993 and #3000
  (client error text), #2766 (JSON logs), #2697 (health check during shutdown), #3205 (BEP 21
  `paused`), #3194 (legacy specs EPIC)
- Related ADRs: `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`,
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`,
  `docs/adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md`,
  `docs/adrs/20260727000000_events_are_objective_facts.md`,
  `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md`
- Operator documentation: `docs/logging.md`

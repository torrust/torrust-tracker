---
schema-version: 1
doc-type: issue
issue-type: feature
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/inbound-rejection-counter/ISSUE.md
branch: "docs/inbound-rejection-counter-spec"
related-pr: null
last-updated-utc: "2026-12-24 12:27"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20260727000000_events_are_objective_facts.md
    - docs/issues/drafts/generalize-error-events/EPIC.md
    - docs/issues/closed/1987-add-config-option-to-use-ip-from-announce-query-string/error-event-observability-analysis.md
    - docs/adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md
    - docs/benchmarking.md
    - .claude/skills/run-benchmarks/SKILL.md
    - docs/architecture/events.md
    - packages/udp-server/src/statistics/event/handler/error.rs
    - packages/udp-server/src/event.rs
    - packages/http-core/src/event.rs
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Count requests rejected for malformed inbound values and test UDP/HTTP parity per field

## Goal

Give operators a bounded rejection counter, labelled by delivery protocol, field and client family,
and give maintainers one parity test per field that pins the same accept/reject decision on UDP and
HTTP. Both are required by Agreement 5 and Agreement 7 of the
[inbound-tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
and neither exists.

## Background

### What the ADR asks for

- **Agreement 5:** "The tracker counts every request rejected for a malformed inbound value,
  labeled by delivery protocol, field and a bounded client family, so the number of affected real
  clients can be read before a tolerance is added." This first sentence has no log alternative.
  The second sentence, about the counter of each tolerance, is the one that says "emitted as an
  objective event" and allows "a rate-limited log" where a metric is not feasible. This spec still
  raises the rejection as an objective event, because the
  [Events ADR](../../../adrs/20260727000000_events_are_objective_facts.md) is how every counter of
  the tracker is fed, not because the first sentence says so.
- **Agreement 7:** "Each field has a parity test that sends the same values through both protocols
  up to the point where the request is accepted or refused, which includes the wire-to-domain
  conversion and not only the parser."
- Agreement 3 accepts as evidence for a tolerance either a named client and version that sends the
  value (an issue report, a packet capture, or the client's source) or this rejection metric, so
  without the metric the evidence rule can only be met case by case from reports, captures or
  client source code.

Task T4 of #2842 asked for one follow-up issue per leniency (announce `port = 0`, `num_want`, the
HTTP `ip` parameter, the scrape info-hash cap, byte counts). Those are handled in their own issues;
this issue is the cross-cutting item that no inventory row owns.

### Verification against `torrust/develop` (2026-12-02, `7db78c6a5`)

| Claim                                              | Result                                                                                                                                                                                                                                                                                                                                                                                         |
| -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| No rejection counter by field exists               | Confirmed. The rejection-related metrics are `udp_tracker_server_errors_total` (labels: connection context and `request_kind`; no field, no client), `udp_tracker_server_connection_id_errors_total` (cookie errors only), `udp_tracker_server_requests_banned_total`, `udp_tracker_server_ips_banned_total`, `udp_tracker_server_requests_discarded_total` (source port zero in the receive loop or a local connection ID service failure in the handler) and `udp_tracker_server_responses_sent_total` with `result="error"`. None of them names a field. The HTTP side (`http-core`) has only `http_tracker_core_requests_received_total` and no error metric at all. |
| The UDP error event cannot say which field         | Confirmed. `ErrorKind` has `RequestParse(String)`, `BadRequest(String)` and similar variants that carry a formatted message, not a bounded field/reason.                                                                                                                                                                                                                                       |
| HTTP rejections raise no event                     | Confirmed. `packages/http-core/src/event.rs` has only `TcpAnnounce` and `TcpScrape` (both successes). Parser errors become a bencoded `failure reason` in `axum-http-server` without passing through the event bus.                                                                                                                                                                              |
| Parity tests exist                                 | Not found. Protocol parsers have their own unit tests; none sends one value through both protocols.                                                                                                                                                                                                                                                                                            |
| The event contract is open                         | Yes, and this is the main constraint: see below.                                                                                                                                                                                                                                                                                                                                               |

### The blocking precedent: the deferred error-events contract

Issue #1987 added an event and a counter for a rejected HTTP announce `ip` parameter. On 2026-08-19
the maintainer chose to **remove** them (Option B of the
[error-event observability analysis](../../closed/1987-add-config-option-to-use-ip-from-announce-query-string/error-event-observability-analysis.md))
because a one-off rejection event becomes an accidental public event API with unclear coverage.
The decision is recorded as the draft EPIC
[generalize-error-events](../generalize-error-events/EPIC.md), which says no similar event or metric
is added before the contract exists, and the source of `udp-server/src/event.rs` and
`http-core/src/event.rs` tells contributors the same.

This issue **is** the kind of consumer that EPIC anticipates, so it must be built on that contract
and must not add an isolated event variant. That EPIC is itself a draft with no GitHub issue yet.
Consequence for planning: this issue is blocked on, or must be merged with, that EPIC's subissue 1
(the contract). See [Open Questions](#open-questions-for-the-maintainer).

### Existing metrics and statistics design to fit

- `torrust-metrics` holds `MetricCollection` with counters, gauges, `LabelSet` and descriptions.
  Each layer owns one aggregate `Repository` (`udp-server`, `udp-core`, `http-core`) behind an async
  lock, fed by an event listener per layer (see `docs/architecture/events.md`).
- Metric names are constants with a per-package prefix (`udp_tracker_server_*`,
  `http_tracker_core_*`) and are registered with a description in `describe_metrics()`.
- Labels derived from the connection already include `server_binding_protocol`, binding IP/port,
  and `client_address_ip_family` / `client_address_ip_type`. The protocol label therefore comes for
  free whenever an event carries the connection context.
- **A client-family precedent exists.** `error.rs` in the UDP statistics handler labels
  `udp_tracker_server_connection_id_errors_total` with `client_software_name` and
  `client_software_version`, from `torrust_peer_id::PeerId::client()` (`PeerClient`), and the
  mapping function `extract_name_and_version` lives in that handler. That counter is the model for
  this one, with the cardinality problems noted below.
- Labelled metrics reach operators through `GET /api/v1/metrics`, in JSON (`format=json`) and in
  Prometheus text (`format=prometheus`). Per Agreement 2 of the
  [stats and metrics endpoints ADR](../../../adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md),
  new labelled metrics belong there, while `GET /api/v1/stats` keeps its fixed set of unlabelled
  values and is not changed by this issue. Adding the counter adds new series to both formats of
  `/api/v1/metrics`, which is additive.

## Priority and Monitoring-Load Gate

The maintainer reviewed this spec on 2026-12-04: the spec and the idea are good, but the work is
not a priority now (hence `priority: p3`). Before any implementation, the implementation must be
reviewed carefully for metric cardinality, so that it does not stress the REST API, Prometheus,
Grafana or the rest of the monitoring stack: adding many labelled metrics needs care.

Task T0 is that review. It documents, in the issue folder:

- the worst-case series count: the product of the label value sets per layer, multiplied by the
  number of listeners each layer can have in the configuration;
- the size of the `GET /api/v1/metrics` responses in JSON and in Prometheus text, before and with
  the new counters at that worst case;
- the scrape cost (response time and bytes per scrape at that worst case);
- the effect on Grafana dashboards (panels and queries that would gain series);
- a comparison of the exposure options of Open Question 10 (same endpoint always on, same endpoint
  off by default behind a switch, or a separate internal endpoint).

T0 reviews the final label contract: the labels kept and the closed value set of each label, as
T1 settles them. T2 does not start before the maintainer approves the T0 review (AC9). If a later
task changes a label or a closed value set, the review is updated for the new series bound and
approved again before work continues.

## Scope

### In Scope

1. A counter for requests rejected because a client-sent value is malformed, for UDP and HTTP, with
   labels for protocol, field, reason class and client family.
2. The rejection fact raised as an objective event under the accepted error-event contract, at the
   point where the value is refused (wire parser, or wire-to-domain conversion per ADR Agreement 6
   and 8), and consumed by the existing statistics listeners.
3. A bounded client-family derivation shared by UDP and HTTP, replacing the private
   `extract_name_and_version` copy when practical.
4. A parity test per field in the ADR scope that drives the same values through the UDP and the HTTP
   paths up to accept/refuse (including the wire-to-domain conversion) and asserts the same verdict.
   Where only one wire format can express a value, the test records the documented difference.
5. Exposure through `GET /api/v1/metrics` (JSON and Prometheus), metric descriptions, and documentation of the counter, its labels and
   the bounded values.

### Out of Scope

- Deciding, changing or registering any individual leniency (`port = 0`, `num_want`, HTTP `ip`,
  scrape cap, byte counts): each has its own issue; this issue only supplies the counter and the
  parity-test harness they use. It does not replace them.
- A general event for every error (authentication, whitelist, database, internal): that is the
  [generalize-error-events](../generalize-error-events/EPIC.md) EPIC. This issue only covers
  rejections caused by a malformed inbound value.
- Banning clients on rejection (the ADR keeps banning with the UDP ban service rules).
- Per-tolerance counters (Agreement 5, second sentence) for tolerances that do not exist yet.
  The design must make adding one trivial; none is added here.
- Logging changes.

## Design

### Where rejections are raised

| Path                                             | Today                                                                                          | Needs                                                                                                                                  |
| ------------------------------------------------ | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| UDP wire parse failure (`udp-protocol`)          | `Error::InvalidRequest` becomes `ErrorKind::RequestParse(String)`; the offending field is lost | A bounded field and reason on the parse error, not a message string                                                                    |
| UDP wire-to-domain conversion (`udp-core`)       | `UdpAnnounceError::InvalidAnnounceRequest` becomes `ErrorKind::BadRequest(String)`             | The same bounded field and reason (for example the negative `left` of #2850)                                                           |
| HTTP query parse failure (`http-protocol`)       | Error becomes a `failure reason` response; no event                                            | An event with the same bounded field and reason                                                                                        |
| HTTP service-level rejection (`http-core`)       | `HttpAnnounceError`; no event                                                                  | As above; internal error composition must not be the payload (the #1987 analysis, question 4)                                          |

The field and reason must be small closed enums owned by the protocol packages (stable, `non_exhaustive`
decision per the contract), never `Display` strings of an error and never raw client values.

### Counter

Recommended: one counter per layer, named after the existing convention:

- `udp_tracker_server_inbound_value_rejections_total`
- `http_tracker_core_inbound_value_rejections_total`

Labels (all from closed sets):

| Label                      | Values                                                                                          | Source                          |
| -------------------------- | ----------------------------------------------------------------------------------------------- | ------------------------------- |
| `server_binding_protocol`  | `udp`, `http`, `https` (already produced by the connection context, `service_binding.protocol()`) | Connection context              |
| `request_kind`             | `announce`, `scrape`, `connect`                                                                  | Event                           |
| `field`                    | One value per ADR field (`left`, `downloaded`, `uploaded`, `port`, `num_want`, `ip`, `event`, `info_hash`, `peer_id`, ...) plus `other` | Closed enum in the protocol package |
| `reason`                   | A short closed set (`negative`, `out_of_range`, `not_an_ip`, `zero`, `too_long`, `invalid_encoding`, ...) plus `other` | Closed enum                     |
| `client_family`            | A closed list of known client names, plus `unknown` (see below)                                  | Peer-id prefix                  |

Not recommended as labels: client IP, the raw field value, the full peer id, the user agent, the
`info_hash`, or the client software version (see Risks). `server_binding_protocol` is always a
label. The other connection-context labels that the layer counters carry (binding IP, port,
binding address type and family, `client_address_ip_family`, `client_address_ip_type`,
`public_url`) are kept only if the contract decides to keep them uniform; they multiply series by
the number of listeners, which is bounded by the configuration, and by the closed IP family and
type sets, not by clients. T6 and the series bound of AC7 count the label set this rule gives.
Where the counter is exposed, and whether it is on by default, is subject to Open Question 10 and
is settled in T0/T1 before implementation.

The metric name does not repeat the protocol because the package prefix and the
`server_binding_protocol` label already carry it, and a single query
`sum by (server_binding_protocol, field, reason)({__name__=~".*_inbound_value_rejections_total"})`
reads both protocols side by side for the parity comparison (the protocol stays in the grouping, so
the two are never summed together). Whether to use one shared name with a `protocol` label instead is an open
question.

### Client family

The ADR says "bounded client family". Options:

| Option                                        | Cardinality                          | Privacy                                       | Availability                                                       |
| --------------------------------------------- | ------------------------------------ | --------------------------------------------- | ------------------------------------------------------------------ |
| A. `PeerClient` name only (recommended)       | Bounded by the closed `PeerClient` list, `Other`/`Unknown` collapsed | Software name, no personal data | Needs a parsed `peer_id`                                           |
| B. Name and version (the existing precedent)  | Unbounded in practice: `OtherWithPrefix*` carries two attacker-chosen prefix characters, and the version four more | Same, but fingerprints single installs | Same                                                               |
| C. HTTP `User-Agent` header                   | Unbounded, free text                 | Can identify a person's build or tool         | HTTP only; there is no UDP equivalent, so the labels would not match |

Recommendation: **A**. Derive the family from the peer id with a bounded mapping that returns a
fixed name for each known client and collapses every `Other*` to `other` and every non-parseable
case to `unknown`. Version is dropped because the ADR decision is "how many clients are affected",
not "which version", and a maintainer who needs the version has the existing request logs. Peer id
is a self-declared string and can be forged, so the family is a hint for sizing the problem, not an
identity; the documentation says so.

Availability caveat: a request that fails to parse may have no usable peer id. Over UDP the peer id
sits at a fixed offset of the announce packet, so it can be read even when a later field is
malformed; over HTTP the `peer_id` query parameter can be extracted on its own. The design decides
whether to do this extraction on the rejection path (extra, but off the hot success path) or to
accept `unknown` for parse-level rejections. The label value `unknown` must therefore never be
read as "no client".

### Event and ownership

Per the Events ADR, the producer states the fact (a request was rejected because field F failed
reason R, in request kind K, from the connection context, with the bounded client family) and the
statistics listener maps it to the counter. The producer derives the client family from the peer id
before it emits the event, with the shared function of T3, so the raw `PeerId` never enters the
payload. The service does not depend on the metrics package. The event has two parts:

- **The connection context:** the existing `ConnectionContext` of the layer, unchanged, as every
  other event of that layer carries it (`packages/udp-core/src/event.rs`,
  `packages/http-core/src/event.rs`): the configuration instance id, the resolved client address,
  the server service binding (protocol, IP and port) and the optional `public_url`. The resolved
  client address is the socket address over UDP. Over HTTP it is the address that
  `resolve_remote_client_addr` (`packages/http-protocol/src/v1/services/peer_ip_resolver.rs`)
  returns: the IP from the `X-Forwarded-For` header in reverse-proxy mode, otherwise the connection
  IP, with an optional port. These come from the transport, the configuration or the proxy
  header, not from the announce or scrape values being validated. The
  listener maps them to labels by the rule of [Counter](#counter): `server_binding_protocol`
  always, the other connection-context labels only if the contract keeps them uniform; the client
  IP itself is never a label.
- **Rejections without a resolved client address (HTTP):** an HTTP parse rejection happens in the
  `ExtractRequest` extractor of `axum-http-server`, before the announce or scrape service calls
  `resolve_remote_client_addr`, and in reverse-proxy mode resolution itself fails without a valid
  `X-Forwarded-For` header. AC3 counts these rejections, so T5 builds their context from the
  connection socket address (`ResolvedIp::FromSocketAddr`), the only address that exists then
  (recommended). In reverse-proxy mode that is the proxy's address, so for these rejections the
  client-address labels, if kept, describe the proxy. Open Question 9 asks the maintainer to
  confirm this source.
- **The rejection fields:** `field`, `reason`, `request_kind` and `client_family`, all bounded
  enums. The rule "only bounded enums, never an error string or a raw client value" applies to
  these fields: no field value, no peer id, no user agent, no error message.

Exact shape follows the accepted error-event contract; this spec does not define it.

## Options

### Option 1 (recommended): build on the general error-event contract

Wait for, or deliver together with, subissue 1 of the generalize-error-events EPIC, then add the
`InboundValueRejected` fact for malformed values only.

**Advantages:** consistent with the maintainer's Option B decision; no accidental public API; the
payload rules (bounded reasons, no raw values) are decided once.

**Disadvantages:** blocked on a draft EPIC with no issue yet; the ADR's evidence rule has no
metric until then.

### Option 2: dedicated rejection event now, scoped to malformed inbound values

Define a narrow event (`InboundValueRejected { field, reason, request_kind, client_family }`) in
`udp-server` and `http-core` now and declare the boundary explicitly (only malformed client values,
not auth or database errors). The producer derives `client_family` before emitting, as in
[Event and ownership](#event-and-ownership), so the payload carries no raw `PeerId` (AC2).

**Advantages:** delivers the ADR's measurement soon; each per-leniency issue can use it.

**Disadvantages:** it is the one-off precedent that #1987 Option B removed, and consumers may read
it as full rejection coverage. Only acceptable if the maintainer accepts the explicit boundary and
reconciles it with the EPIC.

### Option 3: logs only (rate-limited)

A structured, rate-limited log line with field, reason and client family, instead of a counter.

The ADR's log alternative ("where a metric is not feasible, a rate-limited log") is in the second
sentence of Agreement 5, which is about the counter of each tolerance. The first sentence, which
asks to count every rejected request, has no log alternative. This option therefore needs an
amendment of the inbound-tolerance ADR before it can be chosen.

**Advantages:** no new event, no metric cardinality risk.

**Disadvantages:** needs an ADR amendment; not readable through `/api/v1/metrics` or Prometheus;
operators cannot size the affected clients without log aggregation.

### Recommendation

Option 1 for the design, with Option 2's scope statement ("malformed inbound client values
only") adopted as the first subissue boundary of the contract, so this issue does not wait for the
whole EPIC. The maintainer decides (Open Questions 1).

## Architectural Decisions

- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20260727000000_events_are_objective_facts.md`.
- ADRs to create: none known. The error-event contract may need one (EPIC subissue 1). If this
  issue chooses the bounded client family (Option A), the decision to drop the version label
  relative to the existing `client_software_version` precedent goes into that ADR or an amendment
  of the inbound-tolerance ADR.

## Design and Ownership Review

Not applicable: no child processes, readiness or reusable fixtures. Ownership of the new event is
described in Design above.

## Bug-Fix Process

Not applicable: a missing feature required by an accepted ADR, not broken behaviour.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                                           | Notes / Expected Output                                                                                                                                                  |
| --- | ------ | -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| T0  | TODO   | Cardinality and monitoring-load review (see Priority and Monitoring-Load Gate) | Documented worst-case series count per layer and per listener, `/api/v1/metrics` JSON and Prometheus response sizes, scrape cost and Grafana dashboard effect, for the final label sets and closed values T1 settles, plus a comparison of the exposure options (Open Question 10). Output: an issue-local review document and the maintainer's approval; a later change to a label or a closed value set needs an updated review and a new approval. Blocks T2 onward (AC9). |
| T1  | TODO   | Settle the event contract boundary with the maintainer         | Decision recorded (Open Questions 1, 2, 8): Option 1 or 2, shared or per-layer metric name, and the AC8 tolerance for the rejection-path microbenchmark. Output: updated spec, and ADR or amendment if needed. Blocks T2 onward.           |
| T2  | TODO   | Closed `field` and `reason` enums on UDP and HTTP rejections   | `udp-protocol`, `udp-core`, `http-protocol` errors expose a bounded field and reason. HTTP needs a parser change for this: `extract_number_of_bytes_from_param` in `packages/http-protocol/src/v1/requests/announce.rs` refuses every bad `left`, `downloaded` or `uploaded` through `u64::from_str` with one `InvalidParam` error, so `-1` and `abc` look the same, while UDP reads an `i64` and refuses `-1` in `udp-core`. T2 makes HTTP classify a value that parses as a negative integer as `reason=negative` (as UDP does) and any other unparsable value with another reason of the closed set. Verified by unit tests per variant, built with the test-development loop below. Depends on T1.                                  |
| T3  | TODO   | Bounded client-family derivation                               | One shared function from `PeerId` to a closed family name, in an in-tree package both producers depend on: `torrust-tracker-primitives` (`packages/primitives`), which `udp-core`, `udp-server`, `http-core` and `axum-http-server` already depend on and which already depends on the crates.io crate `torrust-peer-id` (no release of that external crate is needed); unit tests for every known client, `other`, `unknown`, built with the test-development loop below. Depends on T1.                                         |
| T4  | TODO   | Rejection event and counter in `udp-server`                    | Event raised for parse-level and conversion-level rejections; listener increments the counter with the labels above; test that a malformed announce increments it, built with the test-development loop below. T2, T3 |
| T5  | TODO   | Rejection event and counter in `http-core` / `axum-http-server`| Same for HTTP, including the parser/extractor failures that today skip the event bus; rejections before address resolution, or when resolution fails, get the connection context of Event and ownership (socket address, Open Question 9); tests built with the test-development loop below. T2, T3                                                                             |
| T6  | TODO   | Expose and document the counter                                | Present in `GET /api/v1/metrics` in both formats (`format=json` and `format=prometheus`, per the stats and metrics endpoints ADR); `/api/v1/stats` unchanged; descriptions registered; doc page lists labels and their closed values. Endpoint and on/off default subject to Open Question 10, settled in T0/T1. T4, T5                               |
| T7  | TODO   | Per-field parity tests                                         | One test per field in the ADR scope driving UDP and HTTP to accept/refuse including conversion; harness reusable by the per-leniency issues; built with the test-development loop below. T2                          |
| T8  | TODO   | Performance and cardinality check                              | Measure with the instruments and pass rules of AC8 (rejection-path microbenchmark and end-to-end UDP load test), record every run in issue-local `performance-evidence.md`; the two cardinality tests of AC7: random peer ids and values keep every label value in the closed sets and the series count within the product of the closed label sets, and a repeat of the same fixed malformed cases with new peer ids of one `other` prefix adds no new series. The rejection-path microbenchmark is added in its own commit before any production change if none exists. T4, T5   |

### Test-development loop for T2 to T5 and T7

Every test-producing task uses the `write-unit-test` skill: write the smallest behavior-focused
increment, then, after it passes focused validation, perform and record the prose-first
Arrange-Act-Assert design review (temporary prose per section, refactor until the code expresses
it, remove redundant prose) in the task evidence before maintainer review and commit. Complete the
review for each test-producing subtask before starting the next one.

### Parity-test fields

The parity tests (T7, AC6) cover exactly the fields of the ADR inventory: announce `left`,
`downloaded`, `uploaded`, `port`, `num_want`/`numwant`, `ip`, `event`, and the scrape info-hash cap.
A field added to the inventory later extends this list in the same change. Each per-leniency issue
owns the decision for its field; the parity test only pins the verdict that issue chose.

## Commit Points

| Task | Coherent change set                                       | Commit policy                                        |
| ---- | --------------------------------------------------------- | ---------------------------------------------------- |
| T0   | Cardinality and monitoring-load review document           | Commit after maintainer review and approval.         |
| T1   | Spec update and ADR/amendment (if any)                    | Commit after maintainer review.                      |
| T2   | Closed field/reason enums per protocol package            | Commit after focused validation and required review. |
| T3   | Client-family function and tests                          | Commit after focused validation and required review. |
| T4   | UDP event, listener and counter                           | Commit after focused validation and required review. |
| T5   | HTTP event, listener and counter                          | Commit after focused validation and required review. |
| T6   | Stats/Prometheus exposure and documentation               | Commit after focused validation and required review. |
| T7   | Parity-test harness and per-field tests                   | Commit after focused validation and required review. |
| T8   | Benchmark and cardinality evidence                        | Commit after focused validation and required review. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/inbound-rejection-counter/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5) - Drafted the spec after verifying Agreements 5 and 7 against `torrust/develop` (`7db78c6a5`); no duplicate issue found.
- 2026-12-02 18:33 UTC - Claude Code (Sonnet 5.5) - Addressed the 7 CodeRabbit findings of round 1 (protocol in the query, bounded family in the event, parity-test fields, AC8 procedure, test loop, concrete manual scenarios).
- 2026-12-03 17:27 UTC - Claude Code (Opus 5.5) - Addressed review 6166430950 (da2ce7) and the CodeRabbit follow-ups 4774362336 and 4774465848: ADR readings (Agreements 3 and 5, Option 3 needs an amendment), protocol label values, metrics endpoint `/api/v1/metrics`, in-tree package for the client family, AC8 pass rules and instruments, one parity-test rule, full manual commands and the disposable script rationale.
- 2026-12-03 18:01 UTC - Claude Code (Opus 5.5) - Addressed review 6175487352 (da2ce7) and the CodeRabbit follow-up 4788805206: deterministic M3 floods with the series bound, AC7 split into a bound test and a deterministic repeat test, T2 asks HTTP to classify a negative integer as `negative`, and `--peer-id=` for the hyphen-led peer id.
- 2026-12-03 18:35 UTC - Claude Code (Opus 5.5) - Addressed the Nit of review 6176042281 (da2ce7) and the CodeRabbit follow-up 4789240056: T8 now names the two cardinality tests of AC7 (bound for random input, no new series only for the repeated fixed cases).
- 2026-12-03 18:47 UTC - Claude Code (Opus 5.5) - Addressed CodeRabbit review 6176223111: the event carries the layer's existing connection context plus the bounded rejection fields (AC2 aligned), and the agreed tolerance replaces the strict median rule for the rejection-path microbenchmark only (AC8 and Open Question 8).
- 2026-12-03 18:58 UTC - Claude Code (Opus 5.5) - Addressed the CodeRabbit follow-up 4789807301: the connection context names the resolved client address (socket address over UDP; over HTTP from `X-Forwarded-For` in reverse-proxy mode, with an optional port).
- 2026-12-04 19:13 UTC - Claude Code (Opus 5.5) - Addressed CodeRabbit review 6176644463 and the Nit of da2ce7 review 6177221222: the context of HTTP rejections without a resolved address (socket address, new Open Question 9), and one rule for the connection-context labels in Counter and Event and ownership.
- 2026-12-04 19:26 UTC - Claude Code (Opus 5.5) - Added the maintainer's guidance given on 2026-12-04 in the coordinating session (relayed to this agent): not a priority now (`priority: p3`), and a cardinality and monitoring-load review (T0, AC9) approved before any implementation.
- 2026-12-04 19:48 UTC - Claude Code (Opus 5.5) - Added Open Question 10 (audience and exposure), raised by the maintainer on 2026-12-04 in the coordinating session (relayed to this agent); no decision was taken. AC5, T6, Counter and the manual scenarios note that the endpoint and the on/off default follow it, and T0 compares the exposure options. Also addressed CodeRabbit comment 4805096743: T0 reviews the final label sets, and a later label change needs an updated review and approval (T0, gate section, AC9).
- 2026-12-24 12:12 UTC - Claude Code (Claude Opus 5.6) - Issue #1166 is decided and closed: a request refused because of the client is logged at `DEBUG`. Recheck the sentence "a maintainer who needs the version has the existing request logs" when this draft is completed: once the draft EPIC `request-log-levels` is implemented, those logs need `trace_filter = "debug"`. - `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md`
- 2026-12-24 12:27 UTC - Claude Code (Claude Opus 5.6) - Correction to the entry of 12:12 (review of pull request 3350): `DEBUG` is the level the ADR decides, not what the code does. Today a malformed UDP request is still logged at `ERROR` (`log_non_cookie_error` in `packages/udp-server/src/handlers/error.rs`), and the draft EPIC `request-log-levels` will move it.

## Acceptance Criteria

- [ ] AC1: A counter of requests rejected for a malformed inbound value exists for UDP and HTTP, with
      labels for protocol, field, reason and client family, all drawn from closed sets.
- [ ] AC2: The rejection is raised as an objective event under the accepted error-event contract; no
      service depends on the metrics package. The event carries the layer's existing connection
      context unchanged plus the bounded rejection fields of Event and ownership; no rejection
      field carries a raw value from the request (field value, peer id, user agent) or an error
      string.
- [ ] AC3: Every rejection in the ADR scope increments the counter exactly once, including parse-level
      rejections on both protocols; a request accepted by the tracker increments nothing.
- [ ] AC4: The client family comes from the peer id, is one of the closed set, and collapses unknown
      clients to `other` and unreadable cases to `unknown`; the version is not a label.
- [ ] AC5: The counter appears in `GET /api/v1/metrics`, in JSON (`format=json`) and in Prometheus
      text (`format=prometheus`) with `# HELP` and `# TYPE`, as the
      [stats and metrics endpoints ADR](../../../adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md)
      requires for new labelled metrics; `GET /api/v1/stats` is unchanged. Its labels and values are
      documented. The endpoint and the on/off default are subject to Open Question 10 and are
      settled in T0/T1 before implementation; AC5 follows that decision.
- [ ] AC6: For each field of the list in Parity-test fields below there is a parity test that sends
      the same values through UDP and HTTP, including the wire-to-domain conversion, and asserts the
      same verdict (or records the documented wire-level difference). A test fails when a field of
      that list has no case.
- [ ] AC7: A test sending many requests with distinct random peer ids and random malformed values
      finds every label value in the closed sets and never more series than the product of the
      closed label sets. A second test sends the same fixed list of malformed cases twice, each time
      with new peer ids that share one prefix the T3 mapping collapses to `other`, and the second
      batch leaves the number of series unchanged.
- [ ] AC8: Performance evidence follows
      [Recording Before-and-After Evidence](../../../benchmarking.md#recording-before-and-after-evidence)
      and the `run-benchmarks` skill, and every run is recorded in issue-local
      `performance-evidence.md`. Instruments: a Criterion microbenchmark of the changed code (a
      malformed UDP announce and a malformed HTTP announce, from the refused value to the event being
      sent, including the client-family derivation), and the end-to-end UDP load test with
      `share/default/config/tracker.udp.benchmarking.toml`. The existing `udp_tracker_core_benchmark`
      and `http_tracker_core_benchmark` time successful announces only (the UDP one with events
      disabled), so they do not run the rejection path and are not the instruments. Baseline on the
      commit the branch starts from plus benchmark-only commits, built in its own detached worktree;
      3 Criterion runs and 5 load-test runs of 30 seconds, before and after, on the same machine with
      the same build profile, configuration and load. Pass rules: the load-test after mean is not
      below the lowest baseline run, and each after Criterion median is not above the highest
      baseline median. These strict rules apply to the load test and to every success-path
      measurement. The rejection-path microbenchmark deliberately adds work (the event and the
      family derivation), so for it an explicit tolerance `t` (a fraction, for example `0.10`) is
      agreed with the maintainer in T1, before the after measurement (Open Question 8), and recorded
      in the spec and in `performance-evidence.md`. For that benchmark the tolerance replaces the
      strict median rule: it passes when each after Criterion median is at most the highest baseline
      median multiplied by `1 + t`. Changing `t` after the after measurement is not allowed.
- [ ] AC9: Before T2 starts, the T0 cardinality and monitoring-load review is documented (worst-case
      series count per layer and per listener, `/api/v1/metrics` JSON and Prometheus response sizes,
      scrape cost, effect on Grafana dashboards, comparison of the exposure options) for the final
      label sets and closed values, and the maintainer has approved it. A later change to a label or
      a closed value set has an updated review and a new approval.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated (stats documentation and the inbound-tolerance ADR inventory)

## Verification Plan

### Automatic Checks

- `linter all`
- Unit tests for the enums, the client-family function and each listener
- Parity tests (AC6) and the cardinality test (AC7)
- Rejection-path microbenchmark and end-to-end UDP load test before and after, against the pass rules of AC8
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

The scenarios read `/api/v1/metrics`, the current draft's exposure; if Open Question 10 settles
another endpoint or an off-by-default switch, they use that endpoint with the counter enabled.

| ID  | Scenario                                   | Human-oriented command/steps                                                                                              | Expected Result                                                                                         | Status | Evidence                                     |
| --- | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Malformed UDP announce is counted          | Steps 1 to 3 below, then read the UDP samples (`curl -s -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/metrics?format=prometheus" \| grep '^udp_tracker_server_inbound_value_rejections_total{'`) and record the matching sample (or its absence). Send one UDP announce with a negative `left` (the script connects first): `cargo run --manifest-path docs/issues/open/{number}-inbound-rejection-counter/manual-verification/send-malformed-announces/Cargo.toml -- udp --tracker 127.0.0.1:6969 --left=-1 --peer-id=-qB0000-000000000001`. Read the samples again | The sample with `field="left"`, `reason="negative"`, `server_binding_protocol="udp"` and the client family of `-qB0000-` increased by exactly one; no other sample changed | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The same value over HTTP is counted        | With the same tracker, read the HTTP samples (`curl -s -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/metrics?format=prometheus" \| grep '^http_tracker_core_inbound_value_rejections_total{'`), then send `curl -s "http://127.0.0.1:7070/announce?info_hash=%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00%00&peer_id=-qB0000-000000000001&port=6881&left=-1&uploaded=0&downloaded=0"`, and read them again. Also read the JSON form: `curl -s -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/metrics?format=json"` | The response is a bencoded `failure reason`; the HTTP sample with `field="left"`, `reason="negative"` and `server_binding_protocol="http"` increased by exactly one; the JSON form shows the same values; grouping by `server_binding_protocol, field, reason` shows the UDP and the HTTP sample with the same verdict | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | Hostile peer ids do not grow the series    | Count the sample lines of both counters (`curl -s -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/metrics?format=prometheus" \| grep -c '^[a-z_]*inbound_value_rejections_total{'`; `grep -c` prints `0` and exits 1 when there is none), and read their sum. Send 500 malformed announces over UDP and 500 over HTTP; the script cycles through one fixed list of malformed cases (one per `field` and `reason` it covers) and gives each request a new peer id that starts with one fixed prefix the T3 mapping collapses to `other` (a T3 unit test pins that prefix): `cargo run --manifest-path docs/issues/open/{number}-inbound-rejection-counter/manual-verification/send-malformed-announces/Cargo.toml -- flood --udp-tracker 127.0.0.1:6969 --http-tracker http://127.0.0.1:7070 --count 500`. Count the sample lines again, run the same flood a second time (same cases, new peer ids), and count once more | The counter totals increased by 1000 after each flood; every label value of the sample lines is from the closed sets; the count never exceeds the product of the closed label sets; the second flood leaves the number of sample lines unchanged, because it reaches the same `field`, `reason` and `client_family` combinations as the first and the new peer ids add no series | TODO   | `manual-verification-evidence.md` section V3 |

Steps before M1, from the repository root:

1. Build the tracker and the script: `cargo build --bin torrust-tracker` and
   `cargo build --manifest-path docs/issues/open/{number}-inbound-rejection-counter/manual-verification/send-malformed-announces/Cargo.toml`.
2. Start the tracker with the development configuration (UDP `6969`, HTTP `7070`, REST API `1212`,
   token `MyAccessToken`):
   `TORRUST_TRACKER_CONFIG_TOML_PATH=share/default/config/tracker.development.sqlite3.toml cargo run --bin torrust-tracker`.
3. Check that the API answers:
   `curl -s -o /dev/null -w '%{http_code}\n' -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/metrics?format=json"`
   prints `200`.

#### Disposable verification script

- **Path and form:** `docs/issues/open/{number}-inbound-rejection-counter/manual-verification/send-malformed-announces/`, a standalone Rust crate with an empty `[workspace]` table, so it is not
  a member of the repository workspace (the precedent is
  `docs/issues/closed/1348-1347-add-tests-udp-core/manual-verification/invalid-connection-id/`). It
  depends on `torrust-tracker-udp-protocol` by path, because the project's own types build the UDP
  packets, and on `tokio`.
- **What it verifies:** M1 (`udp` subcommand: one connect, then one announce with the given values)
  and M3 (`flood` subcommand: the UDP half as above, and the HTTP half as plain HTTP/1.1 `GET`
  requests on a `tokio::net::TcpStream`, with the query of M2 and the same fixed cases and peer-id
  prefix as the UDP half, so no HTTP client crate is added). M2 needs only `curl`.
- **Why not a maintained automatic test:** the behaviour is pinned by maintained Rust tests: AC3
  (each rejection counted once) and AC7 (closed label values, the series bound, and no new series when the fixed cases repeat with new peer ids) run in-process. The script
  only drives the built binary once over real sockets, with values the project's client refuses
  (it takes `--left` as `u64`), so the manual scenarios can be run; a maintained end-to-end harness
  for the same check would duplicate AC3 and AC7.
- **Owner and removal:** the implementer keeps it in the issue folder while the issue is open, so
  reviewers can inspect what ran, and removes it before closing the issue, or promotes any durable
  check into a Rust automatic test. No Python is proposed.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence               |
| ----- | ---------------------- | ---------------------- |
| AC1   | TODO                   | {test/log/PR link}     |
| AC2   | TODO                   | {test/log/PR link}     |
| AC3   | TODO                   | {test/log/PR link}     |
| AC4   | TODO                   | {test/log/PR link}     |
| AC5   | TODO                   | {test/log/PR link}     |
| AC6   | TODO                   | {test/log/PR link}     |
| AC7   | TODO                   | {test/log/PR link}     |
| AC8   | TODO                   | {benchmark comparison} |
| AC9   | TODO                   | {review document and approval link} |

## Risks and Trade-offs

- **Label cardinality (the main risk).** `peer_id` is client-controlled and unauthenticated on HTTP;
  over UDP the connection cookie limits spoofing but not a client that sends many peer ids. The
  existing `client_software_version` label already allows arbitrary prefix and version strings.
  Mitigation: closed label sets, version dropped, `other` and `unknown` buckets, the AC7 test, and
  the T0 cardinality and monitoring-load review approved before any implementation (AC9).
  Existing metrics with the version label are not changed by this issue.
- **Hot-path performance.** The counter is only touched on the rejection path, and the event is sent
  on the existing broadcast bus, but a flood of malformed requests would take the repository write
  lock per event. Mitigation: AC8 benchmark, and a documented follow-up (batching or atomic counters)
  if rejection floods show contention.
- **Metrics contract.** New series are additive for the consumers of `/api/v1/metrics` (JSON and Prometheus). The
  metric name and label values become a public interface once released; the closed sets are
  documented and any new value is a documented change.
- **Event contract.** A rejection event shipped before the general contract recreates the problem
  that #1987 Option B removed; hence the dependency in Open Questions 1.
- **Client family is a hint.** Peer ids can be forged and a client may reuse another's prefix; the
  counter sizes a problem, it does not identify a client. Stated in the documentation.
- **Privacy.** Labels carry software names only; no IP, raw value or user agent. A software name can
  still be rare enough to point at one person on a tiny swarm; mitigation: no version label, and the
  `other` bucket.
- **Parity tests can drift** when a field is added. Mitigation: the rule of AC6, and only that rule:
  the test has a case for each field of [Parity-test fields](#parity-test-fields) (the ADR
  inventory) and fails when one of them has none. The `field` enum also has `info_hash`, `peer_id`
  and `other`; those rejections are counted, but they get a parity case only when the ADR inventory
  adds them, which extends Parity-test fields in the same change.

## Open Questions for the Maintainer

1. **Contract dependency.** Is this issue blocked on subissue 1 of the generalize-error-events
   EPIC (Option 1), or may it define a narrowly scoped "malformed inbound value" event first
   (Option 2)? The EPIC has no GitHub issue yet.
2. **Metric names.** Per-layer names with the existing prefixes (recommended), or one shared name
   with a `protocol` label?
3. **Client family.** Is dropping the version label acceptable (Option A), given the existing
   `client_software_version` label on the connection-id errors counter? Should that existing label
   be aligned in a separate issue?
4. **Parse-level rejections.** Is it acceptable to read the peer id from the raw packet or query on
   the rejection path so those rejections get a client family, or is `unknown` enough?
5. **Sub-issue of an EPIC.** This spec is standalone (`epic: null`). It does not belong to
   EPIC #1347. Should it become a subissue of the error-events EPIC once that has an issue number?
6. **Parity-test location.** Where should the cross-protocol tests live (the root `tests/` crate, or
   a new test in `packages/test-helpers`)? Neither protocol package can depend on the other.
7. **Scope of fields.** The spec fixes the parity-test fields to the ADR inventory (see
   Parity-test fields). Confirm, or name more fields.
8. **Benchmark tolerance.** The rejection-path microbenchmark of AC8 measures work this issue adds
   on purpose, so the strict one-sided rule cannot pass for it as written. Which tolerance `t` is
   acceptable? It is agreed in T1, before the after measurement, and replaces the strict median
   rule for that benchmark only (after median at most the highest baseline median times `1 + t`).
9. **Context of HTTP rejections without a resolved address.** Confirm that a rejection raised
   before `resolve_remote_client_addr` runs, or when it fails, uses the connection socket address
   as its client address (the proxy's address in reverse-proxy mode), or choose another source.
10. **Audience and exposure.** Raised by the maintainer (josecelano) on 2026-12-04, not decided:
    these metrics may serve tracker developers more than normal operators, and mixing them with
    the user-facing metrics adds noise and series. Options:
    (a) the same `GET /api/v1/metrics` endpoint, always on (the current draft);
    (b) the same endpoint, off by default behind a configuration switch or feature toggle;
    (c) a separate internal or diagnostics endpoint, optionally behind a toggle. This needs a
    decision against the
    [stats and metrics endpoints ADR](../../../adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md),
    whose Agreement 2 makes `/metrics` the supported endpoint for the extendable labelled metrics
    and the place for new metrics.
    The T0 review compares these options; the choice is settled in T0/T1 before implementation.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from the repository template at
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no
  material discovery.

## References

- Related issues: #2842 (the ADR); #2850 (byte counts, first application); #1987 (rejected `ip`
  event removed); #2505 (banned-IPs metric, the existing rejection-style metric). Sibling follow-ups
  for announce `port = 0`, `num_want`, the HTTP `ip` parameter and the scrape info-hash cap are
  handled in their own issues (numbers to be linked when they exist).
- Related ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20260727000000_events_are_objective_facts.md`
- Draft EPIC: `docs/issues/drafts/generalize-error-events/EPIC.md`
- Analysis: `docs/issues/closed/1987-add-config-option-to-use-ip-from-announce-query-string/error-event-observability-analysis.md`

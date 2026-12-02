---
schema-version: 1
doc-type: issue
issue-type: feature
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/inbound-rejection-counter/ISSUE.md
branch: "docs/inbound-rejection-counter-spec"
related-pr: null
last-updated-utc: "2026-12-02 17:50"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20260727000000_events_are_objective_facts.md
    - docs/issues/drafts/generalize-error-events/EPIC.md
    - docs/issues/closed/1987-add-config-option-to-use-ip-from-announce-query-string/error-event-observability-analysis.md
    - docs/issues/open/2842-inbound-tolerance-adr/ISSUE.md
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
  clients can be read before a tolerance is added", emitted as an objective event.
- **Agreement 7:** "Each field has a parity test that sends the same values through both protocols
  up to the point where the request is accepted or refused, which includes the wire-to-domain
  conversion and not only the parser."
- Agreement 3 makes the counter one of the two kinds of evidence that justify a tolerance, so
  without it the evidence rule can only be met by a packet capture or a client report.

Task T4 of #2842 asked for one follow-up issue per leniency (announce `port = 0`, `num_want`, the
HTTP `ip` parameter, the scrape info-hash cap, byte counts). Those are handled in their own issues;
this issue is the cross-cutting item that no inventory row owns.

### Verification against `torrust/develop` (2026-12-02, `7db78c6a5`)

| Claim                                              | Result                                                                                                                                                                                                                                                                                                                                                                                         |
| -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| No rejection counter by field exists               | Confirmed. The only rejection-related metrics are `udp_tracker_server_errors_total` (labels: connection context and `request_kind`; no field, no client), `udp_tracker_server_connection_id_errors_total` (cookie errors only), `udp_tracker_server_requests_banned_total` and `udp_tracker_server_ips_banned_total`. The HTTP side (`http-core`) has only `http_tracker_core_requests_received_total` and no error metric at all. |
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
- The metrics reach operators through the REST API stats endpoints and the Prometheus export;
  adding a counter changes both outputs (new series), which is additive.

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
5. Stats/Prometheus exposure, metric descriptions, and documentation of the counter, its labels and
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
| `server_binding_protocol`  | `udp`, `tcp` (already produced by the connection context)                                        | Connection context              |
| `request_kind`             | `announce`, `scrape`, `connect`                                                                  | Event                           |
| `field`                    | One value per ADR field (`left`, `downloaded`, `uploaded`, `port`, `num_want`, `ip`, `event`, `info_hash`, `peer_id`, ...) plus `other` | Closed enum in the protocol package |
| `reason`                   | A short closed set (`negative`, `out_of_range`, `not_an_ip`, `zero`, `too_long`, `invalid_encoding`, ...) plus `other` | Closed enum                     |
| `client_family`            | A closed list of known client names, plus `unknown` (see below)                                  | Peer-id prefix                  |

Not recommended as labels: client IP, the raw field value, the full peer id, the user agent, the
`info_hash`, or the client software version (see Risks). The connection-context labels that the
other layer counters carry (binding IP, port, `public_url`) are kept only if the contract decides
to keep them uniform; they multiply series by the number of listeners, which is bounded by the
configuration, not by clients.

The metric name does not repeat the protocol because the package prefix and the
`server_binding_protocol` label already carry it, and a single query
`sum by (field, reason)({__name__=~".*_inbound_value_rejections_total"})` reads both protocols for
the parity comparison. Whether to use one shared name with a `protocol` label instead is an open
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
reason R, in request kind K, from the connection context, with the optional peer id) and the
statistics listener maps it to the counter and the client family. The service does not depend on
the metrics package. The event payload carries the bounded enums and the `PeerId`, not an error
string. Exact shape follows the accepted error-event contract; this spec does not define it.

## Options

### Option 1 (recommended): build on the general error-event contract

Wait for, or deliver together with, subissue 1 of the generalize-error-events EPIC, then add the
`InboundValueRejected` fact for malformed values only.

**Advantages:** consistent with the maintainer's Option B decision; no accidental public API; the
payload rules (bounded reasons, no raw values) are decided once.

**Disadvantages:** blocked on a draft EPIC with no issue yet; the ADR's evidence rule has no
metric until then.

### Option 2: dedicated rejection event now, scoped to malformed inbound values

Define a narrow event (`InboundValueRejected { field, reason, request_kind, peer_id }`) in
`udp-server` and `http-core` now and declare the boundary explicitly (only malformed client values,
not auth or database errors).

**Advantages:** delivers the ADR's measurement soon; each per-leniency issue can use it.

**Disadvantages:** it is the one-off precedent that #1987 Option B removed, and consumers may read
it as full rejection coverage. Only acceptable if the maintainer accepts the explicit boundary and
reconciles it with the EPIC.

### Option 3: logs only (rate-limited)

The ADR allows "where a metric is not feasible, a rate-limited log". A structured, rate-limited log
line with field, reason and client family.

**Advantages:** no new event, no metric cardinality risk.

**Disadvantages:** not readable through the stats API or Prometheus; operators cannot size the
affected clients without log aggregation; weaker than Agreement 5.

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
| T1  | TODO   | Settle the event contract boundary with the maintainer         | Decision recorded (Open Questions 1, 2): Option 1 or 2, shared or per-layer metric name. Output: updated spec, and ADR or amendment if needed. Blocks T2 onward.           |
| T2  | TODO   | Closed `field` and `reason` enums on UDP and HTTP rejections   | `udp-protocol`, `udp-core`, `http-protocol` errors expose a bounded field and reason. Verified by unit tests per variant. Depends on T1.                                  |
| T3  | TODO   | Bounded client-family derivation                               | One shared function from `PeerId` to a closed family name; unit tests for every known client, `other`, `unknown`. Depends on T1.                                         |
| T4  | TODO   | Rejection event and counter in `udp-server`                    | Event raised for parse-level and conversion-level rejections; listener increments the counter with the labels above; test that a malformed announce increments it. T2, T3 |
| T5  | TODO   | Rejection event and counter in `http-core` / `axum-http-server`| Same for HTTP, including the parser/extractor failures that today skip the event bus. T2, T3                                                                             |
| T6  | TODO   | Expose and document the counter                                | Present in the REST stats output and the Prometheus export; descriptions registered; doc page lists labels and their closed values. T4, T5                               |
| T7  | TODO   | Per-field parity tests                                         | One test per field in the ADR scope driving UDP and HTTP to accept/refuse including conversion; harness reusable by the per-leniency issues. T2                          |
| T8  | TODO   | Performance and cardinality check                              | Benchmark the announce path before and after (no regression on the success path); test that a hostile sequence of random peer ids and values adds no new series. T4, T5   |

## Commit Points

| Task | Coherent change set                                       | Commit policy                                        |
| ---- | --------------------------------------------------------- | ---------------------------------------------------- |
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
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5) - Drafted the spec after verifying Agreements 5 and 7 against `torrust/develop` (`7db78c6a5`); no duplicate issue found.

## Acceptance Criteria

- [ ] AC1: A counter of requests rejected for a malformed inbound value exists for UDP and HTTP, with
      labels for protocol, field, reason and client family, all drawn from closed sets.
- [ ] AC2: The rejection is raised as an objective event under the accepted error-event contract; no
      service depends on the metrics package and no payload carries a raw client value or an error string.
- [ ] AC3: Every rejection in the ADR scope increments the counter exactly once, including parse-level
      rejections on both protocols; a request accepted by the tracker increments nothing.
- [ ] AC4: The client family comes from the peer id, is one of the closed set, and collapses unknown
      clients to `other` and unreadable cases to `unknown`; the version is not a label.
- [ ] AC5: The counter appears in the REST stats output and the Prometheus export, with a description,
      and its labels and values are documented.
- [ ] AC6: For each field in the ADR scope there is a parity test that sends the same values through
      UDP and HTTP, including the wire-to-domain conversion, and asserts the same verdict (or records
      the documented wire-level difference).
- [ ] AC7: A test sending many distinct random peer ids and values leaves the number of series
      unchanged beyond the closed label sets.
- [ ] AC8: The announce success path shows no measurable regression in the existing benchmarks.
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
- Existing announce benchmarks before and after (AC8)
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                   | Human-oriented command/steps                                                                                              | Expected Result                                                                                         | Status | Evidence                                     |
| --- | ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Malformed UDP announce is counted          | Run the tracker; send a UDP announce with a malformed field (for example negative `left`); read the Prometheus export     | The UDP counter has one sample with the matching `field`, `reason` and `client_family`                  | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The same value over HTTP is counted        | Send the equivalent HTTP announce; read the Prometheus export and the REST stats                                          | The HTTP counter has one sample with the same `field` and `reason`; both protocols agree                | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | Hostile peer ids do not grow the series    | Send announces with many random malformed values and random peer ids; count the series of the counter                     | The series count stays within the closed label sets                                                     | TODO   | `manual-verification-evidence.md` section V3 |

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

## Risks and Trade-offs

- **Label cardinality (the main risk).** `peer_id` is client-controlled and unauthenticated on HTTP;
  over UDP the connection cookie limits spoofing but not a client that sends many peer ids. The
  existing `client_software_version` label already allows arbitrary prefix and version strings.
  Mitigation: closed label sets, version dropped, `other` and `unknown` buckets, and the AC7 test.
  Existing metrics with the version label are not changed by this issue.
- **Hot-path performance.** The counter is only touched on the rejection path, and the event is sent
  on the existing broadcast bus, but a flood of malformed requests would take the repository write
  lock per event. Mitigation: AC8 benchmark, and a documented follow-up (batching or atomic counters)
  if rejection floods show contention.
- **Metrics contract.** New series are additive for the REST stats and Prometheus consumers. The
  metric name and label values become a public interface once released; the closed sets are
  documented and any new value is a documented change.
- **Event contract.** A rejection event shipped before the general contract recreates the problem
  that #1987 Option B removed; hence the dependency in Open Questions 1.
- **Client family is a hint.** Peer ids can be forged and a client may reuse another's prefix; the
  counter sizes a problem, it does not identify a client. Stated in the documentation.
- **Privacy.** Labels carry software names only; no IP, raw value or user agent. A software name can
  still be rare enough to point at one person on a tiny swarm; mitigation: no version label, and the
  `other` bucket.
- **Parity tests can drift** when a field is added. Mitigation: the test lists every field of the
  ADR inventory and fails when a field in the closed enum has no parity case.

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
7. **Scope of fields.** Should the parity tests cover only the fields in the ADR inventory today
   (`left`, `downloaded`, `uploaded`, `port`, `num_want`, `ip`, `event`, scrape cap), or every
   inbound field?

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

---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p3
epic: null
github-issue: 3163
spec-path: docs/issues/closed/3163-scrape-info-hash-cap-policy/ISSUE.md
branch: "3163-scrape-info-hash-cap-policy"
related-pr: 3264
last-updated-utc: "2026-12-14 16:59"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md
    - docs/issues/closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md
    - docs/issues/drafts/inbound-rejection-counter/ISSUE.md
    - packages/http-protocol/src/v1/requests/scrape.rs
    - packages/udp-protocol/src/request.rs
    - packages/udp-server/src/server/receiver.rs
---

<!-- skill-link: create-issue -->

# Issue #3163 - Decide the policy for a scrape above the info-hash cap: reject, or keep dropping as a registered tolerance

## Goal

Settle, with evidence, what the tracker does when a scrape request carries more info hashes than
the per-protocol cap, and make the outcome observable where that is worth its cost.

The maintainer decided on 2026-12-09 (see "Maintainer decisions"): the tracker keeps serving the
first hashes up to the cap on both protocols (option A). The HTTP cap of 100 is a **policy
limit**; each truncated HTTP scrape is reported by a `truncated` fact on the `TcpScrape` event and
counted by its own "scrape truncated" counter (see "T3 agreement").
The UDP cap of 74 is a **transport limit**; it is recorded and not counted. Both limits are
registered in a new "Register of policy limits" in the tolerance ADR. The decision is subject to
the client evidence of T1.

## Maintainer decisions (2026-12-09)

The maintainer answered the six open questions of this spec one at a time. This section is the
record; the rest of the spec is aligned with it. The options table and the reasoning written
before the decision are kept under "Options considered".

### Terms

- **Malformed**: a value a client sends that its protocol specification does not allow (rule 1 of
  the tolerance ADR). A **tolerance** is a deliberate acceptance of a malformed value. The
  maintainer's rule: tolerance applies only to what the BEPs leave undefined or ambiguous. Where a
  BEP states a limit, clients are expected to follow it.
- **Policy limit**: the protocol specification allows the request, and the tracker serves only
  part of it because of a limit the tracker itself sets. The value is hardcoded today and could
  become a configuration setting.
- **Transport limit**: a policy limit that follows from how the tracker reads the transport, not
  from a choice about one request type. The tracker reads at most `MAX_PACKET_SIZE` (1496) bytes
  of any UDP datagram. Bytes past that are never read, so the tracker makes no decision to accept
  or reject them.

### Answers

| # | Question | Decision |
| - | -------- | -------- |
| 1 | Is A acceptable as the starting position? | Yes: A, "keep, with counter", subject to the T1 evidence. The counter has no storage or exposure mechanism of its own: where it is exposed follows Open Question 10 of the [rejection-counter draft spec](../../drafts/inbound-rejection-counter/ISSUE.md), which is not decided yet. The maintainer's view is that such metrics serve developers, not end users. The event is the contract and can be implemented and tested before that question is decided. |
| 2 | Is an over-cap scrape malformed, or outside a policy limit? | The two are distinguished (see "Terms"). The HTTP scrape above 100 is outside a policy limit: BEP 48 sets no maximum. The limit is hardcoded, so registering it is mandatory, in an inventory separate from the register of tolerances: a new "Register of policy limits" in the tolerance ADR. |
| 3 | Its own counter, or an instance of the rejection counter? | Its own "scrape truncated" event and counter. A truncated scrape is served, not rejected, so it does not belong in a rejection counter. It follows the rejection-counter spec for naming style and exposure, and does not wait for that counter. |
| 4 | UDP: accept the blind spot, or change the receive buffer? | No receiver change and no UDP counter. The 74 is an implementation policy based on the conventional reading of BEP 15, not a MUST of the specification: the BEP says "Up to about 74 torrents can be scraped at once" and records no derivation (confirmed by the maintainer on 2026-12-11, after T1). No client checked in T1 sends more than 74 over UDP, and the only one that batches, Transmission, stops at 60. If clients in practice send more, they will report it and the tracker will adapt. The case is recorded as a transport limit in the register of policy limits, with metric "none". The register of tolerances stays empty. The counter is therefore HTTP only. |
| 5 | Does rule 7 of the tolerance ADR cover the difference between the protocols? | Yes, with no exception and no amendment to rule 7. Both protocols give the same verdict (the request is served with the first hashes up to the limit). 75 to 100 hashes is a range only HTTP can express, which is the case the rule names. Rule 7 is about accept or refuse, not about metrics, so the HTTP-only counter does not touch it. |
| 6 | What does the HTTP parser do with parameters past the 100th? | Detect only. The scrape parser reports whether a 101st `info_hash` parameter exists ("truncated: yes or no"). It still does not decode or validate the info-hash value of any parameter past the cap (decision 4 of the scrape cap ADR stays). The event carries no count of the excess. The generic query-syntax check is a different step and is not changed; see "Validation boundary on HTTP". |

### Consequences of the answers

- **The UDP path does not change.** No hot-path cost, no receive-buffer change, no new UDP
  counter. The existing UDP tests already pin the behavior.
- **The HTTP 100 has no evidence behind it.** The scrape cap ADR calls it "a standalone
  abuse-mitigation policy value" and gives no derivation. The new counter is the first data on
  how often clients exceed it; the "reconsider when" cell of its register row says so, and also
  says that a counter at zero does not prove that rejecting is safe.
- **Validation boundary on HTTP.** Two steps read the query, and only the second has a cap. First
  the extractor (`extract_scrape_from` in
  `packages/axum-http-server/src/v1/extractors/scrape_request.rs`) parses the whole query string
  into a `Query` (`packages/http-protocol/src/v1/query.rs`), which checks that every parameter has
  the form `name=value`, wherever it is. Then `Scrape::try_from` takes the first 100 `info_hash`
  values and percent-decodes and validates only those. So 100 valid hashes followed by
  `info_hash=a=b` are refused today with `ParseQueryError::InvalidParam` before the scrape parser
  runs, while 100 valid hashes followed by a well-formed parameter with an invalid info hash are
  served. This issue changes neither step: the query-syntax check stays for the whole query, and
  "not decoded or validated past the cap" means the info-hash value only. T5 adds a test that pins
  the first case. A side effect: the whole query is already walked once, so finding out that a
  101st `info_hash` parameter exists costs no extra pass.
- **`http-protocol` emits no events.** The package only implements the BEP. The parser returns
  the fact (a "truncated" flag on the parsed request) and the layer above it emits the event. T3
  fixes the exact place.
- **If T1 contradicts a premise** (for example BEP 15 does not state a clear limit, or a major
  client sends more than 100 hashes over HTTP and depends on the full answer), the finding goes
  back to the maintainer before T4 starts.

### T3 agreement (2026-12-11)

The maintainer agreed the event contract before T4. It refines answer 3: the counter stays its
own, the event does not.

- **No new event variant.** The truncation is not a second thing that happens. It is a property of
  the one scrape request, known at the same moment and in the same place. Events are objective
  facts and are not shaped for one consumer (see
  [the events ADR](../../../adrs/20260727000000_events_are_objective_facts.md) and the header of
  `packages/http-core/src/event.rs`, which asks not to add one-off variants only to support a
  metric). So the existing event gains a field: `Event::TcpScrape { connection, truncated }`. A
  listener that wants both facts reads one event; a listener that wants only truncations filters
  on the field.
- **The parser reports the fact.** The parsed request type becomes
  `Scrape { info_hashes, truncated }` in `http-protocol`. `truncated` is true when the query has
  more `info_hash` parameters than `MAX_SCRAPE_INFO_HASHES`. This is a breaking change of a public
  Rust type; the maintainer accepted it.
- **`ScrapeService::handle_scrape` in `http-core` sends the event**, as it does today, and copies
  the flag from the request.
- **The HTTP response does not change.** The flag is for the operator. BEP 48 has no warning field
  for a scrape response, and a client can already see the truncation: the response has fewer
  entries than it asked for.
- **Counter name, for T7:** `http_tracker_core_scrapes_truncated_total`, with the labels of
  `http_tracker_core_requests_received_total`. Until T7 the statistics handler adds no counter, so
  nothing new appears in `GET /api/v1/metrics`.
- **`UdpScrape` does not change** (answer 4).

Where this spec says "scrape truncated event", read: a `TcpScrape` event with `truncated: true`.

### Where these decisions were given

The answers of 2026-12-09, the review of the T1 evidence, and the T3 agreement were given by the
maintainer in the conversation of the implementing agent session, not in a GitHub comment. So this
spec is their only record and there is no comment URL to cite. The quotes below are the
maintainer's replies that the 2026-12-11 entries rest on, typing corrected:

- On the T1 evidence, to "keep option A and decision 4, with the 74 worded as an implementation
  policy based on the conventional reading of BEP 15": "Yes, keep both".
- On the event: "Remember events have to be agnostic. They should not be designed on purpose for
  consumers. We have to carefully define the granularity."
- On the flag and the breaking change: "Yes, keep the flag for the operator's counter. Breaking
  change is not a problem".

An `ACK` on a pull request accepts its head. It is not a statement of these decisions.

### Decision of 2026-12-14: no counter for now

After T1 to T6 were merged (PR #3230), the maintainer decided what happens to the counter. It
changes answer 1 ("keep, with counter") to "keep, with no counter for now" and replaces the
"Counter name, for T7" point of the T3 agreement. The rest of the answers stand.

- **The counter is not implemented now.** T7 and manual scenario M3 are deferred, not moved to
  another issue, and this issue closes without them. Open Question 10 of the rejection-counter spec
  no longer blocks anything here.
- **Why.** The limit of 100 is a constant, not a setting, so a counter gives an operator nothing
  to tune. The limit looks reasonable, no client checked in T1 sends more than 74 info hashes, and
  a client that needs more will report it.
- **When to come back.** When clients report that 100 is too low. The work is then a new issue
  that adds the counter and a configuration option for the limit, together. The `truncated` field
  of `Event::TcpScrape` is already there to feed the counter, and the name
  `http_tracker_core_scrapes_truncated_total` stays reserved for it.
- **A higher limit has a cost.** A higher value lets one request ask for more work and opens the
  door to abuse; a limit per request is also a natural way to share the tracker's bandwidth
  between clients.
- **Clients are told by the documentation only.** The response does not say that a scrape was
  shortened, and it will not: BEP 48 and BEP 15 have no field for it, and a custom, undocumented
  field is not wanted. A client either notices that it got fewer entries than it asked for and can
  find the limit in the documentation, or it does not notice, and then the short answer is not a
  problem for it.

The maintainer gave this decision in the conversation of the implementing agent session, like the
earlier ones. His replies, typing corrected:

- "I do not have the feeling that this is critical. The 100 limit looks reasonable and a client
  wanting more will complain anyway in the future. If that's the case we can implement the counter
  and the config option so operators can increase it. [...] A higher number can open the door for
  clients to abuse."
- On telling clients only through the documentation: "Yes, I think it's enough because there is
  no way to tell them without adding custom and not documented changes in the BEP specs."

## Background

The ADR
[Reject malformed inbound protocol values unless real clients need the tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
(issue #2842) lists "Scrape above the info-hash cap" in its inventory of existing leniencies:
extra hashes are dropped on both protocols, with no metric. Its task T4 asked for one follow-up
issue per leniency. This is the one for the scrape cap. The sibling leniencies and the
cross-cutting rejection counter have their own specs and are out of scope here. All four spec PRs
are merged, so the four specs are on `develop` (checked 2026-12-09):

| Sibling | Spec | Spec PR |
| ------- | ---- | ------- |
| HTTP announce `ip` parameter | `docs/issues/closed/3175-align-ip-adr-with-rejecting-code/ISSUE.md` | #3142 (merged 2026-12-04); issue #3175 |
| Announce `port = 0` | `docs/issues/closed/3169-announce-port-zero-udp-http-parity/ISSUE.md` | #3144 (merged 2026-12-03); issue #3169 |
| Announce `num_want` | `docs/issues/closed/3173-num-want-parity/ISSUE.md` | #3146 (merged 2026-12-03); issue #3173 |
| Cross-cutting rejection counter and parity tests | `docs/issues/drafts/inbound-rejection-counter/ISSUE.md` | #3148 (merged 2026-12-08) |

The `ip`, `port = 0` and `num_want` specs were promoted to the issues #3175, #3169 and #3173. The
three issues are closed and their specs are archived under `docs/issues/closed/`. The rejection-counter spec is still under
`docs/issues/drafts/`. Related: the draft EPIC, which is on `develop`,
[`generalize-error-events`](../../drafts/generalize-error-events/EPIC.md). `HttpScrapeError` in
`packages/http-core/src/services/scrape.rs` already says that a future rejected-request event
must use the reason types that EPIC defines, so a counter for this issue (T3) follows it too.

### Behavior on `develop` (verified 2026-12-02)

| Protocol | Cap | Where | Over-cap behavior |
| -------- | --- | ----- | ----------------- |
| HTTP | `MAX_SCRAPE_INFO_HASHES = 100` | `packages/http-protocol/src/v1/requests/scrape.rs`, `extract_info_hashes`: `.take(MAX_SCRAPE_INFO_HASHES)` | First 100 `info_hash` parameters kept; the rest are neither counted, decoded nor validated, so an invalid value past the 100th is ignored. The response is a normal success with up to 100 entries. |
| UDP | `MAX_SCRAPE_INFO_HASHES = 74`, computed from `MAX_PACKET_SIZE` | `packages/udp-protocol/src/request.rs`, `Request::parse_bytes`: `.take(max_scrape_info_hashes)` | First 74 kept. A trailing partial hash is rejected ("Invalid info hash list") only when the whole datagram fits the 1496-byte receive buffer; a partial 75th hash after 74 full ones is cut off by the kernel (see below) and the scrape succeeds with 74. |

The decision to truncate silently was recorded on 2026-10-05 in
[ADR 20261005124222](../../../adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md) and the
closed spec of
[#2417](../../closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md) (option A, "No log or
metric for truncation"). That decision predates the tolerance ADR, so it carries no evidence of
client behavior and no metric, which the tolerance ADR now requires for a kept leniency. Option B
(reject) was set aside there because it "breaks clients that send more than N today", without
evidence that any such client exists. The original Warp HTTP tracker rejected over-cap scrapes.

### Finding to account for: UDP over-cap is mostly invisible to the parser

The UDP server reads each datagram into a `MAX_PACKET_SIZE` (1496-byte) buffer
(`packages/udp-server/src/server/receiver.rs`). The 74-hash scrape is exactly 1496 bytes
(`16 + 74 * 20`). A datagram with more hashes is cut by the kernel at 1496 bytes, so the parser
receives exactly 74 hashes and no remainder. Consequences for this issue:

- The parser's own `take(74)` only fires for payloads parsed outside a socket.
- A counter placed in the parser cannot observe an over-cap UDP scrape from the wire.
- Rejecting an over-cap UDP scrape needs the receiver to tell a datagram that filled the buffer
  from one that fit (for example a buffer one byte larger than the cap), which is a change to the
  receive path and has a cost on the hot path.
- A buffer one byte larger is not neutral. With 1497 bytes, a 75-hash datagram (1516 bytes) is
  cut to 1497 bytes, so `Request::parse_bytes` sees 1481 bytes after the 16-byte header: 74 hashes
  and one leftover byte, which it refuses with "Invalid info hash list". That is option B's
  verdict. Under option A the receiver has to note that the buffer was filled and cut the payload
  back to 1496 bytes before parsing, or the change made for the counter breaks the truncation it
  is meant to keep. Decision 4 leaves the receiver unchanged, so this does not arise.
- BEP 15 itself says "up to about 74 torrents": 74 is a transport limit, not a policy. A client
  that follows the BEP never exceeds it, and the HTTP cap of 100 is a policy value with no BEP
  behind it (BEP 48 sets no maximum).

## Options considered

Decided on 2026-12-09: option A, with the shape recorded in "Maintainer decisions". This section is
kept as the record of what was weighed.

| Option | Behavior | Notes |
| ------ | -------- | ----- |
| A. Keep, register, count | Keep truncating; add a row to the ADR's register of tolerances with evidence; add a counter incremented when a scrape is truncated | No client breaks. The counter makes the leniency observable and gives the "reconsider when" data. On UDP the counter needs the receive-path change above, or UDP is documented as not observable. |
| B. Reject over-cap | Bencoded `failure reason` on HTTP; an error response on UDP | Explicit, matches the ADR's default (reject malformed values). Breaks any client that sends more than the cap today. |
| C. Split | Reject on HTTP (where the cap is a pure policy value and the client can split requests), keep UDP truncation (a transport limit the kernel already enforces) | Protocols disagree on the verdict. Not chosen. Rule 7 of the tolerance ADR was open for this option when the spec was written. |

Rule 7 of the tolerance ADR reads: "The protocols agree on the verdict for a value both wire
formats can express. [...] A range that only one wire format can express follows that protocol's
own specification: the protocols may differ at the wire level and are equal in the domain, as in
Cap scrape info hashes per protocol." The rule names this very cap as its example of a permitted
difference. More than 74 hashes do not fit the tracker's UDP packet budget, so a reading of the
rule is that a count above 74 is a range only HTTP can express and C needs no exception. The
other reading is that the example covers the different cap values, not a different verdict
(reject against truncate) for an over-cap request. C was not chosen, so the question no longer
needs an answer: under A both protocols give the same verdict (decision 5).

**Conclusion proposed before the decision, and accepted on 2026-12-09: option A, "keep, with
counter".** Reasons given at the time (reason 1 is refined by decision 2: the UDP case is not
"not malformed", it is a stated BEP 15 limit that the tracker never reads past):

1. Over-cap is not malformed input: every hash in the request is valid, and the extra ones are
   simply beyond what the tracker serves per request. The tolerance ADR targets malformed
   values.
2. The truncation and the absence of a log or metric (decision 1 of ADR 20261005124222) were
   recorded on 2026-10-05 with #2417, before the tolerance ADR of #2842. Reversing them needs
   data, not a principle; the counter produces that data.
3. Truncation is the only option that costs real clients nothing, and the cost of keeping it
   (a client sees fewer entries than it asked for) is bounded and detectable by the client
   (fewer entries than hashes sent).
4. If the counter later shows no real client exceeds the cap, switching to rejection is a small,
   safe change ("Reconsider when" column).

The evidence for option A must be gathered in T1 before it is registered; the proposed
conclusion is not itself evidence.

## Scope

### In Scope

- T1 research: what real clients do above the cap, and the exact text of BEP 15 and BEP 48 on
  the number of info hashes. Candidates to check from their source and documentation, not from
  memory: Transmission (multi-scrape batch size and its fallback when the tracker rejects),
  libtorrent and qBittorrent (one info hash per scrape), rTorrent, Deluge, and scraping tools
  such as `torrust-tracker-client`. Record what each sends, with links, in the spec evidence. Use
  the `research-external-evidence` skill.
- HTTP: a "truncated" fact returned by the scrape parser (detect only, decision 6) and a "scrape
  truncated" event emitted by the layer above it (decision 3), with tests.
- The counter fed by that event, exposed where Open Question 10 of the rejection-counter spec
  decides (decision 1). This step is blocked until that question is decided. Deferred on
  2026-12-14: see "Decision of 2026-12-14: no counter for now".
- An amendment to the tolerance ADR: the definitions of "policy limit" and "transport limit", a
  new "Register of policy limits" with two rows (HTTP scrape, UDP datagram), and the inventory row
  "Scrape above the info-hash cap" marked as resolved by this issue.
- An amendment to the scrape cap ADR: decision 1 says "No log or metric records the truncation";
  that becomes true only for UDP.
- A code comment at each limit that links to the register.
- The HTTP and UDP protocol documentation that mentions the limit.

### Out of Scope

- Changing the cap values (74, 100) or making them configurable. The register row for HTTP
  records that the value could become a configuration setting.
- Any change to the UDP receive path (`Receiver`, `MAX_PACKET_SIZE`) and any UDP counter
  (decision 4).
- Rejecting an over-cap scrape on either protocol (options B and C).
- Counting, decoding or validating the HTTP parameters past the cap (decision 6). If the number
  sent turns out to matter, the follow-up is a debug-level log line, not a metric.
- A storage or exposure mechanism of its own for the counter (decision 1).
- Rate limiting and total-load protection (EPIC #2411).
- The other inventory leniencies (announce `port = 0`, `num_want`, HTTP `ip`, `left`) and the
  cross-cutting rejection counter itself.
- The 1000-hash local probe and the cap's value: already settled in #2417.

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`.
- ADRs to create: none. Two amendments, each through the ADR's own "Amendments" section:
  - Tolerance ADR: add the terms "policy limit" and "transport limit" next to "malformed", add
    the "Register of policy limits" below the register of tolerances, and update the inventory
    row. The register of tolerances stays empty. Rule 7 is not amended (decision 5).
  - Scrape cap ADR: amend decision 1 ("No log or metric records the truncation") to say that an
    HTTP truncation is reported by an event and a UDP one is not.
- Register of policy limits, as agreed. Columns: limit, protocols, value, where it is defined
  (constant or configuration key), behavior above the limit, metric, reconsider when.

  | Limit | Protocols | Value | Where defined | Behavior above the limit | Metric | Reconsider when |
  | ----- | --------- | ----- | ------------- | ------------------------ | ------ | --------------- |
  | Info hashes per scrape | HTTP | 100 | `MAX_SCRAPE_INFO_HASHES` in `packages/http-protocol/src/v1/requests/scrape.rs` | The first 100 `info_hash` parameters are served; the rest are not decoded or validated | `http_tracker_core_scrapes_truncated_total` (exposed in T7) | The counter shows real clients exceed it (raise the value or make it a setting). A counter at zero is not by itself a reason to reject: it only says no truncation was recorded where and while the counter was collected. Rejecting needs a stated observation period, instances that have the metric enabled and exposed (the statistics listener does not count events of a metrics-disabled instance), and the client evidence of T1 |
  | Bytes read per datagram | UDP | 1496 (74 info hashes per scrape) | `MAX_PACKET_SIZE` in `packages/udp-protocol/src/common.rs` | The rest of the datagram is not read, for any request type; a scrape is served with its first 74 hashes | None: not observable without a change to the receive path | Clients report missing scrape results, or the receive loop is reworked |

  The final wording of the rows is settled in the ADR amendment (T6), with the T1 evidence.

## Design and Ownership Review

Not applicable. The UDP receive path is not changed (decision 4), so the asynchronous I/O items
that an earlier version of this spec listed for a receive-buffer change do not apply. The HTTP
change is synchronous: a flag returned by a pure parser and an event sent by the existing service
or handler.

One ownership point for T3: `http-protocol` implements the BEP and emits no events, so the
"truncated" fact crosses a package boundary as data on the parsed request. T3 records which type
carries it and which layer sends the event, before T4 starts.

## Bug-Fix Process

Not applicable. The behavior matches its recorded ADR; the issue is a policy and observability
gap, not a defect.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`, `DEFERRED`.

| ID | Status | Task | Notes / Expected Output | Depends on | Verified by |
| -- | ------ | ---- | ----------------------- | ---------- | ----------- |
| T1 | DONE | Research real client behavior above the cap, and the BEP texts | Evidence in [`client-evidence.md`](client-evidence.md); reviewed by the maintainer on 2026-12-11, who kept option A and decision 4. Evidence file in the issue folder: per client, how many hashes per scrape, source links, and what it does on a failure or a short response; the exact text of BEP 15 and BEP 48 on the number of info hashes. Confirms or contradicts the premises of the decision. | None | Maintainer review of the evidence file |
| T2 | DONE | Maintainer decision A, B or C | A, with the shape in "Maintainer decisions" (2026-12-09). | None | Progress-log entry of 2026-12-09 |
| T3 | DONE | Settle the event contract and where the truncation is reported | The name of the event and of the counter, in the naming style of the rejection-counter spec. Where the HTTP truncation is reported: `Scrape` holds only `info_hashes` and `extract_info_hashes` has already dropped the rest, so `http-core`, which sends the `TcpScrape` event, cannot tell 101 hashes from 100; the parser passes a "truncated" flag on, which changes the public `Scrape` type or the service call. Which layer sends the event. No client-family label and no protocol label (the counter is HTTP only). | T1 | "T3 agreement (2026-12-11)" and the progress-log entry of the same day |
| T4 | DONE | Implement the "truncated" fact and the "scrape truncated" event on HTTP | The parser detects a 101st `info_hash` parameter without decoding it (decision 6); the event is emitted once per truncated scrape as an objective event; a code comment at each limit (HTTP constant, UDP `MAX_PACKET_SIZE`) links to the register of policy limits. | T3 | Focused tests of the changed packages and `linter all` |
| T5 | DONE | Tests | The literal-count tests already exist and assert truncation (see below); keep them unchanged. Add: a parser test that 101 parameters set the flag and exactly 100 do not; a test that a well-formed parameter with an invalid info hash past the cap still does not fail the request and still sets the flag; an extractor test that 100 valid hashes followed by `info_hash=a=b` are refused with the malformed-query-parameter error (existing behavior, not pinned today); a test that fails when a truncated HTTP scrape does not emit the event, and one showing that exactly 100 hashes emit none; a parity test that sends the same counts, up to 74, through both protocols and gets the same result (rule 7). UDP: no new production code, so no new UDP test is required; check that `should_return_only_the_first_74_torrent_stats_when_the_request_has_75_info_hashes` still pins the socket-level result and add nothing if it does. | T4 | The tests of the new behavior (the flag and the event at 100 and 101) fail before T4's change and pass after it. The parity test up to 74 hashes and the `info_hash=a=b` extractor test pin behavior that already exists, so they pass before and after T4; each is checked once against a deliberately wrong expectation to show it can fail. The full test command below passes |
| T6 | DONE | Amend the two ADRs and update the docs | Tolerance ADR: terms, "Register of policy limits" with its two rows, inventory row resolved. Scrape cap ADR: decision 1 amended, and its context corrected with the T1 history: in this repository the literal 74 of BEP 15 came first and the 1496-byte buffer was sized to it later, so the buffer is not the origin of 74. HTTP and UDP protocol docs state the limits and what happens above them. | T1, T4 | `linter all`; maintainer review of the amendments |
| T7 | DEFERRED | Expose the counter | Deferred by the maintainer on 2026-12-14 ("Decision of 2026-12-14: no counter for now"): not done in this issue and not moved to another one. The text that follows is the plan as it stood. The counter fed by the event is exposed where Open Question 10 of the rejection-counter spec decides (same `GET /api/v1/metrics` always on, same endpoint behind a switch, or a separate internal endpoint). Blocked until that question is decided. If it is still open when T1 to T6 are done, the maintainer decides whether this issue waits or T7 moves to the rejection-counter issue. | T4; Open Question 10 of `docs/issues/drafts/inbound-rejection-counter/ISSUE.md` | A test that reads the exposed value after a truncated scrape; manual scenario M1 |

Existing boundary tests (on `develop` at `7db78c6a5`), which pass today and would stay green if
the event were never emitted:

- HTTP parser, `packages/http-protocol/src/v1/requests/scrape.rs`:
  `it_should_keep_all_100_info_hashes_when_the_request_has_exactly_100`,
  `it_should_keep_only_the_first_100_info_hashes_in_request_order_when_the_request_has_101`,
  `it_should_ignore_an_invalid_info_hash_after_the_first_100_without_validating_it` and
  `it_should_count_repeated_info_hashes_toward_the_limit_of_100` (both send 101 parameters and
  expect the first 100 back), and
  `it_should_still_fail_for_an_invalid_info_hash_within_the_first_100` (101 parameters, the
  invalid one first; expects `InvalidInfoHashParam`).
- HTTP server contract,
  `packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_scrape_request.rs`:
  `should_return_only_the_first_100_files_when_the_request_has_101_infohashes`.
- UDP parser, `packages/udp-protocol/src/request.rs`:
  `it_should_fit_74_info_hashes_and_no_more_in_one_scrape_request_packet`,
  `it_should_keep_all_74_info_hashes_when_the_request_has_exactly_74`,
  `it_should_keep_only_the_first_74_info_hashes_in_request_order_when_the_request_has_75`.
- UDP handler, `packages/udp-server/src/handlers/mod.rs`:
  `it_should_scrape_only_the_first_74_info_hashes_of_a_payload_with_75`.
- UDP server contract, `packages/udp-server/tests/server/contract.rs`:
  `should_return_only_the_first_74_torrent_stats_when_the_request_has_75_info_hashes`.

All of them keep their assertions under the decision. Decision 6 keeps the order of the HTTP
checks as it is: the syntax of every query parameter is checked first, then the info-hash values
within the cap are decoded and validated, and the info-hash values past it are not (see
"Validation boundary on HTTP"). The scrape cap
ADR notes that a socket-level UDP test cannot tell the receive-buffer cut from the parser cap; the
UDP handler test covers the parser cap and the UDP server contract test covers the end-to-end
result.

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Research evidence file | Commit after review of the evidence. |
| T3 | Event and counter names, and where the truncation is reported (spec text only) | Commit after the maintainer agrees. |
| T4 | "Truncated" fact and event on HTTP, with the code comments | Commit after focused validation and required review. |
| T5 | Tests | Commit after focused validation and the test design review. |
| T6 | ADR amendments and protocol docs | Commit after `linter all`. |
| T7 | Counter exposure | None: deferred on 2026-12-14. |

For test-producing work, use the `write-unit-test` skill, complete the prose-first
Arrange-Act-Assert review, and sign every commit with GPG. Complete the test design review for
each test-producing increment before starting the next one. Stop for maintainer review after the
final increment, before final verification, commit, or pull request.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md` (moved to `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`)
- [x] Spec reviewed and approved by user/maintainer (PR #3143, ACK of the maintainer and of da2ce7 on `09492a70c`)
- [x] GitHub issue created and issue number added to this spec (#3163)
- [x] Spec-only PR merged into `develop` before implementation (PR #3143, merge commit `3ba958773`)
- [x] Open questions answered by the maintainer and recorded in the spec (2026-12-09)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed, or recorded as `DEFERRED`, in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:50 UTC - Claude Code (Claude Sonnet 5.5) - Drafted the spec from the #2842 ADR inventory; verified the behavior against `torrust/develop` at `7db78c6a5`.
- 2026-12-03 12:25 UTC - Claude Code (Claude Opus 5.5) - Applied the findings of PR #3143 reviews 6156637540 (coderabbitai[bot]) and 6166115542 (da2ce7), checked against the tree: corrected the kernel-cut and one-byte-larger buffer statements; kept option C open with the text of tolerance ADR rule 7; linked the sibling spec PRs #3142, #3144, #3146 and #3148 (no GitHub issues yet) and the `generalize-error-events` draft; added dependencies, verification, the HTTP drop-report question, the ADR rules 4, 5 and 7, the existing boundary tests, the async I/O items and the test-loop checkpoints to the plan; aligned the checkpoints with the template; fixed the package names in the test command. The policy (A, B or C) and the GitHub issue stay with the maintainer.
- 2026-12-03 13:04 UTC - Claude Code (Claude Opus 5.5) - Applied round 2 of PR #3143 (coderabbitai[bot] review 6169874182, da2ce7 review 6170267010), checked against the tree: listed the three HTTP parser tests that send 101 parameters and tied the order of the count and value checks to open question 6 (with a proposal to confirm); T5 requires a socket-level UDP boundary test; Background states that the sibling draft paths are only on their open PR branches. The policy (A, B or C) and the GitHub issue stay with the maintainer.
- 2026-12-03 14:02 UTC - Claude Code (Claude Sonnet 5.5) - PR #3143 merged (`3ba958773`); created GitHub issue #3163 and moved the spec from `docs/issues/drafts/` to `docs/issues/open/3163-scrape-info-hash-cap-policy/`; updated `status` (planned), `github-issue`, `spec-path`, `branch` and the checkpoints. The Type field of #3163 could not be set by the bot account and is left to the maintainer. The policy (A, B or C) stays with the maintainer.
- 2026-12-09 13:48 UTC - Claude Code (Claude Opus 5.5) - From PR #3176 (issue #3175), on da2ce7 review 6247131556: the sibling table and the Background prose now state that all four sibling spec PRs are merged (#3142 on 2026-12-04, #3144 and #3146 on 2026-12-03, #3148 on 2026-12-08), that the `ip` spec is the open issue #3175 and that the other three specs are still under `docs/issues/drafts/` (checked 2026-12-09); the stale 2026-12-03 statements (open PRs, no issue, draft paths only on PR branches) are removed.
- 2026-12-09 16:04 UTC - Claude Code (Claude Fable 5.2) - The maintainer answered the six open questions, one at a time, and asked for the spec to be updated before implementation. Recorded in "Maintainer decisions": option A; malformed, policy limit and transport limit are distinguished; the HTTP cap of 100 is a policy limit with its own "scrape truncated" event and counter (HTTP only, detect only, exposure follows Open Question 10 of the rejection-counter spec); the UDP cap of 74 is a transport limit with no counter and no receiver change; both go in a new "Register of policy limits" in the tolerance ADR; rule 7 covers the difference with no exception. Aligned the scope, the ADR section, the plan (T2 done, T7 added and blocked), the acceptance criteria, the manual scenarios and the risks. The maintainer also decided that #3163 stays a standalone issue (`epic: null`).

- 2026-12-09 16:16 UTC - Claude Code (Claude Fable 5.2) - Applied the four findings of PR #3191 review 6264371802 (coderabbitai[bot]), each checked against the tree: a counter at zero is not by itself a reason to reject (register row); the validation boundary on HTTP is stated (the `Query` syntax check covers the whole query, the cap applies to info-hash decoding and validation) with a test for `info_hash=a=b` past the cap; T5 separates the tests that must fail before T4 from the ones that pin existing behavior; the event of a manual request gets its own scenario M3, blocked on T7.
- 2026-12-09 18:58 UTC - Claude Code (Claude Fable 5.2) - PR #3191 merged. T1: gathered the BEP texts and the client evidence in `client-evidence.md`. Nothing contradicts the decision: BEP 48 states no maximum; libtorrent (qBittorrent, Deluge) and rTorrent send one hash per scrape; Transmission sends at most 60 on both protocols. Two points for the maintainer: BEP 15 says "Up to about 74 torrents can be scraped at once", a capacity and not a rule; and Transmission treats a truncated successful response as a success with unknown counts.
- 2026-12-11 13:12 UTC - Claude Code (Claude Fable 5.2) - The maintainer reviewed the T1 evidence and asked where the 74 of BEP 15 comes from. Researched the history of the XBT Tracker document and code, of the BEP, of opentracker and of this repository: no source records the reason; the original tracker's 2048-byte buffer does not explain it; a 1500-byte packet budget is consistent and unconfirmed; here the literal 74 came first (2021) and the 1496-byte buffer later (2022). Recorded in `client-evidence.md`. The maintainer kept option A and decision 4, with the 74 worded as an implementation policy based on the conventional reading of BEP 15. T1 is done.
- 2026-12-11 17:03 UTC - Claude Code (Claude Fable 5.2) - T3 agreed with the maintainer. He rejected a separate `TcpScrapeTruncated` event: events are agnostic facts and are not designed for one consumer, and many small events make a listener of several facts harder. Agreed: a `truncated` field on the existing `TcpScrape` event and on the parsed `Scrape` request; its own counter `http_tracker_core_scrapes_truncated_total`, exposed in T7; no change to the HTTP response (the flag is for the operator); the breaking change of `Scrape` is accepted. Recorded in "T3 agreement (2026-12-11)".
- 2026-12-11 17:12 UTC - Claude Code (Claude Fable 5.2) - T4, T5 and T6 done. T4: `Scrape::truncated` in `http-protocol` (the parser compares the number of `info_hash` parameters with the limit and decodes nothing past it) and `truncated` on `Event::TcpScrape` in `http-core`; comments at both limits link to the register. T5: the parser, service and extractor tests of the flag at 100 and 101 failed before the change and pass after it; the `info_hash=a=b` extractor test and the new main-application test `scrape-protocol-parity` (1 and 74 info hashes over HTTP and UDP) pin existing behavior, and each was run once against a deliberately wrong expectation and failed. `should_return_only_the_first_74_torrent_stats_when_the_request_has_75_info_hashes` still passes unchanged, so no UDP test was added. T6: both ADRs amended, HTTP and UDP protocol docs updated. T7 stays blocked. The acceptance criteria are left for the task reviewer.
- 2026-12-11 17:15 UTC - Claude Code (Claude Fable 5.2) - Manual verification M1 and M2 done against a local tracker; see `manual-verification-evidence.md`. HTTP: 101 and 100 `info_hash` parameters both return 100 entries and no error. UDP: 75 info hashes return 74 entries and no error. M3 stays blocked on T7.
- 2026-12-11 17:57 UTC - Claude Code (Claude Fable 5.2) - Completion review of T1 and T3 to T6, and round 1 of PR #3230 (da2ce7 review 6303666200, eight findings, all applied; see `docs/pr-reviews/pr-3230-review/PR-REVIEW.md`). No `implementation-retrospective.md` is written now. The one deviation from the first plan is the event: a field on `TcpScrape` and not a separate event. It was agreed in T3 before any code, and "T3 agreement (2026-12-11)" records it with its reason, so a retrospective would repeat that section. The issue is not complete: T7 is blocked. The retrospective is assessed when T7 is done or moved. Also in this round: the counter is worded as not implemented (not as "not exposed"); the register rule is scoped to what one inbound request may carry; the manual evidence V1 was run again with its commands and configuration recorded, and V3 quotes the debug log lines of the two events.
- 2026-12-14 12:05 UTC - Claude Code (Claude Fable 5.2) - PR #3230 merged on 2026-12-14 (T1 and T3 to T6). The maintainer then decided that the counter is not implemented now: T7 and M3 are `DEFERRED`, not moved, and the issue closes without them; the response stays unchanged and clients are told by the documentation only. Recorded in "Decision of 2026-12-14: no counter for now", with his replies. The register row of the tolerance ADR and the amendment of the scrape cap ADR, which both named task T7, are updated in the same pull request.
- 2026-12-14 16:59 UTC - Claude Code (Claude Fable 5.2) - PR #3264 merged on 2026-12-14 at 16:58 UTC, which closed issue #3163. Archived this spec to `docs/issues/closed/` with `status: done` and `related-pr: 3264`, and repointed the two ADR links to `client-evidence.md`. Ticked the checkpoints that the record supports: implementation (T1 and T3 to T6 done, T7 `DEFERRED` by the maintainer), automatic verification, manual verification (M1 and M2 done, M3 `DEFERRED`), completion review, spec progress, issue closed and spec moved. No task review (`review-task`) ran on this work, so the acceptance criteria and the two reviewer checkpoints stay unticked. Retrospective assessed: written as `implementation-retrospective.md`, because the work left reusable findings (a planned counter that was deferred once someone asked what an operator does with it, three statements broader than the evidence, and a stale GitHub description, which was updated on 2026-12-14 with the maintainer's approval).

## Acceptance Criteria

- [ ] AC1: The over-cap scrape policy is decided by the maintainer (done, 2026-12-09) and the T1 evidence is recorded and does not contradict it, or the contradiction was taken back to the maintainer.
- [ ] AC2: A truncated HTTP scrape emits its `TcpScrape` event with `truncated: true`, and a scrape with exactly 100 `info_hash` parameters emits it with `truncated: false` (see "T3 agreement"). The parser reports the truncation without decoding or validating any parameter past the cap.
- [ ] AC3: The tolerance ADR defines "policy limit" and "transport limit" and has a "Register of policy limits" with the HTTP scrape row and the UDP datagram row; its register of tolerances is unchanged; its inventory row for the scrape cap points to this issue. The scrape cap ADR's "no log or metric" decision is amended. The code at each limit carries a comment that links to the register.
- [ ] AC4: Tests pin the behavior with literal counts. The existing truncation tests listed under "Implementation Plan" already pass on `develop`, so this criterion is met only by T5's additions: the flag at 100 and 101 parameters, the event at 100 and 101, the invalid info hash past the cap, the malformed query parameter past the cap, and the parity test up to 74 hashes.
- [ ] AC5: Documentation that states the scrape limits matches the final behavior, including that an over-cap UDP scrape is neither counted nor rejected.
- [ ] AC6: The counter fed by the event is exposed where Open Question 10 of the rejection-counter spec decides and manual scenario M3 is done, or the maintainer has moved that step and M3 to the rejection-counter issue and the progress log says so, or the maintainer has deferred that step and M3 and the spec records the decision (added on 2026-12-14; see "Decision of 2026-12-14: no counter for now").
- [ ] The UDP receive path (`packages/udp-server/src/server/receiver.rs`, `MAX_PACKET_SIZE`) is unchanged.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`, or are recorded there as `DEFERRED` with the maintainer's decision (added on 2026-12-14 for M3)
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-udp-protocol -p torrust-tracker-udp-server -p torrust-tracker-axum-http-server`
  (package names from the `packages/*/Cargo.toml` manifests). Add `-p torrust-tracker-http-core`
  or `-p torrust-tracker-udp-core` when T3 places the counter or the drop report in those
  packages.
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`, `DEFERRED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | HTTP scrape with 101 info hashes against a local tracker | `curl` with 101 `info_hash` parameters, then with exactly 100 | 101: 100 entries. 100: 100 entries. Neither is an error | DONE | `manual-verification-evidence.md` section V1 |
| M2 | UDP scrape with 75 info hashes | `torrust-tracker-client` UDP scrape with 75 hashes, checking the transmitted count | 74 entries and no error | DONE | `manual-verification-evidence.md` section V2 |
| M3 | The "scrape truncated" event of a human-sent request is visible | The two `curl` requests of M1, reading the exposed counter before and after each | The counter grows by 1 after the 101-hash request and does not change after the 100-hash request | DEFERRED | `manual-verification-evidence.md` section V3 |

M3 is blocked on T7: until the counter is exposed, nothing shows a person that their own request
emitted the event, and the automated test of T5 is not evidence for a manual request. If the
maintainer moves T7 to the rejection-counter issue, M3 moves with it, and the evidence file of this
issue records M3 as moved, with the link, not as done.

On 2026-12-14 the maintainer deferred T7, so M3 is deferred with it: there is no counter to read.
The evidence file records M3 as deferred, not as done.

Record the toolchain or runtime for every validation command result.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |
| AC4 | TODO | |
| AC5 | TODO | |
| AC6 | TODO | |

## Risks and Trade-offs

- **BEP 15 gives a capacity, not a rule.** T1 found that the sentence about 74 torrents has no
  "must" and no recorded derivation, so a scrape with 75 hashes is not clearly malformed. The UDP
  case is therefore recorded as the tracker's own transport limit and is worded that way in the
  register. T1 found nothing against BEP 48 having no maximum.
- **An over-cap UDP scrape stays invisible.** The tracker serves 74 results and records nothing.
  Accepted by the maintainer: a client that follows BEP 15 never sends one, a client that does
  can see the short answer, and detecting it costs a check on the UDP hot path.
- **The event exists before anything shows it.** T4 can finish while T7 is blocked on Open
  Question 10. Until then the counter is only observable in tests. Mitigation: T7, AC6 and the
  blocked manual scenario M3 keep the gap visible, and the maintainer decides whether the issue
  waits. Outcome (2026-12-14): the maintainer deferred the counter, so the event field stays with
  no consumer in the tracker. It is covered by tests and is what a later counter reads.
- **A public type changes.** Passing the "truncated" fact out of the parser changes `Scrape` or
  the service call in `http-protocol`, a package meant for extraction. Accepted for
  `3.0.0-develop`; T3 chose a `truncated` field on `Scrape`, and the maintainer accepted the
  breaking change.
- **Two registers in one ADR.** The tolerance ADR now also holds limits that are not tolerances.
  The maintainer chose a separate table so the register of tolerances keeps its meaning.
- **Naming drift.** The counter name must follow the rejection-counter spec to avoid two
  conventions; that spec is still a draft, so the name may need to change with it.
- **Not abuse protection.** Per ADR 20261005124222, a per-request cap bounds one request, not
  total load; this issue does not change that.

## Open Questions for the Maintainer

The six questions of the first version of this spec were answered on 2026-12-09; see "Maintainer
decisions". One point is open and is not this issue's to decide:

1. Where the counter is exposed: Open Question 10 of the
   [rejection-counter draft spec](../../drafts/inbound-rejection-counter/ISSUE.md). T7 waits for
   it.

Closed for this issue on 2026-12-14: the maintainer deferred T7 ("Decision of 2026-12-14: no
counter for now"), so nothing here waits for that question. No question is open.

## Implementation Completion Review

- Retrospective: [`implementation-retrospective.md`](implementation-retrospective.md), written in the close-up of this issue on 2026-12-14. Before that this line said `Deferred to the completion of T7` (see the progress-log entry of 2026-12-11 17:57 UTC); T7 was deferred on 2026-12-14, so the assessment was made at the close-up.
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md`; otherwise record in the progress log why none
  was needed.
- When an independent reviewer receives this folder-style specification, it writes its result as
  a JSON reply file in the `agent-replies/` folder of the specification, named
  `<agent>-<subject>-r<round>.json` and validated against
  `docs/schemas/agent-reply-v1.schema.json`. A review made on a branch that does not have the
  reviewer agent yet is recorded in `agent-review-reports.md`, created from
  `docs/templates/AGENT-REVIEW-REPORTS.md`.

## References

- Parent record: issue #2842 (tolerance ADR) and its task T4
- Closed spec: [#2417](../../closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md)
- ADRs: `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`
- BEP 15 (UDP, "up to about 74 torrents"), BEP 48 (HTTP scrape)
- EPIC #2411 (spam and abuse resistance)

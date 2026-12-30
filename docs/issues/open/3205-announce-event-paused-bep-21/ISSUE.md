---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p2
epic: null
github-issue: 3205
spec-path: docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md
branch: "3205-announce-event-paused-bep-21-spec-decisions"
related-pr: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - research-external-evidence
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/research-external-evidence/SKILL.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/http-core/src/services/announce.rs
    - packages/udp-protocol/src/request.rs
    - packages/udp-protocol/src/announce.rs
    - packages/udp-core/src/peer_builder.rs
    - docs/issues/closed/3187-http-announce-empty-event/ISSUE.md
    - docs/issues/drafts/inbound-rejection-counter/ISSUE.md
    - docs/issues/open/3205-announce-event-paused-bep-21/manual-verification-evidence.md
    - docs/issues/open/3205-announce-event-paused-bep-21/external-evidence.md
---

<!-- skill-link: create-issue -->

<!-- cspell:ignore arvidn opentracker chihaya webtorrent downloaders -->

# Issue #3205 - Decide what the tracker does with the BEP 21 `paused` announce event (HTTP `event=paused`, UDP event 4)

## Goal

Decide, with the evidence on record, whether the tracker keeps refusing the announces that
libtorrent and Transmission send for a partial seed, and make the code, the tests and the
[inbound tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
say the same thing.

## Background

### The bug in plain terms

A user downloads only some files of a multi-file torrent. When those files are complete, the
client has nothing more to download and is not a seed either. BEP 21 calls this a partial seed and
says the client MUST add `event=paused` to every announce while it is in that state.

1. A libtorrent-based client (qBittorrent, Deluge) or Transmission in that state announces to an
   HTTP tracker with `event=paused`. libtorrent announces to a UDP tracker with the event number 4.
2. This tracker's HTTP parser knows `started`, `stopped`, `completed` and `empty`. It answers
   `Invalid announce request: invalid param value paused for event`.
3. This tracker's UDP parser accepts the event numbers 0 to 3. It answers with an error packet,
   `Invalid request: Invalid announce event`, and logs the request at `ERROR`.
4. The peer is not stored. It gets no peer list, and no other peer learns about it from this
   tracker, although it holds complete files it could upload. Because the client sends the value in
   every announce, this lasts as long as the state does.

What it violates: nothing the tracker promises. The tracker does not claim to implement BEP 21,
which is a Draft. The cost is to the swarm: a peer that could upload is invisible on this tracker,
and the two most used open-source client families behave this way by design.

What is observable today: the refusals (reproduced, see below) and, on UDP, an `ERROR` log line
that names no event number. No metric counts them by field. How many real announces are refused is
**not known**.

### What the documents say

Quotes and sources are in [external-evidence.md](external-evidence.md).

- BEP 21 (status Draft, last modified 2016-07-21) defines the partial seed, requires `event=paused`
  in every announce of one, and says a tracker that supports the extension MUST add a `downloaders`
  field to the scrape reply (`incomplete - downloaders` is then the number of partial seeds). It
  speaks of the HTTP parameter only. It says nothing about UDP or about the announce reply.
- BEP 15 (Accepted) defines the UDP event numbers 0 to 3.
- No document found gives `paused` a UDP number. The number 4 is what libtorrent's enum happens to
  hold and what webtorrent's bittorrent-tracker accepts.

### What the tracker does (`develop` at `09eaff452`, reproduced 2026-12-09)

`develop` has since moved to `86a5bff4e` by a documentation-only merge.

| Where | Behavior |
| ----- | -------- |
| `impl FromStr for Event` (`packages/http-protocol/src/v1/requests/announce.rs`) | Matches `started`, `stopped`, `completed`, `empty`. Any other word is `ParseAnnounceQueryError::InvalidParam`. |
| `Request::parse_bytes` (`packages/udp-protocol/src/request.rs`) | `!matches!(request.event.0.get(), 0..=3)` gives the sendable error "Invalid announce event". |
| `impl From<AnnounceEventBytes> for AnnounceEvent` (`packages/udp-protocol/src/announce.rs`) | `1`, `2`, `3` map to their events and `_ => Self::None`. The catch-all arm is unreachable for an inbound request because the parser refuses first. |
| `peer_builder::from_request` (`packages/udp-core/src/peer_builder.rs`) and `http-core` `services/announce.rs` | Map the four wire events to the four domain events. The domain (`primitives::AnnounceEvent`) has `Started`, `Stopped`, `Completed`, `None`. |

Observed on a locally run tracker
([manual-verification-evidence.md](manual-verification-evidence.md)):

| Request | Reply |
| ------- | ----- |
| HTTP `event=paused` | `d14:failure reason62:Invalid announce request: invalid param value paused for evente` |
| HTTP `event=started`, and no `event` | accepted |
| UDP event `0` | accepted |
| UDP event `4` | error packet, `Invalid request: Invalid announce event` |
| UDP event `5` | the same error packet |

The released `v3.0.0` refuses both as well: its HTTP parser matches three words
(`src/servers/http/v1/requests/announce.rs`) and its UDP parsing is the `aquatic_udp_protocol`
crate, where the `0..=3` check comes from.

### Tests that pin it today

- HTTP: `it_should_fail_if_the_event_param_is_invalid` (value `INVALID_EVENT_VALUE`) and
  `it_should_name_an_invalid_event_and_no_source_path_when_the_event_is_parsed_on_its_own` (value
  `x`), both in `packages/http-protocol/src/v1/requests/announce.rs`. No test names `paused`.
- UDP: none. No test sends an event outside 0 to 3. The `quickcheck` generator for
  `AnnounceRequest` only produces valid events.

### Evidence about clients

All of it is read from source, at the commits named in
[external-evidence.md](external-evidence.md). Nothing was captured from a running client.

| Client | HTTP | UDP | Since |
| ------ | ---- | --- | ----- |
| libtorrent (qBittorrent and Deluge use it and have no announce code of their own) | `event=paused` when the torrent is finished and not a seed. It replaces `started` and the regular announce; `completed` is not sent; `stopped` is kept. | the number 4, on the same condition | 0.16.0 (2012) |
| Transmission | `event=paused` for a partial seed, unless the event is `stopped` | never 4: the ordinary 0 to 3 | 1.50 (2009) |
| rTorrent, aria2, BiglyBT | never | never | |

In both senders `left` is above zero for a partial seed, so this tracker would count the peer as a
leecher (`incomplete`), which is what BEP 21 expects of `incomplete`.

This corrects the note that started this issue on one point: Transmission does not send "0 over
UDP" for a partial seed, it sends its ordinary event (2 for `started`, for example).

Other trackers, which are not evidence under rule 3 of the ADR: opentracker, XBT and Ocelot ignore
any unknown event; bittorrent-tracker and the qBittorrent embedded tracker accept `paused` by name
(bittorrent-tracker also 4 over UDP); chihaya and aquatic refuse it. None returns `downloaders`.

Issue #1448 (2025-04-14) recorded `Invalid announce event` from UDP clients in the demo tracker's
logs. It names no event number and no client, so it does not show that those were partial seeds.

## Decision to make

**Decided on 2026-12-14 by the maintainer: option B in this issue, and option D (full BEP 21) as a
separate feature issue.** The tracker is to implement BEP 21, which he judges important. BEP 21
therefore becomes a specification the tracker implements: `event=paused` over HTTP is
specification-allowed, not a tolerance. The UDP number 4 is in no BEP; it is accepted as a
registered tolerance for what a client implements outside the specification, with libtorrent's
source as the evidence. The work is split in two so that the refusal, which is a bug, is fixed
first and the feature gets its own specification. The answers to all eight open questions are in
"Open Questions for the Maintainer". The text below is kept as the record of what was weighed.

Two values are in question and they do not stand on the same ground: `event=paused` over HTTP is
written in a BEP; the number 4 over UDP is written nowhere.

| Option | Behavior | Under the #2842 rule |
| ------ | -------- | -------------------- |
| A. Keep refusing both | No behavior change. Add the missing tests, and say in the docs and the ADR inventory that `paused` and 4 are refused and why. | The tracker reads "its protocol specification" (rule 1) as BEP 3 and BEP 15 only, and holds that source evidence without a measured share does not meet "a meaningful share of real clients" (rule 3). |
| B. Accept HTTP `paused` as specification-allowed; accept UDP 4 as a registered tolerance | Both are a regular announce (domain event `None`). One register row, for UDP 4. Scrape is unchanged. | BEP 21 is a published specification that allows the HTTP value. The UDP number is in no specification, so it needs evidence, and has it: a named open-source client, its versions and its source. |
| C. Accept both as registered tolerances | Same behavior as B. Two register rows, each with its counter. | A Draft BEP the tracker does not implement is not "its protocol specification"; both values are tolerated malformed values, with the client source as evidence. |
| D. Implement BEP 21 | As B, plus the tracker remembers which peers are partial seeds and the scrape reply gains `downloaders`. | A feature, not a tolerance decision. It adds peer state and a scrape field. |

**Recommendation: B, and D as a separate feature issue if wanted.** Reasons, in order of weight:

1. The evidence rule 3 asks for exists, for both values and from the clients the rule weighs most:
   libtorrent (with qBittorrent and Deluge) and Transmission, by source, on every maintained branch
   read, for more than ten years of releases. This is "a named client and version that sends the
   value", from "the client's source".
2. The refusal is not a one-off. BEP 21 makes the client repeat `paused` in every announce, so a
   refused partial seed stays outside the swarm on this tracker for as long as it is one.
3. Accepting costs no domain change. Both values become the domain event `None`, which the domain
   already has (rule 6), and `left` already makes the peer a leecher.
4. Rule 7: UDP and HTTP must agree on a value both can express. libtorrent expresses the same state
   on both, so accepting only the HTTP word would leave the same client refused over UDP.
5. Between B and C the behavior is the same. The difference is bookkeeping: under C the HTTP word
   also needs a register row and a counter. B is recommended because the HTTP word is not
   malformed: a published BEP defines it. Calling it a tolerance would say the BEP is wrong.

The case for A, so that it is on record: BEP 21 has been a Draft since it was created in 2008 and the tracker does
not implement it; nothing measured says how many announces are affected (issue #1448 does not);
chihaya and aquatic refuse it and are widely deployed; and accepting `paused` while not returning
`downloaders` is a partial reading of BEP 21, whose scrape sentence starts "If the tracker supports
this extension". Under A the next step is the rejection counter (spec
[inbound-rejection-counter](../../drafts/inbound-rejection-counter/ISSUE.md)): measure first, decide after.

Why not D here: it needs a per-peer flag in the swarm, a new field in `SwarmMetadata` and in both
scrape replies (BEP 15 has no place for it over UDP), and no client read depends on it to work
(libtorrent reads `downloaders` when present and defaults to -1). No other tracker read returns
it. It deserves its own specification.

This recommendation rests on client source and on the text of the BEPs. It does not rest on a
capture or on a measured share of traffic; neither exists yet.

### Effect on the #2842 ADR

The inventory row "Announce event outside the defined set: rejected, rejected, Consistent" is
amended whatever is chosen. It names the set per protocol and records this finding:

- A: UDP `0..=3`; HTTP the four words. `paused` and 4 are refused; BEP 21 is not implemented;
  link to this issue and its evidence. No register row.
- B: UDP `0..=3` by BEP 15 plus the tolerated 4; HTTP the four words plus `paused` by BEP 21.
  One register row:

  | Field | Protocols | Tolerated values | Normalized to | Evidence | Metric | Reconsider when |
  | ----- | --------- | ---------------- | ------------- | -------- | ------ | --------------- |
  | Announce event | UDP | 4 | no event (0) | libtorrent since 0.16.0 writes its `event_t::paused` enum value for a partial seed (`include/libtorrent/tracker_event.hpp`, `src/udp_tracker_connection.cpp`); see this issue's `external-evidence.md` | the tolerance counter of rule 5 | a BEP gives `paused` a UDP number (then it is specification-allowed and the row is removed), or the counter shows no use |

- C: as B, with a second row for HTTP `paused` (evidence: libtorrent and Transmission source).
- D: as B, and the ADR is not the place for the feature; the new issue records it.

The row for the empty `event=` value
([http-announce-empty-event](../../closed/3187-http-announce-empty-event/ISSUE.md)) changes the same inventory
row. Whichever issue is implemented second rebases its amendment on the first.

The amendment follows the rule for patching ADRs of the
[maintain-adrs-by-amending-or-superseding](../../closed/3186-maintain-adrs-by-amending-or-superseding/ISSUE.md)
specification. If that rule is not implemented yet, it uses the form of the ADR's existing
Amendments section.

## Decision History

The record of what the tracker did with `paused`, why, and why it changed. The implementation
copies the rows that matter into the ADR amendment.

| When (UTC) | Where | Decision | Why | Why it replaced the one before |
| ---------- | ----- | -------- | --- | ------------------------------ |
| 2023-02-15 | Commit `74ed59221` (#184, Axum HTTP tracker, optional announce params) | The HTTP `Event` has `started`, `stopped`, `completed`. Any other word is an invalid parameter. | Not recorded. Nothing shows BEP 21 was considered. | First implementation. |
| Before `v3.0.0` | Dependency `aquatic_udp_protocol` | UDP parsing is the aquatic crate, which refuses an event outside `0..=3`. | Not a decision of this project: the check came with the crate. | First implementation. |
| 2025-04-14 | Issue #1448 | No decision. `Invalid announce event` seen from real UDP clients in the demo logs; the proposal was to lower the log level. | The errors were read as client noise. The event number was not looked at. | |
| 2026-05-05 | Commits `5d062ebd2` and `978327c5e` (#1732, internal fork of the aquatic packages, absorbed into `udp-protocol` the next day) | The `0..=3` check is now this repository's code (`packages/udp-protocol/src/request.rs`). | The fork copied the crate as it was. | The check is now ours to decide. |
| 2026-11-11 | The #2842 ADR | General rule: reject what the specification does not allow; tolerate only with evidence. Inventory row: event outside the defined set is rejected on both protocols, "Consistent". | UDP and HTTP disagreed about `left` by accident. | The row did not ask whether a value outside the set is one that real clients send. |
| 2026-12-03 | Spec of the empty `event=` issue (PR #3167) | No decision. The finding is recorded: libtorrent and Transmission send `paused`, and the tracker refuses it. | Found while reading client source for another value. | Opened the question this issue answers. |
| 2026-12-09 | This spec | Proposed: B. Not decided. | See "Decision to make". | Waits for the maintainer. |
| 2026-12-14 | The maintainer, in the session of this issue | B here; full BEP 21 (D) as a separate feature issue. HTTP `paused` is specification-allowed because the tracker implements BEP 21; UDP 4 is a registered tolerance on libtorrent's source, with no measured share. The UDP event check moves to `udp-core`. Priority `p2`. | BEP 21 is important to him. The refusal is a bug and is fixed first; the feature (partial-seed state, scrape `downloaders`) has design questions of its own. | The refusal was never a decision (rows above). This is the first one. |

What would change the decision later, and where to record it:

- A capture or the rejection counter showing the real share of `paused` announces: under A it is
  the measured evidence to move to B; under B or C it confirms or removes the register row.
- BEP 21 changing status, or any BEP giving `paused` a UDP number: follow it, and add a row here
  and in the ADR.
- libtorrent or Transmission changing what they send.

## Scope

### In Scope

- The maintainer's decision among A, B, C and D, recorded in the Decision History.
- Under B or C: accept `event=paused` over HTTP and event 4 over UDP as a regular announce.
- Tests that pin the chosen verdict for `paused` and 4, and for an unknown word and the number 5,
  on both protocols, including the parity test rule 7 asks for.
- The rustdoc of the event types, the `axum-http-server` crate docs row for `event`, and the ADR
  inventory row (and register row under B or C).
- A capture from a real client with deselected files, made during implementation (scenario M3) in
  containers with a pinned image and client version, so that it can be repeated.
- The refused UDP event number carried in the error value, so that the existing log line and the
  `UdpError` event show it. No log line is added and no log level changes.

### Out of Scope

- The scrape `downloaders` field and any partial-seed state (option D): its own feature issue, [issue #3329](../3329-bep-21-partial-seeds/ISSUE.md).
- The empty `event=` value and the word `empty`
  ([http-announce-empty-event](../../closed/3187-http-announce-empty-event/ISSUE.md)).
- The rejection counter itself ([inbound-rejection-counter](../../drafts/inbound-rejection-counter/ISSUE.md)).
- Announce `ip`, `port=0`, `num_want` and the scrape cap, which have their own specifications.
- The log level of UDP parse errors and of any other refusal caused by the client. That is issue
  #1166, which gets its own specification and ADR.
- Counting the refusals: the rejection counter issue.
- Answering issue #1448 with traffic: the demo tracker is shut down, so there is nothing to read.
- A `paused` option in `torrust-tracker-client`.

## Architectural Decisions

- Related ADRs:
  [Reject malformed inbound protocol values unless real clients need the tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
  (amended by this issue) and
  [Keep protocol and domain types decoupled](../../../adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md)
  (the wire types gain a value; the domain event does not).
- ADRs to create: none known. Option D would need its own decision record in its own issue.

Design constraints under B or C:

- HTTP: `Event` gains a `Paused` variant parsed from `paused`. The conversion in `http-core` maps
  it to the domain `AnnounceEvent::None`. The domain enum is not changed.
- UDP: the wire field stays `AnnounceEventBytes(I32)`. The value 4 is accepted and becomes the
  domain `None`. The code that accepts it carries a comment that links to the ADR (rule 4).
- UDP, the conversion that already exists: `From<AnnounceEventBytes> for AnnounceEvent` in
  `packages/udp-protocol/src/announce.rs` maps 1, 2 and 3 to their events and **every other
  value** to `AnnounceEvent::None`, so 4 and 5 both become `None` there. The `udp-protocol`
  `AnnounceEvent` enum has no `Paused` variant. `peer_builder::from_request` calls this conversion
  first. The check of this issue therefore reads the raw wire value (`announce_request.event`)
  before that conversion: once converted, 4, 5 and 0 cannot be told apart.
- UDP, place of the check (decided 2026-12-14, open question 5): it moves out of the wire parser
  into the fallible conversion in `udp-core` (`peer_builder::from_request`), as the maintainer
  decided for `port = 0` on 2026-12-03
  ([announce-port-zero-udp-http-parity](../../closed/3169-announce-port-zero-udp-http-parity/ISSUE.md), decision
  2). The decision which numbers are accepted, 4 included, and which are refused then sits in one
  project-owned place, and the wire parser accepts every `i32`, as it does for `num_want`. This
  does not make `udp-protocol` free of leniency: its lossy conversion above still turns any
  unknown number into `None`. This issue does not change that conversion; it only stops relying
  on it by checking the raw value first.
- The number 5 and any other value outside the accepted set stay refused. The reply text
  changes, as it did for `port = 0`: the refusal now comes from `udp-core` as a new
  `FromRequestError` variant, which the server answers through the existing
  `UdpAnnounceError::InvalidAnnounceRequest` path (`Error::client_message` in
  `packages/udp-server/src/error.rs`) as `Invalid announce request: <the variant's text>`. Today's
  text, `Invalid request: Invalid announce event`, belongs to the parser's error and goes away
  with the parser's check. No server-side mapping is added to keep the old text: the `port = 0`
  issue made the same change, and the client error text ADR lets a reply text change. The
  variant's text names the field and the refused number, as `NegativeNumberOfBytes` does for a
  byte count.
- Order of the checks. Today the parser refuses event 5 before the connection id is looked at.
  After the move, `AnnounceService::handle_announce` (`packages/udp-core/src/services/announce.rs`)
  validates the connection cookie first and calls `peer_builder::from_request` after it. So a
  packet with event 5 **and** an invalid connection id is answered with the connection-id text,
  not with the event error, and it counts as a connection-id error for the ban service. The event
  refusal described here applies to a request with a valid connection id. This is the order
  `port = 0`, the byte counts and `num_want` already have; this issue does not add a second,
  earlier event check to keep the old order.
- The error that refuses a UDP event carries the refused number. The log line
  `packages/udp-server/src/handlers/error.rs` already writes for it then shows the number, and so
  does the `UdpError` event. No new log line and no level change: a client can already cause one
  line per packet, and whether that line should exist at `ERROR` is issue #1166.
- Where `paused` becomes "no event", for the BEP 21 feature issue (#3329) to change. HTTP: one place, the
  conversion in `http-core` from `Event::Paused` to the domain `None`. UDP: two places, the
  `udp-protocol` conversion above, which turns 4 into its own `None`, and then the domain mapping
  in `peer_builder::from_request`. Whether the feature issue (#3329) changes the `udp-protocol`
  conversion too, or only the domain mapping, is its design question 9: how `udp-protocol`
  represents `paused` (a new enum variant, or the raw number read in `udp-core`, its
  recommendation 9A, not yet decided). This issue adds no `Paused` variant to `udp-protocol`.

## Design and Ownership Review

Not applicable: no child process, asynchronous I/O, readiness wait, resource cleanup or reusable
fixture is added.

## Bug-Fix Process

Follows the [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill.

1. Analysis: done. The deciding code is `impl FromStr for Event` (HTTP) and the range check in
   `Request::parse_bytes` (UDP). Hypothesis: both refuse because neither was written with BEP 21
   in mind, not because someone decided to refuse it.
2. Reproduction: **Reproduced**, recorded in
   [manual-verification-evidence.md](manual-verification-evidence.md) (V1 HTTP, V2 UDP). The
   requests are hand-built; a real client was not run (V3, `TODO`).
3. Regression-test boundary: see the next section.
4. Red tests before the fix, with the failing output recorded (under B or C).
5. Fix: the parser changes above.
6. Green tests and the like-for-like recheck of V1 and V2 on the final build.

Under A there is no fix: steps 4 to 6 become "add the tests that pin the refusal; they pass at
once".

## Regression Test Strategy

The smallest deterministic boundary is a unit test at each parser, because each parser alone
decides the verdict:

| Layer | Test | Under B or C | Under A |
| ----- | ---- | ------------ | ------- |
| `http-protocol` (unit) | `"paused".parse::<Event>()` | gives the `Paused` variant; red before the fix | fails with `InvalidParam` |
| `http-protocol` (unit) | an unknown word (`x`) | still fails with `InvalidParam` (exists today) | same |
| `http-core` (unit) | the `rstest` table of `it_should_map_the_announce_event_to_the_announcement_event` | new case `paused` maps to `AnnounceEvent::None` | not needed |
| `udp-protocol` (unit) | `Request::parse_bytes` with event 4, and with event 5 | gives an announce request for both, because the parser no longer checks the event; red before the fix | gives the sendable error "Invalid announce event" |
| `udp-core` (unit) | `peer_builder::from_request` with wire event 5 and with -1 | refused with the new `FromRequestError` variant, which carries the number | under A the check stays in the parser and the reply stays "Invalid announce event" |
| `udp-core` (unit) | `handle_announce` with event 5 and an invalid connection id, cookie validation on | the connection cookie error, not the event error | not needed |
| `udp-server` (unit) | `Error::client_message` for the new variant | `Invalid announce request:` followed by the variant's text | not needed |
| `udp-core` (unit) | `peer_builder::from_request` with wire event 4 | domain event `None` | not needed |
| `axum-http-server` and `udp-server` (contract) | one announce with `paused` / 4 against a running server | accepted; the peer is in the next peer list | refused with today's text |
| Parity (rule 7) | the same event values through both protocols up to accept or refuse | `paused` / 4 accepted on both, unknown / 5 refused on both | all refused on both |

Where the parity test lives follows what the `num_want` issue decides for its own parity test
([num-want-parity](../../closed/3173-num-want-parity/ISSUE.md), decision D5); this issue does not choose a second
place.

## Implementation Plan

Strategy: one small progressive change, tests first. No spike and nothing in parallel. T2 is done
during implementation (decided 2026-12-14); it does not gate the other tasks.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output | Depends on | Verified by |
| --- | ------ | ---- | ----------------------- | ---------- | ----------- |
| T1  | DONE | Maintainer decision A, B, C or D | A row in the Decision History with the option and the reasons. Decided 2026-12-14: B, and D as a separate feature issue. | None | The row exists and names the maintainer's reasons |
| T2  | TODO | Capture from a real client | Scenario M3: a libtorrent-based client and Transmission, each with a finished torrent that has deselected files, announce to a local tracker over HTTP and UDP; the request lines and event numbers are recorded in `manual-verification-evidence.md` V3. Run in containers; record the image and its digest and the client version so the capture can be repeated. | The implementing session asks the maintainer for permission to pull and run the images | V3 is `DONE` with the captured requests, the images and the versions |
| T3  | TODO | Parser and conversion tests | The unit rows of the Regression Test Strategy. Under B or C the `paused` and 4 tests are recorded failing. | T1 | The red run is in the evidence file |
| T4  | TODO | HTTP change (B, C) | `Event::Paused`, its `Display`, the `http-core` mapping to `None`. | T3 | `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-http-core` |
| T5  | TODO | UDP change (B, C) | The event check moves to `udp-core` (`peer_builder::from_request`) and reads the raw wire value before the `udp-protocol` conversion to `AnnounceEvent`, which maps every unknown number to `None`. Event 4 is accepted and becomes `None`; the comment links to the ADR. The error for any other number is a new `FromRequestError` variant that carries the refused number; the server answers it through the existing `InvalidAnnounceRequest` path, so the reply becomes `Invalid announce request: <the variant's text>` and no client-message mapping is added. | T3 | `cargo test -p torrust-tracker-udp-protocol -p torrust-tracker-udp-core` |
| T6  | TODO | Contract and parity tests | The contract and parity rows of the Regression Test Strategy. | T4, T5 (B, C) or T3 (A) | `cargo test -p torrust-tracker-axum-http-server -p torrust-tracker-udp-server` |
| T7  | TODO | Tolerance counter (B, C) | The counter rule 5 asks for each register row. If the rejection counter issue is not implemented yet, record the dependency in the register row and add the counter in that issue. | T5, the rejection counter issue | The metric is visible in the metrics endpoint, or the dependency is recorded |
| T8  | TODO | Documentation | Rustdoc of both event types; the `event` row in the `axum-http-server` crate docs (it says "positive integer" and lists three words today). | T1 | `cargo doc` builds for the packages; review |
| T9  | TODO | Amend the #2842 ADR | Inventory row and register rows as in "Effect on the #2842 ADR". | T1 | `linter all`; maintainer review |
| T10 | TODO | Final recheck | Repeat V1 and V2 on the final build and record them. | T4, T5, T6 | New sections in `manual-verification-evidence.md` |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Decision History row | Commit with the spec update. |
| T2 | The capture evidence | Commit with the progress-log entry. |
| T3, T4 | HTTP tests and, under B or C, the HTTP change | Commit after focused validation and the test design review. |
| T3, T5 | UDP tests and, under B or C, the UDP change | Commit after focused validation and the test design review. |
| T6 | Contract and parity tests | Commit after focused validation and the test design review. |
| T7 | The tolerance counter, or the recorded dependency | Commit after the focused tests pass. |
| T8 | Rustdoc and crate docs | Commit after `linter all`. |
| T9 | ADR amendment | Commit after `linter all`. |
| T10 | Evidence | Commit with the progress-log entry. |

For test-producing work, use the `write-unit-test` skill, complete the prose-first
Arrange-Act-Assert review after each passing test increment, and sign every commit with GPG. Stop
for maintainer review after the final increment, before final verification or a pull request.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (PR #3189 ACKed and merged 2026-12-09; the open questions stay open)
- [x] GitHub issue created and issue number added to this spec (#3205)
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-09 14:00 UTC - Claude Code (Claude Fable 5.2) - Drafted the spec. Verified the two parsers and their tests on `develop` at `09eaff452`, reproduced the HTTP `event=paused` refusal and the UDP event 4 and 5 refusals on a locally run tracker, and re-read the BEPs, five clients and seven trackers from source. No request was captured from a real client. - [manual-verification-evidence.md](manual-verification-evidence.md), [external-evidence.md](external-evidence.md)
- 2026-12-09 19:13 UTC - Claude Code (Claude Sonnet 5.5) - PR #3189 merged (merge commit `9d6287a55`) after two rebases that only repointed links to sibling specs that moved to `open/`. Created GitHub issue #3205 and moved the spec to `docs/issues/open/3205-announce-event-paused-bep-21/`. The issue Type field (Bug) could not be set by the bot account and is left to the maintainer. The decision among options A to D is still open.
- 2026-12-14 11:37 UTC - Claude Code (Claude Fable 5.2) - Recorded the maintainer's answers of 2026-12-14 to the eight open questions: option B here and full BEP 21 as a separate feature issue; HTTP `paused` specification-allowed and UDP 4 a registered tolerance; the UDP event check moves to `udp-core`; the capture is made during implementation in containers with pinned versions; the refused event number goes in the error value with no new log line and no level change; priority `p2`. Added AC9. Found that no ADR records the rule about not logging client errors: it is issue #1166, which gets its own specification.
- 2026-12-14 14:16 UTC - Claude Code (Claude Fable 5.2) - PR #3260, review round 1 (`coderabbitai[bot]`, three Minor findings, all valid against the code and all applied): the UDP check must read the raw wire value, because the `udp-protocol` conversion already turns every unknown number into `None`; the reply text of a refused UDP event changes to the `Invalid announce request:` form, as for `port = 0`, and no mapping is added to keep the old text; the connection id is checked before the event. The second and third correct what the spec and the session told the maintainer on question 5 ("the reply text stays"). The branch was also rebased once on `develop` to resolve a conflict on `last-updated-utc`. - [audit](../../../pr-reviews/pr-3260-review/PR-REVIEW.md)
- 2026-12-22 18:44 UTC - Claude Code (Claude Opus 5.5) - The BEP 21 feature issue now exists: #3329. The places that called it "its own feature issue" or "the feature issue" name it (pull request #3330, on a suggestion by da2ce7). - [issue #3329](https://github.com/torrust/torrust-tracker/issues/3329)
- 2026-12-22 18:58 UTC - Claude Code (Claude Opus 5.5) - Correction of the previous entry's change (pull request #3330, review by CodeRabbit): the note on where `paused` becomes "no event" no longer says that #3329 must change both UDP places; whether it changes the `udp-protocol` conversion is its design question 9, still open. - [issue #3329](https://github.com/torrust/torrust-tracker/issues/3329)
- 2026-12-24 12:12 UTC - Claude Code (Claude Opus 5.6) - Issue #1166 is decided and closed: a request refused because of the client is logged at `DEBUG`. The line that shows the refused event number is still at `ERROR` in the code; the draft `request-log-levels-si-2-udp-refusals-at-debug` moves it. After that, reading the number from the log needs `trace_filter = "debug"`. No change to the scope of this issue. - `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md`

## Acceptance Criteria

- [ ] AC1: The Decision History has a row with the maintainer's choice among A, B, C and D and the reasons.
- [ ] AC2: An HTTP announce with `event=paused` gets the chosen verdict: under B or C it is accepted, the peer is stored with the domain event `None`, and it appears in another peer's list; under A it gets `invalid param value paused for event`.
- [ ] AC3: A UDP announce with event 4 gets the same verdict as AC2 for the same peer state: under B or C accepted and stored with the domain event `None`; under A the error packet `Invalid announce event`.
- [ ] AC4: An HTTP announce with an unknown event word (`x`) is refused with today's reply. A UDP announce with event 5 or -1 and a valid connection id is refused; under B its reply is `Invalid announce request:` followed by the text of the new `FromRequestError` variant, which replaces today's `Invalid request: Invalid announce event`. With an invalid connection id the reply is the connection-id text.
- [ ] AC5: Each row of the Regression Test Strategy table is a test that exists and passes, or is recorded as not needed with the reason.
- [ ] AC6: Under B or C the code that accepts UDP event 4 (and, under C, HTTP `paused`) has a comment that links to the ADR, and the register has the row, with its counter or the recorded dependency on the rejection counter issue.
- [ ] AC7: The ADR inventory row names the accepted event set per protocol and links to this issue.
- [ ] AC8: The rustdoc of both event types and the `event` row of the `axum-http-server` crate docs name the accepted values.
- [ ] AC9: A UDP announce with an event outside the accepted set is refused in `udp-core`, and the error value, the existing log line and the `UdpError` event carry the refused number. No log line is added and no log level changes.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-http-core -p torrust-tracker-udp-protocol -p torrust-tracker-udp-core -p torrust-tracker-axum-http-server -p torrust-tracker-udp-server` (stable Rust toolchain)
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | HTTP announce with `event=paused`, before the fix | `curl` against a locally run tracker, next to `event=started` and no event | Before: `invalid param value paused for event` | DONE | `manual-verification-evidence.md` section V1 |
| M2  | UDP announce with event 4 and 5, before the fix | A hand-built BEP 15 announce after a real connect, next to event 0 | Before: `Invalid announce event` for both | DONE | `manual-verification-evidence.md` section V2 |
| M3  | A real client with deselected files | A libtorrent-based client and Transmission, each in a container with a pinned image and client version, announce a finished torrent with deselected files to a local tracker over HTTP and UDP | The request carries `event=paused` (both, HTTP) and event 4 (libtorrent, UDP) | TODO | `manual-verification-evidence.md` section V3 |
| M4  | M1 and M2 repeated on the final build | The same commands | Under B or C: `paused` and 4 accepted, the peer is in the next peer list, 5 still refused. Under A: unchanged | TODO | New sections in `manual-verification-evidence.md` |

### Disposable Verification Scripts

The UDP probe of V2 is a 16-line Python script, recorded verbatim in
`manual-verification-evidence.md` and not kept as a file. Temporary automation is right for it
because it must send values `torrust-tracker-client` cannot express (its event is an enum), and
Python's standard library builds the packet with no build step. The maintained check is the
`udp-protocol` unit test of T3; the script is reused once for M4 and has no other owner.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |
| AC7   | TODO                   |          |
| AC8   | TODO                   |          |
| AC9   | TODO                   |          |

## Risks and Trade-offs

- **The client evidence is source, not traffic.** Mitigation: the source is the same on every
  maintained branch and release tag read, which the ADR accepts as evidence; M3 and the rejection
  counter can add a capture and a share.
- **Accepting `paused` without `downloaders` is half of BEP 21.** A reader may take it as support
  for the extension. Mitigation: the docs say the event is accepted as a regular announce and that
  the scrape extension is not implemented. The maintainer decided on 2026-12-14 that the rest of
  BEP 21 follows in its own feature issue, #3329.
- **The UDP number 4 is a convention of one client.** If a future BEP assigns another number, the
  tolerance is wrong. Mitigation: the register row's "reconsider when".
- **A peer that sends `paused` never sends `started` or `completed`.** Any statistic or logic keyed
  on those events does not see partial seeds. Today the swarm treats `Started`, `None` and
  `Completed` alike on arrival and the `downloaded` count only moves on `Completed`, which a
  partial seed should not trigger. To confirm in T6.
- **Two issues amend the same ADR row** (this one and the empty `event=` issue) and touch the same
  `FromStr`. Mitigation: implement them one after the other.
- **Under A the cost stays unknown.** Refused partial seeds are invisible until the rejection
  counter exists, and the UDP log line names no event number.

Assumptions: the behavior read from source is what released clients do; `left` is above zero for a
partial seed in both clients (read from source).

## Open Questions for the Maintainer

All eight were answered by the maintainer on 2026-12-14. None is open.

1. A, B, C or D? The recommendation is B.
   **Answer (2026-12-14):** B in this issue, and D as a separate feature issue. He wants BEP 21
   implemented and judges it important. The split puts the bug fix first.
2. Does a Draft BEP count as "its protocol specification" under rule 1 of the #2842 ADR? If yes,
   HTTP `paused` is specification-allowed (B). If no, it is a tolerance (C) or refused (A).
   **Answer (2026-12-14):** yes for BEP 21, because the tracker is to implement it. It is not a
   general ruling on every Draft BEP.
3. Is client source that shows a value is sent by design, in every release for years, enough for
   "a meaningful share of real clients" in rule 3 when the share itself is not measured? If not,
   the answer is A until the rejection counter gives a number.
   **Answer (2026-12-14):** yes for UDP event 4. It is accepted as a tolerance for what a client
   implements outside the BEP, on libtorrent's source, with no measured share.
4. Should a real client be run before deciding (M3)? It needs your permission to install
   qBittorrent or Deluge, and Transmission, on the machine (or to run them in containers). It
   would turn "read from source" into "captured", and would not change what the source says.
   **Answer (2026-12-14):** not before deciding. The capture is made during implementation (M3),
   in containers with a pinned image and client version so that it can be repeated.
5. Under B or C, where should the UDP range check live? The proposal is the fallible conversion
   in `udp-core`, as you decided for `port = 0` (rule 6), so that the `udp-protocol` package
   carries no tolerance. The difference from `port = 0`: BEP 15 does list the event numbers, and
   the ADR inventory says the `0..=3` check "mirrors BEP 15", so keeping the check in the wire
   parser and widening it to `0..=4` is also defensible and is the smaller change. Moving it
   changes where 5 is refused and which error type carries it; the reply text stays.
   **Answer (2026-12-14):** move it to `udp-core`. Reasons: it is consistent with the `port = 0`
   decision under rule 6; the `udp-protocol` package, which is to be extracted as a library,
   carries no tolerance for a number no BEP defines; the tolerance and the refusal of the other
   numbers sit in one project-owned place.
   **Correction (2026-12-14, CodeRabbit review of PR #3260):** the question above says "the reply
   text stays". That is wrong. Moving the check changes the reply for a refused number from
   `Invalid request: Invalid announce event` to `Invalid announce request: <text>`, and a packet
   with a bad connection id is now answered about the connection id first. Both are what the
   `port = 0` move did. See "Design constraints".
6. Should a feature issue for full BEP 21 (scrape `downloaders`) be drafted now, or only if someone
   asks for it?
   **Answer (2026-12-14):** now. It is drafted in its own session and specification.
7. Can you look at the demo tracker's traffic for the event numbers behind `Invalid announce
   event` (issue #1448)? The tracker's log line does not name the number, so it needs a packet
   capture on the demo host or a temporary log change.
   **Answer (2026-12-14):** not possible. The demo tracker was shut down some months ago. This
   issue puts the refused event number in the error value instead, with no new log line and no
   level change, and real clients are tried locally in containers. He recalled deciding not to
   log errors caused by clients misusing the protocol, because clients could then flood the log.
   No ADR records that: it is the position of issue #1166 (open, no decision), applied once by
   issue #1447 to connection-id errors. Issue #1166 gets its own specification and ADR.
8. Priority: `p2` is a guess. The refusal affects by design every partial seed on libtorrent and
   Transmission; how many there are is unknown.
   **Answer (2026-12-14):** `p2`.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: #2842 (the ADR), #1448 (`Invalid announce event` in the demo logs), #1732
  (internal fork of the aquatic packages), #1166 (tracing levels, where the log level of client
  errors is to be decided), #1447 (connection-id errors lowered to `WARNING`)
- Related PRs: #3167 (the empty `event=` spec, where this finding was first recorded), #3148 (the
  rejection counter spec), #3146 (`num_want` spec and rule 3 amendment), #3144 (`port=0` spec),
  #3165 (ADR maintenance spec)
- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md`
- [BEP 21: Extension for Partial Seeds](https://www.bittorrent.org/beps/bep_0021.html)
- [BEP 15: UDP Tracker Protocol](https://www.bittorrent.org/beps/bep_0015.html)
- [BEP 3: The BitTorrent Protocol Specification](https://www.bittorrent.org/beps/bep_0003.html)

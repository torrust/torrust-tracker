---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - docs/issues/closed/2842-inbound-tolerance-adr/ISSUE.md
    - docs/adrs/20261007082938_bound_protocol_agnostic_values_by_the_tightest_delivery_protocol.md
    - docs/adrs/20260723184019_separate_configuration_value_invariants_from_consistency_validation.md
    - docs/adrs/20260721100000_use_newtypes_for_constrained_configuration_field_types.md
    - docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md
    - docs/adrs/20260727000000_events_are_objective_facts.md
    - docs/adrs/20260617093046_reject_wildcard_external_ip.md
    - docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md
    - docs/adrs/20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md
    - packages/http-protocol/src/v1/requests/announce.rs
    - packages/udp-protocol/src/request.rs
    - packages/primitives/src/peer.rs
    - docs/issues/closed/2850-non-negative-number-of-bytes/ISSUE.md
    - docs/issues/closed/2838-1347-udp-reject-negative-announce-bytes/ISSUE.md
    - docs/packages.md
---

<!-- skill-link: create-adr -->

# Reject Malformed Inbound Protocol Values Unless Real Clients Need the Tolerance

> Amended: see [Amendments](#amendments).

## Scope

Repository-level. The decision applies to every delivery protocol that receives client requests
(`udp-protocol`, `udp-server`, `http-protocol`, `axum-http-server`) and to the domain types in
`primitives` that those protocols feed, so it belongs in `docs/adrs/`.

## Description

BitTorrent is decentralized and has no conformance authority. Implementations that accept the
widest range of client behavior interoperate with the most clients ("be liberal in what you
accept"). A tracker that is liberal everywhere, however, hides client bugs, lets different delivery
protocols disagree about the same value, and pushes values into the domain that its code never
considered.

The first case found is the announce `left` field. BEP 15 encodes it as a 64-bit integer,
which the implementation document it cites types as `int64_t`, and the UDP announce accepts a
negative value. The HTTP announce parses `left` as `u64` and rejects
it. `Peer::is_seeder` (`packages/primitives/src/peer.rs`) treats `left <= 0` as a seeder, so a
negative value from a UDP client counts the peer as a seeder (the `complete` count), while the same
value over HTTP is an error. Nobody decided this; it follows from the parsers being written independently.

The existing ADRs cover the other direction. [Bound protocol-agnostic values by the tightest
delivery protocol](20261007082938_bound_protocol_agnostic_values_by_the_tightest_delivery_protocol.md)
is about values the tracker sends. The [value-invariant
ADR](20260723184019_separate_configuration_value_invariants_from_consistency_validation.md) and the
[newtype ADR](20260721100000_use_newtypes_for_constrained_configuration_field_types.md) say how to
reject a bad configuration value. None of them says what to do with a value a client sends.

## Agreement

1. **Strict by default.** A value a client sends that its protocol specification does not allow is
   rejected with the protocol's normal error response (a BEP 15 error packet over UDP, a bencoded
   `failure reason` over HTTP). It is not clamped, defaulted, or silently ignored.

2. **Judge each field on its own.** A value that looks unusual may be legitimate: BEP 15
   `num_want = -1` means "use the default", and `left`, `downloaded` and `uploaded` are 64-bit
   integers in BEP 15, and the sources do not document why they are signed. The question for each field is what its
   specification allows, not whether the value is negative or large. "Reject all negatives" is
   not the rule.

3. **Tolerate only with recorded evidence.** The tracker tolerates a malformed value only when
   there is evidence that a meaningful share of real clients relies on it. Evidence is one of: a
   named client and version that sends the value (an issue report, a packet capture, or the
   client's source), or the rejection metric described in point 5. A tolerance without evidence is
   not added, and a "might break some client" argument alone is not evidence. Evidence is weighed
   by who sends the value: only open-source clients count, because their behavior can be read and
   they build the community, and the most widely used ones (libtorrent and the clients built on it,
   such as qBittorrent and Deluge, and Transmission) weigh more than rarely used ones. The same holds
   for the rejection metric: rejections it attributes to a closed-source client family are reported
   but do not justify a tolerance; only rejections from open-source client families do. Another
   tracker's tolerance is not evidence; it is a reason to look for the client that needs it.

4. **Record every tolerance in code and in this ADR.** A tolerance is one row in the register
   below, and its code carries a comment that links to this ADR. The row says the field, the
   protocols, the tolerated values, what they are normalized to, the evidence, the metric, and
   when to reconsider it. Adding or removing a row is an amendment to this ADR and goes through a
   PR like any other change.

5. **Make the decision measurable.** The tracker counts every request rejected for a malformed
   inbound value, labeled by delivery protocol, field and a bounded client family, so the number
   of affected real clients can be read before a tolerance is added. Every tolerance has its own
   counter, emitted as an objective event per [Events Are Objective Facts](20260727000000_events_are_objective_facts.md) (or, where a metric is not feasible, a rate-limited log) so the register can be
   reviewed with data and a tolerance that no client uses is removed.

6. **Implement the public specification strictly; refuse at the first project-owned type.**
   Following a public protocol specification faithfully has priority over failing fast. A type
   that mirrors a BEP keeps the shape the BEP gives it and is not narrowed, because the
   specification is not our decision and its reasons may be unknown. The wire parser therefore
   accepts what the BEP type allows. A value the specification allows but the domain does not is
   refused at the first conversion into a type the project owns (application or domain layer),
   as issue #2850 did for a negative `left` with a fallible conversion in `udp-core`. The malformed value
   never reaches `primitives` or `tracker-core`. A tolerance normalizes to a value the domain
   already accepts. Domain types protect their invariants with newtypes and constructors (for
   example a non-negative number of bytes) and carry no special cases for malformed input. See
   [Keep protocol and domain types decoupled](20260527175600_keep_protocol_and_domain_types_decoupled.md).

7. **The protocols agree on the verdict for a value both wire formats can express.** UDP and
   HTTP must not disagree about whether such a value is accepted. A range that only one wire
   format can express follows that protocol's own specification: the protocols may differ at the
   wire level and are equal in the domain, as in [Cap scrape info hashes per
   protocol](20261005124222_cap_scrape_info_hashes_per_protocol.md). Rejecting a malformed value
   is not by itself a reason to ban the client; banning stays with the rules of the UDP ban
   service. Each field has a parity test that sends the same values through both protocols up to the
   point where the request is accepted or refused, which includes the wire-to-domain conversion
   and not only the parser.

8. **Validate each kind of rule in the layer that owns it, as early as possible.** Syntax is
   validated in the delivery layer (the wire parser), application invariants in the service, and
   domain invariants in the domain. Public protocol packages follow
   [Package Conventions](../packages.md#package-conventions), principle 2: `*-protocol`
   packages strictly implement BEP specifications.

9. **Protect invariants with constructors or newtypes, not standalone validation functions.** A
   value that must hold an invariant has a type whose constructor enforces it, so a valid value
   cannot be bypassed and the check is not repeated by every caller.

### First application: byte counts

Announce `left`, `downloaded` and `uploaded` apply the rules above. This records the design;
the code change was made by issue #2850 (PR #2872)
([specification](../issues/closed/2850-non-negative-number-of-bytes/ISSUE.md)).

- Domain `NumberOfBytes` (in `primitives`) is a private `u64` with no upper bound.
- UDP wire type `NumberOfBytes(I64)` and `Request::parse_bytes` stay unchanged. A negative value
  is refused in a fallible `peer_builder::from_request` in `udp-core`; its error is wrapped by
  `UdpAnnounceError`. No standalone validation function is added: PR #2839, which proposed one,
  was closed without merging in favour of this design.
- The HTTP protocol type becomes a private `u64` and its `i64::MAX` limit
  (`NumberOfBytesOverflow`) is removed, because the limit only existed to fit the old shared
  `i64` type. HTTP then accepts `0..=u64::MAX` and UDP `0..=i64::MAX`; the domain is the same for
  both.
- REST resource fields for byte counts are `u64`.

Research behind the signed UDP fields: BEP 15 and the XBT Tracker document say only "64-bit
integer" for these fields, never signed or unsigned. The libtorrent document (cited by BEP 15 as
an existing implementation) uses `int64_t` for the byte counts, but `uint32_t` for `ip` and `key`
and `uint16_t` for `port`, so unsigned types exist in the format. BEP 3 says only "encoded in
base ten ascii". No document says why the counts are signed or what a tracker must do with a
negative value. The "Evidence on real clients and other trackers" section of the
[#2838 specification](../issues/closed/2838-1347-udp-reject-negative-announce-bytes/ISSUE.md) shows that, before the metadata is known, libtorrent sends `left = 16384`
and Transmission sends `left = i64::MAX`; neither sends a negative value.

### Register of tolerances

| Field | Protocols | Tolerated values | Normalized to | Evidence | Metric | Reconsider when |
| ----- | --------- | ---------------- | ------------- | -------- | ------ | --------------- |
| _None yet_ | | | | | | |

### Register of policy limits

A limit is not a tolerance, and it is not registered as one. Three terms keep them apart:

- **Malformed**: a value a client sends that its protocol specification does not allow (rule 1). A
  **tolerance** is a deliberate acceptance of a malformed value, and it applies only to what the
  specifications leave undefined or ambiguous. Where a specification states a limit, clients are
  expected to follow it.
- **Policy limit**: the protocol specification allows the request, and the tracker serves only part
  of it because of a limit the tracker itself sets. The value is a constant or a configuration
  setting.
- **Transport limit**: a policy limit that follows from how the tracker reads the transport, not
  from a choice about one request type. Bytes past it are not read, so the tracker makes no
  decision to accept or reject them.

Every limit on what one inbound request may carry (a number of items or a number of bytes) must
have a row here, whether it is a policy limit or a transport limit. The code that defines the limit
links to this register. Two kinds of limit are not in scope. One is a limit on what the tracker
returns, for example the number of peers in an announce response (`max_peers_per_announce`). The
other is a default of a library that the tracker does not set, for example the HTTP library's limit
on the size of the request head; it becomes a row here when the tracker sets its own value.

| Limit | Protocols | Value | Where defined | Behavior above the limit | Metric | Reconsider when |
| ----- | --------- | ----- | ------------- | ------------------------ | ------ | --------------- |
| Info hashes per scrape (policy limit) | HTTP | 100 | `MAX_SCRAPE_INFO_HASHES` in [`packages/http-protocol/src/v1/requests/scrape.rs`](../../packages/http-protocol/src/v1/requests/scrape.rs) | The first 100 `info_hash` parameters are served and the response does not say that some were left out. The info hashes past the limit are not decoded or validated; the syntax of the whole query is still checked. The `TcpScrape` event carries `truncated: true` | None. The event carries the fact and no counter reads it: the maintainer deferred the counter on 2026-12-14 (issue #3163). The name `http_tracker_core_scrapes_truncated_total` is reserved for it | Clients report that the limit is too low: add the counter and make the value a setting, together. A higher value lets one request ask for more work, so raising it is weighed against abuse. Rejecting an over-limit scrape is not planned; it would need client evidence, and a counter at zero would not be enough by itself |
| Bytes read per datagram (transport limit) | UDP | 1496, which is 74 info hashes per scrape | `MAX_PACKET_SIZE` in [`packages/udp-protocol/src/common.rs`](../../packages/udp-protocol/src/common.rs); `MAX_SCRAPE_INFO_HASHES` in [`packages/udp-protocol/src/request.rs`](../../packages/udp-protocol/src/request.rs) | On Linux and macOS the rest of the datagram is not read, for any request type, and a scrape is served with its first 74 info hashes. On Windows the whole datagram is dropped and no reply is sent ([ADR](../../packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md)) | None. On Linux and macOS a longer datagram cannot be told from a full one without a change to the receive path. On Windows the receive error identifies it: the drop is logged at debug level and not counted | Clients report missing scrape results, or the receive path is reworked |

BEP 48 states no maximum for an HTTP scrape, so the 100 is the tracker's own choice. BEP 15 says
"Up to about 74 torrents can be scraped at once", which describes a capacity and gives no rule;
the 74 here is an implementation policy based on the conventional reading of that sentence. No
client checked for issue #3163 sends more than 74 info hashes in one scrape (see the
[client evidence](../issues/closed/3163-scrape-info-hash-cap-policy/client-evidence.md)). The two
values differ and rule 7 holds: up to 74 info hashes the same scrape gets the same answer on both
protocols, as long as every counter fits the signed 32-bit field of a UDP scrape response. A counter
above 2147483647 is reported in full on HTTP and as 2147483647 on UDP. A test pins the parity for
small counters; it does not cover that boundary.

### Existing leniencies (inventory, not yet applied to this rule)

These were found while writing this ADR. They predate it, so none has recorded evidence or a
metric. Each is to be kept (and registered with its evidence), changed to reject, or aligned across
protocols in its own issue; this ADR does not change any of them.

| Field | UDP | HTTP | Note |
| ----- | --- | ---- | ---- |
| Announce `left`, `downloaded`, `uploaded` | rejects negative (`NegativeNumberOfBytes` in `udp-core`; accepted before #2850) | rejects negative and above `i64::MAX` (the limit exists only to fit an `i64` type) | First application: bug #2838, fixed by issue #2850 (PR #2872) |
| Announce `port` = 0 | rejected at the conversion into a peer (`FromRequestError::ZeroPort` in `udp-core`); the wire parser accepts it, as BEP 15 allows (it rejected it before #3169) | rejected at the conversion into a peer (`HttpAnnounceError::PortZero` in `http-core`; accepted before #3169, so the peer was stored and returned as `ip:0`) | Consistent since issue [#3169](https://github.com/torrust/torrust-tracker/issues/3169): both protocols refuse at the first project-owned conversion (rules 6 and 7). No tolerance is registered: the one report found (a libtorrent bug report through Deluge 1.3.15, `port=0` on IPv6 announces, not verified against the client source) describes a client bug in an old version, not a client that needs port 0. The event check (`0..=3`) in the UDP parser mirrors BEP 15 |
| Announce `num_want` / `numwant` | refuses a value below `-1`; `-1` is the BEP 15 default, `0` asks for no peers, a positive value is capped at the tracker limit and never refused (`peer_builder::peers_wanted` in `udp-core`; before issue #3173: any `i32`, with zero and negative meaning as many as possible) | `u32` only, so every negative value is rejected, `-1` included; `0` asks for no peers (`PeersWanted::only`) | Settled by issue #3173. Both protocols agree on zero and on the refusal of `-2` and below; the one difference is the literal `-1`, the BEP 15 default over UDP and refused over HTTP, where no client was found that sends it (decision D4). No tolerance was chosen, so the register has no row for it |
| Announce event outside the defined set | rejected; the set is `0..=3` (BEP 15) | rejected; the set is `started`, `completed`, `stopped`, the word `empty` and the empty string (`event=`); the last two mean no event | Consistent: each protocol rejects what its own set does not allow. BEP 3 is ambiguous about `empty` and the tracker reads it as allowing both the word and the empty string, so `event=` is specification-allowed, not a tolerance and not in the register ([issue #3187](https://github.com/torrust/torrust-tracker/issues/3187)). UDP cannot express "present but empty" |
| Announce `ip` that is not an IP address | field ignored always | rejected (`PeerIpDnsNameUnsupported`, `PeerIpInvalid`), an empty `ip=` included; an absent `ip` uses the resolved client address | The `ip` field has no tolerance left, the empty value included, so it has no row in the register of tolerances. [The `ip` ADR](20260716000000_accept_only_ip_addresses_in_http_announce_ip_param.md) was amended to say so (issue #3175); no metric |
| Announce param repeated in the query (`port=1&port=2`) | not applicable: BEP 15 has a fixed binary layout, so no field can repeat | rejected: a `failure reason` that names the param and echoes no value, for any of the ten params the announce reads, identical values included (`ParseAnnounceQueryError::RepeatedParam` in `http-protocol`; the first value was used silently before [issue #3234](https://github.com/torrust/torrust-tracker/issues/3234)) | BEP 3 is silent on repeated keys, so this is not a tolerance and not in the register: it applies the intent of rule 1, with the HTTP parameter pollution argument (a proxy or filter may read another value of the same request). A scrape repeats `info_hash` on purpose and is unchanged; a param the tracker does not read may repeat |
| Scrape above the info-hash cap | extra hashes dropped | extra hashes dropped | Resolved by issue #3163: not a leniency. HTTP is a policy limit and UDP a transport limit, both in the [Register of policy limits](#register-of-policy-limits) |

## Alternatives Considered

### Tolerant by default

Accept and normalize anything that can be interpreted. Rejected: it maximizes compatibility but
hides client bugs, discourages good implementations, and has already produced a protocol
disagreement and a domain type that must handle values it should never receive.

### Strict by default with no exceptions

Rejected. A widely deployed client that cannot be fixed would be locked out of a tracker, which
defeats a tracker's purpose. The evidence rule keeps the choice open without making tolerance the
default.

### Per-protocol policy

Let each delivery protocol decide its own tolerance. Rejected: it is how the `left` disagreement
arose, and one swarm served over several protocols should not depend on which one a client used.

### Make tolerance a configuration option

Rejected for now. An operator switch multiplies the combinations to test and does not produce the
evidence this ADR asks for. It can be reconsidered for one specific tolerance if the evidence
shows operators disagree.

### Normalize in the domain instead of the parser

Rejected. It spreads protocol knowledge into `primitives`, against [Keep protocol and domain types
decoupled](20260527175600_keep_protocol_and_domain_types_decoupled.md), and the same value would
need handling in every consumer.

## Consequences

- **Positive**: one explicit, reviewable rule for every inbound field; UDP and HTTP stop
  disagreeing by accident.
- **Positive**: the domain can rely on valid values, so `is_seeder` and similar code stay simple.
- **Positive**: tolerance decisions are driven by data (the rejection counters) and can be undone.
- **Negative**: a client with a malformed value is rejected until someone shows evidence and a
  tolerance is registered, so the maintainers will occasionally get a compatibility bug report.
- **Negative**: a closed-source client with a malformed value stays rejected, because no evidence about it counts
  (rule 3); only its vendor fixing the value ends the rejection.
- **Negative**: the rejection counter and per-tolerance metrics are new work, and the client-family
  label needs a bounded cardinality.
- **Negative**: the existing leniencies in the inventory are inconsistent with the rule until each
  is handled.

## Affected Code

- [`packages/http-protocol/src/v1/requests/announce.rs`](../../packages/http-protocol/src/v1/requests/announce.rs):
  HTTP announce parsing.
- [`packages/udp-protocol/src/request.rs`](../../packages/udp-protocol/src/request.rs): UDP request
  parsing.
- [`packages/primitives/src/peer.rs`](../../packages/primitives/src/peer.rs): `Peer::is_seeder`.

This ADR changes no code. Follow-up issues apply it field by field.

## Date

2026-11-11

## Amendments

Entries are ordered oldest first. Each says what changed and why; the decision stands in every one.

- **2026-12-02, follow-up of issue #2842.** Three statements described issue #2850 as a plan. #2850 is implemented (PR
  #2872, merged 2026-11-16, which also closed #2838), so those statements and the first row of the inventory are now in
  the past tense. The banner at the top of this ADR recorded this before this section existed.
- **2026-12-03, issue for announce `num_want` / `numwant` (spec PR #3146).** Rule 3 gains how the evidence is weighed:
  only open-source clients count, the most widely used ones weigh more than rarely used ones, and another tracker's
  tolerance is not evidence by itself. Why: deciding `num_want` showed that the rule named what counts as evidence but
  not how to compare it, and that a tolerant tracker (opentracker maps a negative HTTP `numwant` to the default) was easy
  to mistake for a reason to be tolerant although no client was found that sends the value. Rule 3 also says how the
  rejection metric of rule 5 is read: a closed-source client family in it does not justify a tolerance. This narrows
  the reason recorded under "Strict by default with no exceptions": a widely deployed client that cannot be fixed may
  now be locked out when it is closed source, and a Consequences line says so. The alternative stays rejected for
  open-source clients; this amendment chooses to leave the alternative's text as written, so it still shows the reason
  given when the ADR was accepted. The core decision and the other rules are unchanged.
- **2026-12-11, issue #3173 (announce `num_want` / `numwant`, implementation).** The `num_want` row of the inventory now
  records the result: UDP refuses a value below `-1` and zero means no peers on both protocols, with HTTP `-1` still
  refused. No rule changed and no tolerance was added, so the register stays as it was.
- **2026-12-11, issue #3169 (announce `port` = 0).** The inventory row for `port` said "possible disagreement": UDP
  rejected port 0 in the wire parser, and HTTP was to be verified. It was a disagreement: HTTP accepted port 0, stored
  the peer and returned it to other peers as `ip:0`. Issue #3169 applies rules 6 and 7: both protocols now refuse port 0
  when the request is converted into a peer, and the UDP wire parser accepts it, because BEP 15 does not forbid it. The
  row now states this. No tolerance is registered: the one report found (a libtorrent bug report through Deluge 1.3.15,
  `port=0` on IPv6 announces, not verified against the client source) describes a client bug in an old version, not a
  client that needs port 0. For such a client the change is real but bounded: HTTP now answers those IPv6 announces with
  a failure reason instead of peers, and UDP already refused them.
- **2026-12-11, issue #3187.** The inventory row "Announce event outside the defined set" now names the set per protocol. On
  HTTP the set includes the empty string (`event=`) beside the word `empty`: BEP 3 says the key maps to `started`,
  `completed` or `stopped` "(or `empty`, which is the same as not being present)", and the maintainer decided on
  2026-12-09 to read that as allowing both forms. Both are specification-allowed, so the register of tolerances gains no
  row. The decision and the rules are unchanged.
- **2026-12-11, issue #3175.** The inventory row for the announce `ip` said that an absent or empty value uses the
  connection IP and that the difference between the `ip` ADR and the code needed a follow-up. The follow-up is done:
  an empty `ip=` is rejected, the `ip` ADR is amended, and the row now says the field has no tolerance left. The
  decision and the rules are unchanged.
- 2026-12-11, [issue #3163](https://github.com/torrust/torrust-tracker/issues/3163) (scrape above the info-hash cap): the ADR gains the terms "policy limit" and "transport
  limit" next to "malformed", and a "Register of policy limits" with two rows: the 100 info hashes of an HTTP scrape
  and the 1496 bytes read from a UDP datagram (74 info hashes per scrape). The inventory row for the scrape cap is
  marked as resolved. Why: the inventory listed the dropped info hashes as a leniency, but nothing a client sends
  there is malformed. BEP 48 states no maximum, and BEP 15 gives a capacity ("up to about 74") and no rule. Putting
  these limits in the register of tolerances would have changed what a tolerance means, so they get their own table,
  and registering a limit there is mandatory. The register of tolerances stays empty. Rule 7 is not amended: the two
  values differ, and up to the lower one both protocols answer alike, except for a counter above 2147483647, which UDP
  reports as 2147483647 because its response field is a signed 32-bit integer. The core decision and the rules are
  unchanged.
  The three notes that stood under the title were replaced by one banner in the commit
  `docs(adrs): use the one-line amendment banner in the inbound tolerance ADR`, and their content is in the entries of
  this section. The note of 2026-12-02 also said where the first application landed: a negative `left`,
  `uploaded` or `downloaded` is refused in `udp-core` (`peer_builder::from_request`, error `NegativeNumberOfBytes`), and
  the domain byte count is non-negative by construction.
- 2026-12-14, [issue #3234](https://github.com/torrust/torrust-tracker/issues/3234) (announce repeated param): the inventory gains a row for an announce query that repeats a
  param. HTTP used the first value silently for all ten params the announce reads; it now refuses the request with a
  failure reason that names the param, identical values included. UDP cannot express a repeat. BEP 3 does not say
  whether a key may repeat, so the row records a policy that follows the intent of rule 1, not a literal application of
  rules 1 and 3, and the register of tolerances gains no row. The decision and the rules are unchanged.
- 2026-12-14, [issue #3163](https://github.com/torrust/torrust-tracker/issues/3163) (no counter for the HTTP scrape limit): the HTTP row of the "Register of policy
  limits" said the counter was "not implemented yet" and made the counter the trigger to reconsider the limit. The
  maintainer decided not to implement the counter now: the limit is a constant, so the counter gives an operator
  nothing to tune, and a client that needs more will report it. The row now says that no counter exists, and that the
  limit is reconsidered when clients report it is too low, by adding the counter and a setting together. The rule
  that a limit must be registered here does not ask for a metric, so the row still meets it. The core decision and the
  rules are unchanged.
- 2026-12-28, [issue #3366](https://github.com/torrust/torrust-tracker/issues/3366) (UDP datagram limit on Windows): the UDP row of the "Register of policy limits"
  described Linux and said that other platforms were not verified. It now names macOS, which cuts a longer datagram as
  Linux does, and Windows, where the server drops the whole datagram and sends no reply. Its metric cell makes the same
  distinction. The limit, the core decision and the rules are unchanged.

## References

- [Issue #2842](https://github.com/torrust/torrust-tracker/issues/2842) — this ADR
- [EPIC #1347](https://github.com/torrust/torrust-tracker/issues/1347) — package testing overhaul, where the `left` finding came up
- [BEP 3: The BitTorrent Protocol Specification](https://www.bittorrent.org/beps/bep_0003.html)
- [BEP 15: UDP Tracker Protocol](https://www.bittorrent.org/beps/bep_0015.html)
- [Issue #2850](https://github.com/torrust/torrust-tracker/issues/2850) — first application, the design recorded above; it fixes [issue #2838](https://github.com/torrust/torrust-tracker/issues/2838). [PR #2839](https://github.com/torrust/torrust-tracker/pull/2839) was the first, tactical attempt: reject a negative `left`, `uploaded` or `downloaded` in a UDP announce
- [Events Are Objective Facts](20260727000000_events_are_objective_facts.md) — how rejections and tolerances are reported
- [Reject wildcard IPs as invalid `external_ip` values](20260617093046_reject_wildcard_external_ip.md) — the same fail-fast stance for configuration
- [Use Exact IP Counters for UDP Banning](../../packages/udp-core/docs/adrs/20260829204258_use_exact_ip_counters_for_udp_banning.md) — ban rules, independent of this decision
- [Bound protocol-agnostic values by the tightest delivery protocol](20261007082938_bound_protocol_agnostic_values_by_the_tightest_delivery_protocol.md)
- [Separate Configuration Value Invariants from Consistency Validation](20260723184019_separate_configuration_value_invariants_from_consistency_validation.md)
- [Use Newtypes for Domain-Constrained Configuration Field Types](20260721100000_use_newtypes_for_constrained_configuration_field_types.md)

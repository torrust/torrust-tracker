---
schema-version: 1
doc-type: issue
issue-type: feature
status: planned
priority: p2
epic: null
github-issue: 3329
spec-path: docs/issues/open/3329-bep-21-partial-seeds/ISSUE.md
branch: "3329-bep-21-partial-seeds-spec"
related-pr: null
last-updated-utc: "2026-12-22 18:44"
semantic-links:
  skill-links:
    - create-issue
    - research-external-evidence
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/research-external-evidence/SKILL.md
    - docs/issues/open/3329-bep-21-partial-seeds/external-evidence.md
    - docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md
    - docs/issues/open/3205-announce-event-paused-bep-21/external-evidence.md
    - docs/issues/open/3290-registry-peerless-removal-loses-announced-peer/ISSUE.md
    - docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
    - docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md
    - docs/adrs/20261215153316_accept_losing_statistics_events_under_high_load.md
    - packages/primitives/src/announce.rs
    - packages/primitives/src/peer.rs
    - packages/primitives/src/swarm_metadata.rs
    - packages/swarm-coordination-registry/src/swarm/coordinator.rs
    - packages/http-core/src/services/announce.rs
    - packages/udp-core/src/peer_builder.rs
    - packages/http-protocol/src/v1/responses/scrape/encoding.rs
    - packages/http-protocol/src/v1/responses/scrape/deserialization.rs
    - packages/udp-protocol/src/scrape.rs
    - packages/rest-api-protocol/src/v1/context/torrent/resources/torrent.rs
    - packages/rest-api-protocol/src/v1/context/stats/resources/stats.rs
    - packages/swarm-coordination-registry/src/statistics/mod.rs
    - tests/scrape/protocol_parity.rs
---

<!-- skill-link: create-issue -->

<!-- cspell:ignore downloaders downloadersi arvidn opentracker chihaya tcpdump -->

# Issue #3329 - Implement BEP 21: record partial seeds and return `downloaders` in the scrape reply

## Goal

The tracker supports BEP 21 (Extension for Partial Seeds): it remembers which peers are partial
seeds and returns the `downloaders` field in the HTTP scrape reply, so that a scrape tells active
downloaders from peers that only count as incomplete.

Type: **feature**. It adds a capability the tracker does not have; nothing that works today is
broken.

## Background

### In plain terms

A user downloads only some files of a multi-file torrent. When those files are complete the client
downloads nothing more, and it is not a seed either. BEP 21 calls this peer a **partial seed**.

- The client tells the tracker by sending `event=paused` in **every** announce while the state
  lasts.
- A tracker that supports the extension adds a fourth number to the scrape reply, `downloaders`:
  the peers that are still downloading. `incomplete` keeps counting both, so
  `incomplete - downloaders` is the number of partial seeds.

Without the extension a swarm of ten seeds and five partial seeds reports `incomplete = 5`, and a
reader takes that as five peers that want data. Nobody in that swarm wants data.

### How this relates to issue #3205

On 2026-12-14 the maintainer decided that the tracker is to implement BEP 21, and split the work in
two (recorded in the
[specification of issue #3205](../3205-announce-event-paused-bep-21/ISSUE.md); the
pull request that records the decision is #3260):

| Part | Issue | What it does |
| ---- | ----- | ------------ |
| Bug | #3205 | Stops the refusal. HTTP `event=paused` is accepted as specification-allowed and UDP event 4 as a registered tolerance. Both become the domain event `None`: a regular announce. The UDP event check moves to `udp-core`. |
| Feature | this issue | The tracker acts on the state: the domain knows a partial seed, and the scrape reply gains `downloaders`. |

This issue changes what #3205 does with the value after it is accepted. Over HTTP that is one
place: the conversion in `http-core`, which says `None` for `paused`. Over UDP it is two places,
because `paused` becomes "no event" twice (design question 9): the conversion
`From<AnnounceEventBytes> for AnnounceEvent` in `udp-protocol` maps every number other than 1, 2
and 3 to `None`, and `peer_builder::from_request` in `udp-core` then maps that `None` to the
domain. The wire-level values #3205 accepts (`Event::Paused` in `http-protocol`, the number 4 in
`udp-core`) stay.

### What BEP 21 says

Quotes and sources are in the
[evidence of issue #3205](../3205-announce-event-paused-bep-21/external-evidence.md) and in
this issue's [external-evidence.md](external-evidence.md).

- Status **Draft**. Created 2008-05-08, last modified 2016-07-21.
- Announce: a partial seed "MUST send an `event=paused` parameter in every announce while it is a
  partial seed". The reason given: "to avoid relying on the state being stored in the tracker".
- Scrape: "If the tracker supports this extension, it MUST add a fourth field, 'downloaders'.
  This field is the number of active downloaders in the swarm, it does not include partial seeds.
  The number of partial seeds can be calculated by: `incomplete - downloaders`."
- It speaks of the HTTP parameter and the HTTP scrape dictionary only. It says nothing about UDP,
  about the announce reply or about the peer list.
- It has a third part between peers, the `upload_only` extension header. The tracker has no role
  in it.

### What clients and other trackers do

Read from source, not captured from a running client.

| Who | Sends | Reads `downloaders` |
| --- | ----- | ------------------- |
| libtorrent (qBittorrent, Deluge) | `event=paused` over HTTP and event 4 over UDP, since 0.16.0 (2012) | Parses it from an HTTP scrape and **does not use it**: the parameter is unnamed in the receiving function |
| Transmission | `event=paused` over HTTP only, since 1.50 (2009). Over UDP it sends its ordinary event | Yes, from an HTTP scrape. It uses it on private torrents to stop connecting out, to order its announces, and in its RPC |
| rTorrent, aria2, BiglyBT | nothing | not read |

No other tracker read for issue #3205 returns `downloaders` (opentracker, chihaya, aquatic, XBT,
bittorrent-tracker, Ocelot, the qBittorrent embedded tracker). This tracker would be the first of
that list to do so.

### What the benefit is, stated honestly

The maintainer judges BEP 21 important and decided to implement it. This section records what the
evidence supports, so that the size of the feature can be weighed against it. Details and line
references are in [external-evidence.md](external-evidence.md).

1. **Correct numbers.** This is the main benefit. With `downloaders`, a scrape separates demand
   from peers that hold some files and want nothing. Operators, index sites and monitoring that
   scrape get a true count. Whether any existing index or tool reads the field is **not
   verified**.
2. **One mechanical saving, in one client.** Transmission, on a **private** torrent and over
   **HTTP** only: when the scrape says `downloaders = 0`, a finished torrent with peer exchange
   disabled stops starting connections. Today such a peer keeps trying to connect to partial
   seeds because `incomplete > 0`. The size of the saving is **not measured**.
3. **Nothing changes for libtorrent-based clients today.** qBittorrent and Deluge get the value
   and drop it. libtorrent decides which torrent to seed first from `incomplete`.
4. **Peers do not depend on the tracker for this.** They tell each other with `upload_only`.

The tracker's own bandwidth does not go down. Each scraped torrent costs about 17 more bytes in
the HTTP reply (`11:downloadersi0e`). A saving in the tracker's own traffic would come from the
peer list (design question 5), which BEP 21 does not ask for.

### What the tracker does today (`develop` at `a28fcedd8`, read 2026-12-14)

Issue #3205 is not implemented yet: `develop` still refuses `paused` and event 4.

| Where | Today |
| ----- | ----- |
| `primitives::AnnounceEvent` (`packages/primitives/src/announce.rs`) | `Started`, `Stopped`, `Completed`, `None` |
| `Peer` (`packages/primitives/src/peer.rs`) | Stores the last `event`. `is_seeder()` is `left == 0 && event != Stopped`; `role()` gives `PeerRole::Seeder` or `PeerRole::Leecher` |
| `Coordinator::handle_announcement` (`packages/swarm-coordination-registry/src/swarm/coordinator.rs`) | `Started`, `None` and `Completed` insert or update the peer; `Stopped` removes it. The counters move by `role()` |
| `SwarmMetadata` (`packages/primitives/src/swarm_metadata.rs`) | `downloaded`, `complete`, `incomplete` |
| HTTP scrape reply (`packages/http-protocol/src/v1/responses/scrape/encoding.rs`) | The keys `complete`, `downloaded`, `incomplete` per torrent. `File` in `deserialization.rs` has the same three |
| UDP scrape reply (`packages/udp-protocol/src/scrape.rs`) | `TorrentScrapeStatistics`: `seeders`, `completed`, `leechers`, 12 bytes, as BEP 15 defines |
| Peer list (`Coordinator::peers_excluding`) | Every peer of the swarm except the one that announces, up to the limit. Seeders are not filtered for a seeder |
| REST API | Torrent resource: `seeders`, `completed`, `leechers` and the peers, each with its `event` as a string. Global stats: `seeders`, `completed`, `leechers`, `torrents` |
| Metrics | `swarm_coordination_registry_peer_connections_total` and the added, removed and updated counters carry the label `peer_role` with the values `seeder` and `leecher` |
| Persistence | The `torrents` table stores `completed` per torrent, and `torrent_aggregate_metrics` the global downloads. Peers are not stored |

## Design questions for the maintainer

Each question has options and a recommendation. Nothing here is decided. The answers go in the
Decision History and, by question 7, in an ADR.

### 1. How the domain records a partial seed

| Option | What | Pros | Cons |
| ------ | ---- | ---- | ---- |
| 1A | A new variant `AnnounceEvent::Paused`. A peer is a partial seed when its stored event is `Paused` and `left > 0`. `Peer::is_partial_seed()` answers it | The peer already stores its last event, so no field is added. The tracker keeps no state of its own: the client restates it in every announce, which is what BEP 21 intends. Few places change: the exhaustive matches on the event | An event ("what the client reported") carries a state. It is correct only because BEP 21 requires the event in every announce. The REST API shows `Paused` as a new value of the peer's `event` string |
| 1B | A new field `Peer.partial_seed: bool`; the domain event for `paused` stays `None` | The state has its own name. The four domain events stay | Every place that builds a `Peer` changes (the fixtures, the benchmark package, the tests). Two fields must agree, and only the conversion from the wire keeps them so. The REST peer resource needs a new field to show it |

**Recommendation: 1A.** It follows the BEP's own design (no state kept apart from the last
announce) and is the smaller and safer change. Effort is one of the reasons but not the only one:
1B adds a second source of truth for something the event already says.

When a peer enters and leaves the state, under either option:

- **Enters** when an announce with `paused` (HTTP) or event 4 (UDP) is stored for it.
- **Stays** while every announce repeats it. Each announce replaces the stored one.
- **Leaves** when a later announce of the same peer carries another event: no event or `started`
  (the user selected more files, so it is a downloader again), `completed` with `left = 0` (it is
  now a seed), or `stopped` (it is removed). It also leaves when it expires for inactivity, like
  any peer.
- **`left = 0` wins.** A peer that sends `paused` with `left = 0` is a seeder. `left` is the older
  signal and every client sends it; libtorrent does not send `paused` for a seed (commit
  `a1567458c`, issue #3205 evidence).

So there are three kinds of peer, and the last two are both "incomplete":

| Kind | Condition | Counts in |
| ---- | --------- | --------- |
| Seeder | `left = 0` | `complete` |
| Partial seed | `left > 0`, last event `paused` | `incomplete` |
| Downloader | `left > 0`, any other last event | `incomplete` and `downloaders` |

A partial seed never sends `completed`, so the `downloaded` counter of the torrent does not move
for it. BEP 21 does not ask for more, and this issue does not change it.

### 2. `downloaders` in `SwarmMetadata` and in the HTTP scrape reply

| Option | What | Pros | Cons |
| ------ | ---- | ---- | ---- |
| 2A | `incomplete` keeps counting partial seeds. `SwarmMetadata` gains `downloaders`, kept by the coordinator like the other counters. The HTTP scrape reply always carries the key | The wording of BEP 21. Every existing consumer sees the numbers it sees today: scrape `incomplete`, announce `incomplete`, UDP `leechers`, REST `leechers` | A new public field in a published type: every `SwarmMetadata { .. }` literal and every call to the derived positional `SwarmMetadata::new` changes (library code, many tests and the benchmark package). All the fields are `u32`, so a call with the arguments in the wrong order still compiles |
| 2B | `incomplete` stops counting partial seeds | "Leechers" would mean "wants data" everywhere | Against the BEP: a client that computes `incomplete - downloaders` gets zero partial seeds. Changes what existing consumers see |
| 2C | No new counter; the scrape handler counts by reading the peers | No change to `SwarmMetadata` | A scrape becomes a walk over every peer of every scraped torrent |

**Recommendation: 2A.** What it means for existing consumers: the numbers they read today do not
change. A reader that ignores the new key reads the same reply as today.

One known reader does not ignore it: this project's own. `parse_bencoded_file` in
`packages/http-protocol/src/v1/responses/scrape/deserialization.rs` returns `InvalidFileField` for
any key other than the three, and release 3.0.0 has the same check. `torrust-tracker-client` uses
it for its `scrape` command and for the HTTP scrape of its checker. T6 makes the new key known, but
a client or checker built before T6 fails on every HTTP scrape of a tracker that returns
`downloaders`. Users of release 3.0.0 run its `http_tracker_client` and `tracker_checker`
binaries, which issue #2765 removed and `tracker_client` replaced; both fail the same way. The
4.0.0 release notes must say to replace them, together with the tracker, with the `tracker_client`
built from the tracker's 4.0.0 tag (package `torrust-tracker-client` in `console/tracker-client`,
which has its own version) (T10).

Details under 2A:

- The key is present for every file in the reply, also for a torrent the tracker does not know or
  does not authorize (all zeros today, so `downloaders` is `0` too).
- The invariant `downloaders <= incomplete` holds after every announce.
- Naming: the domain field is `downloaders`, like the other three fields, which carry the scrape
  names. `SwarmMetadata::partial_seeds()` returns `incomplete - downloaders`. The alternative is
  to store `partial_seeds` and derive `downloaders`; the result is the same.
- The HTTP protocol crate has its own reply type (the
  [decoupling ADR](../../../adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md)); it
  gains the field too. Its `File` type, which reads a reply, gains an **optional** `downloaders`,
  because every other tracker omits it.
- The new field breaks the public API of the `primitives` and `http-protocol` crates. It lands in
  4.0.0 (see the Decision History).

### 3. UDP scrape

BEP 15 gives a scrape reply exactly three 32-bit numbers per torrent. There is no place for a
fourth.

| Option | What | Pros | Cons |
| ------ | ---- | ---- | ---- |
| 3A | Leave the UDP scrape reply unchanged. `leechers` keeps counting partial seeds | BEP 15 as written. `leechers` over UDP equals `incomplete` over HTTP, so the scrape parity test (`tests/scrape/protocol_parity.rs`) keeps holding for the three shared numbers | A UDP-only client cannot learn `downloaders`. No client read looks for it over UDP: libtorrent passes `-1` and Transmission has no code for it |
| 3B | Over UDP, `leechers` excludes partial seeds | UDP clients see real demand | The same field means two things on the two protocols. Against BEP 15's `leechers` and against the parity the tracker tests |
| 3C | Add a fourth number after the three | Complete | No specification and no client. A client that checks the reply length against BEP 15 would fail |

**Recommendation: 3A.** A partial seed that announces over UDP with event 4 is still known as one,
because the swarm is shared: it lowers `downloaders` in the HTTP scrape of the same torrent.

Known limit, whatever is chosen: Transmission does not signal the state over UDP, so the tracker
counts a Transmission partial seed on a UDP tracker as a downloader.

### 4. REST API, metrics and persisted data

| Option | What | Pros | Cons |
| ------ | ---- | ---- | ---- |
| 4A | Scrape only. The REST API and the metrics do not show partial seeds | Smallest | The operator cannot see whether the feature is used at all. The share of partial seeds stays unknown, as it is today |
| 4B | Additive. The REST torrent resource and the global stats gain `partial_seeds`. One new gauge counts partial seeds. `seeders`, `leechers` and the `peer_role` label keep their meaning (a partial seed is a leecher) | Nothing existing changes meaning. The operator gets the number that says whether BEP 21 matters on the instance | Two more public fields and one more metric to maintain |
| 4C | A third role. `PeerRole` gains `PartialSeed`, the `peer_role` label gains the value `partial_seed`, and REST `leechers` excludes them | The model is uniform: three kinds everywhere | `peer_role="leecher"` and REST `leechers` change meaning and stop matching scrape `incomplete`. Existing dashboards and API consumers silently read lower numbers |

**Recommendation: 4B.** Under option 1A the peer's `event` string in the REST torrent resource
shows `Paused` for a partial seed; that is documented as a new value of an existing field.

**Persistence: no change, under every option.** The database stores downloads, not peers. After a
restart the partial-seed counts start at zero with the other peer counts and are rebuilt by the
next announces. This is the case BEP 21's rationale describes.

The metric name is chosen at implementation with the repository's metric naming rules. The
proposal is `swarm_coordination_registry_partial_seeds_total`, a gauge, moved by the same swarm
events that move the peer gauges.

### 5. The peer list

BEP 21 does not ask the tracker to treat a partial seed differently in the announce reply.

| Option | What | Pros | Cons |
| ------ | ---- | ---- | ---- |
| 5A | No difference. A partial seed is returned and receives peers like any other peer | What the BEP says. A partial seed can upload, so downloaders must receive it | A seeder and a partial seed receive peers they have no use for |
| 5B | A peer that only uploads (seeder or partial seed) receives downloaders only | Smaller replies and fewer useless connections. This is where a real saving in traffic would be | Not in any BEP. The tracker does not filter seeders for a seeder today, so this is a new peer-selection policy for every swarm, not a part of BEP 21. It needs its own evidence (what other trackers do was **not read**) |

**Recommendation: 5A in this issue.** If 5B is wanted, it is a separate specification about peer
selection for upload-only peers, in which the partial seed is one case. Effort is not the reason:
5B changes behavior for every seeder and is not part of the extension.

### 6. Order relative to issue #3205, and one issue or an EPIC

- **Dependency:** this issue starts after the implementation of #3205 is merged. It needs the wire
  values #3205 adds. It then changes the conversions (`http-core` `services/announce.rs` and
  `udp-core` `peer_builder::from_request`, see question 9) from `None` to the partial-seed event.
- **Size:** the plan below has thirteen tasks in four groups that depend on each other in a line:
  the domain, the scrape reply, the REST API, the documents and the capture. The metric (T9) is the
  exception: it waits for the fix of issue #3290, so it is a pull request of its own, and nothing
  but the close-out waits for it.

| Option | What | Pros | Cons |
| ------ | ---- | ---- | ---- |
| 6A | One issue, implemented in a pull request per group and one for the metric | The groups are one feature and only make sense together; one specification holds the decisions | A long-lived issue; one session carries all of it |
| 6B | An EPIC with one subissue per group | One session per subissue; each closes on its own | Overhead for a feature whose first group has no visible result on its own |

**Recommendation: 6A**, and an EPIC only if question 4 is answered 4C or question 5 is answered 5B,
because each of those is a change of its own size.

### 7. ADR, and the effect on the #2842 ADR

**Recommendation: one new root ADR**, written in the first implementation pull request, for
example "Support BEP 21 partial seeds from the last announce and report `downloaders` on HTTP
scrape only". It records the answers to questions 1 to 5 and 9. It is a root ADR because it spans
`primitives`, the swarm registry, both protocol packages and the REST API. The reasons to have
one: each question chooses among real alternatives, and the tracker would be the first tracker of
those read to implement the field, so there is no convention to point to.

The [inbound tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
(#2842) is amended in place, by the rule of
[Maintain ADRs by amending in place or superseding](../../../adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md).
Issue #3205 amends it first; this issue amends what #3205 leaves:

- Inventory row "Announce event outside the defined set": `paused` (HTTP) and 4 (UDP) no longer
  mean "a regular announce". They mean "a partial seed", with a link to the new ADR.
- Register row for UDP event 4: "Normalized to" changes from "no event (0)" to the domain
  partial-seed event. The row stays: the number 4 is still in no BEP, so it is still a tolerance,
  with the same evidence and the same "reconsider when".
- Rule 7 (the protocols agree) still holds: `paused` and 4 give the same domain state.
- One line in the ADR's Amendments section, dated, with this issue's number.

### 8. Smaller questions

1. **A setting to turn the feature off?** Recommendation: no. BEP 21 says a tracker that supports
   the extension MUST add the field, and a reader that looks keys up by name ignores one it does
   not know. The exception is this project's own reader before T6 (question 2): it is fixed by
   updating the client, not by a setting.
2. **The announce reply.** Recommendation: unchanged. BEP 21 says nothing about it, and no client
   read looks for a downloader count there.
3. **The README list "Implemented BitTorrent Enhancement Proposals".** Recommendation: add BEP 21
   and say it is a Draft and that `downloaders` is returned over HTTP only.
4. **Priority.** `p2` is a guess, the same as #3205. The feature is not urgent: nothing is broken
   once #3205 is done.
5. **A maintained real-client test.** The capture of the verification plan is manual. The
   repository already has a qBittorrent E2E runner (`qbittorrent_e2e_runner`). Recommendation:
   keep the capture manual in this issue; if it proves stable, propose a partial-seed scenario for
   the runner as a follow-up.

### 9. How the UDP side carries `paused` to the domain

Over HTTP the protocol crate will have `Event::Paused` after #3205, so `http-core` only changes
one arm. Over UDP there is nothing to match on. The wire field is `AnnounceEventBytes(I32)`. The
`udp-protocol` enum `AnnounceEvent` has `Started`, `Stopped`, `Completed` and `None`, and its
conversion from the wire sends 0, 4 and 5 alike to `None`
(`packages/udp-protocol/src/announce.rs`). `peer_builder::from_request` calls that conversion on
its first line, so after it a partial seed cannot be told from a regular announce. Issue #3205
checks the raw number in `udp-core` before the conversion and adds no variant to `udp-protocol`;
it leaves the representation to this issue.

| Option | What | Pros | Cons |
| ------ | ---- | ---- | ---- |
| 9A | `udp-core` reads the raw number. `peer_builder::from_request` maps the wire value 4 to the domain partial-seed event before, or instead of, the lossy conversion. The number has one named constant in `udp-core`, with the comment that links to the tolerance register row. `udp-protocol` does not change | Keeps the maintainer's decision for #3205 (answer 5, 2026-12-14): `udp-protocol`, which is to be extracted as a library, carries no value that no BEP defines. The tolerance, the refusal of other numbers and the mapping sit in one project-owned place | `udp-core` handles a raw integer next to an enum. The `udp-protocol` conversion still says `None` for 4, which is misleading for another user of that crate, so its rustdoc must say so |
| 9B | `udp-protocol::AnnounceEvent` gains `Paused`, mapped from and to 4 | Symmetric with HTTP; `udp-core` matches on an enum; `torrust-tracker-client` could send it | The protocol crate then states that 4 means `paused`, which no BEP says. It reverses the reason given for moving the check out of `udp-protocol` in #3205 |

**Recommendation: 9A.** If a BEP ever gives `paused` a UDP number, the value becomes
specification-allowed and moves into `udp-protocol` (9B) with that BEP as its source; the register
row's "reconsider when" already says so.

## Decision History

| When (UTC) | Where | Decision | Why | Why it replaced the one before |
| ---------- | ----- | -------- | --- | ------------------------------ |
| 2023-02-15 to 2026-12-09 | See the Decision History of issue #3205 | The tracker refused `paused` and event 4. Never a decision about BEP 21 | Not recorded | |
| 2026-12-14 | The maintainer, in the session of issue #3205 (recorded by pull request #3260) | The tracker implements BEP 21. The refusal is fixed in #3205 (both values become a regular announce); the rest of BEP 21 is a separate feature issue | He judges BEP 21 important. The bug goes first; the feature has design questions of its own | First decision about BEP 21 |
| 2026-12-14 | This specification | Proposed, not decided: 1A, 2A, 3A, 4B, 5A, 6A, one new ADR, 9A | See "Design questions for the maintainer" | Waits for the maintainer |
| 2026-12-14 | The maintainer, in the session that wrote this specification | The feature is included in release 4.0.0. `AnnounceEvent` and `SwarmMetadata` are not marked `#[non_exhaustive]` | The new variant and the new field break the public API of `primitives`; without `#[non_exhaustive]` they would otherwise wait for the next major version | It replaced his first thought, the same day, to implement it after 4.0.0 |
| 2026-12-15 | The maintainer, in the same session | This specification links the swarm-removal bug (issue #3290) before it is merged | The bug is confirmed and T9 depends on its fix | |
| 2026-12-15 | The maintainer, in the same session | The gauge is not reconciled after lost events. The decision of 2025-05-05 to accept lost statistics events ([issue #1449](https://github.com/torrust/torrust-tracker/issues/1449#issuecomment-2851485982)) covers gauges too; an ADR in a separate pull request records it (since merged: [Accept losing statistics events under high load](../../../adrs/20261215153316_accept_losing_statistics_events_under_high_load.md), pull request #3296) | Metrics are statistical: they help operators tune and size the tracker, and nothing critical depends on them being exact | It answers the open question added the same day in review round 3 |

What would change these decisions later, and where to record it:

- BEP 21 changes status or text, or a BEP defines `paused` or `downloaders` for UDP: follow it; add
  a row here and in the ADR.
- libtorrent starts using `downloaders`, or Transmission changes what it does with it: update the
  benefit section; it may raise the priority.
- The partial-seed gauge of question 4 shows the share on real instances: it is the first measured
  number about this feature and belongs in this table.

## Scope

### In Scope

- The domain knows a partial seed (question 1) and the swarm keeps the count of downloaders
  (question 2).
- HTTP `event=paused` and UDP event 4 put a peer in that state; any other event takes it out.
- The HTTP scrape reply carries `downloaders` for every file.
- The reading side of the HTTP scrape reply (`File` in `http-protocol`, used by
  `torrust-tracker-client` and the tests) accepts an optional `downloaders`.
- The REST API and the metric, as question 4 is answered.
- A test that pins the UDP scrape reply as question 3 is answered.
- The new ADR and the amendment of the #2842 ADR (question 7).
- The documents: rustdoc of the changed types, the `axum-http-server` crate docs for announce
  `event` and for the scrape reply, the README list of BEPs.
- A capture with real clients in containers (verification plan).

### Out of Scope

- Accepting `paused` and event 4 at all: issue #3205.
- A different peer list for upload-only peers (option 5B): its own specification if wanted.
- A UDP extension for `downloaders` (option 3C).
- The `upload_only` extension header: it is between peers.
- A `paused` option in `torrust-tracker-client`'s announce command. The client only gains the
  reading of `downloaders`.
- Persisting peers or partial-seed counts.
- The rejection and tolerance counters
  ([inbound-rejection-counter](../../drafts/inbound-rejection-counter/ISSUE.md)).

## Architectural Decisions

- Related ADRs:
  [Reject malformed inbound protocol values unless real clients need the tolerance](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
  (amended by this issue),
  [Keep protocol and domain types decoupled](../../../adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md)
  (the domain event and `SwarmMetadata` change; each protocol crate keeps its own reply type and is
  mapped at the boundary) and
  [Maintain ADRs by amending in place or superseding](../../../adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md),
  and [Accept losing statistics events under high load](../../../adrs/20261215153316_accept_losing_statistics_events_under_high_load.md) (the event-loss limit of the new gauge).
- ADRs to create: one root ADR in `docs/adrs/` for BEP 21 support (question 7), if the maintainer
  agrees.

Design constraints, under the recommended options:

- The announce wire types do not change in this issue. `http-protocol` keeps `Event::Paused` and
  `udp-core` keeps accepting 4, as #3205 leaves them.
- Only the conversions to the domain change, and the two protocols must agree (rule 7 of the #2842
  ADR). Over HTTP it is the arm for `Event::Paused` in `http-core`. Over UDP, under option 9A, it
  is `peer_builder::from_request`, which must decide from the raw number before the `udp-protocol`
  conversion loses it.
- `is_seeder()` does not change. A partial seed is never a seeder and a seeder is never a partial
  seed.
- The coordinator moves `downloaders` in the same three functions where it moves `complete` and
  `incomplete` (insert, update, removal). On update it needs a comparison of its own, outside the
  existing role check: `update_metadata_on_update` moves the counters only when
  `previous_announce.role() != new_announce.role()`, and a partial seed and a downloader are both
  `Leecher`, so a change between them does not pass that check. `update_peer_connection_gauges`
  (`packages/swarm-coordination-registry/src/statistics/event/handler.rs`) has the same check, so
  the gauge of T9 needs its own comparison too.
- The domain events of the swarm registry (`PeerAdded`, `PeerUpdated`, `PeerRemoved`) already
  carry the peers. The metric of question 4 is derived from them; no new event is expected. If
  one is needed, it follows
  [Events Are Objective Facts](../../../adrs/20260727000000_events_are_objective_facts.md).
- The gauge must not stay too high when a swarm is removed. This is a confirmed bug of today's
  code, issue #3290 ([specification](../3290-registry-peerless-removal-loses-announced-peer/ISSUE.md)), reproduced there with tests at the registry boundary:
  `Registry::remove_peerless_torrents` and an announce do not exclude each other. The announce
  only has to take the swarm's entry from the map before the cleanup removes it; it can add its
  peer before or after the removal. It then sends `PeerAdded` for a peer that is dropped with the
  swarm and never gets a `PeerRemoved`. The existing `peer_role` gauges are exposed to it today;
  it is not introduced by this feature. Removing the swarm under its lock alone does not fix it
  (tried in #3290). T9 depends on the fix of #3290: the new gauge is added after it and relies on
  it. No new event is added for it here.
- The gauge shares the event-loss limit of the existing peer gauges. The statistics listener reads
  the swarm events from a broadcast channel of 65,536 events
  (`packages/events/src/broadcaster.rs`). When it falls further behind, it logs a warning, skips
  the events it missed and continues
  (`packages/swarm-coordination-registry/src/statistics/event/listener.rs`); nothing replays them.
  A skipped `PeerAdded`, `PeerUpdated` or `PeerRemoved` leaves every gauge built from those events
  wrong until the tracker restarts: today's `peer_role` gauges, and the new one. The fix of #3290
  does not cover this path. The limit is accepted, and no gauge is reconciled: the maintainer
  decided in 2025 that losing some events under high load is not a big problem, because metrics
  only have to show that the tracker runs fine
  ([issue #1449](https://github.com/torrust/torrust-tracker/issues/1449#issuecomment-2851485982)), and confirmed on 2026-12-15 that this covers gauges too (see the Decision
  History). The ADR [Accept losing statistics events under high load](../../../adrs/20261215153316_accept_losing_statistics_events_under_high_load.md) records it. The `partial_seeds` values of the REST API are not
  affected, because they are counted from the swarms and not from events. T9 documents the limit
  with the metric.

## Design and Ownership Review

Not applicable to the product change: no child process, asynchronous I/O, readiness wait, resource
cleanup or reusable fixture is added.

The real-client capture (task T12) starts containers. It is manual verification, not a maintained
fixture. Its compose file names every container, and the evidence records the command that removes
them. If the scenario is later promoted to the E2E runner (question 8.5), that work defines its
own ownership and deadline rules.

## Bug-Fix Process

Not applicable: this is a feature. The refusal of `paused` is the bug, and it is issue #3205.

## Regression Test Strategy

Not applicable: this is a feature. The tests are in the implementation plan and the acceptance
criteria.

## Implementation Plan

Strategy: progressive, in dependency order, tests first in each task. Nothing runs in parallel:
each group needs the one before. The exception is T9, which also waits for the fix of issue #3290;
it is a pull request of its own, and only T13 waits for it. No spike: the code paths are known and small. The plan assumes
the recommended options; T1 adjusts it to the maintainer's answers before any code.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output | Depends on | Verified by |
| --- | ------ | ---- | ----------------------- | ---------- | ----------- |
| T1  | TODO | Record the maintainer's answers | A row per question in the Decision History; the plan, the scope and the acceptance criteria adjusted to them. | Review of this spec | The rows exist; no criterion still says "as question N is answered" |
| T2  | TODO | Write the BEP 21 ADR | `docs/adrs/<timestamp>_...md` from `docs/templates/ADR.md`, with the alternatives of questions 1 to 5 and 9, and its row in the ADR index. | T1, #3205 merged | `linter all`; maintainer review |
| T3  | TODO | Domain: the partial-seed state | `AnnounceEvent::Paused`, `Peer::is_partial_seed()`, the serializer of the event. The same commit adds the arm to every exhaustive match on the event outside `primitives`, so the workspace builds: `Coordinator::handle_announcement` (`Paused` inserts or updates the peer, like `None`) and the benchmark helper `packages/http-core/benches/helpers/util.rs`; the compiler names any other. Unit tests for the three kinds of peer, including `paused` with `left = 0`. | T1 | `cargo test -p torrust-tracker-primitives`, and `cargo check --workspace --all-targets` (stable Rust toolchain), because the package test does not build the other packages or the benchmarks |
| T4  | TODO | Domain: the `downloaders` counter | `SwarmMetadata.downloaders`, `partial_seeds()`, the aggregate type; the coordinator moves the counter on insert, update and removal. Unit tests for every transition between the three kinds, for removal by `stopped` and by inactivity, and for the invariant. The comparison on update is outside the role check (see the design constraints). The same commit updates every `SwarmMetadata` literal and every positional `SwarmMetadata::new` call in the workspace; the order of the arguments is checked by hand, because the compiler cannot. | T3 | `cargo test -p torrust-tracker-primitives -p torrust-tracker-swarm-coordination-registry`, and `cargo check --workspace --all-targets` (stable Rust toolchain), because the package tests do not build the other packages |
| T5  | TODO | Map the wire values to the state | `http-core` maps `Event::Paused` and `udp-core` maps event 4 to the partial-seed event. Over UDP the raw number is read before the `udp-protocol` conversion, which sends 4 to `None` (question 9); the rustdoc of that conversion says so. The tests of #3205 already have both cases and expect the domain `None`: this task changes those two expectations, so their failure is expected and is not a regression. The UDP test gains 0 next to 4, so that the two stay apart. A parity test: the same peer state over both protocols gives the same swarm counters. | T4, #3205 merged | `cargo test -p torrust-tracker-http-core -p torrust-tracker-udp-core`, and the parity test |
| T6  | TODO | HTTP scrape reply | `downloaders` in the reply type and in the bencoded body (key order: `complete`, `downloaded`, `downloaders`, `incomplete`); optional `downloaders` in `File`. `File` is also what the `scrape` command of `torrust-tracker-client` prints, so an absent key is skipped when it is serialized and does not print as `null`. Unit tests of the encoding, of reading a reply with and without the key, and of the JSON of `File` in both cases; a contract test against a running server. | T5 | `cargo test -p torrust-tracker-http-protocol -p torrust-tracker-http-core -p torrust-tracker-axum-http-server -p torrust-tracker-client` |
| T7  | TODO | UDP scrape reply stays as it is | A contract test: with a partial seed in the swarm, the UDP reply is 12 bytes per torrent and `leechers` counts the partial seed. `tests/scrape/protocol_parity.rs` gains a partial seed and still compares the three shared numbers. | T5 | `cargo test -p torrust-tracker-udp-server`; `cargo test --test scrape-protocol-parity` |
| T8  | TODO | REST API | `partial_seeds` in the torrent resource, the torrent list and the global stats (JSON and Prometheus forms). The new field has `#[serde(default)]` in `Stats`, `Torrent` and `ListItem`, like the fields added to `Stats` later, so a program built with the new types still reads the reply of an older tracker (as 0); a test for each type reads a reply without the field. The conversions are in `rest-api-runtime-adapter`. The peer `event` documents the value `Paused`. | T4 | `cargo test -p torrust-tracker-rest-api-protocol -p torrust-tracker-rest-api-runtime-adapter -p torrust-tracker-axum-rest-api-server` and the REST API contract tests |
| T9  | TODO | Metric | The partial-seed gauge, moved by the swarm events. The update needs its own comparison, outside the role check (see the design constraints). Unit tests of the handler for add, update in both directions and removal. Scenario M6 is run with this task; it needs T5, because before T5 a paused announce is stored as `None` and no peer is a partial seed. T9 waits for the fix of the swarm-removal bug (issue #3290, see the design constraints). | T5; the fix of issue #3290 | `cargo test -p torrust-tracker-swarm-coordination-registry`; the metric is in the metrics endpoint |
| T10 | TODO | Documents | Rustdoc of the changed types; `axum-http-server` crate docs (announce `event`, scrape reply); README list of BEPs; a line for the 4.0.0 release notes that says to replace the client together with the tracker (question 2): users of 3.0.0 replace its `http_tracker_client` and `tracker_checker` with the `tracker_client` built from the tracker's 4.0.0 tag (package `torrust-tracker-client` in `console/tracker-client`; the package has its own version, so the note names the tag, not a client version), users of a `develop` build rebuild `tracker_client` from that tag. The tracker release process collects only MSRV raises for its notes, so the line is kept until the release in the breaking-changes list of `console/tracker-client/README.md`, and the pull request description of T10 asks the maintainer to copy it into the 4.0.0 release notes. | T6, T8 | `cargo doc` builds for the packages; `linter all` |
| T11 | TODO | Amend the #2842 ADR | The inventory row, the register row and the Amendments line of question 7. | T2, T5 | `linter all`; maintainer review |
| T12 | TODO | Manual scenarios and real-client capture | Scenario M1 on a locally run tracker, and scenarios M2 to M5 in containers, recorded in `manual-verification-evidence.md`; for M2 to M5 with the images, their digests and the client versions. | T6, T8; for M2 to M5, the maintainer's permission to pull and run the images | The evidence file has sections V1 to V5 with the observed output |
| T13 | TODO | Acceptance review and completion review | Each criterion checked against observed behavior; the retrospective, or the reason none is needed. | All | The Acceptance Verification table is filled |

Proposed pull requests under option 6A: T2 to T5 (domain and mapping), T6 and T7 (scrape), T8
(REST API), T10 to T12 (documents, ADR amendment, capture), and T9 (metric) on its own once the
fix of issue #3290 is merged; it may land before or after T10 to T12. T13 (close-out) comes last,
after T9.

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Decision History rows and the adjusted plan | Commit with the spec update. |
| T2 | The new ADR and its index row | Commit after `linter all`. |
| T3 | The event variant, the predicate and their tests | Commit after focused validation and the test design review. |
| T4 | The counter, the coordinator transitions and their tests | Commit after focused validation and the test design review. |
| T5 | The two conversions, their tests and the parity test | Commit after focused validation and the test design review. |
| T6 | The HTTP scrape reply, its reader and their tests | Commit after focused validation and the test design review. |
| T7 | The UDP scrape tests | Commit after focused validation and the test design review. |
| T8 | The REST API fields and their tests | Commit after focused validation and the test design review. |
| T9 | The gauge and its tests | Commit after focused validation and the test design review. |
| T10 | Documents | Commit after `linter all`. |
| T11 | The ADR amendment | Commit after `linter all`. |
| T12 | The capture evidence and its compose file | Commit with the progress-log entry. |
| T13 | The acceptance tables and the completion review | Commit with the progress-log entry. |

For test-producing work, use the `write-unit-test` skill, complete the prose-first
Arrange-Act-Assert review after each passing test increment, and sign every commit with GPG. The
commits of T3 to T9 are local commits on the implementation branch: each one follows its own test
design review, and none is pushed on its own. The final increment of each pull request is
different: after it passes its focused validation and its test design review, the session stops
for maintainer review **before it commits that increment**, and so before the final verification,
the push and the pull request. The earlier local commits stay as they are.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/bep-21-partial-seeds/ISSUE.md`, now `docs/issues/open/3329-bep-21-partial-seeds/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (#3267 ACKed and merged 2026-12-22; the nine design questions stay open)
- [x] GitHub issue created and issue number added to this spec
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

- 2026-12-14 14:03 UTC - Claude Code (Claude Fable 5.2) - Drafted the spec. Verified the domain event, the peer, the coordinator, `SwarmMetadata`, both scrape replies, the REST resources, the metric labels and the persisted tables on `develop` at `a28fcedd8`; issue #3205 is not implemented there yet. Reused the client and tracker evidence of issue #3205. Read libtorrent, Transmission, qBittorrent and Deluge from source for what they do with `downloaders`, and re-read BEP 21. No client was run. - [external-evidence.md](external-evidence.md)
- 2026-12-14 14:19 UTC - Claude Code (Claude Fable 5.2) - Review round 1 of the spec pull request (CodeRabbit, four findings): T3 names the exhaustive matches it must update and checks the whole workspace; the capture setup says how the announces are observed (debug level and a packet capture); the commit points say where the maintainer review comes; the possible stale gauge after a swarm removal is recorded as a constraint, a risk and an unverified point, and T9 tests it first. - [audit](../../../pr-reviews/pr-3267-review/PR-REVIEW.md)
- 2026-12-14 14:23 UTC - Claude Code (Claude Fable 5.2) - Added design question 9 after a note from the session of issue #3205: over UDP `paused` becomes no event in two places, the `udp-protocol` conversion and `peer_builder::from_request`. Checked against `packages/udp-protocol/src/announce.rs` and `packages/udp-core/src/peer_builder.rs` on `develop` at `a28fcedd8`. The background, the design constraints and T5 now say so.
- 2026-12-14 14:29 UTC - Claude Code (Claude Fable 5.2) - Review round 2 (CodeRabbit, one re-raised finding): the final increment of each pull request is committed only after the maintainer review. - [audit](../../../pr-reviews/pr-3267-review/PR-REVIEW.md)
- 2026-12-15 12:41 UTC - Claude Code (Claude Fable 5.2) - Update to the 14:19 entry: the swarm-removal ordering is no longer a possible bug. Issue #3290 confirmed and reproduced it; the constraint, the risk, T9 and the unverified list now say so, and T9 depends on its fix. Recorded the maintainer's decision that the feature is included in 4.0.0 without `#[non_exhaustive]`. - [issue #3290](../3290-registry-peerless-removal-loses-announced-peer/ISSUE.md)
- 2026-12-15 12:54 UTC - Claude Code (Claude Fable 5.2) - Review round 3 of the spec pull request (CodeRabbit, three findings): the event-loss limit of the gauge is a design constraint, a risk and an open question; M4 needs Transmission 4.1.0 or later; the audit record has a dated note on its first finding. - [audit](../../../pr-reviews/pr-3267-review/PR-REVIEW.md)
- 2026-12-15 15:31 UTC - Claude Code (Claude Opus 5.5) - Recorded the maintainer's decision on lost statistics events: the limit is accepted for gauges too, so the open question of review round 3 is closed; the constraint and the risk say so. The decision existed since 2025-05-05 only as a comment in issue #1449; a separate session records it in an ADR. - [issue #1449](https://github.com/torrust/torrust-tracker/issues/1449#issuecomment-2851485982)
- 2026-12-17 09:43 UTC - Claude Code (Claude Opus 5.5) - Review by da2ce7 of the spec pull request (approved, with minor findings): the project's own strict scrape reader is named as an exception; the counter and the gauge need a comparison outside the role check; T4 checks the whole workspace; T5 changes two expectations of #3205; the client output moves from T10 to T6; the REST fields have a default; M6 reads the gauge, and T12 no longer depends on T9. - [audit](../../../pr-reviews/pr-3267-review/PR-REVIEW.md)
- 2026-12-22 13:42 UTC - Claude Code (Claude Opus 5.5) - Merged `develop` (`68308f192`), which now has the ADR on lost statistics events (pull request #3296); the event-loss constraint, its Decision History row and the related ADRs link it. On the maintainer's word in the session, the fixes of da2ce7's review are pushed before the merge. - [ADR](../../../adrs/20261215153316_accept_losing_statistics_events_under_high_load.md)
- 2026-12-22 14:02 UTC - Claude Code (Claude Opus 5.5) - Review round 5 of the spec pull request (CodeRabbit): M1 gives each of its four peers its own announced port, and M6 reuses them and polls the metrics endpoint with a 10-second limit for each value. - [audit](../../../pr-reviews/pr-3267-review/PR-REVIEW.md)
- 2026-12-22 16:14 UTC - Claude Code (Claude Opus 5.5) - Review round 6 of the spec pull request (da2ce7, approved with minor findings): T9 is a pull request of its own, so only the close-out waits for issue #3290; the release-note line names the 3.0.0 `http_tracker_client` and `tracker_checker` and is kept in the client README until the release; M1 names the probe's fixed port 6882 and info hash. - [audit](../../../pr-reviews/pr-3267-review/PR-REVIEW.md)
- 2026-12-22 16:45 UTC - Claude Code (Claude Opus 5.5) - Review round 7 of the spec pull request (CodeRabbit): T9 depends on T5, which scenario M6 needs; the release-note line names the client built from the tracker's 4.0.0 tag, since the client package has its own version. - [audit](../../../pr-reviews/pr-3267-review/PR-REVIEW.md)
- 2026-12-22 17:21 UTC - Claude Code (Claude Opus 5.5) - Review round 8 of the spec pull request (da2ce7, approved with minor findings): T12 runs scenario M1 as well; the risk of issue #3290 says a late fix delays 4.0.0 only if the release is held for the gauge, which is the maintainer's choice. - [audit](../../../pr-reviews/pr-3267-review/PR-REVIEW.md)
- 2026-12-22 18:03 UTC - Claude Code (Claude Opus 5.5) - The spec pull request #3267 was merged into `develop` after eight review rounds. GitHub issue #3329 was created with Type Feature, and the folder moved from `docs/issues/drafts/bep-21-partial-seeds/` to `docs/issues/open/3329-bep-21-partial-seeds/`. The nine design questions are still open. - [issue #3329](https://github.com/torrust/torrust-tracker/issues/3329)
- 2026-12-22 18:44 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of the spec-move pull request #3330 (da2ce7, approved): the approval checkpoint names its source and says the nine design questions stay open; the evidence file has a new update time; the spec of #3205 names this issue. - [audit](../../../pr-reviews/pr-3330-review/PR-REVIEW.md)

## Acceptance Criteria

The criteria assume the recommended options. T1 rewrites the ones the maintainer's answers change.

- [ ] AC1: The Decision History has a row for each design question with the maintainer's answer and reasons.
- [ ] AC2: A peer whose last announce is HTTP `event=paused` or UDP event 4 with `left > 0` is stored as a partial seed. The scrape of its torrent counts it in `incomplete` and not in `downloaders`.
- [ ] AC3: The same peer state announced over HTTP and over UDP gives the same `complete`, `incomplete` and `downloaders` for the torrent.
- [ ] AC4: A partial seed leaves the state when its next announce has no event or `started` (`downloaders` goes up by one, `incomplete` stays), when it sends `completed` with `left = 0` (`complete` up, `incomplete` down), and when it sends `stopped` or expires (`incomplete` down). After each of these, `downloaders <= incomplete` holds.
- [ ] AC5: A peer that sends `paused` with `left = 0` is counted in `complete` only.
- [ ] AC6: The HTTP scrape reply has the key `downloaders` for every file, including a torrent the tracker does not know, and the body is valid bencode with sorted keys. `complete`, `downloaded` and `incomplete` have the values they have without this feature.
- [ ] AC7: The UDP scrape reply is unchanged in size and layout, and `leechers` equals the HTTP `incomplete` for the same torrent.
- [ ] AC8: The peer list returned to an announce is the same with and without partial seeds in the swarm, apart from the partial seeds being peers: a partial seed is returned to others and receives peers.
- [ ] AC9: `File` reads a scrape reply with `downloaders` and one without it.
- [ ] AC10: The REST torrent resource, the torrent list and the global stats report `partial_seeds`; `seeders` and `leechers` have the values they have without this feature.
- [ ] AC11: The partial-seed gauge goes up and down with the state changes of AC2 and AC4, and the `peer_role` series keep their values.
- [ ] AC12: The new ADR exists and is in the ADR index. The #2842 ADR has the amended inventory row, the amended register row and the Amendments line.
- [ ] AC13: The rustdoc of the changed types, the `axum-http-server` crate docs and the README list of BEPs describe the behavior, including that `downloaders` is HTTP only and that BEP 21 is a Draft.
- [ ] AC14: The real-client capture shows a libtorrent-based client and Transmission entering the state over HTTP, libtorrent over UDP, and the scrape values that result. The images, digests and client versions are recorded.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-primitives -p torrust-tracker-swarm-coordination-registry -p torrust-tracker-http-protocol -p torrust-tracker-http-core -p torrust-tracker-udp-core -p torrust-tracker-udp-server -p torrust-tracker-axum-http-server -p torrust-tracker-rest-api-protocol -p torrust-tracker-rest-api-runtime-adapter -p torrust-tracker-axum-rest-api-server -p torrust-tracker-client` (stable Rust toolchain)
- `cargo test --test scrape-protocol-parity` (stable Rust toolchain)
- `cargo test --workspace` once before each pull request, because the new `SwarmMetadata` field touches many packages (stable Rust toolchain)
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

M2 to M5 use real clients in containers, as the maintainer asked for issue #3205. The setup:

- The tracker built from the implementation branch, with one HTTP tracker, one UDP tracker and
  the REST API.
- A libtorrent-based client: qBittorrent, starting from the image the repository's E2E runner
  already uses (`lscr.io/linuxserver/qbittorrent:5.1.4`). A Transmission image chosen at execution
  time, with Transmission 4.1.0 or later: `tracker_stats.downloader_count`, which M4 reads, was
  added to the RPC in 4.1.0 (Transmission's `docs/rpc-spec.md`).
- **Every image is pinned by tag and digest.** The evidence records the image reference, its
  digest, the client version the container reports and, for qBittorrent, the libtorrent version.
- A two-file torrent made for the test. One container seeds both files.
- **How the announces are observed.** The tracker runs with `trace_filter = "debug"`: the UDP
  server logs each packet it handles at `DEBUG` (`packages/udp-server/src/handlers/mod.rs`) and the
  default level is `INFO`, so the default configuration shows no UDP request. The debug line prints
  the raw packet, so the event is also read from a packet capture (`tcpdump` on the tracker's
  ports, in the tracker's network namespace): the 32-bit event at offset 80 of the UDP announce,
  and the `event=` parameter of the HTTP request line. The evidence records the capture command
  and the decoded values. What exactly the tracker logs for an HTTP request at `DEBUG` is checked
  when the scenario runs; the capture does not depend on it.
- The implementing session asks the maintainer for permission before it pulls or runs an image.
- The same setup serves scenario M3 of issue #3205. If that capture already exists, reuse its
  compose file.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | Hand-built requests on a locally run tracker | `curl` announces for one torrent: a seeder, a downloader, and a peer with `event=paused` and `left > 0`; the UDP probe of issue #3205 with event 4 for a fourth peer. Each of the four peers announces its own `port`, because the swarm keys a peer by its IP and announced port, and all four come from one host: the probe always announces port 6882 (a constant in its packet) and the info hash `3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0`, so the `curl` peers use ports 6881, 6883 and 6884 and the same info hash; then `curl` the HTTP scrape, the UDP scrape with `torrust-tracker-client`, and the REST torrent resource | HTTP scrape: `complete 1`, `incomplete 3`, `downloaders 1`. UDP scrape: `seeders 1`, `leechers 3`. REST: `partial_seeds 2` | TODO | `manual-verification-evidence.md` section V1 |
| M2  | qBittorrent becomes a partial seed, HTTP tracker | Add the torrent with one file set to "do not download"; wait until the other file is complete; read the packet capture and the tracker log, then scrape | The announces carry `event=paused`; scrape shows the peer in `incomplete` and not in `downloaders` | TODO | section V2 |
| M3  | qBittorrent becomes a partial seed, UDP tracker | The same with the UDP announce URL | The announces carry event 4; the HTTP scrape of the same torrent shows the same counts as M2 | TODO | section V3 |
| M4  | Transmission, HTTP and UDP | The same with Transmission, once per protocol. Then read `tracker_stats.downloader_count` over Transmission's RPC | HTTP: `event=paused`, counted as a partial seed, and the RPC shows the tracker's `downloaders`. UDP: an ordinary event, counted as a downloader (the known limit) | TODO | section V4 |
| M5  | Leaving the state | In the qBittorrent of M2, select the second file again; later let it complete | After selecting: `downloaders` up by one. After completing: `complete` up by one, `incomplete` and `downloaders` down by one | TODO | section V5 |
| M6  | The gauge follows the state | On a locally run tracker, the announces of M1; read the partial-seed gauge and the `peer_role` gauges from the metrics endpoint. Then announce the HTTP partial seed again with no event, read them again, send `stopped` for the UDP one, and read them once more. The re-announce and `stopped` use the port of the matching M1 peer. The statistics listener updates the gauges after the announce has returned, so each read polls the metrics endpoint until it shows the expected value or 10 seconds pass; a timeout is recorded as a failure | The gauge shows 2, then 1, then 0. `peer_role="leecher"` shows 3, then 3, then 2 | TODO | section V6 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Every recorded command result names the toolchain or runtime that produced it.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`
  when executing these scenarios.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

- `real-client-capture/compose.yaml` in this issue's folder: the containers of
  M2 to M5. Temporary automation is right for it because the scenario needs two third-party
  client images and manual steps in their interfaces; a maintained Rust test for it would be the
  E2E runner scenario of question 8.5, which is a follow-up. It is kept in the issue folder as
  evidence of what was run, and the issue's implementer owns it.
- The UDP probe of M1 is the 16-line Python script recorded in the evidence of issue #3205. It is
  reused, not copied into a file. Python is used because `torrust-tracker-client` cannot send
  event 4 (its event is an enum), and the standard library builds the packet with no build step.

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
| AC10  | TODO                   |          |
| AC11  | TODO                   |          |
| AC12  | TODO                   |          |
| AC13  | TODO                   |          |
| AC14  | TODO                   |          |

## Risks and Trade-offs

- **The benefit is mostly information.** Only Transmission acts on the field, and its saving is
  limited to private torrents over HTTP. Mitigation: the benefit section says so; the gauge of
  question 4 gives the first real number.
- **BEP 21 is a Draft and has been since 2008.** It may never be accepted, or may change.
  Mitigation: the change is additive and small on the wire (one key); the ADR records what would
  make the tracker follow a change.
- **No other tracker read returns the field, so client code that reads it is rarely exercised.**
  A client bug that only shows when the key is present is possible. Mitigation: the capture runs
  both client families against the new reply.
- **A reader with a strict scrape parser.** rTorrent, aria2 and BiglyBT were not read for this.
  This project's own reader is strict: a `torrust-tracker-client` built before T6 fails on every
  HTTP scrape of a tracker with this feature (question 2). Mitigation: for our client, T6 and a
  line in the 4.0.0 release notes, which also names the 3.0.0 `http_tracker_client` and
  `tracker_checker`. For the others, readers usually look keys up by name; T12 may
  add one of them to the capture if the maintainer wants, and a setting to turn the key off
  (question 8.1) is the fallback if a real client breaks.
- **Transmission over UDP is counted as a downloader.** `downloaders` is then too high for swarms
  with Transmission partial seeds on UDP trackers. Mitigation: none in the tracker; documented.
- **The state rides on the last event (option 1A).** A client that sends `paused` once and then
  announces without it is counted as a downloader from the second announce. That is a client that
  breaks BEP 21's MUST; the tracker follows the BEP.
- **A client that lies.** A peer can send `paused` to lower `downloaders`. It can already send any
  `left`. No new kind of trust is added.
- **Public API changes.** `AnnounceEvent` and `SwarmMetadata` are public types of a published
  crate; the new variant and field break exhaustive matches and struct literals downstream.
  Mitigation: the feature lands in 4.0.0 (decided, see the Decision History).
- **A swarm removed while a peer is added leaves the peer gauges too high.** Confirmed and
  reproduced in issue #3290; it affects the existing `peer_role` gauges too. Mitigation: T9
  depends on the fix of #3290. If that fix is late, only T9 and the close-out wait for it. What
  needs the major version is the new event variant and the new field, which do not wait for T9, and
  the gauge is additive (option 4B); so a late fix delays 4.0.0 only if the release is held for the
  gauge, which is the maintainer's choice.
- **Lost events leave the gauge wrong.** A statistics listener that lags by more than 65,536
  events skips them, and the partial-seed gauge is then wrong until a restart, like the existing
  `peer_role` gauges. Accepted by the maintainer (see the Decision History). Mitigation: none; the
  limit is documented with the metric and the REST values stay correct.
- **Order with issue #3205.** Starting before #3205 is merged would mean changing code that does
  not exist yet. Mitigation: T2 and T5 depend on it explicitly.

Assumptions: the behavior read from client source is what released clients do; `left` is above zero
for a partial seed in both clients (issue #3205 evidence); issue #3205 is implemented as its
specification says.

## Open Questions for the Maintainer

The nine design questions above, with these recommendations:

1. Domain: **1A**, a new `AnnounceEvent::Paused`; the state is the last event with `left > 0`.
2. Scrape and `SwarmMetadata`: **2A**, `incomplete` keeps counting partial seeds and
   `downloaders` is added.
3. UDP scrape: **3A**, unchanged.
4. REST API and metrics: **4B**, additive `partial_seeds` and one gauge; no persistence change.
5. Peer list: **5A**, no difference.
6. Order and shape: after #3205; **6A**, one issue in a pull request per group and one for the metric.
7. ADR: one new root ADR, and the #2842 ADR amended in place.
8. Smaller ones: no setting; announce reply unchanged; README lists BEP 21 as a Draft; priority
   `p2`; the capture stays manual.
9. UDP representation: **9A**, `udp-core` reads the raw number 4; `udp-protocol` does not change.

## What could not be verified

- No client was run. What clients send and what they do with `downloaders` is read from source.
- The size of Transmission's saving, and how many real peers are partial seeds. No measurement
  exists; the demo tracker is shut down (issue #3205, answer 7).
- Whether rTorrent, aria2, BiglyBT or any closed-source client accepts a scrape reply with a
  fourth key.
- Whether any index site or tool reads `downloaders`.
- What other trackers do with the peer list for upload-only peers (question 5).
- Older libtorrent branches and Transmission release tags, for the reading of `downloaders`.
- The swarm-removal bug on a running tracker. Issue #3290 reproduced it with tests at the
  registry boundary, not from outside the process.
- What the tracker logs for an HTTP announce at `DEBUG`.
- Issue #3205's implementation: it does not exist yet, so the exact code this issue changes is
  known from its specification only.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: #3205 (accept the `paused` event; the first part of BEP 21), #2842 (the inbound
  tolerance ADR), #3163 (scrape parity test)
- Related PRs: #3260 (records the maintainer's decisions of 2026-12-14 on issue #3205), #3189 and
  #3206 (the specification of issue #3205)
- Related ADRs:
  `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`,
  `docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md`,
  `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md`,
  `docs/adrs/20260727000000_events_are_objective_facts.md`,
  `docs/adrs/20261215153316_accept_losing_statistics_events_under_high_load.md`
- [BEP 21: Extension for Partial Seeds](https://www.bittorrent.org/beps/bep_0021.html)
- [BEP 15: UDP Tracker Protocol](https://www.bittorrent.org/beps/bep_0015.html)
- [BEP 48: Tracker Protocol Extension: Scrape](https://www.bittorrent.org/beps/bep_0048.html)
- [BEP 10: Extension Protocol](https://www.bittorrent.org/beps/bep_0010.html)

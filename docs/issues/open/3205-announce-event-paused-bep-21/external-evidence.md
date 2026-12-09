---
doc-type: external-evidence
issue-spec: docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md
last-updated-utc: "2026-12-09 19:13"
---

<!-- cspell:ignore downloaders Olafvd PRUDP arvidn rakshasa erdgeist biglybt Bigly opentracker chihaya ocelot webtorrent rtorrent libtransmission urlencoded HTTPERROR hton evbuffer masroore -->

# External Evidence: the `paused` announce event

## Question

Do real BitTorrent clients send the BEP 21 `paused` announce event (`event=paused` over HTTP,
number 4 over UDP), when exactly, and what do other trackers do with it?

## Method and limits

Gathered on 2026-12-09 with the `research-external-evidence` skill: the BEP pages were fetched
with `curl`, the repositories cloned and read with `git show` and `grep`. A second pass re-read
the BEP 21 sentences, the libtorrent condition, enum and UDP write, the libtorrent 0.15.10 and
0.16.0 tags, and the Transmission HTTP function, UDP file and 1.42 and 1.50 tags.

- **Everything here is read from source or from a document. No client was run and no packet was
  captured.**
- Closed-source clients were not read (they cannot be, and they do not count under rule 3 of the
  [inbound tolerance ADR](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)).
- The line numbers are for the commits named in the tables. Branch heads move.

## Sources

| Source | Reference |
| ------ | --------- |
| BEP 21, Extension for Partial Seeds | <https://www.bittorrent.org/beps/bep_0021.html>, status Draft, created 2008-05-08, version `9c5c1dd1b372016e05af84fb34fccac6752ef54a`, last modified 2016-07-21 |
| BEP 15, UDP Tracker Protocol | <https://www.bittorrent.org/beps/bep_0015.html>, status Accepted, version `023256c7581a4bed356e47caf8632be2834211bd` |
| BEP index | <https://www.bittorrent.org/beps/bep_0000.html>, lists BEP 21 under "Draft BEPs" |
| libtorrent | `arvidn/libtorrent`, branch `RC_2_1` at `f4f2d6395`; also `master` `6b9776240`, `RC_2_0` `1c170a2b3`, `RC_1_2` `c5ff6c318`, `RC_1_1` `760f94862`, tags `libtorrent-0_15_10` and `libtorrent_0_16_0` |
| Transmission | `transmission/transmission`, `main` at `4c99ee734`; tags `4.1.5`, `4.0.6`, `4.0.0`, `3.00`, `1.50`, `1.42` |
| qBittorrent | `qbittorrent/qBittorrent`, `master` at `2a76ea88d` |
| Deluge | `deluge-torrent/deluge`, `develop` at `01e5a7363` |
| rTorrent | `rakshasa/libtorrent`, `master` at `1daf48aa2` |
| aria2 | `aria2/aria2`, `master` at `9e7273583` |
| BiglyBT | `BiglySoftware/BiglyBT`, `master` at `98b0f37d2` |
| opentracker | `git://erdgeist.org/opentracker`, `master` at `952da5949` |
| chihaya | `chihaya/chihaya`, `main` at `878b42edf` |
| aquatic | `greatest-ape/aquatic`, `master` at `a2ddc4b32`, and `34b45e923` (the commit issue #1448 links) |
| XBT | `OlafvdSpek/xbt`, `master` at `c5bcfe6de` |
| bittorrent-tracker | `webtorrent/bittorrent-tracker`, `master` at `bd09d7c0f` |
| Ocelot | `WhatCD/Ocelot`, `master` at `972c8d665` |

## What the documents say

BEP 21:

- Definition: "A partial seed is a peer that is incomplete without downloading anything more.
  This happens for multi file torrents where users only download some of the files."
- Announce: "In order to tell the tracker that a peer is a partial seed, it MUST send an
  `event=paused` parameter in every announce while it is a partial seed."
- Scrape: "If the tracker supports this extension, it MUST add a fourth field, 'downloaders'.
  This field is the number of active downloaders in the swarm, it does not include partial seeds.
  The number of partial seeds can be calculated by: `incomplete - downloaders`."
- Rationale: "The reason why every announce should contain event=paused is to avoid relying on
  the state being stored in the tracker."
- It says nothing about the announce response and nothing about UDP (the word does not appear).

BEP 15 defines four event numbers and no more:

```text
80      32-bit integer  event           0 // 0: none; 1: completed; 2: started; 3: stopped
```

**No document found defines a UDP number for `paused`.** Searched: BEP 3, 15, 41 and 48, the BEP
index, libtorrent's `docs/udp_tracker_protocol.rst` (lists 0 to 3 only) and the XBT repository.
The number 4 exists only in implementations: libtorrent's enum (sender) and the
bittorrent-tracker table (receiver).

## Clients

| Client | HTTP | UDP | When | Since |
| ------ | ---- | --- | ---- | ----- |
| libtorrent (and qBittorrent, Deluge, which use it) | `event=paused` | **4** | The torrent is finished but is not a seed. It replaces `started` and the regular (no event) announce. `completed` is not sent in that state. `stopped` is kept. | 0.16.0 (2012-04-11) |
| Transmission | `event=paused` | never 4; the ordinary 0 to 3 | HTTP only. Partial seed and the event is not `stopped`: it replaces `started`, `completed` and the regular announce. | 1.50 (2009-02-13) |
| rTorrent | never | never | | |
| aria2 | never | never | | |
| BiglyBT | never | never | | |

### libtorrent

- The condition, `src/torrent.cpp` lines 3381-3382 in `torrent::announce_with_tracker`:

  ```cpp
  if (e == event_t::none && is_finished() && !is_seed())
      e = event_t::paused;
  ```

  The same statement is on `master`, `RC_2_0`, `RC_1_2` and `RC_1_1`.

- `announce_with_tracker` is called with `none` or `stopped` only. `started` and `completed` are
  derived later in `send_tracker_request` (lines 3631-3640), and only when the event is still
  `none`. So a partial seed sends `paused` where another torrent sends `started` or nothing, and
  never sends `completed` (which also needs `is_seed()`).
- "Finished but not a seed" means some pieces are deselected: `is_finished()` is "all the pieces
  we want have passed the hash check" (`include/libtorrent/aux_/piece_picker.hpp` lines 473-492),
  and unwanted pieces are the ones with priority 0.
- `left` is above zero in that state: `req.left = bytes_left().value_or(16 * 1024)` (line 3557),
  the total size minus the pieces it has.
- HTTP, `src/http_tracker_connection.cpp` line 116: the strings `"completed", "started",
  "stopped", "paused"`, written as `&event=` at lines 140-141.
- UDP, `src/udp_tracker_connection.cpp` line 727: `aux::write_int32(req.event, out); // event`.
  The enum is `none, completed, started, stopped, paused`
  (`include/libtorrent/tracker_event.hpp` lines 20-27), so the number written is 4. No UDP
  special case was found on any branch.
- History: commit `3fb9fcab9` (2010-09-06, "full support for bep-21 (event=paused)") and commit
  `a1567458c` (2010-09-24, "seeding torrents should not send event=paused"). By file content, the
  tag `libtorrent-0_15_10` has no `paused` string and `libtorrent_0_16_0` has it
  (`src/torrent.cpp` lines 2189-2190).
- qBittorrent and Deluge have no announce code of their own. qBittorrent `master` requires
  libtorrent 1.2.19 or 2.0.10 (`CMakeLists.txt` lines 13-14); Deluge requires 1.2.0 or later
  (`DEPENDS.md` line 45).
- libtorrent also reads the BEP 21 scrape key over HTTP: `resp.downloaders =
  int(scrape_data.dict_find_int_value("downloaders", -1))` (`src/http_tracker_connection.cpp`
  line 597).

### Transmission

- HTTP, `libtransmission/announcer-http.cc` lines 83-86:

  ```cpp
  return req.partial_seed && (req.event != TR_ANNOUNCE_EVENT_STOPPED) ? "paused"sv : tr_announce_event_get_string(req.event);
  ```

- `partial_seed` is `tor->is_partial_seed()` (`announcer.cc` line 933): everything wanted is
  there and the torrent is not complete (`completion.h` lines 98-116). `left` is the total size
  minus what it has (`announcer.cc` line 940), so above zero.
- UDP, `libtransmission/announcer-udp.cc`: no use of `partial_seed`. Line 250 writes
  `get_tau_announce_event(in.event)`, which knows 0 to 3 and falls back to 0 (lines 318-353). A
  partial seed sends its ordinary event over UDP.
- The same logic is at tags `4.1.5`, `4.0.6`, `4.0.0` and `3.00`.
- History: commit `d4ee0d714` (2008-12-02) adds the `"paused"` string to `tracker.c`. The tag
  `1.42` does not have it and `1.50` has it (line 786).
- A third party saw it on the wire: the body of bittorrent-tracker PR 411 says Transmission got
  "invalid event" for its `paused` request.

### Clients that never send it

- rTorrent: HTTP writes only `started`, `stopped`, `completed` (`src/tracker/tracker_http.cc`
  lines 326-333). UDP writes its state enum (`tracker_udp.cc` line 308), whose value 4 is an
  internal `EVENT_SCRAPE` that is stopped before an announce (`tracker_list.cc` line 106).
- aria2: `src/AnnounceList.cc` lines 154-172 (HTTP) and `src/UDPTrackerRequest.h` lines 65-70
  (UDP, 0 to 3).
- BiglyBT: `TRTrackerBTAnnouncerImpl.java` lines 1177-1193 (HTTP) and
  `PRUDPPacketRequestAnnounce.java` lines 63-66 (UDP, 0 to 3).

## Other trackers

Other trackers are not evidence for a tolerance (rule 3 of the ADR). They show what a client
meets elsewhere.

| Tracker | HTTP `paused` | HTTP unknown word | UDP 4 | UDP 5 | A paused peer counts as | Scrape `downloaders` |
| ------- | ------------- | ----------------- | ----- | ----- | ----------------------- | -------------------- |
| opentracker | accepted, as no event | accepted, as no event | accepted, as no event | accepted, as no event | leecher (by `left`) | no |
| XBT | accepted, as no event | accepted, as no event | accepted, as no event | accepted, as no event | leecher (by `left`) | no |
| Ocelot | accepted, as no event | accepted, as no event | no UDP | no UDP | by `left` | no |
| bittorrent-tracker | accepted | refused | accepted as `paused` | refused | leecher (by `left`) | no |
| qBittorrent embedded tracker | accepted | refused | no UDP | no UDP | leecher (by `left`) | no scrape |
| chihaya | refused | refused | refused | refused | | no |
| aquatic at `34b45e923` | refused | refused | refused, "Invalid announce event" | refused | | no |
| aquatic at `master` | refused | refused | refused, the packet fails to parse | refused | | no |

- opentracker: `src/ot_http.c` line 576 knows `completed` and `stopped`; any other word falls to
  `default: break` (lines 650-662). `src/ot_udp.c` lines 91 and 194-208 test only for 1 and 3.
- XBT: `Tracker/tracker_input.cpp` lines 15-25 end with `else event_ = e_none`.
  `Tracker/transaction.cpp` line 81 casts the number with no range check.
- Ocelot: `worker.cpp` lines 320-324 test only `completed` and `stopped`.
- bittorrent-tracker: `lib/common-node.js` lines 15-22 has `paused: 4`. UDP,
  `lib/server/parse-udp.js` lines 28-29: a number not in the table throws "invalid event". HTTP,
  `lib/server/swarm.js` lines 43-57 and 139-146: `paused` is a start for an unknown peer and an
  update for a known one. Added in 9.19.0 (2022-06-01, PR 411).
- qBittorrent embedded tracker: `src/base/bittorrent/tracker.cpp` lines 372-389 register the peer
  for `paused` under the comment "[BEP-21] Extension for partial seeds (partial support ...)";
  another word throws `Invalid "event" parameter`.
- chihaya: `bittorrent/event.go` lines 36-55 and `frontend/http/parser.go` lines 56-58 ("failed
  to provide valid client event"); `frontend/udp/parser.go` lines 37-46 and 100-103 ("malformed
  event ID").
- aquatic: `crates/http_protocol/src/common.rs` lines 44-52. UDP at `34b45e923` is the range
  check this repository inherited. At `master` the event is an enum read with
  `try_read_from_prefix` (`crates/udp_protocol/src/request.rs` lines 57-58 and 194-201), so the
  whole packet is "invalid data".

No tracker read keeps a partial-seed count or returns `downloaders`. All of them decide seeder or
leecher from `left`, so a partial seed is a leecher, which is what BEP 21 expects of
`incomplete`.

## Issue #1448

Opened 2025-04-14 from the demo tracker's logs. It shows one `Invalid announce event` line from a
UDP client (address redacted, source port 6886), says the check is the `0..=3` range of the
aquatic crate, and says of all the parse errors together that "there are many of them". It names
no event number, no client and no count. That these were libtorrent partial seeds fits the facts
above and is **not shown**.

## Conclusion

- libtorrent (since 0.16.0) and Transmission (since 1.50) send `event=paused` over HTTP for a
  torrent that has all the wanted data and is not a seed. High confidence: the code is the same
  on every maintained branch and tag read.
- Over UDP only libtorrent sends something for it, the number 4. High confidence.
- BEP 21 is a Draft, speaks of HTTP only, and no document defines the UDP number. High
  confidence for the documents listed.
- Of the eight tracker versions read, five accept `paused` over HTTP and three refuse it.

## Not verified

- No request was captured from a running client.
- The event numbers, clients and volume behind the errors of issue #1448.
- Which libtorrent version each past qBittorrent and Deluge release shipped with (only today's
  minimum versions were read).
- Closed-source clients.
- Earlier revisions of the BEP 21 page.
- What an aquatic `master` server does after the parse failure (reply or silence).
- Whether an old rTorrent release could put its internal value 4 in a UDP announce.

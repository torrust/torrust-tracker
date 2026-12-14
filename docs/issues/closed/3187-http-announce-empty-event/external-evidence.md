---
doc-type: external-evidence
issue-spec: docs/issues/closed/3187-http-announce-empty-event/ISSUE.md
last-updated-utc: "2026-12-14 09:40"
---

# External Evidence: the HTTP announce `event` parameter with an empty value

Gathered on 2026-12-03 with the `research-external-evidence` skill, for the
[issue specification](ISSUE.md). Every statement below was read in this session from the source
named next to it. Nothing here was run: it is source reading, not a capture from a live client.

## Question

1. What does the specification say an HTTP announce `event` may be?
2. What do other trackers do with `event=` (key present, empty value) and with `event=empty`?
3. What do clients send in a regular (interval) announce: no `event` key, `event=`, or
   `event=empty`?

## Specifications

| Document | Text | Source |
| -------- | ---- | ------ |
| BEP 3 (Final) | "This is an optional key which maps to `started`, `completed`, or `stopped` (or `empty`, which is the same as not being present). If not present, this is one of the announcements done at regular intervals." In the published HTML the four words `started`, `completed`, `stopped` and `empty` carry the same literal markup (`<tt class="docutils literal">`). | <https://www.bittorrent.org/beps/bep_0003.html>, last modified 2017-02-04 |
| BEP 52 (v2) | The same sentence, word for word. | <https://www.bittorrent.org/beps/bep_0052.html> |
| BitTorrent protocol page, 2006 | The same sentence, already with "or empty". The archived copy shows no markup that tells a keyword from a description. | <https://web.archive.org/web/20060101100422/http://www.bittorrent.com/protocol.html> |
| wiki.theory.org | "event: If specified, must be one of started, completed, stopped, (or empty which is the same as not being specified). If not specified, then this request is one performed at regular intervals." | <https://wiki.theory.org/BitTorrentSpecification> |
| BEP 15 (UDP) | `32-bit integer  event  0 // 0: none; 1: completed; 2: started; 3: stopped`. The field is always present, and 0 is the explicit "none". | <https://www.bittorrent.org/beps/bep_0015.html> |
| BEP 21 (Draft) | "In order to tell the tracker that a peer is a partial seed, it MUST send an `event=paused` parameter in every announce while it is a partial seed." | <https://www.bittorrent.org/beps/bep_0021.html> |

No BEP and no page read here says whether "empty" is the word `empty` or the empty string. The
history of `beps/bep_0003.rst` in <https://github.com/bittorrent/bittorrent.org> starts in 2016
and has no commit that changes this sentence.

## Trackers

Verdict for an HTTP announce. "None" means the request is accepted as a regular announce.

| Tracker | `event=` (empty value) | `event=empty` | Other unknown word | Source (commit, file) |
| ------- | ---------------------- | ------------- | ------------------ | --------------------- |
| Torrust Tracker (`develop` at `3ba958773`) | rejected | none | rejected | `packages/http-protocol/src/v1/requests/announce.rs`, `impl FromStr for Event` |
| aquatic | rejected ("invalid event: Unknown value: ") | none | rejected | `a2ddc4b`, `crates/http_protocol/src/common.rs` lines 41-53, `request.rs` lines 125-129 |
| chihaya | none (`stringToEvent[""] = None`) | rejected ("failed to provide valid client event"); it accepts the word `none` | rejected | `878b42e`, `bittorrent/event.go` lines 36-55, `frontend/http/parser.go` lines 52-62 |
| opentracker | none | none | none (only a broken percent encoding is an error) | `952da59` of `git://erdgeist.org/opentracker`, `src/ot_http.c` lines 576 and 650-663, `src/ot_urlencoded.c` lines 71-88 |
| XBT Tracker | none | none | none | `c5bcfe6`, `Tracker/tracker_input.cpp` lines 15-25 |
| Ocelot | none | none | none (the value is only compared with `completed`, `stopped`, `started`) | `972c8d6`, `worker.cpp` lines 320-379 |
| webtorrent `bittorrent-tracker` | none (`!params.event`) | none (`params.event === 'empty'`) | rejected ("invalid event"); it accepts `paused` | `bd09d7c`, `server.js` line 672, `lib/server/swarm.js` lines 43-55 |
| qBittorrent embedded tracker | none (`event.isEmpty()`) | none | rejected; it accepts `paused` | `7502f6c`, `src/base/bittorrent/tracker.cpp` lines 73-77 and 370-389 |
| BitTornado tracker | rejected ("invalid event") | rejected | rejected | `03f64f2` of `effigies/BitTornado`, `BitTornado/Tracker/track.py` lines 689-690, 949-958, 994 |
| BitTorrent "mainline" 5.2.2 tracker | rejected ("invalid event") | rejected | rejected | `bfff959` of the mirror `kenorb-contrib/BitTorrent`, `BitTorrent/track.py` lines 493-494, 679-684, 709 |

Summary: of the nine other trackers, six accept `event=` and six accept `event=empty`
(two different sets of six). Three
accept every value. Two accept exactly the two forms (webtorrent, qBittorrent). One reads the
sentence as the empty string only (chihaya), one as the word only (aquatic, which this tracker
copied in 2025), and two accept neither (mainline and its descendant BitTornado).

Mainline is the implementation of the company that published the specification. The copy read
here is a third-party mirror of version 5.2.2, not an official repository.

## Clients

What each client puts in an HTTP announce that reports no event.

| Client | Regular announce | Source (commit, file) |
| ------ | ---------------- | --------------------- |
| libtorrent (arvidn), branch `RC_2_1` | no `event` key: the `&event=` text is added only when the event is not `none` | `4040511`, `src/http_tracker_connection.cpp` lines 116 and 140-141 |
| Transmission | no `event` key: the key is added only when the event string is not empty | `56db80c`, `libtransmission/announcer-http.cc` lines 83-86 and 227-230, `announcer-common.h` lines 39-55 |
| libtorrent (rakshasa), used by rTorrent | no `event` key | `b744a49`, `src/tracker/tracker_http.cc` lines 325-337 |
| aria2 | no `event` key | `9e72735`, `src/DefaultBtAnnounce.cc` lines 187-191, `src/AnnounceList.cc` lines 154-172 |
| BiglyBT | no `event` key | `24f5d4d`, `core/src/com/biglybt/core/tracker/client/impl/bt/TRTrackerBTAnnouncerImpl.java` lines 2718-2720 |
| anacrolix/torrent | no `event` key | `96621c0`, `tracker/http/http.go` lines 46-48 |
| webtorrent `bittorrent-tracker` client | no `event` key (`update` deletes it) | `bd09d7c`, `client.js` lines 186-189 |
| BitTornado | no `event` key | `03f64f2`, `BitTornado/Client/Announce.py` lines 254 and 381 |
| BitTorrent "mainline" 5.2.2 | no `event` key | `bfff959` of the mirror, `BitTorrent/Rerequester.py` lines 248-265 |

Summary: none of the nine clients read sends `event=` or `event=empty` over HTTP.

One client is known to have sent the word `empty`, on another transport. Until 2020-12-30
anacrolix/torrent sent the string `empty` in WebTorrent (WebSocket) announces; the
OpenWebTorrent tracker accepted only `started`, `stopped`, `completed` and the empty string, and
closed the socket. The reporter wrote that BEP 3 "isn't clear" on whether the value is the word
or the empty string, and settled on the empty string after reading libtorrent
(<https://github.com/anacrolix/torrent/issues/416#issuecomment-751427001>; fix in commit
`29cc20e` of that repository). This shows two independent implementers reading the sentence in
opposite ways. It is not evidence about HTTP announces, and the OpenWebTorrent source was not
read here: its behavior is as that comment reports it.

## Not verified

- No request was captured from a running client. The qBittorrent E2E job of this repository
  passes on `develop`, which agrees with libtorrent sending no `event` key, but its requests
  were not inspected.
- µTorrent and the current BitTorrent client are closed source and were not checked.
- Deluge and qBittorrent are taken to follow libtorrent (arvidn); their own code was not read
  for the client side.
- Which reading the authors of BEP 3 intended. Mainline rejects both forms, which fits a
  third reading: "empty" only describes the key being absent.
- Whether any tracker operator has seen `event=` in production. This tracker has no rejection
  counter yet (the #2842 ADR, rule 5) and logs nothing for a rejected announce at the default
  level.

## Related finding, out of scope: `event=paused`

Found while reading the clients, recorded here so that it is not lost. It belongs to its own
issue.

- libtorrent (arvidn) `4040511`: `src/torrent.cpp` lines 3331-3332 turn a regular announce into
  `event_t::paused` when the torrent is finished but is not a seed (some files deselected).
  Over HTTP it sends `event=paused` (`src/http_tracker_connection.cpp` line 116). Over UDP it
  writes the enum value, which is 4 (`include/libtorrent/tracker_event.hpp` lines 19-26,
  `src/udp_tracker_connection.cpp` line 721).
- Transmission `56db80c`: sends `event=paused` over HTTP for a partial seed
  (`libtransmission/announcer-http.cc` lines 83-86). Over UDP it sends 0
  (`announcer-udp.cc` lines 318-351).
- This tracker rejects `event=paused` over HTTP (reproduced, see
  [manual-verification-evidence.md](manual-verification-evidence.md)) and rejects an event above
  3 over UDP with "Invalid announce event" (`packages/udp-protocol/src/request.rs`, read from the
  code, not run).
- Issue #1448 (2025-04-14) recorded "Invalid announce event" errors from real UDP clients in the
  demo tracker logs. Whether those were libtorrent partial seeds was not established.

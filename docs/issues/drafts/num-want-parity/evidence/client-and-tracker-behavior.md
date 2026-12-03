# Evidence: what clients send and how other trackers treat `num_want` / `numwant`

Gathered on 2026-12-03 by reading the sources of other implementations. Seven were cloned shallow (`git clone --depth 1`);
opentracker, chihaya, aquatic and bittorrent-tracker were already on disk. Commits are in the links. Paths are relative to each repository root; each link is a permalink at that commit. Nothing here was
run: this is a source reading, so behavior that depends on configuration or on code outside the cited lines is marked.

This evidence backs decision D1 (zero means zero peers) and informs D2 and D4 in [`../ISSUE.md`](../ISSUE.md).

## Clients: what they send

| Client | Value sent | Source |
| ------ | ---------- | ------ |
| libtorrent (used by qBittorrent and Deluge) | `0` when the event is `stopped`, else the `num_want` setting (default `200`). One request struct feeds both HTTP and UDP | [`src/torrent.cpp#L3567-L3568`](https://github.com/arvidn/libtorrent/blob/404051193e7dd8504f102e2c0fc1bdd5be2107eb/src/torrent.cpp#L3567-L3568); sent as `&numwant=%d` in [`src/http_tracker_connection.cpp#L128`](https://github.com/arvidn/libtorrent/blob/404051193e7dd8504f102e2c0fc1bdd5be2107eb/src/http_tracker_connection.cpp#L128) and as an `int32` in [`src/udp_tracker_connection.cpp#L734`](https://github.com/arvidn/libtorrent/blob/404051193e7dd8504f102e2c0fc1bdd5be2107eb/src/udp_tracker_connection.cpp#L734); default in [`src/settings_pack.cpp#L251`](https://github.com/arvidn/libtorrent/blob/404051193e7dd8504f102e2c0fc1bdd5be2107eb/src/settings_pack.cpp#L251) |
| Transmission | `0` when the event is `stopped`, else a constant (`Numwant`). HTTP and UDP | [`libtransmission/announcer.cc#L936`](https://github.com/transmission/transmission/blob/56db80c75e6fa7a83c889fb38d3e562848498767/libtransmission/announcer.cc#L936); HTTP [`announcer-http.cc#L202`](https://github.com/transmission/transmission/blob/56db80c75e6fa7a83c889fb38d3e562848498767/libtransmission/announcer-http.cc#L202); UDP [`announcer-udp.cc#L261`](https://github.com/transmission/transmission/blob/56db80c75e6fa7a83c889fb38d3e562848498767/libtransmission/announcer-udp.cc#L261) |
| aria2 | `0` when halting or when it already has enough peers, else `50`. HTTP and UDP | [`src/DefaultBtAnnounce.cc#L153-L156`](https://github.com/aria2/aria2/blob/9e7273583f83e881e3ec067b523ba88724088d2f/src/DefaultBtAnnounce.cc#L153-L156) (HTTP) and [`#L256-L260`](https://github.com/aria2/aria2/blob/9e7273583f83e881e3ec067b523ba88724088d2f/src/DefaultBtAnnounce.cc#L256-L260) (UDP); written to the packet in [`src/UDPTrackerClient.cc#L587`](https://github.com/aria2/aria2/blob/9e7273583f83e881e3ec067b523ba88724088d2f/src/UDPTrackerClient.cc#L587) |
| rtorrent | Its default setting is `-1`. **Not verified** what goes on the wire over HTTP: that code is in the separate `rakshasa/libtorrent` repository, not cloned | [`src/command_tracker.cc#L135`](https://github.com/rakshasa/rtorrent/blob/e33ccc36ad0d0b7969a7d20a4935f091dd8e6d5f/src/command_tracker.cc#L135) |
| anacrolix/torrent (UDP client library) | Its documentation says `-1` means default. This is the library's API comment, not a measured value sent by an application | [`tracker/udp/announce.go#L24`](https://github.com/anacrolix/torrent/blob/96621c09c69b56b86e44014ce4c102faa1712e9f/tracker/udp/announce.go#L24) |

Finding: four widely used clients send `0` on purpose to mean "no peers" (libtorrent, Transmission, aria2, and so every
client built on libtorrent). None of the sources read sends `0` to mean "default". The default is expressed by omitting the
field or, on UDP, by `-1`.

## Trackers: how they treat `0` and negative values

| Tracker | `0` | Negative / non-numeric | Source |
| ------- | --- | ---------------------- | ------ |
| opentracker, UDP | `0` peers | The field is read as `uint32`, so `-1` and every negative become huge and are capped to the maximum | `ot_udp.c` lines 188-191 |
| opentracker, HTTP | `0` peers | `numwant < 0` becomes the default `50`; a non-number is a 400 | `ot_http.c` lines 580-588 |
| chihaya, UDP | `0` peers (read as `uint32`, only capped) | `-1` and negatives become huge and are capped | [`frontend/udp/parser.go#L107`](https://github.com/chihaya/chihaya/blob/e523d25f530580a5b7ab2f21ce153dbc5d1e7d4a/frontend/udp/parser.go#L107), [`bittorrent/sanitize.go#L22-L26`](https://github.com/chihaya/chihaya/blob/e523d25f530580a5b7ab2f21ce153dbc5d1e7d4a/bittorrent/sanitize.go#L22-L26) |
| chihaya, HTTP | `0` peers (the store loops stop at `numWant == 0`) | **Rejected**: an invalid value, `-1` included, is a client error `failed to parse parameter: numwant` | [`frontend/http/parser.go#L95-L101`](https://github.com/chihaya/chihaya/blob/e523d25f530580a5b7ab2f21ce153dbc5d1e7d4a/frontend/http/parser.go#L95-L101), [`storage/memory/peer_store.go#L447`](https://github.com/chihaya/chihaya/blob/e523d25f530580a5b7ab2f21ce153dbc5d1e7d4a/storage/memory/peer_store.go#L447) |
| aquatic, UDP | `<= 0` means the maximum (same as Torrust today) | same | [`crates/udp/src/swarm.rs#L342-L349`](https://github.com/greatest-ape/aquatic/blob/822a801c7694516df542c7e8d8f6f4a7195cbec9/crates/udp/src/swarm.rs#L342-L349) |
| aquatic, HTTP | `Some(0)` means the maximum | Parsed as `usize`; a negative is a parse error (rejected) | [`crates/http/src/workers/swarm/storage.rs#L268-L271`](https://github.com/greatest-ape/aquatic/blob/822a801c7694516df542c7e8d8f6f4a7195cbec9/crates/http/src/workers/swarm/storage.rs#L268-L271), [`crates/http_protocol/src/request.rs#L136`](https://github.com/greatest-ape/aquatic/blob/822a801c7694516df542c7e8d8f6f4a7195cbec9/crates/http_protocol/src/request.rs#L136) |
| bittorrent-tracker (JavaScript) | `0` means the default (`\|\| DEFAULT`) | UDP: read as unsigned, so `-1` is huge and is capped. HTTP: `Number(x) \|\| DEFAULT`, then capped | [`lib/server/parse-udp.js#L40-L43`](https://github.com/webtorrent/bittorrent-tracker/blob/4ad7c6da7de982b6b92261cc92778d12edb078ff/lib/server/parse-udp.js#L40-L43), [`lib/server/parse-http.js#L31-L34`](https://github.com/webtorrent/bittorrent-tracker/blob/4ad7c6da7de982b6b92261cc92778d12edb078ff/lib/server/parse-http.js#L31-L34) |

Findings:

- `0` means zero peers in opentracker and chihaya (both protocols) and in Torrust HTTP. It means "maximum" or "default" in
  aquatic (both protocols) and the JavaScript tracker. The trackers are split; the clients are not (above).
- No tracker gives a meaning to a UDP value below `-1`. The ones that read the field as unsigned cap it to the maximum,
  which turns `-2` into the same answer as `-1` by accident.
- On HTTP, a negative is rejected by chihaya and aquatic, mapped to the default by opentracker (and a non-number is a
  400 there), and read as the default by the JavaScript tracker. This is the data for D4.

## Limits of this evidence

- Source reading only; no packet captures. A client's behavior can depend on its configuration.
- Only the clients and trackers listed were read. qBittorrent and Deluge inherit libtorrent's behavior; this was not read
  in their own repositories (qBittorrent is cloned at `qbittorrent/qBittorrent` for any later check).
- opentracker is cited by file and line at commit `1c7fac4cc23801ac81a2abd7d3110683831c4811` of `git://erdgeist.org/opentracker` (no GitHub permalink exists; the clone is at `erdgeist/opentracker`).
- The clone of `bittorrent-tracker` and `aquatic` was already on disk; their `HEAD` commits are the ones cited, and no
  `git pull` was run.

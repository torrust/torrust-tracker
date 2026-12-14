---
doc-type: external-evidence
issue-spec: docs/issues/drafts/bep-21-partial-seeds/ISSUE.md
last-updated-utc: "2026-12-14 14:03"
---

<!-- cspell:ignore downloaders arvidn libtransmission rpcimpl macosx -->

# External Evidence: what clients do with the scrape `downloaders` field

## Question

When a tracker returns the BEP 21 `downloaders` field in a scrape reply, what does a real client do
with it? This decides how much of the benefit of the feature is real.

What clients **send** (`event=paused`, UDP event 4) and what other trackers do is not repeated
here. It is in the evidence of issue #3205:
[external-evidence.md](../../open/3205-announce-event-paused-bep-21/external-evidence.md).

## Method and limits

Gathered on 2026-12-14 with the `research-external-evidence` skill. The BEP 21 page was fetched
with `curl`. The repositories were cloned shallow and read with `grep` and `sed`; the clones were
not kept.

- **Everything here is read from source or from a document. No client was run.**
- Closed-source clients were not read.
- The line numbers are for the commits named in the table. Branch heads move.
- rTorrent, aria2 and BiglyBT were **not** read for this question. They do not send `paused`
  (issue #3205 evidence); whether their scrape parsers accept a reply with a fourth key is not
  verified.

## Sources

| Source | Reference |
| ------ | --------- |
| BEP 21, Extension for Partial Seeds | <https://www.bittorrent.org/beps/bep_0021.html>, status Draft, version `9c5c1dd1b372016e05af84fb34fccac6752ef54a`, last modified 2016-07-21 (the same version issue #3205 read) |
| libtorrent | `arvidn/libtorrent`, branch `RC_2_0` at `fb2ea1c12` (2026-12-14) |
| Transmission | `transmission/transmission`, `main` at `4c99ee734` (2026-12-03) |
| qBittorrent | `qbittorrent/qBittorrent`, `master` at `43e6f7180` (2026-12-14) |
| Deluge | `deluge-torrent/deluge`, `develop` at `42c972c35` (2026-12-13) |

## What BEP 21 says the field is for

- Purpose of the scrape field: "The purpose of this extensions is to let clients distinguish
  between partial seeds and downloaders, both of which currently would be classified as
  incomplete."
- Rationale: "Allowing peers to scrape a tracker and distinguish between active downloaders and
  partial seeds makes it more efficient to determine what to seed based on the downloader/seed
  ratio."
- The BEP has a third part that does not involve the tracker: a partial seed SHOULD put
  `upload_only: 1` in the extension handshake (BEP 10) it sends to other peers. Peers learn the
  state from each other this way, with no tracker.

So the stated use is a client deciding **which of its torrents to seed**, from the ratio of
downloaders to seeds.

## libtorrent (qBittorrent, Deluge)

- It reads the field from an HTTP scrape reply: `resp.downloaders =
  int(scrape_data.dict_find_int_value("downloaders", -1))` (`src/http_tracker_connection.cpp`
  line 586), and passes it on (line 468).
- The receiver does not use it. The parameter has no name:
  `void torrent::tracker_scrape_response(tracker_request const& req, int const complete, int const
  incomplete, int const downloaded, int /* downloaders */)` (`src/torrent.cpp` lines 3510-3511).
- It is not stored. Apart from the declaration of that callback, the only declaration is the field of the response struct
  (`include/libtorrent/tracker_manager.hpp` lines 209-211). No `downloaders` field was found in
  the public headers that describe a torrent or a tracker to the application.
- Over UDP it passes `-1`: `cb->tracker_scrape_response(tracker_req(), complete, incomplete,
  downloaded, -1)` (`src/udp_tracker_connection.cpp` lines 717-718).
- The calculation BEP 21 has in mind, which torrent to seed first, is `torrent::seed_rank`
  (`src/torrent.cpp` line 9645). It takes its number of downloaders from `m_incomplete`, the
  scrape `incomplete` value (line 9696), not from `downloaders`.
- qBittorrent: no match for `downloaders` in `src/`. Deluge: no match in the tracker code (one
  unrelated test value, `num_downloaders`).

**Conclusion: libtorrent parses `downloaders` and throws it away. qBittorrent and Deluge cannot
show it or act on it.** High confidence for the branch read.

## Transmission

- It reads the field from an HTTP scrape reply (`libtransmission/announcer-http.cc` lines
  634-636) into an optional value documented as "the number of active downloaders in the swarm.
  this is a BEP 21 extension that some trackers won't support"
  (`libtransmission/announcer-common.h` lines 211-214).
- No use of `downloaders` in the UDP scrape code (`libtransmission/announcer-udp.cc`).
- It stores it per tracker (`announcer.cc` line 1389) and uses it in three places:
  1. **Private torrents: stop connecting out.** After a scrape, `tr_torrent::on_tracker_response`
     does `if (is_private() && (event->leechers == 0 || event->downloaders == 0))
     swarm_is_all_upload_only_(this);` (`torrent.cc` lines 2114-2117). That marks every known
     connectable peer as upload-only (`peer-mgr.cc` lines 843-853). A torrent that is done, whose
     peers are all upload-only and that has no peer exchange, does not start connections
     (`peer-mgr.cc` lines 2865-2871: "if everyone in the swarm is upload only and pex is
     disabled, then don't initiate connections").
  2. **Announce order.** When several announces wait, tiers are compared by
     `countDownloaders()`, the stored downloader count plus the leecher count (`announcer.cc`
     lines 412-417 and 1492, under the comment "prefer swarms where we might upload").
  3. **RPC.** `tracker_stats.downloader_count`, `-1` when unknown (`rpcimpl.cc` line 607,
     `docs/rpc-spec.md` line 417). No match for the field in the Qt, GTK, web and macOS clients
     of the same repository, so those interfaces do not show it.
- The announce reply carries no downloader count: the announce path publishes the counts with an
  empty value for it (`announcer.cc` line 1125).

**Conclusion: Transmission uses `downloaders`, for HTTP trackers only. The use that saves
traffic applies to private torrents only.** High confidence for the commit read.

## What this means for the benefit

- On a tracker without `downloaders`, a swarm that holds only seeds and partial seeds reports
  `incomplete > 0`. A finished Transmission peer on a private torrent keeps trying to connect to
  peers that will not download. With `downloaders = 0` it stops. This is the one mechanical
  saving found. Its size is **not measured**.
- For libtorrent-based clients, which are the larger family, returning `downloaders` changes
  nothing today.
- Peers already tell each other they are upload-only (the `upload_only` extension header), so a
  client connected to a partial seed does not depend on the tracker to know it.
- The remaining benefit is information: an operator, an index site or a monitoring tool that
  scrapes can tell demand (`downloaders`) from peers that only count as incomplete.

## Not verified

- No client was run; no scrape reply with `downloaders` was shown to a client.
- Whether rTorrent, aria2 and BiglyBT accept a scrape reply with a fourth key. Bencoded
  dictionaries are normally read by key, but their scrape parsers were not read.
- Older libtorrent branches and Transmission release tags, for this question.
- Whether any index site, statistics site or tool reads `downloaders`.
- Closed-source clients.

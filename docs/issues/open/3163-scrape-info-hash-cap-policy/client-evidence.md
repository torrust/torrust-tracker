# Issue #3163 - T1 evidence: the BEP texts and what real clients send in one scrape

Gathered on 2026-12-09 with the `research-external-evidence` skill, by two research subagents of
the implementing session (Claude Code, Claude Fable 5.2). The session re-read four of the quotes
itself from the sources (marked "re-checked"); the other findings are as the subagents reported
them, with the file, line and commit they gave. Clones were shallow and were deleted afterwards.

## Question

Do the BEP texts and the behavior of real clients support the decision recorded in the spec
(serve the first hashes up to the cap; HTTP 100 is a policy limit with a counter; UDP 74 is a
transport limit with no counter)? The premises to confirm or contradict:

- P1: BEP 15 states a limit of about 74 torrents per scrape.
- P2: BEP 48 states no maximum number of `info_hash` parameters.
- P3: libtorrent (used by qBittorrent and Deluge) sends one info hash per scrape.
- P4: Transmission batches scrapes below the caps and shrinks its batch when a tracker complains.
- P5: no real client sends more than 100 hashes over HTTP or more than 74 over UDP.

## Sources

| Source | Version read |
| ------ | ------------ |
| [BEP 15](https://www.bittorrent.org/beps/bep_0015.html) | Page of 2017-01-12 |
| [BEP 48](https://www.bittorrent.org/beps/bep_0048.html) | Page of 2016-09-19 |
| [BEP 3](https://www.bittorrent.org/beps/bep_0003.html) | Fetched 2026-12-09 |
| [wiki.theory.org BitTorrent specification](https://wiki.theory.org/BitTorrentSpecification), "Tracker 'scrape' Convention" | Fetched 2026-12-09 |
| `arvidn/libtorrent`, branch `RC_2_1` | `f4f2d639580258fb02f23c3d944b5cdc95db7ba9` |
| `qbittorrent/qBittorrent`, branch `master` | `2a76ea88dae5d3a47ce62ce9ff9c554ae2c43ec4` |
| `deluge-torrent/deluge`, branch `develop` | `01e5a736377a5104f627ae63bb7739d3365e0e7e` |
| `transmission/transmission`, default branch | `4c99ee734cd91797f003b66efc371c7e5915ece2` |
| `rakshasa/libtorrent` (rTorrent), default branch | `1daf48aa2c02d8760a62044af8f6739c3c650305` |
| `aria2/aria2`, default branch | `9e7273583f83e881e3ec067b523ba88724088d2f` |
| This repository, `packages/tracker-client/` and `console/tracker-client/` | `develop` at the merge of PR #3191 |

## Findings

### The specifications

- **BEP 15** (re-checked). The only sentence on the count: "Up to about 74 torrents can be scraped
  at once. A full scrape can't be done with this protocol." The wording is descriptive. There is
  no "must", no packet-size figure and no derivation of 74, and nothing says what a tracker does
  with more. The request layout is `16 + 20 * n` bytes. The BEP also says that clients and
  trackers should not assume packets to be of a certain size.
- **BEP 48** (re-checked). The `info_hash` key "can be appended multiple times with different
  values". No maximum is stated. The only refusal it defines is a failure response for the whole
  request. It does not say whether a tracker may return fewer `files` entries than hashes asked.
- **BEP 3** does not mention scrape.
- **wiki.theory.org** calls the multi-hash scrape a de-facto standard outside the official
  specification, states no limit, and describes `files` as holding one entry for each torrent
  "for which there are stats", so entries may be absent.

### Clients

| Client | Hashes per HTTP scrape | Hashes per UDP scrape | Short or failed response |
| ------ | ---------------------- | --------------------- | ------------------------ |
| libtorrent (qBittorrent, Deluge) | 1 | 1 | A response without the requested hash is an error (`invalid_hash_entry`); a failure is `tracker_failure`; both post a `scrape_failed_alert` |
| Transmission | At most 60, per scrape URL | At most 60, same constant | Short: success with unknown counts, scraped again at the normal interval, no shrink. Failed: next tracker in the tier and a retry; the batch shrinks by 5 only for three error texts |
| rTorrent (`rakshasa/libtorrent`) | 1 | None: scrape over UDP is not supported | A failure is reported; there is no batch to adjust |
| aria2 | None | None | Not applicable |
| Torrust `tracker_client` (manual CLI) | Unbounded, user-supplied | Unbounded, user-supplied | Short: a `scrape_response_truncated` warning on stderr, exit 0 |
| BiglyBT, scraper libraries | Not checked | Not checked | Not checked |

Details:

- **libtorrent.** HTTP appends exactly one `info_hash` to the scrape URL, with no loop
  (`src/http_tracker_connection.cpp:68-79`, `:111-112`). UDP uses a buffer for one hash,
  `char buf[8 + 4 + 4 + 20];` (`src/udp_tracker_connection.cpp:535`, re-checked). A hybrid v1/v2
  torrent produces two separate single-hash requests, not one request with two hashes
  (`src/torrent.cpp:3817-3821`). qBittorrent and Deluge build no scrape request of their own; they
  call libtorrent.
- **Transmission** (re-checked for the constant). `libtransmission/announcer-common.h:168-177`
  sets `TrMultiscrapeMax = 60U` for both protocols, with a comment that lists the bounds it knows:
  opentracker 64, the UDP protocol 74. The request and response hold fixed arrays of that size,
  so 60 is a structural maximum. The batch size is kept per scrape URL and shrinks by 5, down to
  1, only when the error text contains "Bad Request", "GET string too long" or "Request-URI Too
  Long" (`libtransmission/announcer.cc:1239-1310`). A hash missing from a successful response is
  treated as a success with unknown counts (`announcer.cc:1372-1387`); nothing shrinks and nothing
  is retried early.
- **rTorrent.** One `info_hash` per HTTP scrape (`src/tracker/tracker_http.cc:190-191`,
  `:271-277`). `src/tracker/tracker_udp.cc:72-73` throws "Tracker type UDP does not support
  scrape."
- **This repository's client.** The `scrape` commands of `tracker_client` take a list with no
  count check and send all of it; a test scrapes 125 hashes over UDP
  (`console/tracker-client/tests/tracker_client/scrape.rs`). Both commands warn when fewer entries
  come back than were sent (`console/tracker-client/src/console/clients/unified/scrape.rs`).

## Conclusion against the premises

| Premise | Verdict | Note |
| ------- | ------- | ---- |
| P1: BEP 15 states a limit of about 74 | Confirmed, with a caveat | The sentence describes a capacity ("up to about 74"); it is not a "must", and the BEP does not derive the number. The 1496-byte arithmetic is the tracker's own (`MAX_PACKET_SIZE`), not the BEP's. |
| P2: BEP 48 states no maximum | Confirmed | It is also silent on serving a subset; the only refusal it defines is a failure for the whole request. |
| P3: libtorrent sends one hash per scrape | Confirmed | Also for hybrid torrents: two requests of one hash each. |
| P4: Transmission batches below the caps and adapts | Confirmed, with a correction | The maximum is 60 on both protocols. It shrinks only on three failure texts; a truncated success never makes it shrink. |
| P5: no real client exceeds the caps | Supported for the clients checked | libtorrent (and so qBittorrent and Deluge), Transmission, rTorrent and aria2 stay at or below 60. Only this repository's manual CLI can exceed the caps, by design, and it warns. BiglyBT and scraper libraries were not checked. |

Nothing found contradicts the decision. Two points bear on it:

1. **The BEP 15 wording is softer than "a stated limit".** Decision 4 says clients are expected to
   follow the BEP's limit. The BEP gives a capacity, not a rule, so a client that sends more than
   74 hashes is not clearly breaking it. No checked client does.
2. **Truncation is invisible to the one client that batches.** Transmission treats a short
   successful response as a success with unknown counts. At a batch of 60 it never meets the
   caps, so the case does not arise today; it would if a cap were ever lowered below 60.

## Open points

- BiglyBT, older libtorrent branches, and scraper libraries or scripts were not checked.
- What other trackers do above their own caps was outside this task. Transmission's comment says
  opentracker has an upper bound of 64; that was not verified in opentracker's source.
- How Transmission's interface shows a torrent with unknown counts was not checked.

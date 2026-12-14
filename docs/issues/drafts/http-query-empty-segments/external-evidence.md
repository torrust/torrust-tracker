---
doc-type: external-evidence
issue-spec: docs/issues/drafts/http-query-empty-segments/ISSUE.md
last-updated-utc: "2026-12-14 20:11"
---

<!-- cspell:ignore bytearray pchar Tixati -->

# External Evidence: empty segments in an HTTP tracker query

Gathered on 2026-12-14 with the `research-external-evidence` skill (a read-only research subagent
of this session), for the [issue specification](ISSUE.md). Every tracker and client statement is
source reading at the commit named; nothing was captured from a live client and no other tracker
was run. The URL libraries were probed locally (Node 24.18, Python 3.14.4, Go 1.26.8), and aria2's
own `src/uri_split.c` was compiled with a small driver to check one case.

## Question

An HTTP announce or scrape query can hold an empty segment between `&` separators: a trailing `&`
(`info_hash=X&port=1&`), a leading `&` (`?&info_hash=X`), a doubled `&&`, or an empty query
(`/announce?`). What does each tracker's parser do with one, and with a segment that has no `=`
(`foo`)? Do real clients send empty segments? What do the standards and the common URL libraries
say? Facts only, no recommendation.

## Sources

Shallow clones (depth 1) at these commits:

| Project | Repository | Commit |
| ------- | ---------- | ------ |
| opentracker | `git://erdgeist.org/opentracker` | `952da594` |
| chihaya | `github.com/chihaya/chihaya` | `878b42ed` |
| aquatic | `github.com/greatest-ape/aquatic` | `a2ddc4b3` |
| XBT | `github.com/OlafvdSpek/xbt` | `c5bcfe6d` |
| Ocelot | `github.com/WhatCD/Ocelot` | `972c8d66` |
| bittorrent-tracker (webtorrent) | `github.com/webtorrent/bittorrent-tracker` | `bd09d7c0` |
| qBittorrent | `github.com/qbittorrent/qBittorrent` | `0d3d2406` |
| libtorrent (arvidn) | `github.com/arvidn/libtorrent` | `9803b725` |
| Transmission | `github.com/transmission/transmission` | `4c99ee73` |
| libtorrent (rakshasa, rTorrent) | `github.com/rakshasa/libtorrent` | `4f7981ad` |
| aria2 | `github.com/aria2/aria2` | `9e727358` |
| anacrolix/torrent | `github.com/anacrolix/torrent` | `54324388` |
| rust-url (`form_urlencoded`) | `github.com/servo/rust-url` | `270d956f` |

Documents: [WHATWG URL Standard, application/x-www-form-urlencoded parsing](https://url.spec.whatwg.org/#urlencoded-parsing),
[RFC 3986 section 3.4](https://www.rfc-editor.org/rfc/rfc3986#section-3.4),
[BEP 3](https://www.bittorrent.org/beps/bep_0003.html).

Issue search: three web searches for reports of a trailing `&`, a `&&`, or a passkey announce URL
ending with `?` (in libtorrent, Transmission and qBittorrent, and in general). None found a
relevant report.

## Clients: how the parameters are joined to the announce URL

Every client below appends its own parameters to the announce URL taken from the torrent. None
looks at the last character of that URL, and none ends its own query with `&`.

| Client | Join rule (file:line) | URL ends with `?` | URL ends with `&` (`?passkey=abc&`) |
| ------ | --------------------- | ----------------- | ----------------------------------- |
| libtorrent (arvidn), also in qBittorrent and Deluge | `&` if the URL contains a `?` anywhere, else `?` (`src/http_tracker_connection.cpp:90-111`) | `announce?&info_hash=...` (leading empty segment) | `passkey=abc&&info_hash=...` |
| Transmission | the same rule, announce and scrape (`libtransmission/announcer-http.cc:193-207`, `:526-536`) | `?&info_hash=...` | `&&` |
| rakshasa libtorrent | `&` if the last `?` has no `/` after it (`src/tracker/tracker_http.cc:271-279`, `src/torrent/utils/uri_parser.cc:194-204`) | `?&info_hash=...` | `&&` |
| webtorrent client | `&` if the URL contains a `?` (`lib/client/http-tracker.js:124`) | `?&...` | `&&` |
| aria2 | `&` only if the query is non-empty (`src/DefaultBtAnnounce.cc:107-116`, `:162-205`) | `announce??info_hash=...` (probe): the first key becomes `?info_hash` | `&&` |
| anacrolix/torrent | `&` if Go's `RawQuery` is non-empty (`tracker/http/http.go:69-75`) | `?info_hash=...` (clean; Go probe) | `&&` on announce; scrape is re-encoded with `url.Values.Encode` and is clean (`tracker/http/scrape.go:20-29`) |

The libtorrent snippet, for the record:

```cpp
// if request-string already contains
// some parameters, append an ampersand instead
// of a question mark
auto const arguments_start = url.find('?');
```

libtorrent's opt-in `ssrf_mitigation` refuses an announce URL whose own query holds a tracker
argument name (`src/parse_url.cpp:199-218`); a passkey-only query, or a bare trailing `?`, passes.

So a client sends an empty segment exactly when the announce URL in the torrent (or the one the
user typed) ends with `?` or `&`. Five of the six produce a leading empty segment for a trailing
`?`, all six produce `&&` for a trailing `&`. How often such URLs occur is not known: no report was
found either way.

## Trackers: what the parser does

| Tracker | Empty segment | Segment without `=` (`foo`) |
| ------- | ------------- | --------------------------- |
| opentracker | Skipped silently, all four forms: an empty key is "no keyword matched" (`src/ot_urlencoded.c:77-78`) and the value is skipped to the next `&` (`src/ot_http.c:632-634` announce, `:513-515` scrape) | Unknown key: skipped. Known key (`port&`): `400 Invalid Request` (`src/ot_http.c:636-638`, `:175`) |
| chihaya | Skipped: `if key == "" { continue }` (`bittorrent/params.go:137-146`, a copy of Go's `parseQuery`; it also splits on `;`) | Accepted, empty value (`:147-150`) |
| aquatic | Trailing `&`: accepted. Leading `&` and `&&`: refused with the internal error `no value at a..b` (`crates/http_protocol/src/request.rs:85-153`, `:206-232`); on that path the connection logs at debug level and writes no failure response (`crates/http/src/workers/socket/connection.rs:226-228`). Empty query: `no info_hash` | Refused when another param follows (same error); ignored when last |
| XBT | Trailing `&`: harmless. Leading `&` or `&&`: not refused, but the `&` is glued to the next key (`&info_hash`), which is then unknown and silently dropped; a missing required param gives `404` (`Tracker/connection.cpp:129-147`, `:201-204`; `Tracker/tracker_input.cpp:4-7`, `:71-80`) | Glued to the next key, which is lost |
| Ocelot | Accepted: stores `params[""] = ""` (`worker.cpp:128-150`) | Accepted, empty value |
| bittorrent-tracker (webtorrent) | Skipped by Node's `querystring.parse` (`lib/server/parse-http.js:7-8`, `lib/common-node.js:56`; probed) | Accepted, empty value |
| qBittorrent embedded tracker | Skipped: `splitToViews` defaults to `Qt::SkipEmptyParts` (`src/base/utils/bytearray.h:41`, `src/base/http/requestparser.cpp:226-250`) | Skipped (`:239-241`, "ignores params without name") |

Five of seven skip or accept empty segments. aquatic refuses a leading `&` and `&&` without sending
a failure reason; XBT does not refuse but loses the next parameter. None refuses with a message
that names the problem. These outcomes are traced from the source, not run.

## Standards and libraries

- **WHATWG URL Standard, application/x-www-form-urlencoded parser**: split on `&`; step 3.1 "If
  bytes is the empty byte sequence, then continue." An empty sequence is skipped. A sequence with
  no `=` is a name with an empty value.
- **RFC 3986, section 3.4**: `query = *( pchar / "/" / "?" )`. It defines no parameter separator
  and says nothing about empty segments; an empty query is valid.
- **BEP 3**: lists the keys of the GET request but not how they are joined to the announce URL;
  nothing about empty segments.
- **Rust `form_urlencoded::parse`** (`form_urlencoded/src/lib.rs:51-66`):
  `if sequence.is_empty() { continue; }`; `foo` gives `("foo", "")`. It follows WHATWG.
- **Go `net/url.ParseQuery`**: `if key == "" { continue }`; `foo` gives `foo: [""]`; a `;` is an
  error ("invalid semicolon separator in query").
- **Node** `querystring.parse` and `URLSearchParams`: skip empty segments; `foo` gives `""`.
- **Python `urllib.parse.parse_qsl`**: skips empty segments by default and with
  `keep_blank_values=True`; with `strict_parsing=True` it raises `ValueError: bad query field: ''`
  (an empty query string returns `[]` without error). `foo` is dropped by default, kept with
  `keep_blank_values=True`, and an error with `strict_parsing=True`.

Every general-purpose parser checked skips an empty segment. The only one that refuses it is
Python's opt-in strict mode.

## Not verified

- No request was captured from a running client; how often a torrent's announce URL ends with `?`
  or `&` is unknown.
- Whether clients trim a trailing `?` or `&` when they load a torrent, before the join code: only
  Transmission's URL parser was glanced at (`libtransmission/web-utils.cc:400-415`, no trimming
  seen).
- Closed-source clients (uTorrent, BitComet) and BiglyBT and Tixati were not read.
- The other trackers were read, not run; aquatic's client-visible outcome (timeout or close) is
  not tested. opentracker was read after its 2026 refactor; older releases were not compared.

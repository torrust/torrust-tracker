---
doc-type: external-evidence
issue-spec: docs/issues/closed/3234-http-announce-duplicate-params/ISSUE.md
last-updated-utc: "2026-12-14 13:55"
---

# External Evidence: a scalar HTTP announce parameter repeated in the query

Gathered on 2026-12-08 with the `research-external-evidence` skill (a read-only research subagent
of this session), for the [issue specification](ISSUE.md).
Every statement is source reading at the commit named; nothing was captured from a live client.
Only the Node `querystring` behavior was run (Node 24).

## Question

What does an HTTP BitTorrent tracker do when a scalar ANNOUNCE query parameter appears twice (`port=1&port=2`, `event=started&event=stopped`, `info_hash=A&info_hash=B`)? Second question: do real clients ever send one twice, and does any spec define the meaning of a repeated key? Facts only, no recommendation.

## Sources

Shallow clones (depth 1) in /tmp/dup-param-research/, read with grep/sed:
opentracker 952da59 (git://erdgeist.org/opentracker worked), chihaya 878b42e, aquatic a2ddc4b, xbt c5bcfe6, Ocelot d254fca, bittorrent-tracker bd09d7c (webtorrent), qBittorrent 2a76ea8, BitTornado 03f64f2 (github.com/effigies/BitTornado, a Python 3 port, NOT the original or mainline 5.2.2), libtorrent (arvidn) 9330905, transmission 4c99ee7, rakshasa libtorrent 9dec366, aria2 9e72735, anacrolix/torrent ec7648e, webtorrent (client) dd9f8ae, bittorrent.org BEPs 7b7b41f.
Also ran `node` v24.18 to confirm querystring behaviour. Web queries are listed under "Issue search". Plain `gh` was not used.

## Trackers: announce, scalar key repeated

| Tracker | Verdict (scalar keys, e.g. port/event) | info_hash repeated on announce |
|---|---|---|
| opentracker | Mixture per key: port, numwant, peer_id, ip: last wins. left and event: flags accumulate (OR), see below. Never an array. | Rejected (400) on the second info_hash |
| chihaya | Last wins (documented in comment). Keys lowercased. | Rejected: "multiple info_hash parameters supplied" |
| aquatic | Last wins (each match arm overwrites) | Last wins (silent) |
| XBT | Last wins | Last valid (len 20) wins for announce; all collected in a list used only by scrape |
| Ocelot | Last wins (map assign) | Last wins on announce; list only for scrape |
| bittorrent-tracker (webtorrent) | Duplicate becomes an array via node `querystring.parse`; then rejected or mis-handled per key (below) | Rejected: "invalid info_hash" |
| qBittorrent | Last wins (QHash overwrite) | Last wins |
| BitTornado (python3 port) | First wins | First wins on announce (`params('info_hash')`); list used for scrape |

### opentracker (952da59), src/ot_http.c

- Announce loop `http_handle_announce`, keyword scan at line 626; each case is processed per occurrence, no "seen" flags.
- port, line 635-639: `port = htons((uint16_t)tmp); OT_SETPORT(&ws->peer, &port);` overwritten each time, last wins. Same pattern for numwant (672 `numwant = (size_t)tmp;`) and peer_id (707 `ws->peer_id = write_ptr;`).
- left, lines 642-648: `if (!tmp) OT_PEERFLAG(&ws->peer) |= PEER_FLAG_SEEDING;` The flag is only ever set, never cleared: `left=0&left=5` is seeding, `left=5&left=0` is also seeding (sticky "any left=0 wins").
- event, lines 650-658: `OT_PEERFLAG(&ws->peer) |= PEER_FLAG_COMPLETED / PEER_FLAG_STOPPED`; flags OR-ed, never cleared, so `event=stopped&event=started` leaves STOPPED set. Unknown event values hit `default: break;`. Line 721-: `if (OT_PEERFLAG & PEER_FLAG_STOPPED) remove_peer...`.
- info_hash, lines 681-683: `if (ws->hash) HTTPERROR_400_DOUBLEHASH;` (macro at line 155 maps to CODE_HTTPERROR_400_PARAM, i.e. 400 error).
- Scrape (line 507-): each info_hash appended (`multiscrape_buf + numwant++`), then deduplicated. Multi-value is scrape-only.
- ot_urlencoded.c: keyword matching only; no map.

### chihaya (878b42e)

- bittorrent/params.go:180-186: `if key == "info_hash" { ... q.infoHashes = append(...) } else { q.params[strings.ToLower(key)] = value }` with `params map[string]string`.
- Doc comment above ParseURLData: "in the case of a key occurring multiple times in the query, only the last value for that key is kept. The only exception ... info_hash".
- frontend/http/parser.go:73-75: `if len(infoHashes) > 1 { return nil, bittorrent.ClientError("multiple info_hash parameters supplied") }` (announce). Scrape (line 136-) accepts a list.
- Also: a bad length info_hash fails during parsing (ErrInvalidInfohash) before the count check.

### aquatic (a2ddc4b), crates/http_protocol/src/request.rs

- `parse_query_string` line 70-; `match key {` around 100-145 assigns `opt_info_hash = Some(...)` (101-104), `opt_port = Some(...)` (111-113), `event = value.parse()` (125-129): last wins; no duplicate check.
- Scrape (line 199-243): `info_hashes.push(...)`.
- Note: a duplicate key whose later value is invalid errors (`?` on parse), since each occurrence is parsed.

### XBT (c5bcfe6), Tracker/tracker_input.cpp and connection.cpp

- tracker_input.cpp:4-69 `set(name,value)` is called once per pair (connection.cpp:~125-140); `port_ = htons(to_int(value));` (61-62), `event_ = e_started/...` (14-25), unknown value sets `e_none`: last wins.
- 28-32: `if (name == "info_hash" && value.size() == 20) { info_hash_ = value; info_hashes_.emplace_back(value); }`. Announce validity uses `info_hash_` (last valid one, tracker_input.cpp:75); `info_hashes_` used by scrape (tracker.cpp:884-899).

### Ocelot (d254fca), src/worker.cpp

- lines 156-176: `params_type params` = `std::unordered_map<std::string,std::string>` (ocelot.h:81); `if (action == SCRAPE && key == "info_hash") infohashes.push_back(value); else params[key] = value;` last wins for announce, including info_hash (line 412 `params["info_hash"]`).

### bittorrent-tracker (bd09d7c)

- lib/common-node.js:56: `querystring.parse(q, null, null, { decodeURIComponent: unescape })`. Node's querystring returns an ARRAY for repeated keys. Verified: `port=1&port=2&event=started&event=stopped&info_hash=A&info_hash=B&left=1&left=2` parses to arrays for all four keys.
- lib/server/parse-http.js (announce branch, lines 11-47):
  - info_hash line 14: `typeof params.info_hash !== 'string' ...` throws 'invalid info_hash' (returned as bencoded `failure reason`, server.js:378).
  - peer_id (19) likewise 'invalid peer_id'.
  - port line 24-25: `params.port = Number(params.port); if (!params.port ...) throw new Error('invalid port')`; `Number(['1','2'])` is NaN, so error.
  - left line 27-28: `Number(array)` is NaN, so `left = Infinity` (leecher, silent).
  - numwant 31-34: NaN falls back to default (silent).
  - event is not validated in parse-http. server.js:672 `if (!params.event || params.event === 'empty') params.event = 'update'`; swarm.js:43-60 compares with `===` against strings, array matches none, so `cb(new Error('invalid event'))` -> failure reason.
- Scrape branch (50-61) intentionally accepts a string or an array of info_hash.

### qBittorrent (2a76ea8)

- src/base/http/requestparser.cpp:249: `m_request.query[paramName] = paramValue;` (`QHash<QString,QByteArray>`, request.h:54): last wins. tracker.cpp:306 `queryParams.find(info_hash)`, 327 port, 370 event all read the single value.

### BitTornado (python3 port, 03f64f2), BitTornado/Tracker/track.py

- Lines 953-958: `paramslist.setdefault(key, []).append(val)`; accessor lines 939-942 `return l[key][0]` (and add_data 681-684 the same): FIRST wins. info_hash 986, event 994. Scrape uses `paramslist['info_hash']` (line 597).
- This is a port, not the original BitTornado or mainline 5.2.2; the same code shape ("`params.get(...)[0]`") was NOT verified in those.

## Clients: do they send a scalar key twice?

| Client | Query building | Duplicates? |
|---|---|---|
| libtorrent (arvidn) 9330905 | src/http_tracker_connection.cpp:90-112: if announce URL has `?`, appends `&` else `?`, then `info_hash=`, `&peer_id=&port=&uploaded=&downloaded=&left=&corrupt=&key=&numwant=&compact=1&no_peer_id=1`, `&event=`, `&supportcrypto`, `&trackerid`, `&ip`/`&ipv4`/`&ipv6` (111-201). No dedupe. | A user/torrent-supplied tracker URL query containing any of those keys is simply concatenated, so duplicates would occur. Mitigation exists only when `ssrf_mitigation` is on: src/parse_url.cpp:199-218 `has_tracker_query_string` checks names info_hash, event, port, left, key, uploaded, downloaded, corrupt, peer_id (case-insens.); http_tracker_connection.cpp:99-103 then fails the announce with errors::ssrf_mitigation. Test: test/test_http_parser.cpp:1036. Note: `ip`, `numwant`, `compact` etc. are not on that list. |
| Transmission 4c99ee7 | libtransmission/announcer-http.cc:185-250: `{url}{sep}info_hash=...&peer_id&port&uploaded&downloaded&left&numwant&key&compact=1&supportcrypto=1` plus optional requirecrypto, corrupt, event, trackerid, ipv4, ipv6; sep is `&` if URL contains `?` (207). | No dedupe; same concatenation. |
| rakshasa libtorrent 9dec366 | src/tracker/tracker_http.cc:276-333: `uri_has_query(url) ? '&' : '?'`, then info_hash, peer_id, compact, key, trackerid, ip/ipv4/ipv6, numwant, port, uploaded, downloaded, left, event. | No dedupe. |
| aria2 9e72735 | src/DefaultBtAnnounce.cc:163-190: `uriHasQuery(uri) ? "&" : "?"` then info_hash, ..., `&port=%u`, `&event=`. | No dedupe. |
| anacrolix/torrent ec7648e | tracker/http/http.go:26-75: builds `url.Values` (q.Set, so no duplicates among its own keys) and appends: `if _url.RawQuery != "" { _url.RawQuery += "&" + qstr }`, comment: "Some private trackers require the original query param to be in the first position." Scrape (scrape.go:22-29) parses the existing query, then `query.Add("info_hash", ...)`. | A pre-existing query with the same keys would be kept and duplicated on announce. |
| webtorrent client (bittorrent-tracker lib) | lib/client/http-tracker.js:124: `requestUrl + (requestUrl.indexOf('?') === -1 ? '?' : '&') + common.querystringStringify(params)` | Same append pattern. |

None of the above clients de-duplicates against the keys already in the supplied tracker URL. Whether such URLs (e.g. a passkey query that also carries `port=`) occur in the wild: NOT found (see 6).

## Specs

- BEP 3 (bittorrent.org beps/bep_0003.rst): grep for twice/duplicate/repeated/more than once/multiple times/same key: no match about repeated query keys. BEP 23, 7, 41, 48 likewise, except: BEP 48 line 36 (scrape): "This key can be appended multiple times with different values for collecting data about multiple swarms in one request." (info_hash, scrape only). BEP 41 line 143 concerns a UDP option appearing more than once (not query keys).
- wiki.theory.org/BitTorrentSpecification: WebFetch timed out (connect ETIMEDOUT), NOT read.
- RFC 3986 / WHATWG URL: RFC 3986 section 3.4 defines the query as opaque; key/value and repeated-key semantics are not defined there (from my knowledge, NOT re-fetched this session). WHATWG URLSearchParams (get returns first, getAll returns all) NOT fetched this session.

## Issue search (no authenticated gh)

Queries run (WebSearch):

1. `tracker announce duplicate query parameter "port=" twice announce URL passkey client appends port bittorrent`
2. `chihaya OR opentracker OR aquatic OR bittorrent-tracker github issue "duplicate" announce query parameter info_hash multiple info_hash announce`
Result: nothing found about duplicate scalar announce parameters. Hits were unrelated (I2P docs saying fake port=6881 is sent; launchpad libtorrent port=0 over IPv6; webtorrent/bittorrent-tracker issue 525 on WebRTC offers; Ocelot issue 22 appeared in results, not opened). Also grepped chihaya bittorrent/params_test.go for multiple/twice/duplicate: no match. No repository issue tracker was searched directly (no gh); the absence is NOT proof.

## Cross-project summary (announce, scalar key twice)

- Last wins: chihaya, aquatic, XBT, Ocelot, qBittorrent (5 of 8).
- First wins: BitTornado python3 port (1).
- Mixed per key: opentracker (value keys last wins; event STOPPED/COMPLETED and left=0 are sticky flags; duplicate info_hash 400).
- Array then error/odd: bittorrent-tracker (info_hash, peer_id, port, event rejected; left becomes Infinity; numwant defaults).
- Duplicate announce info_hash: rejected by opentracker, chihaya, bittorrent-tracker; last wins in aquatic, XBT, Ocelot, qBittorrent; first wins in BitTornado port.
- No tracker read treats a repeated scalar key as a spec-defined array. Multi-value is scrape-only (BEP 48 and each tracker's scrape code).
- Clients: all five read append their params after any existing query without dedupe; only libtorrent has an (opt-in, SSRF) check for a subset of keys.

## NOT verified

- Mainline 5.2.2 / original BitTornado track.py (only the effigies port read).
- Which opentracker/other tracker versions are deployed; only default branch heads read. opentracker WANT_IP_FROM_QUERY_STRING `ip` path (line 692-) not analysed beyond overwrite pattern.
- Ocelot URL-decoding path, qBittorrent behaviour for params without `=` beyond line 247 skip; chihaya `;` separator and key case-folding side effects.
- No runtime tests were run for any tracker except the node querystring check.
- Real-world frequency of duplicate keys; issue trackers not searched directly; wiki.theory.org, RFC 3986, WHATWG not fetched.

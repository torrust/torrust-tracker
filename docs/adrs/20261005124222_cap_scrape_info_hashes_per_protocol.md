---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - packages/udp-protocol/src/request.rs
    - packages/http-protocol/src/v1/requests/scrape.rs
    - packages/udp-server/src/handlers/mod.rs
    - packages/tracker-core/src/scrape_handler.rs
    - docs/issues/closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md
---

# Cap Scrape Info Hashes per Protocol, Each for Its Own Reason

> Amended: see [Amendments](#amendments).

- **Date**: 2026-10-05
- **Issue**: [#2417](https://github.com/torrust/torrust-tracker/issues/2417)
- **Spec**: [ISSUE.md](../issues/closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md)

## Scope

Root ADR: the decision spans `udp-protocol`, `http-protocol`, `udp-server`,
`axum-http-server`, and `tracker-core`.

## Context

`torrust_tracker_core::MAX_SCRAPE_TORRENTS` (`74`) said it applied to both the
UDP and the HTTP tracker "at the domain level". Only the UDP parser used it. The
HTTP tracker returned every requested info hash: a local probe returned 1000
entries for 1000 hashes. The original Warp HTTP tracker rejected scrapes above
the limit; the Axum rewrite dropped that check without a recorded decision, and
no test noticed.

The two protocols have different reasons for a limit:

- **UDP: transport constraint.** The server reads each datagram into a
  `MAX_PACKET_SIZE` (1496-byte) buffer. A scrape request has a 16-byte header
  (connection ID, action, transaction ID) followed by 20-byte info hashes, so
  at most `(1496 - 16) / 20 = 74` hashes fit. This is the "up to about 74
  torrents" of [BEP 15](https://www.bittorrent.org/beps/bep_0015.html).
- **HTTP: no transport constraint.** The response is a TCP stream, and the
  request URL has no protocol-level length limit relevant at this scale. Any
  HTTP cap is a policy choice whose only reason is to bound the work one
  request can cause.

## Decision

1. **Each protocol parser caps the number of scrape info hashes, and keeps the
   first N in request order, silently ignoring the rest** (truncate, like UDP).
   No log or metric records the truncation.
2. **UDP: `torrust_tracker_udp_protocol::MAX_SCRAPE_INFO_HASHES`**, computed in
   code from `MAX_PACKET_SIZE`, the scrape request header, and the info-hash
   size (74 today). The reason lives in the expression.
3. **HTTP: `torrust_tracker_http_protocol::v1::requests::scrape::MAX_SCRAPE_INFO_HASHES = 100`**,
   a standalone abuse-mitigation policy value. It is neither derived from the
   UDP limit nor from the persistence batch size; that 100 hashes fit one
   persisted-downloads query
   ([ADR 20261002173716](20261002173716_load_persisted_scrape_downloads_with_a_batched_uncached_lookup.md))
   is a consequence, not a coupling.
4. **The HTTP cap counts `info_hash` parameters as sent.** Duplicates count,
   like UDP's raw 20-byte slots, and parsing stops at the cap, so values past it
   are not decoded or validated.
5. **`tracker-core` has no cap.** `ScrapeHandler` returns an entry for every
   info hash it receives; limits belong to the protocol that has the reason for
   them. `torrust_tracker_core::MAX_SCRAPE_TORRENTS` is removed.
6. **Tests pin each limit with literal counts** (74/75, 100/101), not with the
   constants, so changing a limit fails the tests and leads back here.

A per-request cap is **not** abuse protection on its own: a client can send many
capped requests in parallel and cause the same total work. It bounds the cost
and response size of one request. Total-load protection is rate limiting,
tracked in the spam and abuse EPIC
([#2411](../issues/open/2411-spam-and-abuse-resistance/EPIC.md)).

## Considered Alternatives

| Option | Behavior | Why not chosen |
| --- | --- | --- |
| **A - Truncate (chosen)** | Keep the first N, ignore the rest | Silent, but matches UDP and keeps clients that send too many hashes working |
| **B - Reject** | Bencoded failure above N | Breaks clients that send more than N today; the previous Warp behavior was not restored because it was never a recorded decision |
| **C - Unlimited HTTP** | Fix only the documentation | Leaves the per-request cost unbounded |
| **Shared constant** | One value for both protocols | Changing one protocol's limit would silently change the other, and the UDP reason does not apply to HTTP |
| **74 for HTTP** | Same value on both protocols | The UDP origin is not a reason for HTTP |
| **Literal 74 for UDP** | Keep a hand-written value | The value is a consequence of the packet size; a literal hides that |

## Consequences

- **Positive**: The HTTP documentation matches the behavior, and each limit's
  reason is stated once, next to the value that carries it.
- **Positive**: HTTP per-request scrape cost and response size are bounded.
- **Negative**: HTTP clients sending more than 100 hashes receive fewer entries
  without being told. They must split large scrapes.
- **Negative**: Removing `torrust_tracker_core::MAX_SCRAPE_TORRENTS` is a public
  API change, accepted for `3.0.0-develop`.
- **Note**: UDP truncates twice. The receive buffer already drops hashes past
  the 74th for a datagram arriving on a socket; the parser cap also protects
  callers that parse payloads directly. A `handle_packet` unit test covers the
  parser wiring, because a socket-level test cannot distinguish the two.

## Affected Code

- [`packages/udp-protocol/src/request.rs`](../../packages/udp-protocol/src/request.rs): UDP constant and parser cap
- [`packages/http-protocol/src/v1/requests/scrape.rs`](../../packages/http-protocol/src/v1/requests/scrape.rs): HTTP constant and parser cap
- [`packages/udp-server/src/handlers/mod.rs`](../../packages/udp-server/src/handlers/mod.rs): passes the UDP cap to the parser
- [`packages/tracker-core/src/scrape_handler.rs`](../../packages/tracker-core/src/scrape_handler.rs): uncapped domain handler

## Amendments

Entries are ordered oldest first. Each says what changed and why; the decision stands in every one.

- 2026-12-11, [issue #3163](https://github.com/torrust/torrust-tracker/issues/3163): two changes.
  - Decision 1 said "No log or metric records the truncation". That now holds only for UDP. On
    HTTP the parser reports whether the request had more than 100 `info_hash` parameters
    (`Scrape::truncated`), and the `TcpScrape` event carries the fact. Nothing counts it yet: the
    counter `http_tracker_core_scrapes_truncated_total` is not implemented (issue #3163, task T7). The response is unchanged, so
    the first negative consequence still holds: the client is not told. Why: the limit of 100 is
    the tracker's own policy, and without a count nobody can tell whether real clients reach it.
    UDP stays unrecorded because on Linux most of a longer datagram is never read (other platforms
    are not verified).
  - The Context presents the 1496-byte buffer as the reason for 74. The history in this
    repository is the other way round: the literal 74 of BEP 15 came first (2021) and the buffer
    was sized to 1496 bytes later (2022). No source records where the 74 of BEP 15 comes from;
    `(1500 - 16) / 20 = 74` fits and is not confirmed. BEP 15 says "Up to about 74 torrents can be
    scraped at once", which is a capacity and not a rule, so the UDP limit is an implementation
    policy based on the conventional reading of that sentence. Decision 2 is unchanged: the value
    is still computed from the packet size. The Context text is left as written. See the
    [client evidence](../issues/closed/3163-scrape-info-hash-cap-policy/client-evidence.md).

  Both limits are now registered in the "Register of policy limits" of the
  [tolerance ADR](20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md#register-of-policy-limits).
- 2026-12-14, [issue #3163](https://github.com/torrust/torrust-tracker/issues/3163): the entry above says that nothing
  counts the truncation "yet" and names a task for the counter. The maintainer decided not to implement the counter
  now: the limit of 100 is a constant, so a counter gives an operator nothing to tune, and a client that needs more
  will report it. If that happens, the counter and a setting for the limit are added together. The `TcpScrape` event
  still carries the fact, and at log level `debug` the line that `ScrapeService::send_event` writes for the event shows
  it. Decision 1 stands as amended on 2026-12-11: no metric records the truncation on either protocol, and no log
  record is written for it apart from that debug line on HTTP.
- 2026-12-28, [issue #3366](https://github.com/torrust/torrust-tracker/issues/3366): the note in Consequences describes
  the receive buffer without naming a platform, and the entry of 2026-12-11 says that platforms other than Linux are not
  verified. They now are: macOS cuts a longer datagram to the buffer as Linux does, and Windows refuses to read it, so the server drops the whole
  datagram and sends no reply. A UDP scrape with more than 74 info hashes is therefore answered with its first 74 only on
  Linux and macOS. The decision is unchanged. See the
  [ADR on per-datagram receive errors](../../packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md).

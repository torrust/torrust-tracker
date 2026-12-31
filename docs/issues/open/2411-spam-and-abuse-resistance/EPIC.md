---
schema-version: 1
doc-type: epic
status: planned
epic: null
github-issue: 2411
spec-path: docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-28 12:07"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# EPIC #2411 - Spam and Abuse Resistance

## Goal

Keep one inventory of the ways clients can overload the tracker or its APIs,
then evaluate a shared rate-limiting design and any complementary controls.

## Why This Is Needed

The tracker lacks a shared configurable request-rate policy across its services.
Existing protections, including UDP connection-ID validation, banning, and
bounded active-request handling, must be inventoried rather than assumed absent.
Per-request limits bound individual work but do not bound aggregate work from
parallel requests. This EPIC collects the cases before selecting controls.

## Scope

### In Scope

- An inventory of abuse cases, updated whenever a new one is found.
- Linking existing issues as sub-issues.
- Later: a rate-limiting design (likely an ADR) and its implementation.

### Out of Scope

- Security vulnerabilities that must be reported privately (see
  `SECURITY.md`). Do not add undisclosed vulnerabilities to this public
  inventory.
- Implementing controls in this spec-only PR; implementation belongs to later
  child issues, after the inventory and design are reviewed.

## Abuse Case Inventory

Add a row for every new case. "Source" says where it was found.

| ID | Case | Affected | Effect | Status | Source |
| --- | --- | --- | --- | --- | --- |
| A1 | No shared configurable request-rate policy | UDP, HTTP, REST API, health check | Aggregate work can exceed capacity despite existing local protections | Confirmed: no service has a request-rate policy; HTTP, REST API and health check have no concurrency or connection limit; UDP has only connection-ID banning and an approximate active-request ring. Hypothesis: the capacity at which aggregate work degrades service; confirm by measuring throughput and latency under parallel load on an isolated local tracker | Known limitation |
| A2 | Connections without a client timeout | HTTP, REST API, health check | Idle connections hold resources | Mitigated by #2776 (`axum-server` 0.9): every Axum listener, plaintext and TLS, closes a connection that sends no complete first request within 5 s (`Server::first_request_timeout`), and closes one that is idle after a response (5 s for HTTP/1, about 10 s for HTTP/2); a TLS handshake that does not complete is closed after 10 s. Verified at runtime on the final build ([evidence](../../closed/2776-2411-axum-server-0-9-timeouts/manual-verification-evidence.md)). The server closes the connection without a `408`; the values are not configurable | #324, #2776 |
| A3 | HTTP scrape exceeds the documented 74 info-hash limit | HTTP tracker | Local requests returned 75 and 1000 entries; overload impact not measured | Decided in #2417: HTTP keeps the first 100 as a per-request policy cap ([ADR](../../../adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md)); total load still needs rate limiting | [HTTP limit evidence](../../closed/2417-2411-verify-http-scrape-info-hash-limit/manual-verification-evidence.md) |
| A4 | Announce for new info hashes adds torrents to memory when policy permits | UDP, HTTP tracker | Memory is retained while peers remain active; expiry and optional peerless cleanup affect retention | Confirmed: with the default `listed = false` every info hash is authorized and its first announce adds a swarm, with no cap on the number of swarms; a swarm stays until its peers expire and peerless cleanup removes it, and stays indefinitely when `remove_peerless_torrents = false` or cleanup is disabled. Hypothesis: memory per swarm and its growth rate; confirm by measuring resident memory against distinct announced info hashes | SI-22 session, 2026-10-02 |
| A5 | First announce of an unknown torrent reads the database when persistence is enabled | UDP, HTTP tracker | Database load from random info hashes | Confirmed: an announce for a swarm absent from memory reads the database once when `persistent_torrent_completed_stat` is enabled (default `false`); the swarm it then adds (A4) prevents re-reads until eviction. Hypothesis: database load at a given rate of new info hashes; confirm by counting queries and latency on an isolated local tracker | `AnnounceHandler::load_downloads_metric_if_needed` |
| A6 | Scrape reads the database for authorized info hashes absent from memory when persistence is enabled | UDP, HTTP tracker | Database load via scrape; no memory growth, since a scrape adds no swarm | Confirmed: after the fix, a scrape with persistence enabled loads authorized info hashes absent from memory in one uncached batch (at most 100 per query) and never adds a swarm, so it reads the database on every such request but does not grow memory. Hypothesis: database load from repeated or large HTTP scrapes (A3); confirm by counting queries and latency per scrape rate and size | #2406 |
| A7 | Announces with many distinct peer addresses grow a swarm's peer list | UDP, HTTP tracker | Memory is retained per peer until `max_peer_timeout` expires it | Confirmed: a swarm keys peers by address with no per-swarm or per-client cap; only the announce response is capped. Hypothesis: memory per peer and its growth rate; confirm by measuring resident memory against announced peers on an isolated local tracker | Inventory review, 2026-10-05 |
| A8 | Invalid UDP connection IDs from many source addresses grow the ban counter | UDP tracker | One counter per source IP is retained until the ban reset | Confirmed: the exact counter map is unbounded until the reset, as its ADR records. Hypothesis: memory growth rate; confirm by measuring resident memory against distinct invalid sources. Removal of the ban, and of this counter with it, is specified in #3295 | [UDP banning ADR](../../../../packages/udp-core/docs/adrs/20260829204258_use_exact_ip_counters_for_udp_banning.md) |
| A9 | A refused or failed request writes a log line, so a client controls the volume of the log | UDP tracker mainly; REST API | Log volume and disk use grow with the attacker's traffic, and real failures are hidden among the lines | Confirmed: a UDP packet that does not parse writes one `ERROR` line while a good packet writes none at the default level, and a REST API request without a token writes two `ERROR` lines (read from the code at `8d788161f`, not reproduced). Hypothesis: the disk growth rate; confirm by measuring the log size under a flood of malformed packets. Mitigation decided in #1166 on 2026-12-14: such lines go to `DEBUG` and the cases are counted | [Issue #1166 specification](../../closed/1166-review-tracing-levels/ISSUE.md) |
| A10 | A UDP datagram that does not parse gets an error reply, sent to a source address that nothing has proven | UDP tracker | A sender that forges its source address makes the tracker send error replies to a third party, which can be larger than the request: the reply is short, so it is larger than a short request and smaller than a long one | Confirmed: `handle_packet` answers every parse failure through `handle_error` (`packages/udp-server/src/handlers/mod.rs:96`, `packages/udp-server/src/handlers/mod.rs:140`) before any connection-ID check, also a `RequestParseError::Unsendable`, which the enum's documentation describes as dropped (`packages/udp-protocol/src/request.rs:189`); #3295 changes only requests that the parser accepts, so these replies stay. Hypothesis: a reply is up to about 2.6 times its request with IP and UDP headers (an empty IPv4 datagram, 28 bytes, gets a 74-byte reply), calculated from the code; confirm by measuring request and reply sizes on an isolated local tracker | #3295 specification work, 2026-12-22 |
| A11 | One datagram stopped a UDP listener on Windows | UDP tracker on Windows | Any sender could stop a UDP listener: a datagram larger than the receive buffer, or an ICMP port-unreachable for an earlier reply, made `recv_from` fail, and the receive loop stopped on any error | Mitigated by `3feb88289`: a receive error tied to one datagram (`WSAEMSGSIZE`, a connection reset, an interruption) drops that datagram and the loop continues; every other error still stops it (`classify_received` in `packages/udp-server/src/server/launcher.rs`), as the [receive errors ADR](../../../../packages/udp-server/docs/adrs/20261215114822_treat_per_datagram_udp_receive_errors_as_dropped_datagrams.md) records. Linux and macOS truncate an oversized datagram instead | Commit `3feb88289` |
| A12 | Invalid UDP connection IDs sent with a forged source address get that address banned | UDP tracker | A third party that sent nothing wrong gets no answer from any UDP listener, `connect` included, until the ban reset | Confirmed: the ban counts requests with an invalid connection ID against their source address, which nothing has proven, and with the defaults the 11th such request bans it; reproduced on a local tracker built from `634d859f6`, with a loopback alias standing for the forged source, as the #3295 specification records. Removal of the ban is specified in #3295 | [Issue #3295 specification](../3295-2411-remove-udp-ip-ban/ISSUE.md); review of PR #3377 |
| A13 | An announce or scrape with an invalid UDP connection ID gets an error reply, sent to a source address that nothing has proven | UDP tracker | A sender that forges its source address makes the tracker send a 68-byte error reply to a third party for a 36-byte scrape; in the local reproduction the first 11 requests got a reply and the 12th and 13th got none, but the code guarantees no exact number: the ban is checked before a request is processed, and the counter grows later, when a listener handles the error event, so more than 11 replies are possible, also for a client that waits for each reply | Confirmed: measured on the same local tracker (`634d859f6`), as the #3295 specification records in "What an invalid connection ID costs today". It is the same shape as A10, one step later in the handling. #3295 specifies no reply under `strict` validation | [Issue #3295 specification](../3295-2411-remove-udp-ip-ban/ISSUE.md); review of PR #3377 |

Notes:

- A3: each protocol parser enforces its own scrape limit
  (`MAX_SCRAPE_INFO_HASHES`: 74 in `udp-protocol`, 100 in `http-protocol`).
- A5: sequential announces avoid a database read while the torrent remains in
  memory. Eviction permits another read, and concurrent first announces may
  both observe a miss.
- Case status means an inventory hypothesis unless reproduced. Confirm current
  behavior and existing controls before choosing a mitigation or publishing
  newly discovered security-sensitive details.
- Review basis: a "Confirmed" status was read from the code at `050726d46`, not reproduced at runtime, unless its row names another commit, and A10's was read at `44514f59c`; each "Hypothesis" names the measurement that would confirm it. A3's status records the #2417 decision, whose evidence includes runtime checks (V1 to V3). The `path:line` citations resolve at `44514f59c` (updated on 2026-12-25 from `7970cdf0a`). Issue #2458 later replaced the module that created the UDP connection-ID key, so the UDP connection-ID control row names the key's creation by symbol instead of by line. The UDP IP-ban code, which #3295 removes, is cited by symbol too. [Existing Controls](#existing-controls) lists the protections each case relies on; no row names A9, A10 or A12, because no existing control bounds them.
- A1: no rate limiter, semaphore or connection limit exists in the HTTP tracker, REST API or health check API servers; the UDP ring is not an exact bound (`packages/udp-server/src/server/request_buffer.rs:20`); `interval_min` is advertised to clients (`packages/http-protocol/src/v1/responses/announce/encoding.rs:66`) but not enforced.
- A2 (cited by symbol, as the code stands after #2776): all three Axum server packages build their listener through `from_tcp_with_timeouts` or `from_tcp_rustls_with_timeouts` in `packages/axum-server/src/custom_axum_server.rs`, which call `add_timeouts` to set the first-request, header-read and HTTP/2 keep-alive timeouts from `Timeouts`; `from_tcp_rustls_with` also sets the TLS handshake timeout on the `RustlsAcceptor`; the health check API uses the same constructor (`start_with_cancellation` in `packages/axum-health-check-api-server/src/server.rs`). The earlier `TimeoutAcceptor` copy of a gist, which skipped TLS and the health check API, was removed in #2776.
- A3: UDP keeps the first 74 hashes (`packages/udp-protocol/src/request.rs:41`) and its 1496-byte receive buffer (`packages/udp-server/src/server/receiver.rs:15`) cannot carry more; HTTP keeps the first 100 `info_hash` parameters (`packages/http-protocol/src/v1/requests/scrape.rs:32`, `packages/http-protocol/src/v1/requests/scrape.rs:113`) and ignores the rest without decoding them, as its documentation states (`packages/axum-http-server/src/lib.rs:250`); the cap bounds decoding, not the parsing of the query string, which only the HTTP request size control bounds.
- A4: authorization passes every info hash unless the tracker is listed (`packages/tracker-core/src/whitelist/authorization.rs:50`); the first announce inserts the swarm (`packages/swarm-coordination-registry/src/swarm/registry.rs:61`); a peerless swarm is removed only when `remove_peerless_torrents` is set (`packages/swarm-coordination-registry/src/swarm/coordinator.rs:205`); cleanup is not scheduled when `inactive_peer_cleanup_interval` is `0` (`src/app.rs:830`).
- A5: the memory check and the read are `packages/tracker-core/src/announce_handler.rs:200` and `packages/tracker-core/src/announce_handler.rs:204`; nothing serializes them, which is consistent with the concurrent double read noted above; eviction is peerless cleanup (`packages/swarm-coordination-registry/src/swarm/registry.rs:294`).
- A6: the batch is `packages/tracker-core/src/scrape_handler.rs:186`, split per query by `packages/tracker-core/src/databases/driver/mod.rs:18`; a scrape adds no swarm (`packages/tracker-core/src/scrape_handler.rs:72`, tested by `packages/tracker-core/tests/integration.rs:138`). The fix added no cache and rejected caching a peerless swarm on scrape, as the [batched uncached lookup ADR](../../../adrs/20261002173716_load_persisted_scrape_downloads_with_a_batched_uncached_lookup.md) records.
- A7: peers are inserted by address (`packages/swarm-coordination-registry/src/swarm/coordinator.rs:162`); `max_peers_per_announce` caps only the response (`packages/tracker-core/src/announce_handler.rs:219`).
- A8: one entry per source IP (`BanService::increase_counter` in `packages/udp-core/src/services/banning.rs`), cleared only by the reset job (`ban_cleanup_loop` in `src/bootstrap/jobs/udp_tracker_server.rs`).
- A10: #3295 (its decision D2) silences only an announce or scrape that the parser accepts and that has an invalid connection ID, under `strict`, and leaves the replies to parse failures out of its scope. Whether no parse failure gets a reply, or only `Unsendable` ones lose theirs, is decided in A10's own subissue; the cost of silence is that the developer of a broken client loses the error text. Rate limiting (A1) would reduce this case but does not remove it.
- A11: the case is closed; it stays listed because it was reachable by any sender, and the dropped datagrams are logged at `debug` only.
- A12 and A13: both come from the same requests as A8 and go away with the work of #3295. Until it lands, the ban is the cause of A12 and the only bound of A13.

### Existing Controls

Each control bounds one cost locally; none bounds aggregate work across requests or clients (A1).

| Control | Where | What it bounds | Configuration (default) | Cases |
| --- | --- | --- | --- | --- |
| UDP connection-ID validation | `packages/udp-core/src/connection_cookie.rs:161`, `packages/udp-core/src/connection_cookie.rs:66` | Announce and scrape need a connection ID whose issue time falls within the cookie lifetime; the cookie binds a fingerprint of the source address and the issue time by arithmetic mixing, not a MAC, so a cookie minted for one fingerprint can coincidentally pass for another; the key is generated at startup and not rotated while the process runs (`CookieCipher::random` in `packages/udp-core/src/crypto/cookie_cipher.rs`, called once per composition root by `UdpTrackerCoreServices::initialize_from` in `packages/udp-core/src/container.rs`) | `udp_tracker_server.connection_id_validation`, `strict` (`packages/configuration/src/v3_0_0/udp_tracker_server.rs:27`); `udp_trackers[].cookie_lifetime`, 120 s (`packages/configuration/src/v3_0_0/udp_tracker.rs:60`) | A1, A8 |
| UDP IP banning | `should_discard_request` in `packages/udp-server/src/server/launcher.rs` | Drops, without a response, datagrams from an IP with more connection-ID errors than the limit; only connection-ID errors count (`handle_event` in `packages/udp-server/src/banning/event/handler.rs`); shared by all UDP listeners; enforced only under `strict` | `udp_tracker_server.max_connection_id_errors_per_ip`, 10 (`default_max_connection_id_errors_per_ip` in `packages/configuration/src/v3_0_0/udp_tracker_server.rs`); `udp_tracker_server.ip_bans_reset_interval_in_secs`, 86400, minimum 3600 (`DEFAULT_IP_BANS_RESET_INTERVAL_IN_SECS` in the same file) | A1, A8, A13 |
| UDP active-request ring | `packages/udp-server/src/server/request_buffer.rs:9` | When every tracked processor is unfinished, aborts the oldest after one yield to admit a new datagram (`packages/udp-server/src/server/launcher.rs:336`); not an exact concurrency bound, as the [ring ADR](../../../../packages/udp-server/docs/adrs/20260929181216_bound_udp_request_concurrency_with_task_per_request_ring.md) records | Not configurable, 50 | A1 |
| UDP source-port-zero discard | `packages/udp-server/src/server/launcher.rs:369` | Discards, before processing, datagrams that cannot receive a response | None | A1 |
| UDP datagram size | `packages/udp-protocol/src/common.rs:28` | One 1496-byte receive buffer per datagram (`packages/udp-server/src/server/receiver.rs:15`); a longer datagram is truncated on Linux and macOS and dropped on Windows, without stopping the listener | Not configurable | A3, A11 |
| UDP scrape count | `packages/udp-protocol/src/request.rs:41` | First 74 info hashes per scrape, the rest ignored (`packages/udp-protocol/src/request.rs:150`), with the cap passed by the server (`packages/udp-server/src/handlers/mod.rs:96`) | Not configurable, 74: `MAX_SCRAPE_INFO_HASHES` in `udp-protocol`, computed from the datagram size | A3 |
| HTTP scrape count | `packages/http-protocol/src/v1/requests/scrape.rs:32` | First 100 `info_hash` parameters per request, the rest ignored without decoding (`packages/http-protocol/src/v1/requests/scrape.rs:113`) | Not configurable, 100: `MAX_SCRAPE_INFO_HASHES` in `http-protocol` | A3 |
| HTTP request size | `add_timeouts` in `packages/axum-server/src/custom_axum_server.rs`: only the first-request, header-read and keep-alive timeouts are set; no header or URI size limit is configured, so Hyper's default buffer limit applies | The bytes of a request, and so the parsing of its query string: the scrape extractor parses the whole query (`packages/axum-http-server/src/v1/extractors/scrape_request.rs:68`), `Query::from_str` splits it and inserts every `name=value` pair into a `MultiMap` (`packages/http-protocol/src/v1/query.rs:134`, `packages/http-protocol/src/v1/query.rs:142`), and only then `Scrape::try_from` applies the 100 cap (`packages/http-protocol/src/v1/requests/scrape.rs:100`) | None | A1, A3 |
| HTTP first-request timeout | `add_timeouts` in `packages/axum-server/src/custom_axum_server.rs` | Closes a connection of the HTTP tracker, REST API or health check API that sends no complete first request within 5 s, plaintext and TLS (after the handshake); no `408` ([ADR](../../../adrs/20261111095222_close_idle_connections_without_a_408_response.md)) | Not configurable, 5 s: `Timeouts::default` in `packages/axum-server/src/custom_axum_server.rs`; injectable in tests | A2 |
| HTTP header-read and HTTP/2 keep-alive timeouts | `add_timeouts` in `packages/axum-server/src/custom_axum_server.rs` | HTTP/1 request headers within 5 s, which also closes an idle keep-alive connection 5 s after a response; HTTP/2 keep-alive pings every 5 s with a 5 s reply wait, so an idle HTTP/2 connection that does not answer pings closes after about 10 s; all three Axum listeners, plaintext and TLS | Not configurable, 5 s: `Timeouts::default` in `packages/axum-server/src/custom_axum_server.rs` | A2 |
| TLS handshake timeout | `from_tcp_rustls_with` in `packages/axum-server/src/custom_axum_server.rs` | Closes a TLS connection that does not complete the handshake within 10 s (`RustlsAcceptor::handshake_timeout`) | Not configurable, 10 s: `Timeouts::default` in `packages/axum-server/src/custom_axum_server.rs` | A2 |
| HTTP per-request timeout | `packages/axum-http-server/src/v1/routes.rs:160` | Handler work over 5 s answers `408` on the HTTP tracker and the REST API (`packages/axum-rest-api-server/src/routes.rs:156`) | Not configurable, 5 s (`packages/axum-http-server/src/v1/routes.rs:30`) | A1, A2 |
| Announce response size | `packages/tracker-core/src/announce_handler.rs:219` | Peers returned per announce, not peers stored | `core.announce_policy.max_peers_per_announce`, 74 (`packages/primitives/src/announce.rs:86`) | A7 |
| Peer expiry and peerless cleanup | `packages/tracker-core/src/torrent/manager.rs:104` | Removes peers idle longer than `max_peer_timeout`, then peerless swarms when enabled (`packages/tracker-core/src/torrent/manager.rs:108`) | `core.tracker_policy.max_peer_timeout`, 900 s (`packages/primitives/src/policy.rs:59`); `core.inactive_peer_cleanup_interval`, 600 s, `0` disables (`packages/configuration/src/v3_0_0/core.rs:80`); `core.tracker_policy.remove_peerless_torrents`, `true` (`packages/primitives/src/policy.rs:67`) | A4, A5, A7 |
| Listed and private modes | `packages/tracker-core/src/whitelist/authorization.rs:50` | Only whitelisted info hashes (listed) or keyed HTTP clients (private, `packages/http-core/src/services/announce.rs:319`; a private configuration with UDP listeners is rejected at startup since #3405, `packages/configuration/src/v3_0_0/mod.rs:603`) reach the swarm registry | `core.listed`, `false` (`packages/configuration/src/v3_0_0/core.rs:84`); `core.private`, `false` | A4, A5, A7 |
| Persisted-downloads query size | `packages/tracker-core/src/databases/driver/mod.rs:18` | At most 100 info hashes per query; larger scrapes run several | Not configurable, 100 | A6 |
| REST API token check | `packages/axum-rest-api-server/src/v1/middlewares/auth.rs:164` | Constant-time comparison; no attempt limit | `http_api.access_tokens`; bound to `127.0.0.1:1212` by default (`packages/configuration/src/v3_0_0/tracker_api.rs:62`) | A1 |
| Health check API exposure | `packages/configuration/src/v3_0_0/health_check_api.rs:33` | The loopback default is the only control; each request starts one probe per registered service (`packages/axum-health-check-api-server/src/handlers.rs:42`) | `health_check_api.bind_address`, `127.0.0.1:1313` | A1, A2 |

## Subissues

| Order | Issue | Local Spec | Status | Notes |
| --- | --- | --- | --- | --- |
| 1 | #324 - Denial of Service attack factor | None (pre-dates specs) | DONE | Closed 2026-11-17: idle-connection part fixed by #2776; remaining rate-limiting work is A1 (subissue 4). See [related-issues.md](../../closed/2776-2411-axum-server-0-9-timeouts/related-issues.md) |
| 2 | #2417 - Verify whether HTTP scrape enforces the 74 info-hash limit | [ISSUE.md](../../closed/2417-2411-verify-http-scrape-info-hash-limit/ISSUE.md) | DONE | A3 |
| 3 | #2776 - Adopt `axum-server` 0.9 timeouts and close idle-connection gaps | [ISSUE.md](../../closed/2776-2411-axum-server-0-9-timeouts/ISSUE.md) | DONE | A2 |
| 4 | #[To be assigned] - Rate-limiting design | Not drafted | TODO | Highest-impact mitigation for its effort (A1); deferred until after v4.0.0 |
| 5 | #3295 - Remove the UDP IP ban and ignore requests with an invalid connection ID | [ISSUE.md](../3295-2411-remove-udp-ip-ban/ISSUE.md) | TODO | A8, A12, A13; for v4.0.0 |
| 6 | #[To be assigned] - Error replies to UDP datagrams that do not parse | Not drafted | TODO | A10; the issue and its specification are written after #3295 lands, because both change the reply path of `packages/udp-server/src/handlers/mod.rs` |

## Delivery Strategy

### Phase 1 - Inventory

- Outcome: the inventory lists known cases; existing issues are linked.
- Exit criteria: the maintainer reviews the inventory.

### Phase 2 - Design

- Outcome: a rate-limiting design (per IP, per service, per request type)
  evaluated against the inventory, recorded in a root ADR. Rate limiting is
  not assumed sufficient for idle connections, request sizes, retained state,
  distributed traffic, or shared-IP clients; assess complementary controls.
- Exit criteria: the ADR is accepted.

### Phase 3 - Implementation

- Outcome: sub-issues implement the design and close the inventory cases.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [x] Epic spec reviewed and approved by user/maintainer
- [x] GitHub epic issue created and issue number added to this spec
- [x] #324 linked as a sub-issue
- [x] Subissues created and linked in this spec (#2417; later children are added when approved)

### Progress Log

- 2026-10-02 10:49 UTC - GitHub Copilot - Drafted the EPIC with the first
  inventory (A1-A6), at the maintainer's request during the #1488 SI-22
  session.
- 2026-10-02 18:45 UTC - GitHub Copilot - Marked the creation and linking
  checkpoints done: #2411 exists with #324 and #2417 as GitHub sub-issues
  (PR #2421 review).
- 2026-10-05 13:13 UTC - da2ce7 - Reviewed the inventory against the code at `050726d46`: confirmed A1-A6 from source with `path:line` evidence, separated each remaining hypothesis and its measurement, added A7 and A8, recorded the existing controls, and marked AC1 in progress pending maintainer review.
- 2026-10-06 16:43 UTC - da2ce7 - Aligned the inventory with #2444 and answered the maintainer's review: restated the A3 note against the per-protocol `MAX_SCRAPE_INFO_HASHES` constants, re-cited the UDP scrape-count control, added the HTTP scrape-count control, and stated that the citations resolve at `7970cdf0a`; then added the HTTP request size control and the A3 note's clause that the scrape cap bounds decoding but not query parsing.
- 2026-10-07 10:04 UTC - GitHub Copilot - Recorded the maintainer's approval of
  the reviewed inventory (PR #2438 review) and marked AC1 done. Rate limiting
  (A1) has the highest impact for its effort, but it is deferred until after
  the next major release, which is the current focus.
- 2026-10-07 12:55 UTC - GitHub Copilot - Named v4.0.0 as the release the
  rate-limiting deferral waits for, so the sub-issue row stays true after
  that release ships (PR #2469 review).
- 2026-12-14 15:54 UTC - Claude Code (Claude Fable 5.2) - Added case A9 (log flooding through refused requests), found by the issue #1166 specification; the maintainer asked for the entry on 2026-12-14 (decision 7 of that specification).
- 2026-12-15 16:53 UTC - Claude Code (Claude Opus 5.5) - Added subissue #3295 (remove the UDP IP ban) and its reference in case A8, at the maintainer's decision.
- 2026-12-25 20:08 UTC - Claude Code (Claude Opus 5.5) - Compared the EPIC with `develop` at `44514f59c`: the cases and controls still hold. The maintainer approved these changes on 2026-12-25 in a Claude Code session that checked the EPIC against the code: the `path:line` citations now resolve at `44514f59c`, and the UDP IP-ban rows cite symbols; the A5 note no longer says that #2406 has to decide a cache (it decided none); case A10 (replies to UDP datagrams that do not parse), found during the #3295 specification work on 2026-12-22, becomes subissue 6, whose issue and specification follow #3295; case A11 records the Windows receive-loop stop fixed by `3feb88289`.
- 2026-12-25 20:20 UTC - Claude Code (Claude Opus 5.5) - PR #3377, review round 1 (`greptile-apps[bot]`, one finding, valid): case A10 no longer says that every reply is larger than its request; the error reply is short, so only a short request gets a larger reply.
- 2026-12-28 10:39 UTC - Claude Code (Claude Fable 5.2) - PR #3377, review by `da2ce7` (one Minor finding, three nits and one suggestion, all valid; the maintainer asked for the fixes on 2026-12-28 in the Claude Code session of this pull request): the review-basis note names `44514f59c` as the commit where A10's "Confirmed" status was read; the two ban settings of the UDP IP banning row are cited by symbol, which makes true what the entry of 2026-12-25 20:08 says about the ban rows; the title of subissue 6 no longer reads as a decision, because the A10 note leaves open which datagrams lose their reply; and the review-basis note says that no existing control bounds A9, A10 or A12. The same reviewer observed in a comment (<https://github.com/torrust/torrust-tracker/pull/3377#issuecomment-8092859200>) that the inventory missed two effects of invalid connection IDs that the #3295 specification records; the maintainer decided in the same session to add them as cases A12 (a forged source address gets a third party banned) and A13 (the error reply to an unproven address), both removed by #3295.
- 2026-12-28 11:06 UTC - Claude Code (Claude Fable 5.2) - PR #3377, review by `coderabbitai[bot]` (one finding on this file, valid): case A13 gives its bound for requests sent one after another, because the ban is checked before a request is processed and the counter grows only when the error event is handled, so concurrent requests can get more than 11 replies.
- 2026-12-28 12:07 UTC - Claude Code (Claude Fable 5.2) - PR #3377, second review by `coderabbitai[bot]` (one finding, valid; the maintainer approved a sixth round of fixes on 2026-12-28 in the Claude Code session of this pull request): the entry above and case A13 still gave 11 replies as a bound for requests sent one after another. The counter is updated by a listener after the error event, with no order against the next request, so A13 now gives 11 as what the local reproduction of #3295 observed, not as a bound.

## Acceptance Criteria

- [x] AC1: The inventory is reviewed, distinguishes hypotheses from evidence,
  and records existing controls.
- [ ] AC2: #324 and approved public child issues are linked; related issues
  owned elsewhere, including #2406, remain cross-references.
- [ ] AC3: The design maps every case to a mitigation or an explicit deferral.
- [ ] AC4: Each implemented child includes automatic checks, local manual
  evidence, and post-implementation acceptance and completion review.

### Acceptance Verification

| AC ID | Status | Evidence |
| --- | --- | --- |
| AC1 | DONE | Inventory reviewed against the code at `050726d46`; [maintainer approval](https://github.com/torrust/torrust-tracker/pull/2438#pullrequestreview-5439719978) |
| AC2 | TODO | GitHub parent-child links |
| AC3 | TODO | Accepted ADR and case-to-control mapping |
| AC4 | TODO | Child verification and completion records |

## Architectural Decisions

No existing ADR is selected yet. Phase 2 creates a root ADR because the policy
crosses protocol and API boundaries. Do not prescribe one algorithm before
measuring the cases and reviewing client identity behind proxies and NAT.

## Verification and Completion

Each child runs `linter all`, relevant tests, and required pre-push checks.
Manual checks use an isolated local tracker, never unsolicited public load,
and record commands, toolchain, limits, outcomes, and logs in issue-local
`manual-verification-evidence.md`. Review acceptance criteria after each child.
At EPIC closure, record material discoveries in an implementation retrospective
or state why none is needed. Keep future discoveries in this inventory until
closure, then assign a follow-up owner rather than preventing closure forever.

## Risks and Trade-offs

- Rate limiting can block legitimate heavy users, for example behind a NAT;
  the design must make limits configurable.
- A public inventory tells attackers what is weak; it lists only cases that
  are already public or generic, never private vulnerabilities.

## References

- Related issues: #324, #1510
- Security policy: `SECURITY.md`

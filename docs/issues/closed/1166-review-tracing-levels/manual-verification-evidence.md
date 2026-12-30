---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/1166-review-tracing-levels/ISSUE.md
last-updated-utc: "2026-12-24 12:12"
---

# Manual Verification Evidence

## Purpose

Record scenarios M1 and M2 of the issue #1166 specification. M1 is a run: the inventory of log lines was read
from the code, and this run checks it on a running tracker before the drafts and the ADR are
written. Every command, reply and record below was produced by the run; nothing is invented.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-14, tracker started 15:57:22 and stopped 15:57:40 (timestamps of the
  first and the last record of its log).
- Artifact under test: `torrust-tracker` debug binary built with `cargo build --bin torrust-tracker`
  from `develop` `8d788161f` plus documentation-only commits (this specification and the EPIC #2411
  row); no Rust file differs from `8d788161f`.
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Operating system / environment: Linux, one host, all services on `127.0.0.1`.
- Configuration: [`evidence/m1-tracker.toml`](evidence/m1-tracker.toml). Default threshold
  (`trace_filter = "info"`), default style (JSON), `listed = true` (whitelist mode, empty
  whitelist), one UDP tracker (`26969`), one HTTP tracker (`27070`), the REST API (`21212`) and
  the health check API (`21313`). The token in it is the one of the repository's development
  configuration.
- The tracker ran from an empty working folder with
  `torrust-tracker --config-toml-path ./tracker.toml 2> tracker.log`.
- The records of the four servers and of the whitelist check written after startup are in
  [`evidence/m1-request-records.ndjson`](evidence/m1-request-records.ndjson) (42 records).

## Verification Processes

The steps of V1 ran one after another in the order below, from one shell. V2 is a reading.

### V1 - The inventory matches the running tracker

- Goal: confirm the level and the number of lines of inventory rows U1, U2, U4, H1, H2, A1, A2, C1
  and C2.
- Initial state: tracker started, no request sent; 52 startup records, none above `INFO`.
- Status: `DONE`

#### Steps Performed

1. UDP packets, sent with [`evidence/m1-send-udp.py`](evidence/m1-send-udp.py)
   (from the repository root: `python3 -I docs/issues/closed/1166-review-tracing-levels/evidence/m1-send-udp.py`;
   at the time of the run the same script was a scratch file named `send.py` in the tracker's
   working folder). It sends, in order: a 16-byte packet with action `9` (transaction 1001);
   an announce with connection id `0` (1002); a connect (1003); an announce with the connection id
   just received for an info hash that is not whitelisted (1004); an announce with event `9` (1005).
2. HTTP announce for an info hash that is not whitelisted:
   `curl -s "http://127.0.0.1:27070/announce?info_hash=%44%44%44%44%44%44%44%44%44%44%44%44%44%44%44%44%44%44%44%44&peer_id=-qB4650-012345678901&port=6881&uploaded=0&downloaded=0&left=0" -H "x-request-id: 11111111-1111-4111-8111-111111111111"`
3. HTTP announce without `info_hash`:
   `curl -s "http://127.0.0.1:27070/announce?peer_id=-qB4650-012345678901&port=6881" -H "x-request-id: 22222222-2222-4222-8222-222222222222"`
4. REST API without a token:
   `curl -s -o /dev/null -w "%{http_code}" "http://127.0.0.1:21212/api/v1/stats" -H "x-request-id: 33333333-3333-4333-8333-333333333333"`
5. REST API with the token and a malformed info hash:
   `curl -s -o /dev/null -w "%{http_code}" "http://127.0.0.1:21212/api/v1/torrent/zz" -H "Authorization: Bearer <token>" -H "x-request-id: 44444444-4444-4444-8444-444444444444"`
6. Health check: `curl -s -o /dev/null -w "%{http_code}" "http://127.0.0.1:21313/health_check" -H "x-request-id: 55555555-5555-4555-8555-555555555555"`
7. Shutdown: one TCP connection to the HTTP tracker was opened and held for 8 s (so the drain
   takes time), then `kill -TERM <tracker pid>`, then six health check requests 0.4 s apart with
   request ids `66666666-6666-4666-8666-66666666666N` (N from 1 to 6).

#### Replies Received

| Step | Reply |
| --- | --- |
| 1, tx 1001 | Error packet, transaction `0`: `Invalid request: Invalid action` |
| 1, tx 1002 | Error packet: `Invalid or expired connection id: send a new connect request` |
| 1, tx 1003 | Connect reply, 16 bytes |
| 1, tx 1004 | Error packet: `The torrent 2222222222222222222222222222222222222222 is not whitelisted on this tracker` |
| 1, tx 1005 | Error packet: `Invalid request: Invalid announce event` |
| 2 | Bencoded `failure reason`: `The torrent 4444444444444444444444444444444444444444 is not whitelisted on this tracker` |
| 3 | Bencoded `failure reason`: `Invalid announce request: missing param info_hash` |
| 4 | `500` |
| 5 | `400` |
| 6 | `200` |
| 7 | `503` three times, then the connection was refused three times (the server had stopped) |

#### Records Written

Level, target, message, and the field that ties the record to the request. The full records are in
the NDJSON file.

| Step | Records | Inventory row |
| --- | --- | --- |
| 1, tx 1001 | `ERROR` `UDP TRACKER` "response error", `error` = "error parsing request: SendableRequestParseError { message: \"Invalid action\" ...". 471 bytes for a 16-byte packet | U2 |
| 1, tx 1002 | `WARN` `UDP TRACKER` "response error", `transaction_id` 1002, "Connection cookie error: cookie value is expired ..." | U1 |
| 1, tx 1003 | None | (a good packet writes nothing) |
| 1, tx 1004 | `ERROR` `torrust_tracker_core::whitelist::authorization` "The torrent: 2222...2222, is not whitelisted"; then `ERROR` `UDP TRACKER` "response error", `transaction_id` 1004 | U4 and U2: two `ERROR` records |
| 1, tx 1005 | `ERROR` `UDP TRACKER` "response error", `transaction_id` 1005, "Invalid announce event" | U2 |
| 2 | `INFO` `HTTP TRACKER` "request"; `ERROR` `torrust_tracker_core::whitelist::authorization`; `INFO` `HTTP TRACKER` "response" `status_code` "200 OK" | H1, H2 |
| 3 | `INFO` "request"; `INFO` "response" "200 OK". Nothing says the request was refused | H1 |
| 4 | `INFO` `API` "request"; `ERROR` `API` "response" "500 Internal Server Error"; `ERROR` `API` "response failed" | A2: two `ERROR` records |
| 5 | `INFO` `API` "request"; `INFO` `API` "response" "400 Bad Request" | A1 |
| 6 | `INFO` `HEALTH CHECK API` "request" and "response" "200 OK"; and, from the probes it runs, `INFO` "request" and "response" on `API` and on `HTTP TRACKER` | C1, plus a finding |
| 7 | For each of the three `503`: `INFO` "request"; `ERROR` "response" "503 Service Unavailable"; `ERROR` "response failed" | C2: two `ERROR` records per poll |

#### Result

- Rows U1, U2, U4, H1, H2, A1, A2, C1 and C2 are as the inventory says: same level, same number of
  lines.
- **Finding not in the inventory:** one health check request makes the health check API probe the
  HTTP tracker and the REST API over HTTP, and each probe writes its own two `INFO` access records
  on the probed server. So one poll of the health check writes six `INFO` records at the default
  threshold (two of its own, two on the API, two on the HTTP tracker), with request ids the caller
  did not choose.
- Size: the `ERROR` record of the 16-byte packet with an invalid action is 471 bytes; the other
  `UDP TRACKER` records of refused packets are 456 to 577 bytes, and the whitelist record is 227. One packet, one sample each; not a load
  measurement.
- Not checked by this run: rows U3, U5 to U10, H3 to H5, A3, A4, C3 and C4 (failures inside the
  tracker, overload, discarded and banned packets), which need a fault or a load the run did not
  create.

### V2 - The ADR covers the inventory

- Goal: confirm that each inventory row is changed by a rule of the ADR, kept by a rule of it, or
  named in it as outside its scope (AC3).
- Initial state: `develop` at `8252b71be`, the merge of pull request 3331.
- Date and time (UTC): 2026-12-24 12:12.
- Status: `DONE`

#### Steps Performed

1. Read the table "What the rules do to each line" of
   `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md` beside the
   inventory tables of the specification, row by row.
2. Compared the row identifiers of both with a short script, to be sure that none is missing.

#### Result

- The inventory has 26 rows (U1 to U11, H1 to H5, A1 to A5, C1 to C5) and the table of the ADR has the
  same 26 identifiers, in 25 lines because U4 and H2 share one.
- Changed by a rule (22): U1 to U4, U7 to U9, U11, H1, H2, H4, H5, A1 to A5, C1 to C5. U9 and C3 keep
  their level and gain fields. C4 keeps its level and gains a line for a UDP tracker that does not
  reply in time.
- Kept by a rule (3): U5, U6 and H3.
- Outside the ADR, by name (1): U10, which is about the listener and not about a request.

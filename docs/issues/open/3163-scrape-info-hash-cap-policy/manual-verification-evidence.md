---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md
last-updated-utc: "2026-12-11 17:15"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): 2026-12-11 17:15
- Artifact under test: the branch `3163-scrape-info-hash-cap-policy` at the commit `docs(adrs): [#3163] register the scrape limits as policy limits (T6)`
- Operating system / environment: Linux, `rustc 1.100.1`, debug build of the `torrust-tracker` binary, no containers
- Setup: one tracker started by hand with `--config-toml-path` and a temporary workspace under `.tmp/`: public mode, SQLite, one HTTP tracker on `127.0.0.1:27070`, one UDP tracker on `127.0.0.1:26969`, log level `info`. No torrent was announced, so every scrape entry is zero. The tracker was stopped with `SIGINT` afterwards and its log had no `ERROR` record.

## Verification Processes

### V1 - HTTP scrape with 101 and with 100 info hashes (M1)

Each request was sent with `curl -s "http://127.0.0.1:27070/scrape?<query>"`. The query repeats `info_hash=<20 percent-encoded bytes>` with a different info hash each time (a 2-byte index followed by eighteen `0x5a` bytes). The entries were counted as the occurrences of `d8:completei` in the body.

```text
params=101 http_body_bytes=6910 entries=100 failure=0
params=100 http_body_bytes=6910 entries=100 failure=0
```

The start of the body of the 100-parameter request (`cat -v`):

```text
d5:filesd20:^@^@ZZZZZZZZZZZZZZZZZZd8:completei0e10:downloadedi0e10:incompletei0ee
```

Both requests return 100 entries and no `failure reason`. The two bodies have the same length, so the response to the 101-parameter request says nothing about the truncation. Status: DONE.

### V2 - UDP scrape with 75 info hashes (M2)

```text
cargo run -q -p torrust-tracker-client --bin tracker_client -- udp scrape 127.0.0.1:26969 <75 info hashes>
```

The command exited with 0. Its JSON output has a `Scrape` response with 74 `torrent_stats` entries. Its standard error has the client's own warning:

```json
{"warning":{"kind":"scrape_response_truncated","requested":75,"returned":74,"message":"requested 75 info hashes, tracker returned 74; the tracker may truncate scrapes"}}
```

The tracker served the first 74 info hashes and returned no error. The client sent 75 (`"requested":75`). Status: DONE.

### V3 - The truncation of a manual request is visible (M3)

BLOCKED on T7. The `TcpScrape` event of the 101-parameter request of V1 carries `truncated: true`, but nothing exposes it yet: the counter `http_tracker_core_scrapes_truncated_total` waits for Open Question 10 of the rejection-counter spec. The automated tests of T5 cover the event; they are not evidence for a request sent by hand.

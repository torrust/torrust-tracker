---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3163-scrape-info-hash-cap-policy/ISSUE.md
last-updated-utc: "2026-12-14 16:59"
---

# Manual Verification Evidence

## Environment and Prerequisites

- Date and time (UTC): V1 and V3 on 2026-12-11 at 17:56 (a second run, after the review of PR #3230 asked for reproducible commands); V2 on 2026-12-11 at 17:15
- Artifact under test: the branch `3163-scrape-info-hash-cap-policy`. V2 ran at the commit `docs(adrs): [#3163] register the scrape limits as policy limits (T6)`; V1 and V3 ran on the tree of the commit `docs(issues): [#3163] record the manual verification of the scrape limits` plus the edits that became the commit `docs(issues): [#3163] apply the review findings of PR 3230`, which were not committed yet; the only production source those edits change is the doc comment of `MAX_PACKET_SIZE`
- Operating system / environment: Linux, `rustc 1.100.1`, debug build of the `torrust-tracker` binary (`cargo build --bin torrust-tracker`), no containers
- Setup: one tracker started by hand from the repository root with `./target/debug/torrust-tracker --config-toml-path <workspace>/tracker.toml`, where `<workspace>` is a temporary folder under `.tmp/`. No torrent was announced, so every scrape entry is zero. The tracker was stopped with `SIGINT` afterwards and its log had no `ERROR` record.

The configuration file of the V1 and V3 run. The V2 run used the same file with `trace_filter = "info"`:

```toml
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "debug"

[core]
listed = false
private = false

[core.database]
driver = "sqlite3"
path = "<workspace>/storage/sqlite3.db"

[[http_trackers]]
bind_address = "127.0.0.1:27070"

[[udp_trackers]]
bind_address = "127.0.0.1:26969"

[health_check_api]
bind_address = "127.0.0.1:21313"
```

## Verification Processes

### V1 - HTTP scrape with 101 and with 100 info hashes (M1)

The query is built by a one-line helper, `query.py`. It repeats `info_hash=<20 percent-encoded bytes>` with a different info hash each time: a 2-byte index followed by eighteen `0x5a` bytes.

```python
import sys
print("&".join("info_hash=" + "".join("%%%02x" % b for b in (i.to_bytes(2, "big") + bytes([0x5A] * 18))) for i in range(int(sys.argv[1]))))
```

The commands, run for `n` = 101 and `n` = 100. The body goes to a file, so its NUL bytes are kept and counted:

```bash
curl -s -o body-$n.bin "http://127.0.0.1:27070/scrape?$(python3 query.py $n)"
echo "params=$n body_bytes=$(wc -c < body-$n.bin) entries=$(grep -a -o 'd8:completei' body-$n.bin | wc -l) failure_reason=$(grep -a -c 'failure reason' body-$n.bin)"
cmp body-101.bin body-100.bin && echo identical
```

Output:

```text
params=101 body_bytes=7011 entries=100 failure_reason=0
params=100 body_bytes=7011 entries=100 failure_reason=0
identical
```

Both requests return 100 entries and no `failure reason`. The two bodies are identical byte for byte, so the response to the 101-parameter request says nothing about the truncation. Status: DONE.

The first run of V1 recorded 6910 bytes. That number was wrong: the body was held in a shell variable, which drops the 101 NUL bytes of these info hashes (7011 - 101 = 6910).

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

BLOCKED on T7 for the counter. M3 asks for the exposed counter, and nothing counts the truncation yet: `http_tracker_core_scrapes_truncated_total` is not implemented and waits for Open Question 10 of the rejection-counter spec.

What this run did observe: at log level `debug`, `ScrapeService::send_event` logs the event it sends. The two requests of V1 produced these two lines, in order (101 parameters, then 100), found with `grep -a "Sending TcpScrape event" tracker.log`. Only the end of each `message` is quoted; the rest is the connection context:

```text
"message":"Sending TcpScrape event: TcpScrape { connection: ConnectionContext { ... }, truncated: true }"
"message":"Sending TcpScrape event: TcpScrape { connection: ConnectionContext { ... }, truncated: false }"
```

So the event of a request sent by hand carries the fact. A debug log line is not the operator-facing signal that M3 asks for, so M3 stays BLOCKED.

Update of 2026-12-14: the maintainer deferred the counter (task T7 of the issue specification, "Decision of 2026-12-14: no counter for now"). M3 is therefore DEFERRED, not done: there is no counter to read. The observation above stays as what the run showed.

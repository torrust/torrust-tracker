---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md
last-updated-utc: "2026-12-01 19:47"
---

<!-- cspell:ignore dbwait aquired -->

# Manual Verification Evidence

## Purpose

Record real verification of the behaviour this issue fixes. Part 1 is the **reproduction before the fix** (sections
R1 to R9, performed on 2026-12-01). Part 2 is the **recheck after the fix** (sections V1 to V9, one per scenario
M1 to M9 of the specification) and is still empty. Nothing below was invented: the commands are the ones that ran, and
the output is copied from the terminal.

Outcome of the reproduction (see `fix-bug`): **Reproduced.** The wrong outcome itself was observed on a real tracker
binary with MySQL and with PostgreSQL.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-01, 18:00 to 18:14
- Artifact under test: `torrust-tracker` debug build of `torrust/develop` at the merge of #3113 (the tip when the
  session fast-forwarded its worktree), unchanged
- Operating system: Linux 7.0.0-44-generic, Docker with `mysql:8.0` and `postgres:16` containers
- Rust toolchain: the default stable toolchain of the workspace, `cargo build --bin torrust-tracker`
- Containers, each on a local port:
  - `docker run -d --name dbwait-mysql -e MYSQL_ROOT_PASSWORD=test -e MYSQL_DATABASE=torrust_tracker -e MYSQL_ROOT_HOST=% -p 127.0.0.1:23306:3306 mysql:8.0`
  - `docker run -d --name dbwait-pg -e POSTGRES_PASSWORD=test -e POSTGRES_DB=torrust_tracker -p 127.0.0.1:25432:5432 postgres:16`
- Tracker configuration (MySQL run; the PostgreSQL run differs only in the `[core.database]` section: driver
  `postgresql`, port `25432`, user `postgres`):

```toml
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "info"

[core]
listed = false
private = false

[core.database]
driver = "mysql"
host = "127.0.0.1"
port = 23306
user = "root"
password = "test"
database = "torrust_tracker"

[core.tracker_policy]
persistent_torrent_completed_stat = true

[[udp_trackers]]
bind_address = "127.0.0.1:26969"

[[http_trackers]]
bind_address = "127.0.0.1:27070"

[http_api]
bind_address = "127.0.0.1:21212"

[http_api.access_tokens]
admin = "MyAccessToken"

[health_check_api]
bind_address = "127.0.0.1:21313"
```

- The private-mode run (R3) used the same file with `private = true` and no `[[udp_trackers]]` (the tracker does not
  start UDP in private mode).
- UDP client: a small Python 3 script that sends a BEP 15 connect, then an announce or scrape, and prints the time and
  the reply (`udp.py <host> <port> <announce|scrape> <info-hash-hex> <event> <timeout>`). The code that ran is kept in
  [`evidence/udp.py`](evidence/udp.py), with one added `cspell:ignore` comment line, for the post-fix recheck. The repository's own tracker client has a fixed
  5 second UDP timeout and could not observe the 30 second wait.
- The tracker ran in the foreground of a background shell with its output in a log file. The databases were stopped
  with `docker stop` and started with `docker start`.

## Part 1 - Reproduction before the fix

All times are client-side wall clock (`curl -w '%{time_total}'`, or the script).

### R1 - UDP announce and scrape, database stopped (MySQL and PostgreSQL)

- Goal: time a UDP request that needs the database.
- Initial state: tracker running, a torrent in memory; the database stopped for a torrent that is not in memory.
- Status: `DONE`

Steps (MySQL): `docker stop dbwait-mysql` at 18:00:55.886; then

```bash
python3 udp.py 127.0.0.1 26969 announce 3b245504cf5f11bbdbe1201cea6a6bf45aee1bc3 2 100
python3 udp.py 127.0.0.1 26969 scrape   3b245504cf5f11bbdbe1201cea6a6bf45aee1bc3 0 100
```

Observed:

```text
announce: 30.001s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id: ab994b8b-a925-42b0-9b0e-534e5661379d)
scrape: 30.002s action=3 error=Internal tracker error: the scrape could not be completed, try again later (request id: b5e61ca2-f359-41ed-8e64-73a0e09f23c3)
```

Tracker log (one `ERROR` per request, same request id):

```text
{"timestamp":"2026-12-01T18:01:40.925664Z","level":"ERROR","target":"UDP TRACKER","message":"response error","error":"tracker announce error: Tracker core announce error: Database error: Failed to connect to MySQL database: pool timed out while waiting for an open connection", ... "request_id":"ab994b8b-a925-42b0-9b0e-534e5661379d"}
```

PostgreSQL (`docker stop dbwait-pg` at 18:06:03):

```text
announce: 30.002s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id: e0fbc4ef-dec6-4a18-a841-3328b320e006)
scrape: 30.003s action=3 error=Internal tracker error: the scrape could not be completed, try again later (request id: 59898246-2843-4c31-9ce7-4e229340514d)
```

Conclusion: the UDP client waits 30 seconds on both databases. This is the defect.

### R2 - HTTP tracker announce and scrape, database stopped

- Goal: time an HTTP announce and scrape for a torrent that is not in memory.
- Status: `DONE`

Steps (database stopped as in R1). `IH` is the 20-byte info-hash `3b245504cf5f11bbdbe1201cea6a6bf45aee1bc2`,
percent-encoded; each run used a different last byte (`%C0` to `%D8` across the runs) so that the torrent was not in memory:

```bash
IH=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C2
a() { curl -s -m 100 -w '\n[%{time_total}s http=%{http_code}]\n' "http://127.0.0.1:27070/announce?info_hash=$IH&peer_id=-qB0000000000000000$1&port=17548&left=$2&event=$3&compact=1"; }
a 3 100 started
a 3 0 completed
curl -s -m 100 -w '\n[%{time_total}s http=%{http_code}]\n' "http://127.0.0.1:27070/scrape?info_hash=$IH" | strings
```

Observed (MySQL; PostgreSQL gave `[5.002168s http=408]` for announce and `[5.001591s http=408]` for scrape):

```text
(empty body)
[5.001561s http=408]
(empty body)
[5.001141s http=408]
[5.000890s http=408]
```

Log: only the `request` line of each request. There is no `response` line and no `ERROR`:

```text
{"timestamp":"2026-12-01T18:00:55.890455Z","level":"INFO","target":"HTTP TRACKER","message":"request",... "uri":"/announce?info_hash=...&event=started...","request_id":"94d0ea38-9a3b-48e3-bc84-4ffd3ce5320b"}
{"timestamp":"2026-12-01T18:00:55.890629Z","level":"INFO","target":"sqlx_core::pool::inner","message":"ping on idle connection returned error","error":"error communicating with database: expected to read 4 bytes, got 0 bytes at EOF"}
{"timestamp":"2026-12-01T18:01:00.906648Z","level":"INFO","target":"HTTP TRACKER","message":"request",... (next request, 5 s later)
```

Conclusion: the 5 second timeout layer answers `408` with an empty body, the ADR sentence is never sent, and the log
does not say why.

### R3 - REST key requests and private-mode announce, database stopped

- Goal: time the REST requests that write the database, and a private-mode announce for a new torrent.
- Status: `DONE`
- Initial state: MySQL, private mode (the config above with `private = true`), a key generated while the database was
  up; `docker stop dbwait-mysql` at 18:07:55.

Steps (`K` is the key generated while the database was up, `KEY` its value, `IH` a new info-hash):

```bash
A='Authorization: Bearer MyAccessToken'
t() { curl -s -m 100 -w '\n[%{time_total}s http=%{http_code}]\n' "$@"; }
K=$(curl -s -m 10 -X POST -H "$A" http://127.0.0.1:21212/api/v1/key/3600)
KEY=$(echo "$K" | python3 -c 'import sys,json; print(json.load(sys.stdin)["key"])')
IH=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%D8
docker stop dbwait-mysql
t -X POST -H "$A" http://127.0.0.1:21212/api/v1/key/60
t -X POST -H "$A" -H 'Content-Type: application/json' -d '{"key":"abcdefghijklmnopqrstuvwxyz012345","seconds_valid":60}' http://127.0.0.1:21212/api/v1/keys
t -X DELETE -H "$A" http://127.0.0.1:21212/api/v1/key/$KEY
t -H "$A" http://127.0.0.1:21212/api/v1/keys/reload
t "http://127.0.0.1:27070/announce/$KEY?info_hash=$IH&peer_id=-qB00000000000000001&port=17548&left=100&event=started&compact=1"
```

Observed result:

```text
--- generate key   POST /api/v1/key/60           [5.001335s http=408]
--- add key        POST /api/v1/keys            [5.001168s http=408]
--- delete key     DELETE /api/v1/key/<KEY>     [5.000593s http=408]
--- reload keys    GET /api/v1/keys/reload      [5.001942s http=408]
--- private announce with a valid key, new torrent   [5.001620s http=408]
```

All bodies were empty. The log holds only `request` lines for these (zero `ERROR` lines in the whole run).

Conclusion: REST and the private-mode announce show the same empty 408 after 5 seconds.

### R4 - Requests that need no database, database stopped

- Status: `DONE`

Observed with MySQL stopped, a torrent in memory (announce with and without `event=completed`, scrape, UDP announce and
scrape, REST stats, health check):

```text
http announce (no event)          [0.000406s http=200]
http announce started (new peer)  [0.000351s http=200]
http announce completed           [0.000242s http=200]
http scrape                       [0.000233s http=200]
udp announce: 0.000s ok           udp scrape: 0.000s ok
rest stats                        [0.000292s http=200]
health check                      [0.005530s http=200]
```

During a flood of 120 UDP requests (R8) the in-memory HTTP announce stayed at 0.261 to 1.079 ms, the UDP announce at
0.000 s and the health check at 5.6 ms.

Conclusion: requests that do not need the database are not slowed. The health check does not detect the outage.

### R5 - Recovery without a restart

- Status: `DONE`

Steps: `docker start dbwait-mysql` and wait for `mysqladmin ping`, then the next requests. Observed:

```text
http announce new torrent after restart  [0.000847s http=200]
udp announce: 0.001s action=1 ok len=20
```

After the PostgreSQL outage (`pg up` at 18:07:16): `announce: 0.017s action=1 ok len=20`. After the private-mode
outage: `POST /api/v1/key/60  [0.030393s http=200]`.

Conclusion: the tracker works again as soon as the database answers. No restart.

### R6 - Startup with the database still down

- Goal: find out whether the tracker waits for a database that is not ready at start.
- Status: `DONE`

Steps: MySQL stopped; the tracker launched; `docker start dbwait-mysql` 14 seconds later.

```text
18:13:41.283910840 tracker launched
18:13:55.278974302 starting mysql (10 s after launch)    [the script slept 10 s after its own start; MySQL started 14 s after launch]
18:13:57.929397910 end of wait (the line "Tracker shutdown signal handlers installed" was logged)
{"timestamp":"2026-12-01T18:13:57.549157Z","level":"WARN","target":"sqlx::pool::acquire","message":"acquired connection, but time to acquire exceeded slow threshold","aquired_after_secs":16.25587628,"slow_acquire_threshold_secs":2.0}
```

Conclusion: today the tracker waits (here 16.3 seconds) for a database that is still starting, through the same pool.
A shorter pool timeout without a separate startup wait would break this. Not measured: the tracker started with the
database down for more than 30 seconds (the source says it fails with `PoolTimedOut`).

### R7 - Frozen database (`docker pause`)

- Status: `DONE` (MySQL only)

Steps: a request warms the pool; `docker pause dbwait-mysql` at 18:05:07; requests; `docker unpause` at 18:05:42.

```text
udp announce:  announce: 30.004s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id: 86675e8f-6fd6-451b-acca-45458cb9a426)
http announce: [5.002297s http=408]
after unpause: announce: 0.036s action=1 ok len=20
```

Conclusion: a server that accepts and never answers gives the same 30 seconds on UDP and the same empty 408 on HTTP.

### R8 - Many waiting requests, and writes during the outage (MySQL)

- Status: `DONE`

Steps: `docker stop dbwait-mysql` at 18:03:07; a completed event for an in-memory torrent (started, then completed, by a
new peer); 120 simultaneous UDP announces for torrents not in memory, each from its own `udp.py` process with a 100
second client timeout; probes of in-memory requests; `docker start` after the flood.

```text
      6 announce: NO REPLY after Ns
    114 announce: Ns action=3 error=Internal tracker error: the announce could not be completed, try again later (request id: X)
```

Log: six lines `WARN UDP TRACKER ... Udp::run_udp_server::loop aborting request: (no finished tasks)`, 116 `ERROR response
error` lines (the 114 of the flood, at 18:03, plus the two of the R1 announce and scrape on the same tracker run, at
18:01 and 18:02; the log was counted before the later request of 18:05), and the listener errors:

```text
{"timestamp":"2026-12-01T18:03:37.117048Z","level":"ERROR","target":"torrust_tracker_core::statistics::event::handler","message":"Failed to increase number of downloads for the torrent",...,"error":"ConnectionError { source: PoolTimedOut, driver: MySQL }"}
{"timestamp":"2026-12-01T18:04:07.118631Z","level":"ERROR","target":"torrust_tracker_core::statistics::event::handler","message":"Failed to increase global number of downloads","error":"ConnectionError { source: PoolTimedOut, driver: MySQL }"}
```

After the restart:

```text
torrents:  1  3b245504cf5f11bbdbe1201cea6a6bf45aee1bc1  completed = 2
torrent_aggregate_metrics: torrents_downloads_total = 2
REST stats: {'completed': 3, 'completed_in_session': 3, 'completed_persisted': 2, 'completed_persisted_enabled': True}
```

In the earlier MySQL outage (stopped 18:00:55, started 18:02:44) a completion made at 18:02:33, 11 seconds before the
start, behaved differently: its write waited in the pool, was applied after the restart, and the persisted count went
from 1 to 2 (log line `WARN sqlx::pool::acquire ... aquired_after_secs: 16.26`).

Conclusion: 6 of 120 requests got no reply (the UDP server aborts the oldest of 50 active requests). A completion made
during an outage longer than the pool timeout is lost with an `ERROR` and no retry. Both are outside this issue.

### R9 - Which requests need the database (code trace)

Read by a subagent of the investigating session and spot-checked against the measurements. All paths under
`packages/`.

| Entry point | Database use | Inline wait? | Condition |
| --- | --- | --- | --- |
| HTTP and UDP announce | `load_torrent_downloads` via `AnnounceHandler::load_downloads_metric_if_needed` (`tracker-core/src/announce_handler.rs`) | Yes | `persistent_torrent_completed_stat` and the torrent is not in memory |
| HTTP and UDP scrape | `load_torrents_downloads` via `ScrapeHandler::handle_scrape` (`tracker-core/src/scrape_handler.rs`) | Yes | same, for the hashes absent from memory |
| `event=completed` | `increase_downloads_for_torrent`, `increase_global_downloads` in a background listener (`tracker-core/src/statistics/event/handler.rs`) | No (event broadcast, capacity 65536, one sequential listener) | `persistent_torrent_completed_stat` |
| REST key add, generate, delete, reload | `add_key_to_keys`, `remove_key_from_keys`, `load_keys` | Yes, database first, then memory | `core.private` |
| REST whitelist add, remove, reload | `add_info_hash_to_whitelist`, `remove_info_hash_from_whitelist`, `load_whitelist` | Yes, database first, then memory | `core.listed` |
| Startup | `create_database_tables`, `load_keys`, `load_whitelist`, `load_global_downloads` | Yes | configured database; private, listed, persistent flags |
| Key check, whitelist check | none (in memory) | No | |
| Health check, REST stats and torrents | none | No | |

Other facts: `TorrentsManager::load_torrents_from_database` has no production caller; no periodic job writes the
database; the HTTP tracker and the REST API have a 5 second `TimeoutLayer`; the UDP server has no per-request timeout
and keeps at most 50 active requests (`udp-server/src/server/request_buffer.rs`).

## Part 2 - Recheck after the fix

Empty until the implementation. Sections V1 to V9 repeat M1 to M9 of the specification on the final build and name the
commit subject they ran on.

### V1 to V9

- Status: `TODO`

## Failures and Follow-up

- One mistake during the reproduction, recorded for honesty: after the MySQL run the investigating session stopped its
  tracker with a name-wide `pkill`, which the maintainer's session rules forbid; every later stop used the recorded PID.
  It does not affect the measurements.

---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3451-running-query-time-bound/ISSUE.md
last-updated-utc: "2026-12-31 09:54"
---

<!-- cspell:ignore innodb -->

# Manual Verification Evidence

## Purpose

Record the reproduction before the fix, and later the like-for-like recheck, of a running database statement that has
no time bound.

Reproduction outcome: **Reproduced**.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-28, 12:16 to 12:21 (R1 to R4) and 13:26 to 13:28 (R5)
- Artifact under test: `torrust-tracker` debug build (`cargo build --bin torrust-tracker`) of `develop` at
  `bd4d189bf`, unchanged, `rustc 1.100.1` (stable Rust toolchain)
- Operating system: Linux 7.0.0-56-generic, Docker containers `mysql:8.0` and `postgres:16`
- Containers:
  - `docker run -d --name q3b-mysql -e MYSQL_ROOT_PASSWORD=test -e MYSQL_DATABASE=torrust_tracker -e MYSQL_ROOT_HOST=% -p 127.0.0.1:43316:3306 mysql:8.0`
  - `docker run -d --name q3b-pg -e POSTGRES_PASSWORD=test -e POSTGRES_DB=torrust_tracker -p 127.0.0.1:45442:5432 postgres:16`
- UDP client: [`udp.py`](../3121-db-unreachable-request-wait/evidence/udp.py) of #3121
  (`udp.py <host> <port> <announce|scrape> <info-hash-hex> <event> <timeout>`)
- Tracker configuration (MySQL run). The PostgreSQL run differs only in `[core.database]`: driver `postgresql`, port
  `45442`, user `postgres`. The tracker was started with `TORRUST_TRACKER_CONFIG_TOML_PATH` pointing to it.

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
port = 43316
user = "root"
password = "test"
database = "torrust_tracker"

[core.tracker_policy]
persistent_torrent_completed_stat = true

[[udp_trackers]]
bind_address = "127.0.0.1:46979"

[[http_trackers]]
bind_address = "127.0.0.1:47080"

[http_api]
bind_address = "127.0.0.1:41222"

[http_api.access_tokens]
admin = "MyAccessToken"

[health_check_api]
bind_address = "127.0.0.1:41323"
```

This file loaded at `bd4d189bf`, where the reproduction ran. Since #3356 the configuration of a `mysql` or `postgresql`
database must also have a `[core.database.tls]` table with a `mode`, so this file no longer loads on `develop`. The
recheck adds:

```toml
[core.database.tls]
mode = "preferred"
```

`preferred` matches what the drivers did in this run: at `bd4d189bf` they set no TLS mode, and `preferred` is the
`sqlx` 0.8.6 default of both engines (`MySqlSslMode::Preferred`, `PgSslMode::Prefer`).

- Lock on MySQL, held by a second session for `<n>` seconds:
  `LOCK TABLES torrents WRITE; SELECT SLEEP(<n>); UNLOCK TABLES;`
- Lock on PostgreSQL:
  `BEGIN; LOCK TABLE torrents IN ACCESS EXCLUSIVE MODE; SELECT pg_sleep(<n>); COMMIT;`
- HTTP announce, `<ih>` being a 20 byte info hash:
  `curl "http://127.0.0.1:47080/announce?info_hash=<ih>&peer_id=-qB0000-abcdefghijkl&port=51413&uploaded=0&downloaded=0&left=0&compact=1"`

Each block below is the output of one sequential script run per database; the lines that start with `##` are the steps,
with the UTC time they started. The UDP request for torrent `bb` ran in the background while the HTTP announce and the
in-memory announce ran.

## Part 1 - Reproduction before the fix

### R1 - One unanswered statement, MySQL

- Goal: time UDP and HTTP requests whose statement does not get an answer.
- Initial state: tracker running, torrent `aa` in memory, `torrents` table then locked for 60 seconds.
- Status: `DONE`

```text
## 12:16:25.920 baseline: UDP announce, torrent aa..., no lock
connect: 0.000s action=0
announce: 0.001s action=1 ok len=20
## 12:16:25.944 lock torrents for 60s
## 12:16:27.952 UDP announce, torrent bb... not in memory, client waits 40s
## 12:16:28.959 HTTP announce, torrent cc... not in memory
http=408 time=5.001857s bytes=0
## 12:16:33.980 UDP announce, torrent aa... in memory
connect: 0.000s action=0
announce: 0.000s action=1 ok len=20
## 12:16:33.996 server process list after the HTTP 408
time  state  info
7  Waiting for table metadata lock  SELECT completed FROM torrents WHERE info_hash =
6  Waiting for table metadata lock  SELECT completed FROM torrents WHERE info_hash =
## 12:17:08.152 UDP bb result:
connect: 0.000s action=0
announce: NO REPLY after 40.039s
```

The process list columns are seconds waiting, state and statement: the two rows are the UDP request and the HTTP request
that had already received its `408`.

### R2 - Pool full of unanswered statements, MySQL

- Goal: see what happens to further requests.
- Initial state: tracker running after R1; `torrents` locked for 45 seconds; 12 UDP announces for new torrents sent at
  once. The listing shows the reply line of each.
- Status: `DONE`

```text
## 12:17:30.309 after the lock: UDP announce torrent dd...
connect: 0.000s action=0
announce: 0.001s action=1 ok len=20
## 12:17:30.857 pool: lock 45s, 12 parallel UDP announces for new torrents
## 12:17:42.192 statements waiting on the server:
10
## 12:18:27.227 replies:
announce: 30.001s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id ...)
announce: 30.002s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id ...)
announce: 42.890s action=1 ok len=20
announce: 42.890s action=1 ok len=20
announce: 42.899s action=1 ok len=20
announce: 42.926s action=1 ok len=20
announce: 42.947s action=1 ok len=20
announce: 42.953s action=1 ok len=20
announce: 42.953s action=1 ok len=20
announce: 42.960s action=1 ok len=20
announce: 42.963s action=1 ok len=20
announce: 42.964s action=1 ok len=20
```

One of the two `ERROR` lines of the tracker log (they belong to the 2 requests that found no free connection; the 10
requests with a waiting statement logged no error):

```text
{"timestamp":"2026-12-28T12:18:02.278089Z","level":"ERROR","kind":"log","target":"UDP TRACKER","message":"response error","error":"tracker announce error: Tracker core announce error: Database error: Failed to connect to MySQL database: pool timed out while waiting for an open connection","client_socket_addr":"127.0.0.1:48669","server_socket_addr":"127.0.0.1:46979","service_binding":"udp://127.0.0.1:46979","request_id":"f1707409-f056-4a69-9ccf-89542abd64c5","transaction_id":"4660"}
```

### R3 - The same on PostgreSQL

- Status: `DONE`

The process list columns are seconds waiting, wait event type, wait event and statement.

```text
## 12:18:36.592 baseline: UDP announce, torrent aa..., no lock
connect: 0.000s action=0
announce: 0.001s action=1 ok len=20
## 12:18:36.608 lock torrents for 60s
## 12:18:38.612 UDP announce, torrent bb... not in memory, client waits 40s
## 12:18:39.618 HTTP announce, torrent cc... not in memory
http=408 time=5.001657s bytes=0
## 12:18:44.636 UDP announce, torrent aa... in memory
connect: 0.000s action=0
announce: 0.000s action=1 ok len=20
## 12:18:44.656 server process list after the HTTP 408
5|Lock|relation|SELECT completed FROM torrents WHERE info_hash =
6|Lock|relation|SELECT completed FROM torrents WHERE info_hash =
## 12:19:18.669 UDP bb result:
connect: 0.000s action=0
announce: NO REPLY after 40.040s
## 12:19:40.675 after the lock: UDP announce torrent dd...
connect: 0.000s action=0
announce: 0.001s action=1 ok len=20
## 12:19:40.692 pool: lock 45s, 12 parallel UDP announces for new torrents
## 12:19:52.712 statements waiting on the server:
10
## 12:20:37.794 replies:
announce: 30.001s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id ...)
announce: 30.002s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id ...)
announce: 43.101s action=1 ok len=20
announce: 43.101s action=1 ok len=20
announce: 43.102s action=1 ok len=20
announce: 43.102s action=1 ok len=20
announce: 43.104s action=1 ok len=20
announce: 43.105s action=1 ok len=20
announce: 43.105s action=1 ok len=20
announce: 43.106s action=1 ok len=20
announce: 43.106s action=1 ok len=20
announce: 43.107s action=1 ok len=20
```

```text
{"timestamp":"2026-12-28T12:20:12.717078Z","level":"ERROR","kind":"log","target":"UDP TRACKER","message":"response error","error":"tracker announce error: Tracker core announce error: Database error: Failed to connect to PostgreSQL database: pool timed out while waiting for an open connection","client_socket_addr":"127.0.0.1:46685","server_socket_addr":"127.0.0.1:46979","service_binding":"udp://127.0.0.1:46979","request_id":"5f857524-6e89-4cc1-bacc-efcedb212177","transaction_id":"4660"}
```

### R4 - A database-side limit does not fire on a frozen server (MySQL)

- Goal: check whether a statement limit set on the server is enough.
- Initial state: `torrents` locked by a second session.
- Status: `DONE`

Steps: a client ran
`SET SESSION max_execution_time=3000; SELECT completed FROM torrents WHERE info_hash='x';` under `timeout 20`, and
`docker pause q3b-mysql` ran one second later (12:20:40).

```text
client exit=124 after 20s (124 = still waiting when timeout killed it)
```

Without the pause, the same limit interrupts this `SELECT` with `ERROR 3024 (HY000)` after 2 to 3 seconds (measured on
2026-12-02 with a limit of 2000 ms, on the same image).

### R5 - A statement abandoned by its caller keeps its pool slot (MySQL and PostgreSQL)

- Goal: observe what happens to the pooled connection when the tracker stops waiting for a statement. On `develop` the
  5 second timeout of the HTTP tracker does that, so it stands in for the deadline this issue adds. The 5 second timeout
  of the REST API and the UDP server, when it aborts the oldest of its 50 active requests, abandon a statement too; this
  run did not use them.
- Initial state: fresh containers as above (started 13:25), tracker running, `torrents` locked for 50 seconds; then 10
  HTTP announces for new torrents at once, and after they got their `408`, one UDP announce for another new torrent.
- Run on 2026-12-28, 13:26 to 13:28, same binary and configuration as R1 to R3.
- Status: `DONE`

MySQL:

```text
## 13:26:08.324 lock torrents for 50s
## 13:26:09.329 10 parallel HTTP announces for new torrents (each is cancelled by the 5 s HTTP timeout)
      1 http=408 time=5.001402s
      1 http=408 time=5.001403s
      1 http=408 time=5.001437s
      1 http=408 time=5.001473s
      1 http=408 time=5.002237s
      2 http=408 time=5.002239s
      1 http=408 time=5.003271s
      1 http=408 time=5.007399s
      1 http=408 time=5.007984s
## 13:26:17.345 statements still waiting on the server, 3 s after the tracker gave up on them: 10
## 13:26:17.361 UDP announce for a new torrent (client waits 60 s)
connect: 0.000s action=0
announce: 30.002s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id ...)
## 13:26:47.380 statements waiting on the server now: 10
## 13:27:02.397 after the lock was released: UDP announce for another new torrent
connect: 0.000s action=0
announce: 0.001s action=1 ok len=20
## 13:27:02.415 tracker WARN/ERROR lines:
      1 {"level":"ERROR","kind":"log","target":"UDP TRACKER","message":"response error","error":"tracker announce error: Tracker core announce error: Database error: Failed to connect to MySQL database: pool timed out while waiting for an open connection"
     10 {"level":"WARN","kind":"log","target":"sqlx::query","message":"slow statement: execution time exceeded alert threshold","summary":"SELECT completed FROM torrents …"
## 13:27:02.445 tracker stopped
```

PostgreSQL:

```text
## 13:27:07.453 lock torrents for 50s
## 13:27:08.459 10 parallel HTTP announces for new torrents (each is cancelled by the 5 s HTTP timeout)
      1 http=408 time=5.000384s
      1 http=408 time=5.000606s
      1 http=408 time=5.000918s
      1 http=408 time=5.000960s
      1 http=408 time=5.000989s
      1 http=408 time=5.001082s
      1 http=408 time=5.001220s
      1 http=408 time=5.001229s
      1 http=408 time=5.001289s
      1 http=408 time=5.001850s
## 13:27:16.478 statements still waiting on the server, 3 s after the tracker gave up on them: 10
## 13:27:16.559 UDP announce for a new torrent (client waits 60 s)
connect: 0.000s action=0
announce: 30.001s action=3 error=Internal tracker error: the announce could not be completed, try again later (request id ...)
## 13:27:46.577 statements waiting on the server now: 10
## 13:28:01.644 after the lock was released: UDP announce for another new torrent
connect: 0.000s action=0
announce: 0.001s action=1 ok len=20
## 13:28:01.660 tracker WARN/ERROR lines:
      1 {"level":"ERROR","kind":"log","target":"UDP TRACKER","message":"response error","error":"tracker announce error: Tracker core announce error: Database error: Failed to connect to PostgreSQL database: pool timed out while waiting for an open connection"
     10 {"level":"WARN","kind":"log","target":"sqlx::query","message":"slow statement: execution time exceeded alert threshold","summary":"SELECT completed FROM torrents …"
## 13:28:01.676 tracker stopped
```

The 10 statements were still waiting on the server after the tracker had answered `408`, and the eleventh request did not
add a statement: it found no free connection and failed at the 30 second acquire timeout. After the lock was released
the next request succeeded at once.

### Earlier measurements of database-side limits (2026-12-02, same images, database clients only)

| Setting                                        | Statement waiting for a table lock | Result                                             |
| ---------------------------------------------- | ---------------------------------- | -------------------------------------------------- |
| MySQL `SET SESSION max_execution_time=2000`    | `SELECT`                           | interrupted after 2.0 s (`ERROR 3024`)             |
| MySQL `SET SESSION max_execution_time=2000`    | `INSERT ... ON DUPLICATE KEY`      | not interrupted, waited the 14 s of the lock       |
| MySQL `SET SESSION lock_wait_timeout=2`        | `INSERT ... ON DUPLICATE KEY`      | failed after 2.0 s (`ERROR 1205`)                  |
| PostgreSQL `SET statement_timeout='2s'`        | `SELECT` and `INSERT`              | cancelled after 2.0 s                              |

MySQL global defaults read in the same run: `lock_wait_timeout` 31536000, `innodb_lock_wait_timeout` 50,
`max_execution_time` 0.

## Part 2 - Verification after the fix

Not run yet: scenarios M1 to M7 of the specification.

## Failures and Follow-up

None.

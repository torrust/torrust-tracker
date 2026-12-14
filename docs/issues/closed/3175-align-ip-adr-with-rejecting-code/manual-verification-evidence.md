---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3175-align-ip-adr-with-rejecting-code/ISSUE.md
last-updated-utc: "2026-12-14 10:50"
---

<!-- cspell:ignore badpercent hexbyte ipquery peerslee parametere literale disablede -->

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the completed behavior. This is
evidence from commands or interactions actually performed against the artifact;
do not invent commands, output, logs, or results.

This file holds the reproduction the `fix-bug` skill asks for before the spec is
reviewed (V1). The recheck of scenarios M1a and M1b after the code change is the
section R1 below; the final recheck, R2, follows the ADR amendment (T2).
The red and green runs of the regression tests, with the review of the tests'
design, are the section RT1 below.

## Preserving Verification Artifacts

`.tmp/` and other git-ignored paths are not part of the repository, so a path
there is not evidence once the run ends. The configuration, the script and the
responses of V1 are embedded below.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-03, tracker started at 14:22:02.987, announces
  from 14:22:37.852 to 14:22:37.966, tracker stopped with `SIGINT` at 14:22:42.360.
- Artifact under test: the `torrust-tracker` binary built from the draft-spec
  branch of PR #3142 at the commit
  `docs(issues): draft spec to align the announce ip ADR with the code`. That
  commit adds only this spec, so the tracker code is that of its base on
  `develop`, `7db78c6a5`.
- Operating system / environment: Linux 7.0.0-44-generic, rustc 1.100.0.
- Prerequisites and setup performed: `cargo build --bin torrust-tracker` (exit 0).

## Verification Processes

### V1 - Reproduction: announce with each kind of `ip` value

- Goal: observe what the tracker does with a DNS name, an empty `ip=`, an
  invalid value, bad percent encoding and an IP literal, with the default policy
  and with `use_ip_from_query_string = true`, and compare it with the `ip` ADR
  ("Non-IP values (including DNS names) are silently ignored").
- Initial state: fresh SQLite database under `.tmp/ip-repro/`; two HTTP
  trackers on loopback, one per policy; the REST API to read the stored peers.
- Status: `DONE`

#### Steps Performed

1. Wrote this configuration to `.tmp/ip-repro/tracker.toml`:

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
   driver = "sqlite3"
   path = "./.tmp/ip-repro/sqlite3.db"

   # Default policy: use_ip_from_query_string = false
   [[http_trackers]]
   bind_address = "127.0.0.1:17070"

   # Override enabled
   [[http_trackers]]
   bind_address = "127.0.0.1:17071"
   use_ip_from_query_string = true

   [http_api]
   bind_address = "127.0.0.1:11212"

   [http_api.access_tokens]
   admin = "MyAccessToken"
   ```

   The API token is the one of the default development configuration.

2. Started the tracker in the background (14:22:02.987):

   ```bash
   ./target/debug/torrust-tracker --config-toml-path "$PWD/.tmp/ip-repro/tracker.toml" 2> .tmp/ip-repro/tracker.log
   ```

   The log reported `Started on: http://127.0.0.1:17070`, `http://127.0.0.1:17071`
   and `http://127.0.0.1:11212`.

3. After the three listeners were reported, ran `bash .tmp/ip-repro/run.sh`, which sends each
   announce in turn with `curl` and, for each accepted one, reads the stored peer with the REST
   API. Each step prints its start and end time. The script as run:

   ```bash
   #!/usr/bin/env bash
   # Sequential announces; each step stamped before and after.
   set -u
   announce() { # label port hexbyte ipquery
     local label=$1 port=$2 b=$3 ipq=$4
     local ih="%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}%${b}"
     local url="http://127.0.0.1:${port}/announce?info_hash=${ih}&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0${ipq}"
     echo "### ${label}"
     echo "start: $(date -u +%T.%3N)"
     echo "\$ curl -s '${url}'"
     curl -s "$url"; echo
     echo "end:   $(date -u +%T.%3N)"
   }
   peers() { # hex40
     echo "\$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/$1?token=***' | jq -c '.peers[] | {peer_addr}'"
     curl -s "http://127.0.0.1:11212/api/v1/torrent/$1?token=MyAccessToken" | jq -c '.peers[]? | {peer_addr}'
     echo "end:   $(date -u +%T.%3N)"
   }
   announce "A1 default policy (port 17070), ip absent" 17070 a1 ""
   peers a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1
   announce "A2 default policy, ip= (empty)" 17070 a2 "&ip="
   peers a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2a2
   announce "A3 default policy, ip=localhost (DNS name)" 17070 a3 "&ip=localhost"
   announce "A4 default policy, ip=example.com (DNS name)" 17070 a4 "&ip=example.com"
   announce "A5 default policy, ip=999.999.999.999 (invalid)" 17070 a5 "&ip=999.999.999.999"
   announce "A6 default policy, ip=%ZZ (bad percent encoding)" 17070 a6 "&ip=%ZZ"
   announce "A7 default policy, ip=192.0.2.1 (literal)" 17070 a7 "&ip=192.0.2.1"
   announce "B1 override on (port 17071), ip= (empty)" 17071 b1 "&ip="
   peers b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1
   announce "B2 override on, ip=localhost (DNS name)" 17071 b2 "&ip=localhost"
   announce "B3 override on, ip=999.999.999.999 (invalid)" 17071 b3 "&ip=999.999.999.999"
   announce "B4 override on, ip=192.0.2.1 (literal)" 17071 b4 "&ip=192.0.2.1"
   peers b4b4b4b4b4b4b4b4b4b4b4b4b4b4b4b4b4b4b4b4
   ```

4. Stopped the tracker with `kill -INT` on its PID (14:22:42.360).

#### Observed Result

Responses as printed by `curl` (bencoded) and the stored peer as read from
`/api/v1/torrent/<info hash>`:

| Step | Tracker (policy)        | `ip` query part          | Response                                                                            | Stored peer         | Time (start-end)          |
| ---- | ----------------------- | ------------------------ | ----------------------------------------------------------------------------------- | ------------------- | ------------------------- |
| A1   | 17070 (default, off)    | absent                   | `d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee`       | `127.0.0.1:17000`   | 14:22:37.852-37.874       |
| A2   | 17070 (default, off)    | `&ip=`                   | `d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee`       | `127.0.0.1:17000`   | 14:22:37.876-37.887       |
| A3   | 17070 (default, off)    | `&ip=localhost`          | `d14:failure reason57:DNS names are not supported for the announce ip parametere`   | not read            | 14:22:37.889-37.895       |
| A4   | 17070 (default, off)    | `&ip=example.com`        | `d14:failure reason57:DNS names are not supported for the announce ip parametere`   | not read            | 14:22:37.897-37.903       |
| A5   | 17070 (default, off)    | `&ip=999.999.999.999`    | `d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale`   | not read            | 14:22:37.905-37.911       |
| A6   | 17070 (default, off)    | `&ip=%ZZ`                | `d14:failure reason76:Invalid announce request: malformed percent encoding or invalid UTF-8 for ipe` | not read | 14:22:37.913-37.918 |
| A7   | 17070 (default, off)    | `&ip=192.0.2.1`          | `d14:failure reason37:Client-supplied peer IPs are disablede`                       | not read            | 14:22:37.920-37.925       |
| B1   | 17071 (override on)     | `&ip=`                   | `d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee`       | `127.0.0.1:17000`   | 14:22:37.927-37.938       |
| B2   | 17071 (override on)     | `&ip=localhost`          | `d14:failure reason57:DNS names are not supported for the announce ip parametere`   | not read            | 14:22:37.940-37.946       |
| B3   | 17071 (override on)     | `&ip=999.999.999.999`    | `d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale`   | not read            | 14:22:37.947-37.953       |
| B4   | 17071 (override on)     | `&ip=192.0.2.1`          | `d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee`       | `192.0.2.1:17000`   | 14:22:37.955-37.966       |

The client connected over loopback and the configuration sets no
`network.external_ip`, so the resolved client address is `127.0.0.1`.

#### Conclusion

**Reproduced.** The ADR says a non-IP value is silently ignored and the tracker
falls back to the connection IP. The running tracker instead rejects a DNS name
(A3, A4, B2) and an invalid value (A5, B3) with distinct failure reasons, under
both policies, and rejects malformed percent encoding (A6). An absent `ip` and an
empty `ip=` fall back to the resolved client address (A1, A2, B1). A valid literal
is rejected with the default policy (A7) and stored with the override on (B4).
Every row matches the behavior table in the spec's Background.

Coverage: the override-enabled tracker (port 17071) received only the empty
`ip=`, `ip=localhost`, `ip=999.999.999.999` and `ip=192.0.2.1` (B1 to B4). An
absent `ip` and `ip=%ZZ` were sent only to the default tracker (A1, A6) and were
not reproduced with `use_ip_from_query_string = true`; scenario M1b of the spec
ran them for the first time in R1. `ip=example.com` was also sent
only to the default tracker (A4): the DNS name rejected under both policies is
`ip=localhost` (A3, B2). Each step used its own info hash (hex byte `a1` to
`a7`, `b1` to `b4`), so no step announced to a torrent that an earlier step had
stored a peer in; all steps used the same `peer_id` and port. The stored peers
were read only after the accepted steps (A1, A2, B1, B4): for the rejected
steps the table says "not read", so V1 does not show that a rejected announce
stored no peer.

## Recheck after the change

### R1 - M1a and M1b: announce with each kind of `ip` value

- Goal: observe the agreed behavior of the spec's Decision section after the
  empty-`ip=` rejection (T6) and the doc changes, under both policies, and
  check for every case, rejected ones included, that its own torrent holds no
  peer.
- Date and time (UTC): 2026-12-11, one tracker process, announces from
  13:16:09.350 to 13:16:09.972, tracker stopped with `SIGINT` right after.
- Artifact under test: the `torrust-tracker` binary built with
  `cargo build --bin torrust-tracker` (exit 0) from the implementation branch
  at the commit `docs(http): state the current handling of the announce ip
  parameter`, on top of the commit that rejects the empty `ip=`.
- Operating system / environment: Linux 7.0.0-44-generic, same configuration
  as V1 apart from the database path (a fresh SQLite database, deleted before
  the run). R1 did not record its toolchain when it ran; the toolchain of this
  worktree, printed on the same day for RT1 below, is `rustc 1.100.1` and
  `cargo 1.100.1`.
- Status: `DONE`

#### Steps Performed

1. Configuration (`.tmp/ip-recheck/tracker.toml`; ports 17070 default policy,
   17071 override on):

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
   driver = "sqlite3"
   path = "./.tmp/ip-recheck/sqlite3.db"

   # Default policy: use_ip_from_query_string = false
   [[http_trackers]]
   bind_address = "127.0.0.1:17070"

   # Override enabled
   [[http_trackers]]
   bind_address = "127.0.0.1:17071"
   use_ip_from_query_string = true

   [http_api]
   bind_address = "127.0.0.1:11212"

   [http_api.access_tokens]
   admin = "MyAccessToken"
   ```

2. Started `./target/debug/torrust-tracker --config-toml-path
   "$PWD/.tmp/ip-recheck/tracker.toml"`; the log reported the HTTP trackers on
   `17070` and `17071`, the API on `11212`.

3. Ran the script below. Each case has its own `info_hash` (`c1` to `c6` for
   M1a, `d1` to `d6` for M1b), so no case reads a torrent that an earlier
   accepted case stored a peer in; after each case it prints the raw API
   response for that case's torrent.

   ```bash
   #!/usr/bin/env bash
   # One info hash per case; the stored peers of every case are read after it.
   set -u
   case_() { # label port hexbyte ipquery
     local label=$1 port=$2 b=$3 ipq=$4 ih=""
     for _ in $(seq 20); do ih+="%${b}"; done
     local hex; hex=$(printf "${b}%.0s" $(seq 20))
     local url="http://127.0.0.1:${port}/announce?info_hash=${ih}&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0${ipq}"
     echo "### ${label}"
     echo "start: $(date -u +%T.%3N)"
     echo "\$ curl -s '${url}'"
     curl -s "$url"; echo
     echo "\$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/${hex}?token=***'"
     curl -s "http://127.0.0.1:11212/api/v1/torrent/${hex}?token=MyAccessToken"; echo
     echo "end:   $(date -u +%T.%3N)"
   }
   i=0
   for spec in "17070 M1a" "17071 M1b"; do
     set -- $spec; port=$1; m=$2
     n=0
     for pair in "absent|" "empty|&ip=" "localhost|&ip=localhost" "invalid|&ip=999.999.999.999" "badpercent|&ip=%ZZ" "literal|&ip=192.0.2.1"; do
       n=$((n+1)); b=$(printf '%02x' $((0xc0 + (port-17070)*16 + n)))
       case_ "$m ${pair%%|*}" "$port" "$b" "${pair#*|}"
     done
   done
   ```

#### Observed Result

The API answers `"torrent not known"` for a torrent that has no entry, and the
torrent object with its `peers` otherwise. All cases ran in one tracker
process, so `"torrent not known"` means that no announce of that case stored a
peer.

| Case | `ip` query part       | M1a, default policy (port 17070)                                                     | M1b, override on (port 17071)                                                        |
| ---- | --------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------ |
| 1    | absent                | accepted, stored peer `127.0.0.1:17000`                                              | accepted, stored peer `127.0.0.1:17000`                                              |
| 2    | `&ip=` (empty)        | `The announce ip parameter must be an IPv4 or IPv6 literal`; `torrent not known`      | `The announce ip parameter must be an IPv4 or IPv6 literal`; `torrent not known`      |
| 3    | `&ip=localhost`       | `DNS names are not supported for the announce ip parameter`; `torrent not known`      | `DNS names are not supported for the announce ip parameter`; `torrent not known`      |
| 4    | `&ip=999.999.999.999` | `The announce ip parameter must be an IPv4 or IPv6 literal`; `torrent not known`      | `The announce ip parameter must be an IPv4 or IPv6 literal`; `torrent not known`      |
| 5    | `&ip=%ZZ`             | `Invalid announce request: malformed percent encoding or invalid UTF-8 for ip`; `torrent not known` | same failure reason; `torrent not known`                          |
| 6    | `&ip=192.0.2.1`       | `Client-supplied peer IPs are disabled`; `torrent not known`                          | accepted, stored peer `192.0.2.1:17000`                                               |

The stored peers quoted above are the `peer_addr` fields of the API responses
below. Raw output of the run, as the script printed it (the API token is
masked by the script itself):

```text
### M1a absent
start: 13:16:09.350
$ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0'
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1?token=***'
{"info_hash":"c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1","seeders":1,"completed":0,"leechers":0,"peers":[{"peer_id":{"id":"0x2d71423030303030303030303030303030303031","client":null},"peer_addr":"127.0.0.1:17000","updated":1796994969359,"updated_milliseconds_ago":1796994969359,"updated_at_ms":1796994969359,"uploaded":0,"downloaded":0,"left":0,"event":"None"}]}
end:   13:16:09.373
### M1a empty
start: 13:16:09.388
$ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip='
d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2?token=***'
"torrent not known"
end:   13:16:09.416
### M1a localhost
start: 13:16:09.436
$ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=localhost'
d14:failure reason57:DNS names are not supported for the announce ip parametere
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3?token=***'
"torrent not known"
end:   13:16:09.463
### M1a invalid
start: 13:16:09.479
$ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=999.999.999.999'
d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4?token=***'
"torrent not known"
end:   13:16:09.529
### M1a badpercent
start: 13:16:09.546
$ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=%ZZ'
d14:failure reason76:Invalid announce request: malformed percent encoding or invalid UTF-8 for ipe
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5?token=***'
"torrent not known"
end:   13:16:09.586
### M1a literal
start: 13:16:09.603
$ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=192.0.2.1'
d14:failure reason37:Client-supplied peer IPs are disablede
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6?token=***'
"torrent not known"
end:   13:16:09.641
### M1b absent
start: 13:16:09.670
$ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0'
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1?token=***'
{"info_hash":"d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1","seeders":1,"completed":0,"leechers":0,"peers":[{"peer_id":{"id":"0x2d71423030303030303030303030303030303031","client":null},"peer_addr":"127.0.0.1:17000","updated":1796994969684,"updated_milliseconds_ago":1796994969684,"updated_at_ms":1796994969684,"uploaded":0,"downloaded":0,"left":0,"event":"None"}]}
end:   13:16:09.710
### M1b empty
start: 13:16:09.739
$ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip='
d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2?token=***'
"torrent not known"
end:   13:16:09.767
### M1b localhost
start: 13:16:09.789
$ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=localhost'
d14:failure reason57:DNS names are not supported for the announce ip parametere
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3?token=***'
"torrent not known"
end:   13:16:09.813
### M1b invalid
start: 13:16:09.829
$ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=999.999.999.999'
d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4?token=***'
"torrent not known"
end:   13:16:09.865
### M1b badpercent
start: 13:16:09.880
$ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=%ZZ'
d14:failure reason76:Invalid announce request: malformed percent encoding or invalid UTF-8 for ipe
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5?token=***'
"torrent not known"
end:   13:16:09.909
### M1b literal
start: 13:16:09.926
$ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=192.0.2.1'
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
$ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6?token=***'
{"info_hash":"d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6","seeders":1,"completed":0,"leechers":0,"peers":[{"peer_id":{"id":"0x2d71423030303030303030303030303030303031","client":null},"peer_addr":"192.0.2.1:17000","updated":1796994969940,"updated_milliseconds_ago":1796994969940,"updated_at_ms":1796994969940,"uploaded":0,"downloaded":0,"left":0,"event":"None"}]}
end:   13:16:09.972
```

#### Conclusion

**Matches the expected results of M1a and M1b.** The empty `ip=` that V1 saw
accepted under both policies (A2, B1) is now rejected under both (case 2) with
the failure reason the spec names, and its torrent holds no peer. The absent
`ip` and `ip=%ZZ` with the override on (M1b cases 1 and 5), which V1 did not
send there, behave as in M1a. Every other row is unchanged from V1.

Limit: this run happened before the ADR amendment (T2), which changes no code. The spec
repeats M1a and M1b as R2 after T2 lands, as the final recheck; R1 is the recheck of the code
change. The stored peers were read from one process, right after each announce;
a rejected announce is shown to have stored no peer for its own torrent only.

## Regression Test Runs

### RT1 - Red and green runs of the regression tests

- Goal: show that the tests the fix of the empty `ip=` added or changed fail
  without the production change and pass with it, as the `fix-bug` skill
  asks: the unit test
  `it_should_reject_an_empty_peer_ip_under_any_override_policy` (both cases)
  and, among the contract tests that match `peer_ip`, the empty row of
  `it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters`
  and `it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled`.
- Date and time (UTC): 2026-12-11, red run from 18:26:03 to 18:26:08, green
  run from 18:26:18 to 18:26:21.
- Artifact under test: the implementation branch at the commit
  `docs(issues): [#3175] mark T3 done after the maintainer's review of the added test`.
- Operating system / environment: Linux 7.0.0-44-generic; toolchain:

  ```text
  rustc 1.100.1 (20ddd0171 2026-11-25)
  cargo 1.100.1 (3acc79c0c 2026-11-05)
  ```

- Status: `DONE`

#### Steps Performed

1. Red: in `select_peer_ip_with_policy`
   (`packages/http-core/src/services/announce.rs`) reverted only the
   production change, so that `PeerIp::Absent | PeerIp::Empty` select the
   resolved client address again and only `PeerIp::Invalid` returns
   `PeerIpInvalid`. `git diff` showed those two lines and nothing else.
2. Ran `cargo test -p torrust-tracker-http-core it_should_reject_an_empty_peer_ip_under_any_override_policy`
   and `cargo test -p torrust-tracker-axum-http-server peer_ip`.
3. Restored the file with `git checkout -- packages/http-core/src/services/announce.rs`;
   `git status --short` printed nothing and the file was byte-identical
   (`cmp`) to a copy taken before step 1.
4. Green: ran the same two commands on the restored tree.

Each command's output is below as printed, followed by its exit code; the
absolute path of the worktree is replaced by `<worktree>`.

#### Observed Result

Red, unit test:

```text
   Compiling torrust-tracker-configuration v3.0.0 (<worktree>/packages/configuration)
   Compiling torrust-tracker-core v0.1.0 (<worktree>/packages/tracker-core)
   Compiling torrust-tracker-test-helpers v3.0.0 (<worktree>/packages/test-helpers)
   Compiling torrust-tracker-http-core v0.1.0 (<worktree>/packages/http-core)
    Finished `test` profile [optimized + debuginfo] target(s) in 2.29s
     Running unittests src/lib.rs (target/debug/build/torrust-tracker-http-core/50f12e56318041eb/out/torrust_tracker_http_core-50f12e56318041eb)

running 2 tests
test services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_1_overrides_enabled ... FAILED
test services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_2_overrides_disabled ... FAILED

failures:

---- services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_1_overrides_enabled stdout ----

thread 'services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_1_overrides_enabled' (3754073) panicked at packages/http-core/src/services/announce.rs:781:9:
unexpected result: Ok(127.0.0.1)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_2_overrides_disabled stdout ----

thread 'services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_2_overrides_disabled' (3754074) panicked at packages/http-core/src/services/announce.rs:781:9:
unexpected result: Ok(127.0.0.1)


failures:
    services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_1_overrides_enabled
    services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_2_overrides_disabled

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 198 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p torrust-tracker-http-core --lib`
exit 101
```

Red, contract tests:

```text
   Compiling torrust-tracker-configuration v3.0.0 (<worktree>/packages/configuration)
   Compiling torrust-tracker-core v0.1.0 (<worktree>/packages/tracker-core)
   Compiling torrust-tracker-axum-server v0.1.0 (<worktree>/packages/axum-server)
   Compiling torrust-tracker-test-helpers v3.0.0 (<worktree>/packages/test-helpers)
   Compiling torrust-tracker-http-core v0.1.0 (<worktree>/packages/http-core)
   Compiling torrust-tracker-axum-http-server v0.1.0 (<worktree>/packages/axum-http-server)
    Finished `test` profile [optimized + debuginfo] target(s) in 2.29s
     Running unittests src/lib.rs (target/debug/build/torrust-tracker-axum-http-server/2e383d3f454f4763/out/torrust_tracker_axum_http_server-2e383d3f454f4763)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 0.00s

     Running tests/database_failure.rs (target/debug/build/torrust-tracker-axum-http-server/e6792a7a12f583a1/out/database_failure-e6792a7a12f583a1)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s

     Running tests/integration.rs (target/debug/build/torrust-tracker-axum-http-server/b469fd863180da38/out/integration-b469fd863180da38)

running 6 tests
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters ... FAILED
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled ... FAILED
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_a_failure_response_for_a_non_empty_peer_ip_when_overrides_are_disabled ... ok
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_reject_a_valid_ipv4_peer_ip_when_overrides_are_disabled ... ok
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_reject_an_invalid_peer_ip_parameter ... ok
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_reject_a_valid_ipv6_peer_ip_when_overrides_are_disabled ... ok

failures:

---- server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters stdout ----

thread 'server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters' (3755650) panicked at packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs:323:9:
ip=
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled stdout ----

thread 'server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled' (3755649) panicked at packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs:147:5:
assertion failed: response_body.contains("The announce ip parameter must be an IPv4 or IPv6 literal")


failures:
    server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled
    server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters

test result: FAILED. 4 passed; 2 failed; 0 ignored; 0 measured; 72 filtered out; finished in 1.03s

error: test failed, to rerun pass `-p torrust-tracker-axum-http-server --test integration`
exit 101
```

Green, unit test:

```text
   Compiling torrust-tracker-http-core v0.1.0 (<worktree>/packages/http-core)
    Finished `test` profile [optimized + debuginfo] target(s) in 0.92s
     Running unittests src/lib.rs (target/debug/build/torrust-tracker-http-core/50f12e56318041eb/out/torrust_tracker_http_core-50f12e56318041eb)

running 2 tests
test services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_1_overrides_enabled ... ok
test services::announce::tests::it_should_reject_an_empty_peer_ip_under_any_override_policy::case_2_overrides_disabled ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 198 filtered out; finished in 0.00s

exit 0
```

Green, contract tests:

```text
   Compiling torrust-tracker-http-core v0.1.0 (<worktree>/packages/http-core)
   Compiling torrust-tracker-axum-http-server v0.1.0 (<worktree>/packages/axum-http-server)
    Finished `test` profile [optimized + debuginfo] target(s) in 1.30s
     Running unittests src/lib.rs (target/debug/build/torrust-tracker-axum-http-server/2e383d3f454f4763/out/torrust_tracker_axum_http_server-2e383d3f454f4763)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 54 filtered out; finished in 0.00s

     Running tests/database_failure.rs (target/debug/build/torrust-tracker-axum-http-server/e6792a7a12f583a1/out/database_failure-e6792a7a12f583a1)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s

     Running tests/integration.rs (target/debug/build/torrust-tracker-axum-http-server/b469fd863180da38/out/integration-b469fd863180da38)

running 6 tests
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_reject_an_invalid_peer_ip_parameter ... ok
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_a_failure_response_for_a_non_empty_peer_ip_when_overrides_are_disabled ... ok
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_reject_a_valid_ipv6_peer_ip_when_overrides_are_disabled ... ok
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::should_reject_a_valid_ipv4_peer_ip_when_overrides_are_disabled ... ok
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled ... ok
test server::v1::contract::for_all_config_modes::receiving_an_announce_request::it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 72 filtered out; finished in 1.03s

     Running tests/request_logging.rs (target/debug/build/torrust-tracker-axum-http-server/24ad5d3a8d165ffd/out/request_logging-24ad5d3a8d165ffd)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s

exit 0
```

#### Conclusion

**Red, then green.** With the production change reverted, both cases of the
unit test fail (`Ok(127.0.0.1)` instead of `PeerIpInvalid`), and the two
contract tests fail on the empty `ip=`
(`it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters`
panics with the message `ip=`, the label of its empty row). The other four
contract tests that match `peer_ip` pass in both runs: they do not depend on
the change. With the change restored, all of them pass.

### Test design review of the added and changed tests

A prose-first Arrange-Act-Assert review of the two tests, done in this review
round of PR #3232 by reading the code at the commit above; neither test was
changed by it.

- `it_should_reject_an_empty_peer_ip_under_any_override_policy`
  (`packages/http-core/src/services/announce.rs`). Arrange: a request whose
  `ip` is `PeerIp::Empty`; every other field comes from
  `sample_announce_request()`, which owns only incidental values. Act: the
  production call `AnnounceService::select_peer_ip_with_policy` with the
  policy of the case and a loopback connection address. Assert: the result
  is `Err(HttpAnnounceError::PeerIpInvalid)`. The causal initial state, the
  empty `ip`, is in the test body, and the policy, which must not matter,
  is the `rstest` case parameter. The expected result is stated
  independently of the code. Result: no change needed.
- `it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled`
  (`packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs`).
  Arrange: a public ephemeral configuration whose first HTTP tracker sets
  `use_ip_from_query_string = true`, the one difference from the
  default-policy contract test, and the required announce parameters from
  `AnnounceBuilder`. Act: a `GET` of `announce?...&ip=`. Assert: the
  response body holds the failure reason "The announce ip parameter must be
  an IPv4 or IPv6 literal". The policy and the empty `ip=` are both visible
  in the body. The construction of the required parameters is repeated from
  the neighboring contract tests of the file, which build them the same way;
  extracting it would change tests outside this issue, so it stays. The test
  does not check the stored peers; that check is in R1 (M1b, case 2).
  Result: no change needed.

### R2 - M1a and M1b after the ADR amendment

- Goal: the final recheck of M1a and M1b that the spec asks for after the code
  change and the amendment, run against the artifact that carries both.
- Date and time (UTC): 2026-12-11, one tracker process, announces at about
  20:48:29, tracker stopped with `SIGINT` right after.
- Artifact under test: the `torrust-tracker` binary built with
  `cargo build --bin torrust-tracker` (exit 0) from the branch of the pull
  request of T2, which holds the merge of pull request 3232 (the code change)
  and the amendment of the `ip` ADR. The amendment changes documents only.
- Code under test: the production code of the announce path is that of the
  merge of pull request 3232 into `develop`
  (`Merge torrust/torrust-tracker#3232: fix(http-core): [#3175] reject an empty ip parameter in the HTTP announce`).
  The binary was built before the 20:48:29 run, so before the amendment commit
  and before the branch was rebased onto `develop`, from the branch whose last
  commit was that merge. Between that merge and the branch rebased onto
  `develop` at the merge of #3223 (`d5d037a98`), the
  production code of the HTTP announce path (`http-protocol`, `http-core`,
  `axum-http-server`, `tracker-core`, `primitives`) differs only in doc
  comments and in the removal of `PeersWanted::from_client_request`, which only
  `udp-core` called; the other changes are tests and UDP code (`git diff` from
  that merge to that rebased branch, read on 2026-12-11 after the run). A later
  rebase onto `develop` at the merge of #3236 (`6d001485d`) brought production
  changes on that path: `AnnounceService::peer_from_request` in `http-core`
  refuses port 0 (`HttpAnnounceError::PortZero`), and the MSRV change of #3226
  rewrote two header reads in `axum-http-server/src/v1/routes.rs` with
  `map_or_default`. The port-0 refusal runs after the `ip` selection
  (`select_peer_ip` before `peer_from_request` in `handle_announce`), and every
  R2 announce sends `port=17000`, so R2's announces do not reach it. The raw
  output below is unchanged.
- Environment: Linux 7.0.0-44-generic, `rustc 1.100.1 (20ddd0171 2026-11-25)`,
  `cargo 1.100.1 (3acc79c0c 2026-11-05)`; a fresh SQLite database, deleted
  before the run.
- Status: `DONE`

#### Steps Performed

1. Configuration, the same as R1 apart from the database path:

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
   driver = "sqlite3"
   path = "./.tmp/r2/sqlite3.db"

   # Default policy: use_ip_from_query_string = false
   [[http_trackers]]
   bind_address = "127.0.0.1:17070"

   # Override enabled
   [[http_trackers]]
   bind_address = "127.0.0.1:17071"
   use_ip_from_query_string = true

   [http_api]
   bind_address = "127.0.0.1:11212"

   [http_api.access_tokens]
   admin = "MyAccessToken"
   ```

2. Started `./target/debug/torrust-tracker --config-toml-path
   "$PWD/.tmp/r2/tracker.toml"`; the log reported four `Started on` lines (the
   HTTP trackers on `17070` and `17071`, the API on `11212` and the health check).
3. Ran the script of R1 unchanged, with the same twelve `info_hash` values
   (`c1` to `c6`, `d1` to `d6`), against the new process. The raw output:

   ```text
   ### M1a absent
   start: 20:48:29.747
   $ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1%c1&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0'
   d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1?token=***'
   {"info_hash":"c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1c1","seeders":1,"completed":0,"leechers":0,"peers":[{"peer_id":{"id":"0x2d71423030303030303030303030303030303031","client":null},"peer_addr":"127.0.0.1:17000","updated":1797022109754,"updated_milliseconds_ago":1797022109754,"updated_at_ms":1797022109754,"uploaded":0,"downloaded":0,"left":0,"event":"None"}]}
   end:   20:48:29.760
   ### M1a empty
   start: 20:48:29.767
   $ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2%c2&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip='
   d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2c2?token=***'
   "torrent not known"
   end:   20:48:29.777
   ### M1a localhost
   start: 20:48:29.784
   $ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3%c3&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=localhost'
   d14:failure reason57:DNS names are not supported for the announce ip parametere
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3?token=***'
   "torrent not known"
   end:   20:48:29.794
   ### M1a invalid
   start: 20:48:29.801
   $ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4%c4&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=999.999.999.999'
   d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4c4?token=***'
   "torrent not known"
   end:   20:48:29.811
   ### M1a badpercent
   start: 20:48:29.818
   $ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5%c5&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=%ZZ'
   d14:failure reason76:Invalid announce request: malformed percent encoding or invalid UTF-8 for ipe
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5?token=***'
   "torrent not known"
   end:   20:48:29.827
   ### M1a literal
   start: 20:48:29.833
   $ curl -s 'http://127.0.0.1:17070/announce?info_hash=%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6%c6&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=192.0.2.1'
   d14:failure reason37:Client-supplied peer IPs are disablede
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6c6?token=***'
   "torrent not known"
   end:   20:48:29.843
   ### M1b absent
   start: 20:48:29.851
   $ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1%d1&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0'
   d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1?token=***'
   {"info_hash":"d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1","seeders":1,"completed":0,"leechers":0,"peers":[{"peer_id":{"id":"0x2d71423030303030303030303030303030303031","client":null},"peer_addr":"127.0.0.1:17000","updated":1797022109855,"updated_milliseconds_ago":1797022109855,"updated_at_ms":1797022109855,"uploaded":0,"downloaded":0,"left":0,"event":"None"}]}
   end:   20:48:29.861
   ### M1b empty
   start: 20:48:29.867
   $ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2%d2&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip='
   d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2d2?token=***'
   "torrent not known"
   end:   20:48:29.876
   ### M1b localhost
   start: 20:48:29.882
   $ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3%d3&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=localhost'
   d14:failure reason57:DNS names are not supported for the announce ip parametere
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3d3?token=***'
   "torrent not known"
   end:   20:48:29.893
   ### M1b invalid
   start: 20:48:29.899
   $ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4%d4&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=999.999.999.999'
   d14:failure reason57:The announce ip parameter must be an IPv4 or IPv6 literale
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4d4?token=***'
   "torrent not known"
   end:   20:48:29.909
   ### M1b badpercent
   start: 20:48:29.916
   $ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5%d5&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=%ZZ'
   d14:failure reason76:Invalid announce request: malformed percent encoding or invalid UTF-8 for ipe
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5?token=***'
   "torrent not known"
   end:   20:48:29.926
   ### M1b literal
   start: 20:48:29.933
   $ curl -s 'http://127.0.0.1:17071/announce?info_hash=%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6%d6&peer_id=-qB00000000000000001&port=17000&uploaded=0&downloaded=0&left=0&compact=0&ip=192.0.2.1'
   d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
   $ curl -s 'http://127.0.0.1:11212/api/v1/torrent/d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6?token=***'
   {"info_hash":"d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6d6","seeders":1,"completed":0,"leechers":0,"peers":[{"peer_id":{"id":"0x2d71423030303030303030303030303030303031","client":null},"peer_addr":"192.0.2.1:17000","updated":1797022109936,"updated_milliseconds_ago":1797022109936,"updated_at_ms":1797022109936,"uploaded":0,"downloaded":0,"left":0,"event":"None"}]}
   end:   20:48:29.942
   ```

#### Observed Result

Identical to R1, case by case: the absent `ip` is accepted and stores
`127.0.0.1:17000` under both policies; the empty `ip=`, `localhost`,
`999.999.999.999` and `%ZZ` are rejected under both policies with the failure
reasons of the spec, and their torrents answer `"torrent not known"`; the
literal `192.0.2.1` is rejected with `Client-supplied peer IPs are disabled`
under the default policy and accepted, storing `192.0.2.1:17000`, with the
option on.

#### Conclusion

**Matches the expected results of M1a and M1b.** Nothing changed between R1 and
R2 in the code the scenarios exercise, as expected for a documents-only amendment.

## Failures and Follow-up

None.

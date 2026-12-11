---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3175-align-ip-adr-with-rejecting-code/ISSUE.md
last-updated-utc: "2026-12-11 13:20"
---

<!-- cspell:ignore badpercent hexbyte ipquery peerslee parametere literale disablede -->

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the completed behavior. This is
evidence from commands or interactions actually performed against the artifact;
do not invent commands, output, logs, or results.

This file holds the reproduction the `fix-bug` skill asks for before the spec is
reviewed (V1). The final recheck of scenarios M1a and M1b is the section R1 below.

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
runs them for the first time in the final recheck. `ip=example.com` was also sent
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
  the run).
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

Raw output of the run: the script prints, for each case, the `curl` command,
the bencoded response, the API command and the API response; the stored peers
quoted above are the `peer_addr` fields of those API responses.

#### Conclusion

**Matches the expected results of M1a and M1b.** The empty `ip=` that V1 saw
accepted under both policies (A2, B1) is now rejected under both (case 2) with
the failure reason the spec names, and its torrent holds no peer. The absent
`ip` and `ip=%ZZ` with the override on (M1b cases 1 and 5), which V1 did not
send there, behave as in M1a. Every other row is unchanged from V1.

Limit: this run happened before the ADR amendment (T2), which changes no code; the run
needs no repeat unless the code changes again. The stored peers were read from one process, right after each announce;
a rejected announce is shown to have stored no peer for its own torrent only.

## Failures and Follow-up

None.

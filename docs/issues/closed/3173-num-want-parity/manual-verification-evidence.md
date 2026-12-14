---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3173-num-want-parity/ISSUE.md
last-updated-utc: "2026-12-14 10:19"
---

<!-- cspell:ignore peerslee numwante -->

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the behavior. This file holds the reproduction made while drafting, as the
[fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill asks ("Reproduce Before Review"). The final like-for-like
recheck after the fix is added here by the implementation.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-03, between 17:20 and 17:21.
- Artifact under test: the tracker built from `torrust/develop` at `3ba95877322a0838aa5a0cd2aada8c1a35ba87c0`, as merged
  into the spec branch. The spec branch changes no code under `packages/`, `src/` or `console/`
  (`git diff --stat torrust/develop HEAD -- packages src console` printed nothing).
- Operating system / environment: Linux 7.0.0-44-generic; Rust toolchain `rustc 1.100.0 (0ef1bc386 2026-11-09)`, debug
  build; `curl 8.18.0`.
- Prerequisites and setup performed:

  ```sh
  cargo build -q --bin torrust-tracker
  cargo build -q -p torrust-tracker-client --bin tracker_client
  TORRUST_TRACKER_CONFIG_TOML_PATH=.tmp/numwant-repro/tracker.toml ./target/debug/torrust-tracker \
    > .tmp/numwant-repro/tracker.log 2>&1 &
  ```

  The configuration, verbatim (ports chosen so as not to clash with other local trackers):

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
  path = "./.tmp/numwant-repro/sqlite3.db"

  [[udp_trackers]]
  bind_address = "127.0.0.1:16979"

  [[http_trackers]]
  bind_address = "127.0.0.1:17079"
  ```

  The default `max_peers_per_announce` (74) applies, so it never limits the five-peer swarm below.

## Verification Processes

The steps ran one after another, each waiting for the previous one, in two shell loops (UDP, then HTTP) against the same
running tracker and the same info-hash. Per-step timestamps were not recorded; the order is the order of the commands in
the captured files. The tracker was stopped with `kill <pid>` after the HTTP loop.

### V1 - Reproduce the `0` disagreement and the negative leniency (M1, M2)

- Goal: show that `0` means "as many as possible" over UDP and "no peers" over HTTP, and that UDP accepts values below
  `-1` as the default.
- Initial state: tracker running with the configuration above and an empty database; info-hash
  `9c38422213e30bff212b30c360d26f9a02136422`.
- Status: `DONE`
- Outcome: **Reproduced** (both wrong outcomes were observed on the client response).

#### Steps Performed

1. Seeded four leechers over UDP (ports 7001 to 7004) with
   `./target/debug/tracker_client udp announce 127.0.0.1:16979 <info-hash> --peer-id=-qB0000000000000000<i> --port 700<i> --event started --left 100`.
2. Announced a fifth peer (port 7009) over UDP with `--peers-wanted` set to `0`, `-1`, `-2`, `-2147483648` and `1`.
3. Announced a sixth peer (port 7008) over HTTP with `curl` and `compact=0`: once without `numwant`, then with
   `numwant=0`, `numwant=1` and `numwant=-1`.

The full commands and outputs are in [`evidence/reproduction-udp.txt`](evidence/reproduction-udp.txt) and
[`evidence/reproduction-http.txt`](evidence/reproduction-http.txt).

#### Observed Result

UDP, fifth peer (the swarm holds four other peers):

```text
--peers-wanted=0           {"AnnounceIpv4":{...,"leechers":5,"seeders":0,"peers":["127.0.0.1:7001","127.0.0.1:7002","127.0.0.1:7003","127.0.0.1:7004"]}}
--peers-wanted=-1          {"AnnounceIpv4":{...,"leechers":5,"seeders":0,"peers":["127.0.0.1:7001","127.0.0.1:7002","127.0.0.1:7003","127.0.0.1:7004"]}}
--peers-wanted=-2          {"AnnounceIpv4":{...,"leechers":5,"seeders":0,"peers":["127.0.0.1:7001","127.0.0.1:7002","127.0.0.1:7003","127.0.0.1:7004"]}}
--peers-wanted=-2147483648 {"AnnounceIpv4":{...,"leechers":5,"seeders":0,"peers":["127.0.0.1:7001","127.0.0.1:7002","127.0.0.1:7003","127.0.0.1:7004"]}}
--peers-wanted=1           {"AnnounceIpv4":{...,"leechers":5,"seeders":0,"peers":["127.0.0.1:7001"]}}
```

HTTP, sixth peer (the swarm holds five other peers):

```text
(no numwant)  d8:completei0e10:incompletei6e8:intervali120e12:min intervali120e5:peersld2:ip9:127.0.0.17:peer id20:-qB000000000000000014:porti7001eed ... 4:porti7009eeee   (5 peers)
numwant=0     d8:completei0e10:incompletei6e8:intervali120e12:min intervali120e5:peerslee                                                     (0 peers)
numwant=1     d8:completei0e10:incompletei6e8:intervali120e12:min intervali120e5:peersld2:ip9:127.0.0.17:peer id20:-qB000000000000000014:porti7001eeee (1 peer)
numwant=-1    d14:failure reason60:Invalid announce request: invalid param value -1 for numwante
```

| Value | UDP peers returned | HTTP peers returned |
| ----- | ------------------ | ------------------- |
| `0` | 4 (all) | 0 |
| `-1` | 4 (all, BEP 15 default) | refused |
| `-2` | 4 (all) | not sent (HTTP cannot express it differently from `-1`) |
| `-2147483648` | 4 (all) | not sent |
| `1` | 1 | 1 |
| absent | not applicable (UDP always carries the field) | 5 (all) |

#### Conclusion

Reproduced. The same request for `0` peers returns every peer over UDP and none over HTTP (D1), and UDP treats `-2` and
`i32::MIN` exactly like the BEP 15 default `-1` (D2). This matches the expectation the #2246 evidence recorded for UDP `0`
and `-1` (V1 there), which D1 reverses.

### V2 - Like-for-like recheck after the fix (M1, M2)

- Goal: repeat the V1 steps on the fixed build and compare.
- Environment: 2026-12-11, 13:14 UTC; the tracker built from branch `3173-num-want-parity` at the commit "docs(announce): fix the stale num_want and numwant documentation (#3173)", which follows the last production change, "fix(udp-core): refuse a num_want below -1 and make zero mean zero peers (#3173)". Same configuration as V1 (the paths use `.tmp/numwant-recheck`), same info-hash, same ports, `rustc 1.100.1`, `curl 8.18.0`, debug build.
- Status: `DONE`
- Outcome: **Fixed** (every row of V1 that was wrong now has the expected result; the rows that were right are unchanged).

#### Steps Performed

The same commands as V1, in the same order, with these additions: a `stopped` announce that wants no peers over each protocol, and HTTP rows for `numwant=-2`, `numwant=-2147483648` and `numwant=4294967296`. The commands and outputs are in [`evidence/recheck-udp.txt`](evidence/recheck-udp.txt), [`evidence/recheck-http.txt`](evidence/recheck-http.txt) and, for the tracker's own WARN and ERROR lines, [`evidence/recheck-tracker-log.txt`](evidence/recheck-tracker-log.txt). The script passed each URL to `curl` as one quoted argument; the first capture printed the command line without the quotes, so the `curl` lines of `recheck-http.txt` and `recheck-aria2-stopped.txt` were quoted afterwards (review of PR 3223) to make them copy-and-paste correct. The outputs are unchanged.

#### Observed Result

| Value | UDP before (V1) | UDP after | HTTP before (V1) | HTTP after |
| ----- | --------------- | --------- | ---------------- | ---------- |
| `0` | 4 peers (all) | **0 peers**, `leechers` 5 | 0 peers | 0 peers |
| `-1` | 4 (all) | 4 (all) | refused | refused |
| `-2` | 4 (all) | **error packet**: ``Invalid announce request: `num_want` must be -1 (the default) or not negative, got -2`` | not sent | refused |
| `-2147483648` | 4 (all) | **error packet**, same text with the value | not sent | refused |
| `1` | 1 | 1 | 1 | 1 |
| absent | not applicable | not applicable | 5 (all) | 5 (all) |
| `4294967296` | not applicable | not applicable | not sent | refused |

A `stopped` announce with `num_want = 0` over UDP returned no peers and the swarm count fell from 5 to 4 leechers; a new peer asking for everyone then listed the four others, so the stopped peer was removed. Over HTTP the same `stopped` announce with `numwant=0` returned no peers and the count fell from 6 to 5. The tracker log has two ERROR lines, both for the refused `-2` and `i32::MIN` announces, with the same text the client received, and nothing else.

#### Conclusion

D1 and D2 hold on a running tracker: zero means zero peers on both protocols, values below `-1` are refused over UDP with a message that names the field and the value, and `-1` still means the default. HTTP did not change.

### V3 - A real client on `stopped` (M3)

- Goal: show what a real client sends when it leaves, and that the tracker handles it.
- Environment: same build as V2; `aria2 1.37.0` (the only real client installed). aria2 has no UDP tracker support (its log says "udp is not supported yet"), so this run is over HTTP; the UDP `stopped` case is covered by the UDP step of V2 and by the tests. Magnet link with `tr=http://127.0.0.1:17079/announce`, DHT, peer exchange and local discovery off, listen port 6891.
- Status: `DONE`
- Outcome: **Verified over HTTP with a real client** (no regression; HTTP code did not change). **No real client was run over UDP**; the maintainer decided that M3 does not need it (see the conclusion).

#### Steps Performed and Observed Result

1. Started aria2 on the magnet link. Its own log shows the requests it sent: `numwant=50 ... event=started`, and on quit `numwant=0 ... event=stopped`. So a real client does send `numwant=0` on `stopped`, which is the case that made D1 matter.
2. While it ran, another peer announced and listed aria2 (`127.0.0.1:6891`, `complete` 1, `incomplete` 1).
3. Stopped aria2 with `SIGINT`.
4. The other peer announced again: aria2 was gone (`complete` 0, `incomplete` 1, no peers).
5. The tracker log has no WARN or ERROR line for this run.

The commands and outputs are in [`evidence/recheck-aria2-stopped.txt`](evidence/recheck-aria2-stopped.txt).

#### Conclusion

A real client's `stopped` announce with zero wanted peers is accepted and removes the peer (over HTTP). No real client was run over UDP, and that was a decision, not an omission: on 2026-12-11 the maintainer ruled that M3 is a smoke test of the change, not a survey of what clients send, so it needs no real UDP client. The UDP behaviour is verified by the value-table tests (the unit, service and parity tables cover `i32::MIN`, -2, -1, 0 and `i32::MAX`; the real-socket tests send 0, -1, -2 and `i32::MIN`, not `i32::MAX`) and by the `tracker_client` step of V2, which announced `stopped` with zero peers against the running tracker and saw the peer removed. What aria2 sent (`numwant=0` on `stopped`) is client-inventory evidence for the ADR, not a test of the fix.

## Failures and Follow-up

None. A first attempt of V3 over UDP failed because aria2 does not support UDP trackers; two runs failed to start the tracker because the previous run's sockets were still in `TIME_WAIT`. Neither involves the change.

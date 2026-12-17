# How Other UDP Trackers Handle an Invalid Connection ID

Read-only review of local clones on 2026-12-14, for the design decision in [ISSUE.md](ISSUE.md).
Nothing was built or run, and no live tracker was contacted. Clones may be behind their upstream;
the commit read is named for each.

## BEP 15

Source: `bep_0015.rst` in the `bittorrent/bittorrent.org` repository at `7b7b41f` (2020-05-01).

- On a wrong id: "The tracker verifies the connection_id and ignores the request if it doesn't match."
- On lifetime: "A client can use a connection ID until one minute after it has received it. Trackers should accept the connection ID until two minutes after it has been send."

## Summary

| Implementation (commit, date)           | Invalid id            | Per-request log             | IP ban or rate limit | Id construction                                                      |
| --------------------------------------- | --------------------- | --------------------------- | -------------------- | -------------------------------------------------------------------- |
| opentracker (`1c7fac4`, 2026-05-26)     | Error packet          | None; a statistics counter  | None found           | AES-128 of the IP, hourly key, previous hour accepted; IP only       |
| aquatic UDP (`822a801c`, 2026-04-16)    | Dropped, no reply     | None                        | None found           | Keyed hash of time and IP; 2 minutes; IP only                        |
| chihaya (`e523d25`, 2026-06-22)         | Error packet          | None; metrics               | None found           | Truncated HMAC of time and IP; 2 minutes; IP only                    |
| bittorrent-tracker (`4ad7c6d`, 2026-10-15) | Dropped, no reply  | A `warning` event           | None                 | No real check: the id is the fixed protocol constant                 |
| ExTracker (`face96f`, 2025-06-20)       | Error packet          | None found                  | None found           | Hash of coarse time, IP, port and a secret; port bound               |

## Evidence

- **opentracker** (`ot_udp.c`): lines 25-81 build the id from the IP only; lines 120-133 send an
  action 3 packet and count the mismatch when the id matches neither the current nor the previous
  hour. A comment at lines 117-119 says the id prevents UDP spoofing. The only blacklist found is a
  file-based info-hash list.
- **aquatic UDP** (`crates/udp`): `src/workers/socket/mio/mod.rs` lines 151-188 give no reply to an
  announce or scrape with an invalid id; `tests/invalid_connection_id.rs` asserts that no response
  arrives. The doc comment in `src/workers/socket/validator.rs` says the purpose is to make IP
  spoofing costly, mainly so the tracker is not an amplification vector. A request that cannot be
  parsed is answered with an error only when its id is valid.
- **chihaya** (`frontend/udp`): `frontend.go` lines 279-302 answer a non-connect action that has an
  invalid id with a "bad connection ID" error, and give no reply to a short packet, with the
  comment that it may be a denial-of-service attempt.
- **bittorrent-tracker**: `lib/server/parse-udp.js` throws on a mismatch with the protocol constant
  and `server.js` lines 407-415 emit a warning and do not reply.
- **ExTracker** (`lib/ex_tracker/udp/router.ex`): lines 228-304 answer a mismatch or an expired id
  with an action 3 packet.

## Conclusions

- None of the implementations read bans or rate-limits a source IP for invalid ids.
- BEP 15 says to ignore the request. aquatic does; opentracker, chihaya and ExTracker reply with
  an error.
- None of them was found to write a log line above debug level for each invalid id. Two limits apply:
  bittorrent-tracker emits a `warning` event, which the program that embeds it may log, and the logging
  of ExTracker was checked by search only.

## Not Verified

- XBT, Ocelot and the `anacrolix/torrent` tracker were not available locally and were not read.
- Firewall or reverse-proxy limits that operators of these trackers use were not researched.
- The logging of ExTracker was checked by search only.

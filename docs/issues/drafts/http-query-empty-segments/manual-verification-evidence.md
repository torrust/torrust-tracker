---
doc-type: manual-verification-evidence
issue-spec: docs/issues/drafts/http-query-empty-segments/ISSUE.md
last-updated-utc: "2026-12-14 20:11"
---

<!-- cspell:ignore stringe fooe -->

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the behavior. This is evidence from commands
actually performed against the artifact.

## Preserving Verification Artifacts

The run wrote its files under the git-ignored `.tmp/empty-seg-repro/`. Everything the evidence
relies on is copied into this document: the configuration changes, the commands, the responses and
the relevant log lines.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-14 20:11
- Artifact under test: `torrust-tracker` built with `cargo build --bin torrust-tracker` (`dev`
  profile) from `develop` at `3cdbe509a` ("Merge torrust/torrust-tracker#3262"), with no local
  change.
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, stable Rust toolchain.
- Operating system / environment: Ubuntu, x86_64. Requests sent with `curl 8.18.0`, and with
  `nc` for the two requests that `curl` cannot send (see V1, step 2).
- Prerequisites and setup performed: a copy of
  `share/default/config/tracker.development.sqlite3.toml` with only these values changed, so the
  run could not collide with another tracker on the machine:

  ```toml
  [core.database]
  path = "./.tmp/empty-seg-repro/sqlite3.db"

  [[udp_trackers]]
  bind_address = "127.0.0.1:28868"

  [[udp_trackers]]
  bind_address = "127.0.0.1:28969"

  [[http_trackers]]
  bind_address = "127.0.0.1:28070"

  [[http_trackers]]
  bind_address = "127.0.0.1:28171"

  [http_api]
  bind_address = "127.0.0.1:28212"
  ```

  The tracker was started with
  `./target/debug/torrust-tracker --config-toml-path .tmp/empty-seg-repro/tracker.toml` and answered
  `GET /health_check` on port 28070 (`{"status":"Ok"}`) before the first announce.

## Verification Processes

### V1 - Baseline: announces and scrapes whose query has an empty segment

- Goal: observe, before any change, what the HTTP tracker answers when the query string has an
  empty segment between `&` separators, or is empty.
- Initial state: a freshly started tracker with an empty database.
- Status: `DONE`

#### Steps Performed

1. One shell function sent each request, one after another, to the same HTTP tracker. The
   requests use the same peer, so the `complete` count in a reply depends on the earlier requests;
   the verdict (accepted or refused) does not.

   ```bash
   H='info_hash=%9c8b%22%13%e3%0b%ff%21%2b0%c3%60%d2o%9a%02%13d%22'
   P='peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&compact=1'
   A="http://127.0.0.1:28070/announce"
   S="http://127.0.0.1:28070/scrape"
   probe(){ printf '%-34s -> ' "$1"; curl -s -m 5 -o - -w '  (HTTP %{http_code})\n' "$2" | cat -v; }
   probe "announce baseline" "$A?$H&$P"
   probe "announce trailing &" "$A?$H&$P&"
   probe "announce leading &" "$A?&$H&$P"
   probe "announce doubled &&" "$A?$H&&$P"
   probe "announce two trailing &&" "$A?$H&$P&&"
   probe "announce empty query (?)" "$A?"
   probe "announce no ?" "$A"
   probe "announce ? then &" "$A?&"
   probe "announce segment no = (foo)" "$A?$H&$P&foo"
   probe "announce segment = only" "$A?$H&$P&="
   probe "scrape baseline" "$S?$H"
   probe "scrape trailing &" "$S?$H&"
   probe "scrape leading &" "$S?&$H"
   probe "scrape doubled &&" "$S?$H&&$H"
   probe "scrape empty query (?)" "$S?"
   probe "scrape no ?" "$S"
   ```

2. The tracker's `request` log lines showed that `curl` drops a lone trailing `?`: the two
   "empty query (?)" requests reached the tracker as `/announce` and `/scrape`, the same as the
   "no ?" requests. The lone `?` was therefore sent again as a raw request:

   ```bash
   printf 'GET /announce? HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n' | timeout 3 nc 127.0.0.1 28070 | tail -1
   printf 'GET /scrape? HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n' | timeout 3 nc 127.0.0.1 28070 | tail -1
   ```

   The log shows these two as `"uri":"/announce?"` and `"uri":"/scrape?"`.

3. The tracker was stopped with `kill <pid>`.

#### Observed Result

The bencoded body is shown with `cat -v`; the scrape baseline's info-hash bytes print as control
characters.

```text
announce baseline                  -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
announce trailing &                -> d14:failure reason39:Invalid request: malformed query param e  (HTTP 200)
announce leading &                 -> d14:failure reason39:Invalid request: malformed query param e  (HTTP 200)
announce doubled &&                -> d14:failure reason39:Invalid request: malformed query param e  (HTTP 200)
announce two trailing &&           -> d14:failure reason39:Invalid request: malformed query param e  (HTTP 200)
announce empty query (?)           -> d14:failure reason96:Invalid announce request: missing query params for announce request: the URL has no query stringe  (HTTP 200)
announce no ?                      -> d14:failure reason96:Invalid announce request: missing query params for announce request: the URL has no query stringe  (HTTP 200)
announce ? then &                  -> d14:failure reason39:Invalid request: malformed query param e  (HTTP 200)
announce segment no = (foo)        -> d14:failure reason42:Invalid request: malformed query param fooe  (HTTP 200)
announce segment = only            -> d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e  (HTTP 200)
scrape baseline                    -> d5:filesd20:M-^\8b"^SM-c^KM-^?!+0M-C`M-RoM-^Z^B^Sd"d8:completei1e10:downloadedi0e10:incompletei0eeee  (HTTP 200)
scrape trailing &                  -> d14:failure reason39:Invalid request: malformed query param e  (HTTP 200)
scrape leading &                   -> d14:failure reason39:Invalid request: malformed query param e  (HTTP 200)
scrape doubled &&                  -> d14:failure reason39:Invalid request: malformed query param e  (HTTP 200)
scrape empty query (?)             -> d14:failure reason92:Invalid scrape request: missing query params for scrape request: the URL has no query stringe  (HTTP 200)
scrape no ?                        -> d14:failure reason92:Invalid scrape request: missing query params for scrape request: the URL has no query stringe  (HTTP 200)
```

Raw requests of step 2:

```text
GET /announce?  -> d14:failure reason39:Invalid request: malformed query param e
GET /scrape?    -> d14:failure reason39:Invalid request: malformed query param e
```

The failure reason ends with a space and nothing after it: the echoed segment is the empty string.
The text does not say which segment, where it is, or that it is empty.

Tracker log for the announce with a trailing `&` (the tracker logs the request and a `200 OK`
response, and nothing that says the request was refused or why):

```json
{"timestamp":"2026-12-14T20:11:33.027962Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"request","server_socket_addr":"127.0.0.1:28070","service_binding":"http://127.0.0.1:28070/","method":"GET","uri":"/announce?info_hash=%9c8b%22%13%e3%0b%ff%21%2b0%c3%60%d2o%9a%02%13d%22&peer_id=-qB00000000000000001&port=17548&uploaded=0&downloaded=0&left=0&compact=1&","request_id":"7ce2ca1d-811c-4f55-aef6-96eefdab2ce8"}
{"timestamp":"2026-12-14T20:11:33.028007Z","level":"INFO","kind":"log","target":"HTTP TRACKER","message":"response","server_socket_addr":"127.0.0.1:28070","service_binding":"http://127.0.0.1:28070/","latency_ms":"0","status_code":"200 OK","request_id":"7ce2ca1d-811c-4f55-aef6-96eefdab2ce8"}
```

No `WARN`, `ERROR` or `DEBUG` record was written during the run (103 log lines, all `INFO`).

#### Conclusion

The finding is reproduced, for both the announce and the scrape:

- A trailing `&`, a leading `&`, a doubled `&&`, two trailing `&&` and a query that is only `&`
  refuse the whole request with `Invalid request: malformed query param` followed by a space and an empty echo.
- A lone `?` (empty query) gets the same refusal when it reaches the tracker. With no `?` at all,
  the reply is the clearer `missing query params ... the URL has no query string`. The difference
  comes from `Uri::query()`, which is `Some("")` for a lone `?` and `None` without it.
- Not part of the finding, recorded because the same parser produces it: a segment that is only
  `=` is accepted (it parses as a param with an empty name and an empty value, which no extractor
  reads), and a segment with no `=` (`foo`) is refused with its name echoed.

UDP was not run: BEP 15 is a fixed binary layout with no query string, so it has nothing to
compare.

### V2 - Final recheck on the final build

- Goal: repeat V1 after the change. Under option A, each request with an empty segment gets a
  `failure reason` that says the query has an empty param and where; under option B, each is
  answered as the same request without the empty segment (the announce baseline reply, or the
  scrape baseline reply), and the lone `?` gets the reply chosen for the empty query.
- Initial state: a freshly started tracker built from the final branch.
- Status: `TODO`

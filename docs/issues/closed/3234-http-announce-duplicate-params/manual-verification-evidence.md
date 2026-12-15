---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3234-http-announce-duplicate-params/ISSUE.md
last-updated-utc: "2026-12-14 13:55"
---

# Manual Verification Evidence

## Purpose

Record real verification of the behavior, performed with commands against a running tracker.

## Preserving Verification Artifacts

The run wrote its files under the git-ignored `.tmp/dup-repro/`. Everything the evidence relies on
is copied into this document: the configuration changes, the complete script and the complete raw
output (see V1). The tracker configuration is described under Setup; its file is not copied.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-08 19:01
- Artifact under test: `torrust-tracker` built with `cargo build --bin torrust-tracker` (`dev`
  profile) from `develop` at `eb9439295` ("Merge torrust/torrust-tracker#3150"), no local change.
- Toolchain: `rustc 1.100.0 (0ef1bc386 2026-11-09)`, stable. Requests sent with `curl 8.18.0`.
- Operating system: Ubuntu, x86_64.
- Setup: a copy of `share/default/config/tracker.development.sqlite3.toml` with the database path
  set to `./.tmp/dup-repro/sqlite3.db` and the five bind addresses moved to `127.0.0.1:26868`,
  `26969`, `27070`, `27171` and `21212`. Started with
  `./target/debug/torrust-tracker --config-toml-path .tmp/dup-repro/tracker.toml`; it answered
  `GET /health_check` on port 27070 before the first request.

## Verification Processes

### V1 - Baseline: a repeated scalar announce parameter is accepted and the first value is used

- Goal: observe what the HTTP tracker does when a scalar parameter appears twice.
- Initial state: a fresh tracker, empty database.
- Status: `DONE`

#### Steps Performed

One script sent five announces and two scrapes, one after another (no concurrency). The complete
script and the complete raw output follow; the request table summarizes them. Every announce used
`compact=0` so the peer list is readable. H1 is `%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0`
and H2 is `%AA` repeated 20 times.

| # | Peer | Repeated parameter | What the reply shows |
| - | ---- | ------------------ | -------------------- |
| 1 | 1 | `port` (1111, 2222) | Accepted. Peer 2's next reply lists peer 1 with `port` 1111 (the first value). |
| 2 | 3 | `left` (0, 100) | Accepted. The reply has `complete` 1: the peer counts as a seeder (the first value, 0). |
| 3 | 4 | `event` (started, stopped), `numwant` (1, 50) | Accepted. The peer stays registered (peer 5's reply lists it): `started` won over `stopped`. The reply lists one peer: `numwant=1` won over 50. |
| 4 | 5 | `info_hash` (H1, H2) | Accepted, registered under H1. A scrape of H2 alone returns `complete` 0, `incomplete` 0, `downloaded` 0. |
| 5 | - | scrape, `info_hash` repeated (legitimate) | Both hashes are reported (H1: `complete` 1, `incomplete` 4). |

Script (`.tmp/dup-repro/probe.sh`, in full):

```bash
#!/usr/bin/env bash
# Sequential probes against a local tracker (HTTP on 27070). Prints request and reply.
B=http://127.0.0.1:27070/announce
H1='%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0'
H2='%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA'
pid() { printf -- '-qB0000-%012d' "$1"; }
req() { echo "--- GET $1"; curl -s -g "$B?$1" | cat -v; echo; }
req "info_hash=$H1&peer_id=$(pid 1)&port=1111&port=2222&left=100&compact=0"
req "info_hash=$H1&peer_id=$(pid 2)&port=3333&left=100&compact=0"
req "info_hash=$H1&peer_id=$(pid 3)&port=4444&left=0&left=100&compact=0"
req "info_hash=$H1&peer_id=$(pid 4)&port=5555&left=100&event=started&event=stopped&compact=0&numwant=1&numwant=50"
req "info_hash=$H1&info_hash=$H2&peer_id=$(pid 5)&port=6666&left=100&compact=0"
echo "--- scrape of H2 alone (is peer 5 registered under H2?)"
curl -s -g "http://127.0.0.1:27070/scrape?info_hash=$H2" | cat -v; echo
echo "--- scrape of H1 and H2 together (repeated info_hash is how scrape asks for several)"
curl -s -g "http://127.0.0.1:27070/scrape?info_hash=$H1&info_hash=$H2" | cat -v; echo
```

Raw output (`.tmp/dup-repro/probe.out`, in full; `cat -v` was applied, so `M-` bytes are binary
info-hash bytes):

```text
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB0000-000000000001&port=1111&port=2222&left=100&compact=0
d8:completei0e10:incompletei1e8:intervali120e12:min intervali120e5:peerslee
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB0000-000000000002&port=3333&left=100&compact=0
d8:completei0e10:incompletei2e8:intervali120e12:min intervali120e5:peersld2:ip9:127.0.0.17:peer id20:-qB0000-0000000000014:porti1111eeee
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB0000-000000000003&port=4444&left=0&left=100&compact=0
d8:completei1e10:incompletei2e8:intervali120e12:min intervali120e5:peersld2:ip9:127.0.0.17:peer id20:-qB0000-0000000000014:porti1111eed2:ip9:127.0.0.17:peer id20:-qB0000-0000000000024:porti3333eeee
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB0000-000000000004&port=5555&left=100&event=started&event=stopped&compact=0&numwant=1&numwant=50
d8:completei1e10:incompletei3e8:intervali120e12:min intervali120e5:peersld2:ip9:127.0.0.17:peer id20:-qB0000-0000000000014:porti1111eeee
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&info_hash=%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA&peer_id=-qB0000-000000000005&port=6666&left=100&compact=0
d8:completei1e10:incompletei4e8:intervali120e12:min intervali120e5:peersld2:ip9:127.0.0.17:peer id20:-qB0000-0000000000014:porti1111eed2:ip9:127.0.0.17:peer id20:-qB0000-0000000000024:porti3333eed2:ip9:127.0.0.17:peer id20:-qB0000-0000000000034:porti4444eed2:ip9:127.0.0.17:peer id20:-qB0000-0000000000044:porti5555eeee
--- scrape of H2 alone (is peer 5 registered under H2?)
d5:filesd20:M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*d8:completei0e10:downloadedi0e10:incompletei0eeee
--- scrape of H1 and H2 together (repeated info_hash is how scrape asks for several)
d5:filesd20:;$U^DM-O_^QM-;M-[M-a ^\M-jjkM-tZM-n^[M-@d8:completei1e10:downloadedi0e10:incompletei4ee20:M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*d8:completei0e10:downloadedi0e10:incompletei0eeee
```

No reply was a `failure reason`. The tracker log (`tracker.log`, INFO) held one `request` line per request, with the full `uri` (for request 1 it contains `port=1111&port=2222`), and one `response` line with `200 OK`; no line mentioned the dropped value. (An earlier version of this file said the log held no line for the requests; that was wrong.)

#### Result

The tracker accepts a repeated `port`, `left`, `event`, `numwant` and `info_hash` and uses the
first value of each. The client is not told that the second value was dropped. Finding confirmed.

### V2 - Final recheck: a repeated scalar announce parameter is refused

- Goal: repeat V1 on the final build and compare each reply with the baseline.
- Date and time (UTC): 2026-12-14 11:14
- Artifact under test: `torrust-tracker` built with `cargo build --bin torrust-tracker` (`dev` profile) from the
  branch of issue #3234 at `690d0621d`, rebased onto `develop` at `8d788161f`. Toolchain `rustc 1.100.1 (20ddd0171
  2026-11-25)`, `curl 8.18.0`, Ubuntu, x86_64.
- Setup: the same as V1 (a copy of `share/default/config/tracker.development.sqlite3.toml` with the database path
  `./.tmp/dup-repro/sqlite3.db` and the bind addresses moved to `127.0.0.1:26868`, `26969`, `27070`, `27171` and
  `21212`), a fresh database. Started with `./target/debug/torrust-tracker --config-toml-path
  .tmp/dup-repro/tracker.toml`; it answered `GET /health_check` on port 27070 before the first request.
- Script: the script of V1, byte for byte (compared with `cmp` against the block in V1).
- Status: `DONE`

Raw output (`cat -v` applied, as in V1):

```text
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB0000-000000000001&port=1111&port=2222&left=100&compact=0
d14:failure reason48:Invalid announce request: param port is repeatede
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB0000-000000000002&port=3333&left=100&compact=0
d8:completei0e10:incompletei1e8:intervali120e12:min intervali120e5:peerslee
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB0000-000000000003&port=4444&left=0&left=100&compact=0
d14:failure reason48:Invalid announce request: param left is repeatede
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-qB0000-000000000004&port=5555&left=100&event=started&event=stopped&compact=0&numwant=1&numwant=50
d14:failure reason49:Invalid announce request: param event is repeatede
--- GET info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&info_hash=%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA&peer_id=-qB0000-000000000005&port=6666&left=100&compact=0
d14:failure reason53:Invalid announce request: param info_hash is repeatede
--- scrape of H2 alone (is peer 5 registered under H2?)
d5:filesd20:M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*d8:completei0e10:downloadedi0e10:incompletei0eeee
--- scrape of H1 and H2 together (repeated info_hash is how scrape asks for several)
d5:filesd20:;$U^DM-O_^QM-;M-[M-a ^\M-jjkM-tZM-n^[M-@d8:completei0e10:downloadedi0e10:incompletei1ee20:M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*M-*d8:completei0e10:downloadedi0e10:incompletei0eeee
```

| # | Peer | Repeated parameter | V1 (baseline) | V2 (this build) |
| - | ---- | ------------------ | ------------- | --------------- |
| 1 | 1 | `port` | accepted, first value used | refused: `Invalid announce request: param port is repeated` |
| 2 | 3 | `left` | accepted, first value used | refused: `param left is repeated` |
| 3 | 4 | `event`, `numwant` | accepted, first value used | refused: `param event is repeated` (the first repeated name in the order of the scalar set; `numwant` is repeated too and is not named) |
| 4 | 5 | `info_hash` | accepted, registered under H1 | refused: `param info_hash is repeated`; the scrape of H1 and H2 reports H1 `incomplete` 1 (peer 2 only) and H2 all zero, so peer 5 is registered under neither |
| 5 | - | scrape, `info_hash` repeated | both hashes reported | both hashes reported (unchanged) |

Peer 2 (a single `port`) was accepted, as in V1, and is the one `incomplete` peer of H1: the refused announces
registered nobody.

Log lines (`.tmp/dup-repro/tracker.log`, INFO): 9 `request` lines (the health check and the 8 probes) and 9 `response`
lines, all `200 OK`. The `request` lines carry the full `uri`, so an operator can find a repeated key there; the
`response` line shows only the status, not the `failure reason`. The refusal is therefore visible in the log as a request
whose `uri` repeats a key, not as a distinct response line (scenario M1 asked what the lines show).

#### Result

Every announce that repeats one of the ten scalar parameters is refused with a `failure reason` that names one repeated
parameter and echoes no value; a single-valued announce and a scrape with two `info_hash` values behave as in V1.

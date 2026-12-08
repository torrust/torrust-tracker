---
doc-type: manual-verification-evidence
issue-spec: docs/issues/drafts/http-announce-duplicate-params/ISSUE.md
last-updated-utc: "2026-12-08 19:04"
---

# Manual Verification Evidence

## Purpose

Record real verification of the behavior, performed with commands against a running tracker.

## Preserving Verification Artifacts

The run wrote its files under the git-ignored `.tmp/dup-repro/`. Everything the evidence relies on
is copied into this document: the configuration changes, the script and the replies.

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

One script sent five announces and two scrapes, one after another (no concurrency), for the info
hash `%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0` (H1) and `%AA` x 20 (H2). Peer ids
are `-qB0000-` followed by a 12-digit counter. Every announce used `compact=0` so the peer list
is readable. The request is the part after `GET /announce?`.

| # | Peer | Repeated parameter | Request (abridged) | What the reply shows |
| - | ---- | ------------------ | ------------------ | -------------------- |
| 1 | 1 | `port` | `port=1111&port=2222&left=100` | Accepted. Peer 2's next reply lists peer 1 with `port` 1111 (the first value). |
| 2 | 3 | `left` | `port=4444&left=0&left=100` | Accepted. The reply has `complete` 1: the peer counts as a seeder (the first value, 0). |
| 3 | 4 | `event`, `numwant` | `event=started&event=stopped&numwant=1&numwant=50` | Accepted. The peer stays registered (peer 5's reply lists it): `started` won over `stopped`. The reply lists one peer: `numwant=1` won over 50. |
| 4 | 5 | `info_hash` | `info_hash=H1&info_hash=H2&left=100` | Accepted, registered under H1. A scrape of H2 alone returns `complete` 0, `incomplete` 0, `downloaded` 0. |
| 5 | - | scrape, `info_hash` repeated (legitimate) | `/scrape?info_hash=H1&info_hash=H2` | Both hashes are reported (H1: `complete` 1, `incomplete` 4). |

Raw replies (`cat -v`; `M-` bytes are the binary info hash) of requests 1 and 2:

```text
--- GET ...&peer_id=-qB0000-000000000001&port=1111&port=2222&left=100&compact=0
d8:completei0e10:incompletei1e8:intervali120e12:min intervali120e5:peerslee
--- GET ...&peer_id=-qB0000-000000000002&port=3333&left=100&compact=0
d8:completei0e10:incompletei2e8:intervali120e12:min intervali120e5:peersld2:ip9:127.0.0.17:peer id20:-qB0000-0000000000014:porti1111eeee
--- GET ...&peer_id=-qB0000-000000000003&port=4444&left=0&left=100&compact=0
d8:completei1e10:incompletei2e8:intervali120e...
```

No reply was a `failure reason`, and the tracker log held no line for any of the requests.

#### Result

The tracker accepts a repeated `port`, `left`, `event`, `numwant` and `info_hash` and uses the
first value of each. The client is not told that the second value was dropped. Finding confirmed.

### V2 - Final recheck

Status: `TODO` (repeat V1 on the final build after the implementation).

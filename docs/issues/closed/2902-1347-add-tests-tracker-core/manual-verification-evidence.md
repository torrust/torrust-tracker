---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/2902-1347-add-tests-tracker-core/ISSUE.md
last-updated-utc: 2026-11-30 17:30
---

# Manual Verification Evidence

<!-- cspell:ignore Kmqy peerslee registerede whitelistede -->

## Purpose

Real use of the built tracker against the behavior `torrust-tracker-core` owns and the slices S1 to S5 pinned with
tests: persisted completed downloads that survive a restart, authentication keys in private mode, and the whitelist
in listed mode. Slices S1 to S5 changed tests and documentation only (apart from the corrections that landed with
them in `develop`), so the tracker built from this branch behaves as `develop` does. Everything below was run by hand;
the outputs are copied from the terminal.

## Environment and Prerequisites

- Date and time (UTC): 2026-11-30, 17:23 to 17:24.
- Artifact under test: the `torrust-tracker` debug binary built on the S5 branch, after its test commits (the last
  commit before the build was `docs(issues): [#2902] record no change for the crate root and the test support`, on top
  of `develop` at the merge of #3082).
- Operating system / environment: Linux, stable Rust 1.100.0, loopback interface; requests with `curl`.
- Setup: three isolated configurations, each with its own SQLite file under the git-ignored `.tmp/2902-manual/` and
  non-default loopback ports. `m1.toml` (M1) is embedded below; `m2.toml` (M2) differs by `private = true`, the
  database `.tmp/2902-manual/m2.sqlite3.db`, `persistent_torrent_completed_stat = false` and the ports `27071` and
  `21213`; `m3.toml` (M3) by `listed = true`, its own database, `persistent_torrent_completed_stat = false` and the
  ports `27072` and `21214`.

```toml
[metadata]
app = "torrust-tracker"
purpose = "configuration"
schema_version = "3.0.0"

[logging]
trace_filter = "info"
trace_style = "full"

[core]
inactive_peer_cleanup_interval = 120
listed = false
private = false

[core.database]
driver = "sqlite3"
path = ".tmp/2902-manual/m1.sqlite3.db"

[core.tracker_policy]
max_peer_timeout = 300
persistent_torrent_completed_stat = true
remove_peerless_torrents = false

[[http_trackers]]
bind_address = "127.0.0.1:27070"
tracker_usage_statistics = true
use_ip_from_query_string = false

[http_api]
bind_address = "127.0.0.1:21212"

[http_api.access_tokens]
admin = "MyAccessToken"
```

Started with `./target/debug/torrust-tracker --config-toml-path "$PWD/.tmp/2902-manual/<name>.toml"`. The startup was
confirmed with `ss -tln` (both ports listening) before the first request, and after each stop `ss -tln` showed
neither. The logs of the four runs contain no `WARN` or `ERROR` line and no panic (the only case-insensitive matches of
`error` were metric descriptions in the startup dump). Every step ran after the previous one had returned.

## Verification Processes

### M1 - Persisted downloads survive a restart

- Goal: the `downloaded` count of a scrape and the statistics are the same after a restart.
- Initial state: a fresh database, persistent completed statistics enabled.
- Status: `DONE`

#### Steps Performed

1. Start the tracker (`m1.toml`).
2. Announce `started` for the torrent `aaaa…aa` (20 bytes of `0xaa`), then `completed` from the same peer, with
   `curl -s "http://127.0.0.1:27070/announce?info_hash=%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa&peer_id=-qB00000000000000001&port=6881&uploaded=0&downloaded=100&left=0&event=completed&compact=0"`
   (the `started` request has `left=100` and `downloaded=0`).
3. Scrape: `curl -s "http://127.0.0.1:27070/scrape?info_hash=%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa"`.
4. Read the statistics: `curl -s http://127.0.0.1:21212/api/v1/stats -H "Authorization: Bearer MyAccessToken"` and the
   `/api/v1/metrics?format=prometheus` endpoint, keeping the downloads totals.
5. Stop the tracker (`kill` of its process) and start it again with the same configuration.
6. Scrape and read the statistics again.

#### Observed Result

Step 2 (first the `started`, then the `completed` announce):

```text
d8:completei0e10:incompletei1e8:intervali120e12:min intervali120e5:peerslee
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
```

Step 3 (before the restart; the 20-byte info hash key is shown as raw bytes):

```text
d5:filesd20:<20 bytes>d8:completei1e10:downloadedi1e10:incompletei0eeee
```

Step 4 (before the restart):

```text
{'torrents': 1, 'seeders': 1, 'completed': 1, 'leechers': 0}
tracker_core_in_session_torrents_downloads_total 1
tracker_core_persistent_torrents_downloads_total 1
```

Step 6 (after the restart; the peer is gone, the download count is not):

```text
d5:filesd20:<20 bytes>d8:completei0e10:downloadedi1e10:incompletei0eeee
{'torrents': 0, 'seeders': 0, 'completed': 1, 'leechers': 0}
tracker_core_persisted_torrents_downloads_total 1
tracker_core_persistent_torrents_downloads_total 1
```

#### Conclusion

Met: the scrape `downloaded` count is 1 before and after the restart, the REST statistics report `completed` 1 after
the restart with no torrent in memory, and the persisted downloads total is 1.

### M2 - Private-mode keys

- Goal: an announce with a valid key succeeds; without a key it is rejected with the authentication error.
- Initial state: a fresh database, private mode.
- Status: `DONE`

#### Steps Performed

1. Start the tracker (`m2.toml`).
2. Announce without a key: `curl -s "http://127.0.0.1:27071/announce?info_hash=%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa&port=6881&uploaded=0&downloaded=0&left=0&event=started&compact=0&peer_id=-qB00000000000000001"`.
3. Create a key: `curl -s -X POST http://127.0.0.1:21213/api/v1/key/3600 -H "Authorization: Bearer MyAccessToken"`.
4. Announce with the key: the request of step 2 to `/announce/<key>`.
5. Announce with a key that was never created: the same request to `/announce/AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA`.

#### Observed Result

Step 2:

```text
d14:failure reason102:Tracker authentication error: Missing authentication key: this tracker is private, use /announce/<key>e
```

Step 3 (a key made for this run only, expired with it):

```json
{"key":"33Kmqy8lqL7bUZINkhIAc21kSi7Z2ZgP","valid_until":1796063028,"expiry_time":"2026-11-30 18:23:48 UTC"}
```

Step 4:

```text
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
```

Step 5:

```text
d14:failure reason63:Tracker authentication error: Authentication key not registerede
```

#### Conclusion

Met. Without a key the announce fails with the authentication error that names the private mode; with the created
key it succeeds; a key that is not registered fails with its own message, which does not repeat the submitted key.

### M3 - Whitelist

- Goal: an unlisted torrent is rejected on a listed tracker and accepted once added through the REST API.
- Initial state: a fresh database, listed mode.
- Status: `DONE`

#### Steps Performed

1. Start the tracker (`m3.toml`).
2. Announce the unlisted torrent: `curl -s "http://127.0.0.1:27072/announce?info_hash=%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa%aa&port=6881&uploaded=0&downloaded=0&left=0&event=started&compact=0&peer_id=-qB00000000000000001"`.
3. Add it: `curl -s -i -X POST http://127.0.0.1:21214/api/v1/whitelist/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -H "Authorization: Bearer MyAccessToken"`.
4. Announce again with the request of step 2.

#### Observed Result

Step 2:

```text
d14:failure reason98:Tracker whitelist error: The torrent: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, is not whitelistede
```

Step 3 (status line and body):

```text
HTTP/1.1 200 OK
{"status":"ok"}
```

Step 4:

```text
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peerslee
```

#### Conclusion

Met: the first announce is rejected with the whitelist error, and after the REST call the same announce succeeds.

## Follow-Up

None.

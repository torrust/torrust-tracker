---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/torrent/manager.rs
status: proposed
semantic-links:
  related-artifacts:
    - packages/tracker-core/src/torrent/manager.rs
    - packages/tracker-core/src/statistics/persisted/downloads.rs
---

# Torrents Manager File Test Plan

Follow the shared [guidance](README.md). This plan covers the `manager.rs` part of ledger row 41,
`packages/tracker-core/src/torrent/manager.rs` (`TorrentsManager`). The other files of the row
(`services.rs`, `persisted_downloads.rs` and the two module files) get a no-change record after their mutation check.

## Current State

- **Unit-only coverage** (`--all-features --lib`, stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, S5 base `develop` at
  `082ad2452`, measured 2026-11-25): 151 / 157 lines, 162 / 169 regions. The uncovered lines are 66 (the `?` of
  `load_torrents_from_database` when the store fails) and 120 to 123 and 131 to 132 (the arguments of the two
  `tracing::info!` calls of `log_aggregate_swarm_metadata`: a test run has no logger).
- **Existing tests:** four: the downloads of all torrents are loaded from the database; a peer not updated after the
  cutoff is removed; a peerless torrent is removed when configured; a peerless torrent is kept when not.
- **Module-owned decisions** (read from the code):
  - The load returns the store's error unchanged and imports nothing when it fails.
  - A cleanup removes the peers older than the cutoff, which is now minus the policy's `max_peer_timeout`; a
    cutoff before the epoch is the epoch.
  - Peerless torrents are removed only when the policy says so.
- **Gaps found while planning:** no test keeps a **fresh** peer through a cleanup (all existing cases remove
  something), so a cutoff computed too far in the future, or a cleanup that removes every peer, would pass the
  suite; and the exact timeout boundary is not pinned.

## Maintainer Decision

Pending.

## Test Design

Tests join the file's `tests` module; the clock is `clock::Stopped`.

| Test | Cases | Assert |
| --- | --- | --- |
| a failed load returns the error and imports nothing | a mock `TorrentMetricsStore` whose `load_all_torrents_downloads` fails | `load_torrents_from_database` returns `Err`, and the in-memory repository has no torrent |
| a cleanup uses the timeout as its boundary (`rstest`) | the clock at 1,000 s and the timeout of the default policy; a peer updated one second after the cutoff; a peer updated exactly at the cutoff; a peer updated one second before it | the first is kept; the second is kept or removed as the swarm registry's `remove_inactive_peers` decides (read and pinned at implementation); the third is removed |
| a cleanup keeps what is not stale | a peer updated now | the peer and its torrent are still there |

**Not in this plan:** lines 120 to 123 and 131 to 132, the log arguments: no behavior to assert without a logger.

## Property-Test Decision

No `quickcheck`: three cases around one boundary.

## Named Mutations

| ID | Mutation | Expected killer |
| --- | --- | --- |
| M1 | `load_torrents_from_database` ignores the store error (`?` becomes `unwrap_or_default`) | the failed-load test |
| M2 | `load_torrents_from_database` imports nothing | the existing load test |
| M3 | `current_cutoff` adds the timeout instead of subtracting it | the boundary table and the fresh-peer test |
| M4 | `current_cutoff` is far in the future, so every peer is stale | the fresh-peer test (**no existing test**) |
| M5 | `current_cutoff` is the epoch, so no peer is stale | the existing removal test and the boundary table |
| M6 | `current_cutoff` is off by one second | the boundary table |
| M7 | `cleanup_torrents` skips `remove_inactive_peers` | the existing removal test |
| M8 | `remove_peerless_torrents` removes whatever the policy says | the existing retain test |
| M9 | `remove_peerless_torrents` never removes | the existing removal test |

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| G1 | TODO | The three tests. | They pass. |
| G2 | TODO | Run M1-M9; M4 and M6 show the value of the new tests. | Each killed by its expected case. |
| G3 | TODO | Record the results and ask for the completed-file review. | This record and the ledger. |

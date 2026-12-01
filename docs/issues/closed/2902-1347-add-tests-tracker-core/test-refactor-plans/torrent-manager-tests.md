---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/torrent/manager.rs
status: done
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

Plan approved on 2026-11-25: the failed-load test, the cleanup boundary table and the fresh-peer test, with the
mutants M1-M9 (and a tenth, M10, added to the sweep).

## Mutation Sweep Before Any Test (2026-11-26)

Each mutation applied alone and reverted, with `cargo test -p torrust-tracker-core --all-features --lib` (359 tests
with row 40's):

| ID | Mutation | Result |
| --- | --- | --- |
| M1 | `load_torrents_from_database` ignores the store error (`?` becomes `unwrap_or_default`) | **Survived** |
| M2 | `load_torrents_from_database` imports nothing | Killed by the load test |
| M3 | `current_cutoff` adds the timeout instead of subtracting it | **Survived** |
| M4 | `current_cutoff` is far in the future | **Survived** |
| M5 | `current_cutoff` is the epoch | **Survived** |
| M6a | the timeout is one second longer | **Survived** |
| M6b | the timeout is one second shorter | **Survived** |
| M7 | `cleanup_torrents` skips `remove_inactive_peers` | Killed by the removal test |
| M8 | the peerless-removal flag is inverted | Killed by 2 tests |
| M9 | peerless torrents are never removed | Killed by 2 tests |
| M10 | peerless torrents are removed whatever the flag says | **Survived: an equivalent mutant** (see below) |

M10 is equivalent: the swarm registry's `remove_peerless_torrents` checks the policy itself
(`should_be_removed` is `policy.remove_peerless_torrents && is_empty`), so the manager's own `if` repeats a check
that the registry makes, and no behavior depends on it. It stays as it is; this plan does not remove production code.

## Test Design

Tests join the file's `tests` module; the clock is `clock::Stopped`.

| Test | Cases | Assert |
| --- | --- | --- |
| a failed load returns the error | a mock `TorrentMetricsStore` whose `load_all_torrents_downloads` fails with `UpdateFailed` | `load_torrents_from_database` returns that error |
| a cleanup keeps only the peers updated after the cutoff (`rstest`) | the clock at 10,000 s and the default timeout of 900 s, so the cutoff is 9,100 s; a peer updated 1 s before the cutoff; exactly at it; 1 s after it; now | 0, 0, 1 and 1 peers are left: the swarm registry removes a peer updated **at or before** the cutoff, and the case at the cutoff pins that |

The fresh-peer test of the proposal is the last case of the table (a peer updated now survives): a separate test would
repeat the same setup. **Not in this plan:** lines 120 to 123 and 131 to 132, the arguments of the log calls: no
behavior to assert without a logger.

## Property-Test Decision

No `quickcheck`: four cases around one boundary.

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| G1 | DONE | The sweep M1-M10. | The table above: six survivors and one equivalent mutant. |
| G2 | DONE | The failed-load test and the boundary table. | They pass. |
| G3 | DONE | Run M1, M3-M6b and M10 again. | M10 stays alive as the equivalent mutant; the others are killed. |
| G4 | DONE | Record the results and ask for the completed-file review. | This record and the ledger. |

## Prose-First AAA Review

Temporary prose, written from this plan's Test Design, then compared with the code.

| Test | Arrange prose | Act prose | Assert prose | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_return_the_error_when_loading_the_downloads_fails` | A store whose load fails, a downloads repository over it and a manager. | Load the torrents from the database. | The store's error is returned. | Matches the code. |
| `it_should_keep_only_the_peers_updated_after_the_cutoff_of_the_peer_timeout` (cases) | The clock stopped at 10,000 s and a peer announced at the case's distance from the cutoff. | Clean up the torrents. | The peer is left only when it was updated after the cutoff. | Matches the code. The default-timeout assertion in the Arrange keeps the "now" case honest. |

Smells found: none. The assertion in the Arrange fixes the timeout the last case assumes; the other cases are
relative to the cutoff.

## Results

- **Coverage** (stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, `--all-features --lib`, clean coverage target
  directory, 2026-11-26, with row 40's tests): the file 151 / 157 lines to 169 / 175, regions 162 / 169 to 183 / 189,
  functions 26 / 26 to 29 / 29 (the counts include the test module). The lines left are the two log calls, 120 to 123
  and 131 to 132. The package's unit-only lines 5,787 / 6,547 (88.39%), regions 6,397 / 7,294 (87.70%), functions
  1,021 / 1,216 (83.96%). The failed-load line (66) is now covered.
- **Tests:** 5 added (1 failed load, 4 boundary cases).
- **Mutations** after the tests: M1 killed by the failed-load test; M3 and M4 by the cases after the cutoff and now;
  M5 by the cases before and at the cutoff; M6a by the case at the cutoff; M6b by the case one second after it;
  M10 equivalent. The file was restored and compared after each run.
- **Review outcome:** the maintainer approved the completed file on 2026-11-26.
- **Validation:** `cargo clippy -p torrust-tracker-core --all-targets --all-features` (only the existing
  `axum::serve` warning), `cargo +nightly fmt --all -- --check` pass; `cargo machete` runs with the commit.

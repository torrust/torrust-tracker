---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/torrent/repository/in_memory.rs
status: done
semantic-links:
  related-artifacts:
    - packages/tracker-core/src/torrent/repository/in_memory.rs
    - packages/udp-core/src/container.rs
    - packages/udp-server/src/handlers/announce.rs
---

# Torrent In-Memory Repository File Test Plan

Follow the shared [guidance](README.md). This plan covers ledger row 40,
`packages/tracker-core/src/torrent/repository/in_memory.rs` (`InMemoryTorrentRepository`).

## Current State

- **Unit-only coverage** (`--all-features --lib`, stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, S5 base `develop` at
  `082ad2452`, measured 2026-11-25): 56 / 60 lines, 64 / 70 regions, 23 / 25 functions. The uncovered lines are
  177 to 179: the body of `get_torrent_peers`, and the two functions that stand for it are the method and its
  async block.
- **Existing tests:** none in the file. Every other method is reached through the handlers, the manager and the
  services of the package.
- **What the file decides:** the repository is a wrapper over the swarm registry: each method forwards to the
  registry, and the registry owns the rules (which peers are returned, how swarms are counted). The file adds no
  rule of its own, so the S4 decision for pure forwarding applies (no test of a delegation: it would repeat the
  registry's own tests).
- **The one exception found while planning:** `get_torrent_peers` is public API of a published crate, **no test in the
  package calls it**, and its callers are in `udp-core` and `udp-server`. A mutant that makes it return an empty list
  survives every test of this package, as the two return values of the in-memory whitelist did in row 38. The
  mutation check of this plan confirms that for every method before anything is written.

## Maintainer Decision

Plan approved on 2026-11-25 (amended the same day after the sweep): one test table for `get_torrent_peers`, no test for pure delegations, and a sweep of
all fifteen methods first, reporting any other survivor. The sweep found **five survivors**, and the maintainer
decided on 2026-11-25 to **pin all five**: `get_torrent_peers`, `contains`, `count_peers`, `count_peerless_torrents`
and `get_aggregate_swarm_metadata`.

## Mutation Sweep Before Any Test (2026-11-25)

Each mutation applied alone to the file and reverted, with `cargo test -p torrust-tracker-core --all-features --lib`
(349 tests):

| ID | Mutation | Result |
| --- | --- | --- |
| M1 | `handle_announcement` does nothing | Killed by 16 tests |
| M2 | `remove_inactive_peers` does nothing | Killed by 2 tests |
| M3 | `remove_peerless_torrents` does nothing | Killed by 2 tests |
| M4 | `get` finds nothing | Killed by 4 tests |
| M5 | `get_paginated` returns an empty list | Killed by 4 tests |
| M6 | `get_swarm_metadata` returns `None` | Killed by 3 tests |
| M7 | `get_swarm_metadata_or_default` returns the default | Killed by 4 tests |
| M8 | `get_peers_for` returns an empty list | Killed by 2 tests |
| M9 | `get_torrent_peers` returns an empty list | **Survived** |
| M10 | `get_torrent_peers` ignores the limit | **Survived** |
| M11 | `get_aggregate_swarm_metadata` returns the default | **Survived** |
| M12 | `count_peerless_torrents` returns 0 | **Survived** |
| M13 | `count_peers` returns 0 | **Survived** |
| M14 | `import_persistent` does nothing | Killed by 1 test |
| M15a | `contains` always true | Killed by 1 test |
| M15b | `contains` always false | **Survived** |

## Test Design

Tests join a new `tests` module of the file, with a helper that announces peers to a torrent. The peers are the
shared `complete_peer()` and `incomplete_peer()` (different ids and addresses).

| Test | Cases | Assert |
| --- | --- | --- |
| at most the requested number of peers (`rstest`) | two peers announced; a limit of 0, 1, 2 and 10 | 0, 1, 2 and 2 peers, each one of the announced peers |
| no peers for an unknown torrent | an empty repository | no peer |
| whether it has a torrent (`rstest`) | a torrent with a peer; an unknown torrent | `contains` is `true`, then `false` |
| the peers of all torrents are counted | three peers on two torrents | `count_peers` is 3 |
| only torrents without peers are counted as peerless | a stale peer on one torrent, a fresh peer on another, a cleanup between | `count_peerless_torrents` is 1 |
| no torrent is peerless when every torrent has peers (added after the T4 mutation run) | one torrent with a peer | `count_peerless_torrents` is 0 |
| the swarm metadata is aggregated | a seeder and a leecher on one torrent, a leecher on another | 2 torrents, 1 complete, 2 incomplete, 0 downloaded |

## Property-Test Decision

No `quickcheck`: counts and a limit over a handful of fixed swarms.

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| P1 | DONE | The sweep M1-M15. | The table above: five survivors. |
| P2 | DONE | The eleven tests (six `rstest` cases and five single tests). | They pass. |
| P3 | DONE | Run M9-M13 and M15b again. | Each killed by its test. |
| P4 | DONE | Record the results and ask for the completed-file review. | This record and the ledger. |

## Prose-First AAA Review

Temporary prose, written from this plan's Test Design, then compared with the code.

| Test | Arrange prose | Act prose | Assert prose | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_return_at_most_the_requested_number_of_peers` (cases) | A repository with two peers announced to one torrent. | Get the torrent's peers with the case's limit. | The count is the smaller of the limit and two, and each peer is an announced one. | Matches the code. |
| `it_should_return_no_peers_for_a_torrent_the_repository_does_not_have` | An empty repository. | Get the peers of an unknown torrent. | There is none. | Matches the code. |
| `it_should_report_whether_it_has_a_torrent` (cases) | A repository with the torrent announced, or empty. | Ask whether it contains the torrent. | The answer is whether it was announced. | Matches the code. |
| `it_should_count_the_peers_of_all_torrents` | Three peers on two torrents. | Count the peers. | Three. | Matches the code. |
| `it_should_count_only_the_torrents_that_have_no_peers` | A stale peer on one torrent and a fresh one on another, then the stale one removed by a cleanup. | Count the peerless torrents. | One. | Matches the code. The cleanup is part of the Arrange: it makes the torrent peerless. |
| `it_should_count_no_peerless_torrents_when_every_torrent_has_peers` | One torrent with a peer. | Count the peerless torrents. | None. | Matches the code. |
| `it_should_aggregate_the_swarm_metadata_of_all_torrents` | A seeder and a leecher on one torrent, a leecher on another. | Get the aggregate metadata. | Two torrents, one complete, two incomplete, no downloads. | Matches the code. |

Smells found: none. The `announce` helper holds the Arrange loop shared by the tests.

## Results

- **Coverage** (stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, `--all-features --lib`, clean coverage target
  directory, 2026-11-25): the file 56 / 60 lines to 123 / 123, regions 64 / 70 to 157 / 157, functions
  23 / 25 to 36 / 36 (the counts include the test module). The package's unit-only lines 5,770 / 6,529 (88.37%),
  regions 6,376 / 7,273 (87.67%), functions 1,018 / 1,213 (83.92%).
- **Tests:** 11 added (4 limit cases, 1 unknown torrent, 2 `contains` cases, 4 counting and aggregate tests). The fourth counting test, of the zero case of `count_peerless_torrents`, was added after the bounded mutation run of T4 showed that the test expecting exactly one peerless torrent passed a method that always returned 1 ([mutation evidence](../mutation-evidence.md)).
- **Mutations** after the tests: M9 killed by three limit cases; M10 killed by the limits of 0 and 1; M11 killed by
  the aggregate test; M12 killed by the peerless test; M13 killed by the peers test; M15b killed by the
  torrent-with-peers case. The file was restored and compared after each run.
- **Review outcome:** the maintainer approved the completed file on 2026-11-26.
- **Validation:** `cargo +nightly fmt --all -- --check` passes; clippy and `cargo machete` run with the commit.

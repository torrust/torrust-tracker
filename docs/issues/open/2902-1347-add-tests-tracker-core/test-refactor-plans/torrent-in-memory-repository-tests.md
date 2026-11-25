---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/torrent/repository/in_memory.rs
status: proposed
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

Pending. Recommended: **add one test table for `get_torrent_peers`** (row 38 precedent: a public method whose
behavior no test of the package pins), and **no change** for the other methods, after the mutation check below.
The alternative is no change for the whole file, with the dependent packages' tests as the only protection.

## Test Design

One `rstest` table in a new `tests` module of the file; the repository is built over an empty registry and two peers
with different ids and addresses announce to one torrent.

| Case | Arrange | Act | Assert |
| --- | --- | --- | --- |
| a limit of zero | two peers announced | `get_torrent_peers(info_hash, 0)` | no peer |
| a limit of one | two peers announced | `get_torrent_peers(info_hash, 1)` | one peer, one of the two |
| a limit equal to the peers | two peers announced | `get_torrent_peers(info_hash, 2)` | both peers |
| a limit above the peers | two peers announced | `get_torrent_peers(info_hash, 10)` | both peers |
| an unknown torrent | no announcement | `get_torrent_peers(info_hash, 10)` | no peer |

## Property-Test Decision

No `quickcheck`: a count bounded by a limit, five cases.

## Named Mutations

The sweep runs on every method of the file, each applied alone with the file restored and compared afterwards.

| ID | Mutation | Expected killer |
| --- | --- | --- |
| M1 | `handle_announcement` does nothing | the handler tests (existing) |
| M2 | `remove_inactive_peers` does nothing | the manager tests (existing) |
| M3 | `remove_peerless_torrents` does nothing | the manager tests (existing) |
| M4 | `get` finds nothing | existing tests |
| M5 | `get_paginated` returns an empty list | the services tests |
| M6 | `get_swarm_metadata` returns `None` | existing tests |
| M7 | `get_swarm_metadata_or_default` returns the default | the scrape tests |
| M8 | `get_peers_for` returns an empty list | the announce tests |
| M9 | `get_torrent_peers` returns an empty list | **the table; expected to survive today** |
| M10 | `get_torrent_peers` ignores the limit | the limits of the table |
| M11 | `get_aggregate_swarm_metadata` returns the default | existing tests |
| M12 | `count_peerless_torrents` returns 0 | existing tests |
| M13 | `count_peers` returns 0 | existing tests |
| M14 | `import_persistent` does nothing | the manager test |
| M15 | `contains` always true or always false | existing tests |

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| P1 | TODO | Run M1-M15 and record which survive. | The table below. |
| P2 | TODO | The five-case table, if approved. | They pass. |
| P3 | TODO | Run M9 and M10 again; record the results and ask for the completed-file review. | This record and the ledger. |

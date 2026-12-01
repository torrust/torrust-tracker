---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/torrent/persisted_downloads.rs
status: done
semantic-links:
  related-artifacts:
    - packages/tracker-core/src/torrent/services.rs
    - packages/tracker-core/src/torrent/persisted_downloads.rs
    - packages/tracker-core/src/torrent/mod.rs
    - packages/tracker-core/src/torrent/repository/mod.rs
---

# Torrent Services, Persisted Downloads and Module Files Record

Follow the shared [guidance](README.md). This record covers the other four files of ledger row 41:
`torrent/services.rs`, `torrent/persisted_downloads.rs`, `torrent/mod.rs` and `torrent/repository/mod.rs`
(`manager.rs` has [its own plan](torrent-manager-tests.md)). Decision: `services.rs` and the two module files are
**no change**; `persisted_downloads.rs` gets two tests.

## Current State

- **Unit-only coverage** (`--all-features --lib`, stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, S5 base `develop` at
  `082ad2452`, measured 2026-11-25): `services.rs` 272 / 272 lines, 240 / 240 regions; `persisted_downloads.rs`
  22 / 22, 21 / 21; `torrent/mod.rs` has no executable line (declarations and documentation) and
  `torrent/repository/mod.rs` is two module declarations.
- **Existing tests:** `services.rs` has the tests of the three functions (a torrent's info, a page of torrents, the
  info of several torrents, with limits, pagination and ordering). `persisted_downloads.rs` has no test of its own;
  the announce and scrape handler tests reach it.
- **Module-owned decisions:** the three service functions map the swarm's metadata to `seeders`, `completed` and
  `leechers`, return the peers of one torrent only in `get_torrent_info`, honor the pagination, and skip unknown
  torrents in `get_torrents`. `PersistedDownloads` returns `None` (`load`) or an empty map (`load_many`) when it is
  disabled, and `load_many` runs no query for an empty list.

## Maintainer Decision

Decided on 2026-11-26 after the sweep below: **add a test for the disabled lookup** (the one survivor), and record the
other files as no change.

## Mutation Sweep (2026-11-26)

Each mutation applied alone and reverted, with `cargo test -p torrust-tracker-core --all-features --lib`:

| ID | File | Mutation | Result |
| --- | --- | --- | --- |
| S1 | `services.rs` | `get_torrent_info`: seeders read from the incomplete count | Killed by 1 test |
| S2 | `services.rs` | `get_torrent_info`: completed read from the complete count | Killed by 1 test |
| S3 | `services.rs` | `get_torrent_info`: leechers read from the complete count | Killed by 1 test |
| S4 | `services.rs` | `get_torrent_info`: the peers list is empty | Killed by 1 test |
| S5 | `services.rs` | `get_torrents_page`: seeders from the incomplete count | Killed by 3 tests |
| S6 | `services.rs` | `get_torrents_page`: completed from the complete count | Killed by 3 tests |
| S7 | `services.rs` | `get_torrents_page`: leechers from the complete count | Killed by 3 tests |
| S8 | `services.rs` | `get_torrents_page`: the pagination is ignored | Killed by 2 tests |
| S9 | `services.rs` | `get_torrents`: seeders from the incomplete count | Killed by 1 test |
| S10 | `services.rs` | `get_torrents`: completed from the complete count | Killed by 1 test |
| S11 | `services.rs` | `get_torrents`: leechers from the complete count | Killed by 1 test |
| S12 | `services.rs` | `get_torrents`: every torrent is skipped | Killed by 1 test |
| D1 | `persisted_downloads.rs` | `load` returns `Some(0)` when disabled | **Survived** |
| D2 | `persisted_downloads.rs` | `load` returns `None` when enabled (first draft did not compile) | Killed by 1 test |
| D3 | `persisted_downloads.rs` | `load_many` queries for an empty list | Killed by 1 test |
| D4 | `persisted_downloads.rs` | `load_many` returns an empty map when enabled (first draft did not compile) | Killed by 3 tests |
| D5 | `persisted_downloads.rs` | `enabled` stores no repository | Killed by 4 tests |

D1 survives because the swarm registry treats a persisted count of `Some(0)` like `None` for a new swarm, so announce
and scrape behave the same; only the documented return value differs.

## Test Design

Two tests in a new `tests` module of `persisted_downloads.rs`:

| Test | Assert |
| --- | --- |
| a disabled lookup finds no persisted count | `load` returns `Ok(None)` |
| a disabled lookup finds no counts for several torrents | `load_many` returns an empty map |

## Named Mutations

D1 and a new D6 (`load_many` returns a count for each requested torrent when disabled): D1 is killed by the first
test and D6 by the second.

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| R1 | DONE | The sweep S1-S12 and D1-D5. | The table above: one survivor. |
| R2 | DONE | The two tests. | They pass. |
| R3 | DONE | Run D1 and D6 again. | Each killed by its test. |
| R4 | DONE | Record the results and ask for the completed-file review. | This record and the ledger. |

## Prose-First AAA Review

Temporary prose, written from this plan's Test Design, then compared with the code.

| Test | Arrange prose | Act prose | Assert prose | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_find_no_persisted_count_when_the_lookup_is_disabled` | A disabled lookup. | Load the count of one torrent. | There is none. | Matches the code. |
| `it_should_find_no_persisted_counts_for_several_torrents_when_the_lookup_is_disabled` | A disabled lookup. | Load the counts of two torrents. | The result is empty. | Matches the code. |

Smells found: none.

## Results

- **Coverage** (stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, `--all-features --lib`, clean coverage target
  directory, 2026-11-26, with the other S5 tests so far): `persisted_downloads.rs` 22 / 22 lines to 38 / 38, regions
  21 / 21 to 42 / 42, functions 6 / 6 to 10 / 10 (the counts include the test module); `services.rs` stays 272 / 272.
  The package's unit-only lines 5,804 / 6,563 (88.44%), regions 6,419 / 7,315 (87.75%), functions
  1,025 / 1,220 (84.02%).
- **Tests:** 2 added.
- **Mutations:** D1 killed by the first test and D6 by the second; the file was restored and compared after each run.
  The other sixteen mutants were killed before any test was added.
- **Review outcome:** the maintainer approved the completed file and the no-change decisions on 2026-11-26.
- **Validation:** `cargo clippy -p torrust-tracker-core --all-targets --all-features` (only the existing
  `axum::serve` warning) and `cargo +nightly fmt --all -- --check` pass; `cargo machete` runs with the commit.

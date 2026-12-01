---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/announce_handler.rs
status: done
semantic-links:
  related-artifacts:
    - packages/tracker-core/src/announce_handler.rs
    - packages/tracker-core/src/scrape_handler.rs
    - packages/tracker-core/src/torrent/persisted_downloads.rs
---

# Announce Handler File Test Plan

Follow the shared [guidance](README.md). This plan covers ledger row 42, `packages/tracker-core/src/announce_handler.rs`
(`AnnounceHandler`, `PeersWanted` and the peer address assignment).

## Current State

- **Unit-only coverage** (`--all-features --lib`, stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, S5 base `develop` at
  `082ad2452`, measured 2026-11-25): 392 / 393 lines, 460 / 465 regions. The uncovered line 633 is the second
  operand of an `||` in a test assertion; the uncovered regions of lines 184 and 189 are the two `?` of
  `handle_announcement`: a rejected torrent and a failed persisted-downloads load.
- **Existing tests:** peer address assignment (a loopback client with and without a configured external address, for
  both IP versions, and an unspecified external address), the announce data (empty list for the first peer, the
  previously announced peers, a subset, the swarm stats for a seeder, a leecher and a completing peer) and the
  `PeersWanted` conversions. No test announces to a **listed tracker** a torrent that is not whitelisted, none makes
  the persisted lookup fail, and no test reads the announce **policy** or the lookup's non-repetition.
- **Module-owned decisions** (read from the code):
  - The announce is rejected before anything is recorded when the torrent is not whitelisted, and the error is
    `AnnounceError::Whitelist`.
  - The persisted downloads are read only for a torrent absent from memory; a failed read is
    `AnnounceError::Database` and records no peer.
  - The announce data carries the configured announce policy, the peers limited by the client's wish and the
    configured maximum, and the swarm metadata.

## Mutation Sweep Before Any Test (2026-11-26)

Each mutation applied alone and reverted, with `cargo test -p torrust-tracker-core --all-features --lib`:

| ID | Mutation | Result |
| --- | --- | --- |
| A1 | the whitelist rejection is ignored (`?` becomes `drop`) | **Survived** |
| A2 | the peer address is not assigned | Killed by 1 test |
| A3 | a failed persisted-downloads load is ignored (`?` becomes `unwrap_or_default`) | **Survived** |
| A4 | the loaded downloads are discarded | Killed by 1 test |
| A5 | the lookup runs only for a torrent in memory (condition inverted) | Killed by 1 test |
| A6 | the lookup always runs, also for a torrent in memory | **Survived** |
| A7 | the lookup never runs | Killed by 1 test |
| A8 | the configured maximum of peers is ignored (`limit(usize::MAX)`; first draft did not compile) | **Survived** (found by the rerun) |
| A9 | the announce data carries the default policy, not the configured one | **Survived** |
| A10 | `from_client_request(0)` wants only zero peers | Killed by 1 test |
| A11 | `from_client_request(1)` wants as many as possible | **Survived** |
| A12 | `AsManyAsPossible` returns zero peers | Killed by 4 tests |
| A13 | the limit takes the larger of the wish and the maximum | Killed by 5 tests |
| A14 | `from_client_request` wants one peer more than asked | Killed by 1 test |
| A15 | the external address is used for a non-loopback client | Killed by 4 tests |
| A16 | an unspecified external address is used | Killed by 8 tests |
| A17 | the unspecified guard is removed | Killed by 4 tests |
| A18 | `PeersWanted::only` loses an amount (first draft did not compile) | Killed by 4 tests (rerun) |

## Maintainer Decision

Plan approved on 2026-11-25: five tests for the five survivors, then A8 and A18 run again. The rerun of A8 (rewritten so
it compiles) survived too, so a sixth test pins the configured maximum of peers (see Results).

## Test Design

A new module `with_its_collaborators_under_control` in the file's `tests` module, over a core configuration, an
in-memory torrent repository and, where the persisted lookup matters, a `MockTorrentMetricsStore`:

| Test | Cases | Assert |
| --- | --- | --- |
| a torrent is announced to a listed tracker only when it is whitelisted (`rstest`) | a listed tracker with an empty whitelist; the same with the torrent whitelisted | `Err(AnnounceError::Whitelist(_))` and no torrent in memory; then `Ok` and the torrent in memory |
| a failed persisted lookup fails the announce | a mock store whose `load_torrent_downloads` fails | `Err(AnnounceError::Database(_))` and no torrent in memory |
| a torrent in memory is not read again | a mock store expecting exactly one `load_torrent_downloads`; two announces of one torrent | both succeed; a second read would fail the mock |
| the peers are capped at the configured maximum | a maximum of one peer, two peers announced, a client wanting every peer | one peer |
| the announce data carries the configured policy | a non-default interval, minimum interval and maximum | the announce data's policy equals the configured one |
| a client wanting one peer | `from_client_request(1)` | it equals `PeersWanted::only(1)` (in the existing `PeersWanted` module) |

## Property-Test Decision

No `quickcheck`: the cases are about control flow and one conversion; the existing tests cover the limits.

## Named Mutations

A1, A3, A6, A8, A9, A11 (survivors) and A18 (rewritten so it compiles): each killed by the test of its row in the sweep.

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| H1 | DONE | The sweep A1-A18. | The table above: five survivors and two drafts that did not compile. |
| H2 | DONE | The seven tests (the whitelist table has two cases). | They pass (33 in the file's modules). |
| H3 | DONE | Run A1, A3, A6, A8, A9, A11 and A18 again. | Each killed by its test. |
| H4 | DONE | Record the results and ask for the completed-file review. | This record and the ledger. |

## Prose-First AAA Review

Temporary prose, written from this plan's Test Design, then compared with the code.

| Test | Arrange prose | Act prose | Assert prose | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_announce_a_torrent_to_a_listed_tracker_only_when_it_is_whitelisted` (cases) | A listed tracker, with the torrent whitelisted in one case, and a handler over it. | Announce the torrent. | It succeeds only when whitelisted, fails with the whitelist error otherwise, and only an accepted announce records the torrent. | Matches the code. |
| `it_should_fail_and_record_nothing_when_loading_the_persisted_downloads_fails` | A store whose lookup fails and a handler over it. | Announce a torrent. | The announce fails with the database error and no torrent is recorded. | Matches the code. |
| `it_should_not_read_the_persisted_downloads_of_a_torrent_that_is_already_in_memory` | A store that allows one read, and a first announce of the torrent. | Announce the torrent again. | It succeeds; a second read would fail the mock. | Matches the code. The first announce is part of the Arrange. |
| `it_should_cap_the_peers_at_the_configured_maximum_per_announce` | A maximum of one peer and two announced peers. | Announce as a client wanting every peer. | One peer is returned. | Matches the code. |
| `it_should_return_the_configured_announce_policy` | A non-default announce policy. | Announce a torrent. | The announce data carries that policy. | Matches the code. |
| `it_should_want_only_one_peer_when_the_client_asks_for_one` | None. | Convert a wish of one. | It equals the one-peer wish. | Matches the code. |

Smells found: none.

## Results

- **Coverage** (stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, `--all-features --lib`, clean coverage target
  directory, 2026-11-26, with the other S5 tests so far): the file 392 / 393 lines to 514 / 515, regions 460 / 465 to
  587 / 590, functions 52 / 52 to 67 / 67 (the counts include the test module). The line left is 633, the second operand
  of an `||` in an existing test assertion. The package's unit-only lines 5,926 / 6,685 (88.65%), regions
  6,546 / 7,440 (87.98%), functions 1,040 / 1,235 (84.21%).
- **Tests:** 7 added (2 whitelist cases, 5 single tests).
- **Mutations:** A1 killed by the unlisted-torrent case; A3 by the failed-lookup test; A6 by the no-repeated-read test;
  A8 by the maximum test; A9 by the policy test; A11 by the one-peer wish; A18 by four existing tests. The file was
  restored and compared after each run.
- **Review outcome:** the maintainer approved the completed file on 2026-11-26.
- **Validation:** `cargo clippy -p torrust-tracker-core --all-targets --all-features` (only the existing
  `axum::serve` warning) and `cargo +nightly fmt --all -- --check` pass; `cargo machete` runs with the commit.

---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/container.rs
status: done
semantic-links:
  related-artifacts:
    - packages/tracker-core/src/container.rs
    - packages/tracker-core/src/statistics/mod.rs
---

# Tracker Core Container File Test Plan

Follow the shared [guidance](README.md). This plan covers ledger row 44, `packages/tracker-core/src/container.rs`
(`TrackerCoreContainer::initialize_from`). The ledger named one candidate (the `Persistence` error mapping); the
mutation check of the slice found the wiring of the container unprotected.

## Current State

- **Unit-only coverage** (`--all-features --lib`, stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, S5 base `develop` at
  `082ad2452`, measured 2026-11-25): 137 / 139 lines, 133 / 136 regions, 10 / 11 functions. The uncovered line is 86,
  the `Persistence` error mapping.
- **Existing tests:** four: a container without persistence, the typed error when persistent statistics lack
  persistence, a container with supplied persistence, and the persisted downloads loaded by the container's announce
  handler. None checks that the services of the container **share their collaborators**.
- **What the file decides:** the container is only wiring: which repository each service receives. A service wired to a
  fresh repository of its own would compile, pass every test of the service alone, and break the tracker.

## Mutation Sweep Before Any Test (2026-11-26)

Each mutation applied alone and reverted, with `cargo test -p torrust-tracker-core --all-features --lib`:

| ID | Mutation | Result |
| --- | --- | --- |
| B1 | the database initialization error is mapped to the other error variant | **Survived** |
| B2 | missing persistence panics instead of returning the typed error | Killed by 1 test |
| B3 | the handlers are chosen by the inverted persistent-statistics flag | Killed by 3 tests |
| B4 | the statistics repository receives its two flags swapped | **Survived** |
| B5 | the whitelist manager receives a fresh in-memory whitelist | **Survived** |
| B6 | the keys handler receives a fresh in-memory key repository | **Survived** |
| B7 | the in-memory torrents receive a fresh swarm registry (first draft did not compile) | Killed by 1 test (rerun) |
| B8 | the authentication service receives a fresh in-memory key repository | **Survived** |
| B9 | the whitelist authorization receives a fresh in-memory whitelist | **Survived** |
| B10 | the persistence is not built although a database is supplied | Killed by 2 tests |
| B11 | the torrents manager receives a fresh in-memory torrent repository | **Survived** |

## Maintainer Decision

Plan approved on 2026-11-25: wiring tests for the survivors, each through the public fields of the container.

## Test Design

Tests join the file's `tests` module (and a helper that initializes a container over a configuration):

| Test | Cases | Assert |
| --- | --- | --- |
| an unusable database is a persistence error | a SQLite path inside a directory that does not exist | `Err(Error::Persistence { .. })` |
| the whitelist services share one whitelist | a listed tracker; a torrent added by the whitelist manager | the container's in-memory whitelist contains it, and the container's authorization accepts it |
| the key services share one key repository | a private tracker; a key added by the keys handler | the container's authentication service accepts it |
| the torrents are shared with the announce handler, the registry and the manager | a peer announced by the container's handler, then a cleanup after the peer timeout | the torrent is in the container's repository and in the registry; the cleanup removes it |
| the statistics repository follows the configuration (`rstest`) | usage statistics only; persisted statistics only | the in-session and persisted totals are registered exactly as configured |

## Property-Test Decision

No `quickcheck`: wiring has no input space.

## Named Mutations

B1, B4, B5, B6, B8, B9, B11 (survivors) and B7 (rewritten so it compiles): each killed by the test of its row.

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| W1 | DONE | The sweep B1-B11. | The table above: seven survivors and one draft that did not compile. |
| W2 | DONE | The four single tests and the two-case statistics table. | They pass. |
| W3 | DONE | Run B1, B4-B9 and B11 again. | Each killed by its test. |
| W4 | DONE | Record the results and ask for the completed-file review. | This record and the ledger. |

## Prose-First AAA Review

Temporary prose, written from this plan's Test Design, then compared with the code.

| Test | Arrange prose | Act prose | Assert prose | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_return_a_persistence_error_when_the_database_cannot_be_initialized` | A configuration whose database path is in a missing directory. | Initialize the container. | The result is the persistence error. | Matches the code. |
| `it_should_share_one_whitelist_between_the_whitelist_services` | A container for a listed tracker. | Add a torrent with the whitelist manager. | The container's whitelist contains it and its authorization accepts it. | Matches the code. |
| `it_should_share_one_key_repository_between_the_key_services` | A container for a private tracker. | Add a key with the keys handler. | The container's authentication service accepts the key. | Matches the code. |
| `it_should_share_the_torrents_between_the_announce_handler_the_registry_and_the_torrents_manager` | A container and a peer announced through it with the stopped clock; the clock then moved past the peer timeout. | Clean up the torrents. | The announce had recorded the torrent in the repository and the registry; the cleanup removes it from the repository. | Matches the code. The announce and the clock are part of the Arrange; the first assertion records what the announce did. |
| `it_should_register_the_statistics_that_the_configuration_enables` (cases) | A container for a configuration with one of the two statistics enabled. | Read which downloads totals the statistics repository registered. | Exactly the enabled one is registered. | Matches the code. |

Smells found: none beyond the long name of the torrents test, which names the three collaborators it checks.

## Results

- **Coverage** (stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, `--all-features --lib`, clean coverage target
  directory, 2026-11-26, with the other S5 tests so far): the file 137 / 139 lines to 265 / 265, regions 133 / 136 to
  235 / 235, functions 10 / 11 to 23 / 23 (the counts include the test module). The `Persistence` mapping (line 86) runs.
  The package's unit-only lines 6,054 / 6,811 (88.89%), regions 6,648 / 7,539 (88.18%), functions
  1,053 / 1,247 (84.44%).
- **Tests:** 6 added (4 single tests and 2 statistics cases).
- **Mutations:** B1 killed by the persistence-error test; B4 by both statistics cases; B5 and B9 by the whitelist
  test; B6 and B8 by the key test; B7 and B11 by the torrents test. The file was restored and compared after each run.
- **Review outcome:** the maintainer approved the completed file on 2026-11-26.
- **Validation:** `cargo clippy -p torrust-tracker-core --all-targets --all-features` (only the existing
  `axum::serve` warning) and `cargo +nightly fmt --all -- --check` pass; `cargo machete` runs with the commit.

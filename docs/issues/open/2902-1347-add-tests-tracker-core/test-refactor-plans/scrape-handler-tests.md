---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/scrape_handler.rs
status: done
semantic-links:
  related-artifacts:
    - packages/tracker-core/src/scrape_handler.rs
    - packages/tracker-core/src/announce_handler.rs
    - packages/tracker-core/src/whitelist/authorization.rs
---

# Scrape Handler File Test Plan

Follow the shared [guidance](README.md). This plan covers ledger row 43, `packages/tracker-core/src/scrape_handler.rs`
(`ScrapeHandler`). The ledger said "no change"; the mutation check of the slice found otherwise.

## Current State

- **Unit-only coverage** (`--all-features --lib`, stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, S5 base `develop` at
  `082ad2452`, measured 2026-11-25): 184 / 184 lines, 212 / 212 regions.
- **Existing tests:** a scrape of one, several and many torrents, an unknown torrent (zeroed metadata), a swarm in
  memory read without the persisted lookup, the persisted downloads of the torrents absent from memory in one query,
  a repeated hash looked up once, a failed lookup surfacing as `ScrapeError::Database`. All run on a **public**
  tracker: no test scrapes a torrent that is **not whitelisted**.
- **Module-owned decision:** a scrape of a torrent that the whitelist rejects reports zeroed metadata and never reads
  the swarm, so a listed tracker does not reveal the size of a swarm it does not serve.

## Mutation Sweep Before Any Test (2026-11-26)

Each mutation applied alone and reverted, with `cargo test -p torrust-tracker-core --all-features --lib`:

| ID | Mutation | Result |
| --- | --- | --- |
| C1 | a rejected torrent reports its real swarm metadata | **Survived** |
| C2 | no torrent is recorded as absent from memory (first draft did not compile) | Killed by 3 tests (rerun) |
| C3 | the persisted downloads are reported as zero (first draft did not compile) | Killed by 2 tests (rerun) |
| C4 | the persisted downloads are reported as seeders in place of the downloaded count | Killed by 2 tests |
| C5 | a failed persisted lookup is ignored | Killed by 1 test |
| C6 | no file is added for a requested torrent | Killed by 7 tests |

## Maintainer Decision

Plan approved on 2026-11-25: one two-case table for the whitelist rejection, and C2 and C3 run again.

## Test Design

A table in the file's `tests` module, over a listed tracker whose in-memory repository holds a swarm of one seeder with
3 downloads for the torrent:

| Case | Arrange | Act | Assert |
| --- | --- | --- | --- |
| the torrent is not whitelisted | the swarm in memory, an empty whitelist | scrape the torrent | zeroed metadata |
| the torrent is whitelisted | the swarm in memory, the torrent whitelisted | scrape the torrent | the real metadata: 3 downloads, 1 seeder, 0 leechers |

## Property-Test Decision

No `quickcheck`: two cases of one branch.

## Named Mutations

C1 (killed by the not-whitelisted case), and C2 and C3 rewritten so they compile.

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| K1 | DONE | The sweep C1-C6. | The table above: one survivor and two drafts that did not compile. |
| K2 | DONE | The two-case table. | It passes. |
| K3 | DONE | Run C1, C2 and C3. | Each killed. |
| K4 | DONE | Record the results and ask for the completed-file review. | This record and the ledger. |

## Prose-First AAA Review

Temporary prose, written from this plan's Test Design, then compared with the code.

| Test | Arrange prose | Act prose | Assert prose | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_report_the_swarm_of_a_torrent_to_a_listed_tracker_only_when_it_is_whitelisted` (cases) | A listed tracker, with the torrent whitelisted in one case, and a swarm of one seeder in memory. | Scrape the torrent. | The metadata is zeroed unless the torrent is whitelisted, and then it is the swarm's. | Matches the code. |

Smells found: none.

## Results

- **Coverage** (stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, `--all-features --lib`, clean coverage target
  directory, 2026-11-26): the file stays 184 / 184 lines, 212 / 212 regions and 28 / 28 functions. The coverage data of
  the run holds no segment for the lines of the new `rstest` table (lines 357 to 393), as for the in-memory whitelist
  table of row 38, so the new test adds no measured line and line coverage never showed the gap. The package's unit-only
  lines stay 5,926 / 6,685 (88.65%), regions 6,546 / 7,440 (87.98%), functions 1,040 / 1,235 (84.21%).
- **Tests:** 2 cases added.
- **Mutations:** C1 killed by the not-whitelisted case; C2 by three tests and C3 by two. The file was restored and
  compared after each run.
- **Review outcome:** the maintainer approved the completed file on 2026-11-26.
- **Validation:** `cargo clippy -p torrust-tracker-core --all-targets --all-features` (only the existing
  `axum::serve` warning) and `cargo +nightly fmt --all -- --check` pass; `cargo machete` runs with the commit.

---
doc-type: file-test-plan
issue: 2902
package: torrust-tracker-core
target-file: packages/tracker-core/src/lib.rs
status: done
semantic-links:
  related-artifacts:
    - packages/tracker-core/src/lib.rs
    - packages/tracker-core/src/peer_tests.rs
    - packages/tracker-core/src/test_helpers.rs
---

# Crate Root and Test Support No-Change Record

Follow the shared [guidance](README.md). This record covers ledger row 45: `lib.rs`, `peer_tests.rs` and
`test_helpers.rs` of `packages/tracker-core/src/`. Decision for all of them: **no change**, after a mutation check of
the crate root and a classification of the test support.

## Current State

- **Unit-only coverage** (`--all-features --lib`, stable Rust 1.100.0, `cargo-llvm-cov 0.9.1`, S5 base `develop` at
  `082ad2452`, measured 2026-11-25): `lib.rs` 55 / 55 lines, 62 / 62 regions; `peer_tests.rs` has no entry (only
  `#[test]` functions); `test_helpers.rs` 132 / 146 lines, 127 / 137 regions.
- **`lib.rs`:** the module list, the two `cfg`-gated `CurrentClock` aliases (the working clock in production, the
  stopped clock in tests), the constant `TRACKER_CORE_LOG_TARGET` and two tests that exercise a whole tracker (a scrape
  of a torrent on a public tracker and of an unlisted torrent on a listed tracker).
- **`peer_tests.rs`:** one test, that a `torrust_tracker_primitives::peer::Peer` serializes to the expected JSON. The code
  under test is in `primitives`, not in this package.
- **`test_helpers.rs`:** test support (peers, info hashes, ephemeral configurations, handler initialization and the
  `assert_holds_no_secret` check). Lines 144 to 156 are the persistent-statistics branch of `initialize_handlers`, and
  line 246 is an `unreachable!` of `set_sqlite_database_path`.

## Mutation Check (2026-11-26)

| ID | File | Mutation | Result |
| --- | --- | --- | --- |
| L1 | `lib.rs` | the value of `TRACKER_CORE_LOG_TARGET` changes | **Survived** all 381 unit tests |

The other items of `lib.rs` are covered by construction: a wrong `CurrentClock` alias does not compile or fails every
test that stops the clock, and the two whole-tracker tests are the ones that run the handlers together.

## Maintainer Decision

Decided on 2026-11-26 after the check: **no change** for all three files.

- **L1:** the constant is carried only by log output, and a test that restates it would only mirror it. The survivor is
  recorded, not pinned.
- **`peer_tests.rs`:** the test checks `primitives` code and is misplaced in this package; it is left in place, and
  a move to `primitives` would be a separate change in another package.
- **`test_helpers.rs`:** the persistent-statistics branch of `initialize_handlers` is never reached by a test; handlers
  with persistent statistics are exercised through the container tests of row 44. The branch is recorded as an unused
  branch of test support and left as it is; the `unreachable!` documents a default configuration that always has SQLite
  persistence.

## Steps

| ID | Status | Work | Completion evidence |
| --- | --- | --- | --- |
| T1 | DONE | Run L1 and classify the test support. | The table and decisions above. |
| T2 | DONE | Record the no-change decision. | This record and the ledger. |

## Results

- **Coverage:** unchanged by this record.
- **Tests:** none added.
- **Review outcome:** the maintainer approved the no-change decision on 2026-11-26.
- **Validation:** the file `lib.rs` was restored and compared with its copy after the mutation run.

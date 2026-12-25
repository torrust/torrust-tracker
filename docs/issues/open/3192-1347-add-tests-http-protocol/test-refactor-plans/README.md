---
doc-type: test-refactor-plan-guidance
issue: 3192
package: torrust-tracker-http-protocol
status: in-progress
last-updated-utc: "2026-12-25 21:06"
---

# `http-protocol` File Test Plan Guidance

This folder holds one decision record per Rust source file in `packages/http-protocol/src/` that needs
one. Records are named after the file's path under `src/`, with `/` replaced by `-` (for example
`v1-requests-announce.md`), because the package has several files called `announce.rs`. The workflow,
the two maintainer gates, the commit points, the slices and the ledger are defined once in
[ISSUE.md](../ISSUE.md#per-file-workflow); do not duplicate them here. The
[coverage evidence](../coverage-evidence.md) holds the numbers.

Create a record right before starting its file, never in advance. A record authorizes neither test
changes nor work on another file until the maintainer approves it. Files with no change share one record.

## Two-Phase Sequence

1. **Decide** (gate 1): write the record (current state, review of existing tests, uncovered lines grouped
   by behavior and classified, property-test decision, questions). The maintainer approves it.
2. **Apply** (gate 2): one increment at a time, following `write-unit-test`: write the smallest test, pass
   focused validation, record its prose-first Arrange-Act-Assert review, then the next increment. When
   the file is done, record the results and the mutation proofs, and ask for the completed-file review
   before the commit.

## Records

| Sequence | Record | Slice | State |
| ---: | --- | --- | --- |
| 1 | [v1-requests-announce.md](v1-requests-announce.md) (ledger row 1, parse side) | S1 | DONE for the parse side (gates 1 and 2 on 2026-12-14); the client side is sequence 6 |
| 2 | [v1-query.md](v1-query.md) (ledger row 2) | S1 | DONE (gate 1 on 2026-12-14, gate 2 on 2026-12-15) |
| 3 | [percent-encoding.md](percent-encoding.md) (ledger row 3) | S1 | DONE (gate 1 and gate 2 on 2026-12-15) |
| 4 | [v1-requests-scrape.md](v1-requests-scrape.md) (ledger row 4) | S2 | DONE (gate 1 on 2026-12-25, gate 2 on 2026-12-25) |
| 5 | [v1-requests-scrape-builder.md](v1-requests-scrape-builder.md) (ledger row 5) | S2 | DONE (gate 1 on 2026-12-25, gate 2 on 2026-12-25) |
| 6 | [v1-requests-announce.md](v1-requests-announce.md#client-side-slice-s2) (ledger row 1, client side) | S2 | DONE (gate 1 on 2026-12-25; gate 2 on 2026-12-25) |

## Shared Guardrails

- **Unit-only coverage is the primary metric**
  (`cargo llvm-cov -p torrust-tracker-http-protocol --all-features --lib`); the package has no
  integration target, so the aggregate is the same figure. Do not add a test merely for coverage: a line
  is classified **unit**, **collaborator-owned**, **finding** or **unselected** with the reason.
- Judge existing tests against the `write-unit-test` skill (name `it_should_*`, visible
  Arrange-Act-Assert, state-centred Arrange, one reason to fail, expected values written in the test,
  no production-derived expectations, no logic in the test). List concrete smells; "clean" is also a
  recorded conclusion.
- **Prose-First AAA Review** row for every added or changed test, before the completed-file review.
- **Ownership.** No test pins behavior owned by another spec until that work merges (Q7). State read on
  2026-12-22, unchanged on 2026-12-23:
  merged, so their behavior is settled and tested by their own work: the empty and `empty` event values (#3187),
  malformed percent escapes in `info_hash` and `peer_id` (#3198), repeated parameters (#3234), compact peer
  decoding (#3207), announce `port=0` (#3169), `numwant` (#3173), the `ip` parameter policy (#3175) and the scrape
  cap (#3163). Still open, so the tests of this issue do not pin them: empty query segments and the text of
  `ParseQueryError::InvalidParam` (`docs/issues/drafts/http-query-empty-segments/ISSUE.md`, option B decided; three
  older tests do compare that whole text and change with it:
  `it_should_describe_an_unparsable_param_by_its_raw_text_and_no_source_path` and
  `it_should_cut_and_escape_the_raw_param_that_a_message_repeats` in `query.rs`, and
  `it_should_reject_a_query_param_that_is_not_a_name_value_pair_after_the_first_100_info_hashes` in
  `packages/axum-http-server/src/v1/extractors/scrape_request.rs`) and the rejection counter
  (`docs/issues/drafts/inbound-rejection-counter/ISSUE.md`). Re-check their state at the start of every slice and
  record it in the slice's first record.
- **Decided leniencies are tested as accepted** (Q3): a leading `+` and leading zeros in an integer, and
  `+` in an `info_hash` as the byte `0x2b`.
- **Properties** use `quickcheck` (Q1), added with the `add-rust-dependency` skill and checked with
  `cargo machete --with-metadata`; `proptest` only where a record gives the reason. A property is kept
  only if it protects a state that the examples miss. `quickcheck` 1.1.0 prints the shrunk input, not a
  seed: a failure is recorded in the record and becomes an example test.
- **Toolchains:** stable Rust for tests and coverage, `cargo +nightly fmt --all -- --check` for
  formatting, `git diff --check` after each increment, `linter markdown` and `linter cspell` after
  changing these records. Record the toolchain with every validation result.
- Cite commits by their unique Conventional Commit subject, never by id, until merged.

---
doc-type: file-test-plan
issue: 3192
package: torrust-tracker-http-protocol
target-file: packages/http-protocol/src/v1/requests/scrape.rs
status: done
last-updated-utc: "2026-12-25 12:54"
---

# `v1/requests/scrape.rs` File Test Plan

Follow the shared [guidance](README.md). Ledger row 4, slice S2. Status: **done**: the maintainer approved
this record (gate 1) on 2026-12-25 and the completed file (gate 2) on 2026-12-25. The sections up to the question are the
approved plan.

## Current State

- **Unit-only coverage:** 163 / 168 lines, measured 2026-12-23 at `torrust/develop` `e0535df38` (package
  1,755 / 1,987 lines, 224 unit tests, the same as the end of S1). Stable Rust 1.100.1, `cargo-llvm-cov` 0.9.1.
- **Owners re-checked on 2026-12-23:** the scrape cap (#3163), percent escapes (#3198) and repeated params (#3234) are
  merged and tested by their own work. Empty query segments and the inbound rejection counter are still drafts without
  an issue; nothing planned here touches them. The state of the other owners has not changed since 2026-12-22.
- **Hypothesis:** the cap is well tested. The gaps are the `failure reason` conversion and the text a rejected
  scrape sends to the client.

## Mutants Tried On The Existing Tests (2026-12-23)

Eight mutants, each applied alone, the file restored and checked with `cmp`. Four survive:

| Mutant | Existing tests |
| --- | --- |
| R1 the `failure reason` loses its `Invalid scrape request:` prefix | **survived** |
| R2 the text of `MissingParams` is cut short | **survived** |
| R3 a missing `info_hash` gives an empty scrape | killed |
| R4 the wrong-length error loses the value | killed |
| R5 the truncation flag is set at exactly 100 | killed |
| R6 an invalid `info_hash` is skipped instead of refused | killed |
| R7 the wrong-length message repeats the value whole and unescaped (no `echo`) | **survived** |
| R8 the malformed-escape message repeats the value whole and unescaped (no `echo`) | **survived** |

R1 and R2 are caught by tests of `axum-http-server`, which do not count as unit protection of this package. R7 and
R8 matter most: the value comes from the client, and rule 5 of the
[client error text ADR](../../../../adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md)
limits what a reply repeats. `echo` itself is tested, but nothing checks that these messages use it.

## Review Of The Existing Tests

| Tests | Verdict | Smells and planned change |
| --- | --- | --- |
| `limiting_the_number_of_info_hashes` (10) | clean | Owned by #3163 and #3198. Their fixture builds the query with `scrape_builder`, whose text gets its own literal test in ledger row 5, so the two cannot hide each other's errors. No change. |
| `describing_a_rejected_query` (3) | clean | Literal text. Two tests are added next to them. |
| `it_should_fail_if_the_query_does_not_include_the_info_hash_param`, `it_should_fail_if_the_info_hash_param_is_invalid` | refactor | `is_err()` only, so any error passes. Assert `MissingParam` and `InvalidInfoHashParam` with the param name and the raw value, as in `announce.rs`. |
| `should_be_instantiated_from_the_url_query_with_only_one_infohash` | refactor | Rename to `it_should_*`. Its Arrange builds the raw query with the production `Query`; write the raw text instead. |
| `it_should_keep_identical_info_hashes_as_they_are_asked`, `it_should_ignore_an_unknown_param_that_is_repeated` | refactor | They check a count, and that two results equal each other, but never which info-hash came back. Assert the literal list. |

## Coverage And Decision Analysis

| Behavior group | Lines | Classification | Decision |
| --- | --- | --- | --- |
| `failure reason` of a rejected scrape | 90-94 | Unit | One test with the literal text of `MissingParams`, as in `announce.rs` (only the `axum-http-server` extractor produces that variant, but its text lives here). Kills R1 and R2. |
| A rejected value is cut and escaped in the message | covered | Unit | One `rstest` with two cases, a wrong length and a malformed escape, each a value with a line break and longer than 64 characters. Kills R7 and R8. |

## Property-Test Decision

None in this file. `Scrape::try_from` is already in the never-panics property of `query.rs`, and the round trip from
builder to parser belongs to `scrape_builder.rs` (ledger row 5), where it is decided.

## Question For The Maintainer

1. **The same echo gap exists in `announce.rs`.** Removing `echo` from any of its four messages (`InvalidParam`,
   `InvalidInfoHashParam`, `InvalidPeerIdParam`, `MalformedPercentEncoding`) leaves all 224 tests passing (checked on
   2026-12-23). S1 closed the parse side without seeing it. Recommendation: add one four-case `rstest` in this slice,
   in the `announce.rs` step that S2 already has, recorded there as an addition to the parse side.

## Maintainer Decision (Gate 1, 2026-12-25)

Given in this issue's implementation session on 2026-12-25 ("Approve both"), to the question "Approve the scrape.rs test
plan, including the extra announce.rs test?": the record is approved as proposed, and the four-case `echo` test is added
to `announce.rs` in the `announce.rs` step of this slice.

Before the tests were written, the branch was rebased on `torrust/develop` `bd8aebd13`; nothing under
`packages/http-protocol` had changed. The empty-segments bug draft lists `scrape.rs` as related and has no fix in
progress. Its "Interaction with work in flight" table lets the tests of this issue go on if they do not check the
exact `InvalidParam` text, and none added here does.

## Maintainer Decision (Gate 2, 2026-12-25)

Given in this issue's implementation session on 2026-12-25 ("Approve scrape.rs"): the completed `scrape.rs` result is
approved as applied, with the second rename, and committed as its per-file commit.

## Results (2026-12-25)

Toolchains: stable Rust 1.100.1 for tests and coverage, `cargo-llvm-cov` 0.9.1, nightly rustfmt for formatting.

| Measure | Before | After |
| --- | ---: | ---: |
| Unit tests of the package (`--lib`) | 224 | 227 |
| `scrape.rs` lines | 163 / 168 | 186 / 186 |
| Package unit-only lines | 1,755 / 1,987 (88.32%) | 1,778 / 2,005 (88.68%) |
| Package unit-only regions | 2,024 / 2,272 (89.08%) | 2,037 / 2,282 (89.26%) |
| Package unit-only functions | 265 / 309 (85.76%) | 267 / 310 (86.13%) |

Three tests were added (one `failure reason` test and the two `rstest` cases) and none was removed. One rename was
not in the plan: `it_should_fail_if_the_info_hash_param_is_invalid` is now
`it_should_fail_if_the_info_hash_param_does_not_decode_to_20_bytes`, the name its twin in `announce.rs` has.

The eight mutants were applied again, each alone, and the file restored and checked with `cmp`. All are killed: R1 and
R2 only by the `failure reason` test, R7 and R8 each only by its own case of the `echo` test. R3 to R6 were already
killed before. No tried mutant needs the four strengthened tests; they now fail for the stated reason only.

## Prose-First AAA Review (every added or changed test)

| Test | Arrange (the one causal state) | Act | Assert (literal, independent) | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_give_a_rejected_scrape_the_failure_reason_of_an_invalid_scrape_request` | the `MissingParams` error | `Error::from` | the whole literal text | clean |
| `it_should_cut_and_escape_the_info_hash_that_a_message_repeats` (2 cases) | one value with a line break and over 64 characters | parse as scrape, read the message | the cut and escaped text; the kept length (63 and 60) is counted by hand, not taken from `echo` | clean |
| `it_should_fail_if_the_query_does_not_include_the_info_hash_param` | a query with another param only | `Scrape::try_from` | `MissingParam` with the name | clean |
| `it_should_fail_if_the_info_hash_param_does_not_decode_to_20_bytes` | a 23-byte `info_hash` | `Scrape::try_from` | `InvalidInfoHashParam` with the name and the raw value | clean |
| `it_should_be_instantiated_from_the_url_query_with_only_one_infohash` | the raw query as text | `Scrape::try_from` | unchanged | clean |
| `it_should_keep_identical_info_hashes_as_they_are_asked` | one `info_hash` twice | `Scrape::try_from` | the literal list of two | clean |
| `it_should_ignore_an_unknown_param_that_is_repeated` | one `info_hash` and `foo` twice | `Scrape::try_from` | the literal list of one | clean |

## Validation

`cargo test -p torrust-tracker-http-protocol` (227 unit tests and the 12 + 2 doctests passed);
`cargo clippy -p torrust-tracker-http-protocol --all-targets` (no warnings); `cargo +nightly fmt --all -- --check`;
`git diff --check`; the pre-commit gate at commit.

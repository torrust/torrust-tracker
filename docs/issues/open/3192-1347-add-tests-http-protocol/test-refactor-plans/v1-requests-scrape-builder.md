---
doc-type: file-test-plan
issue: 3192
package: torrust-tracker-http-protocol
target-file: packages/http-protocol/src/v1/requests/scrape_builder.rs
status: done
last-updated-utc: "2026-12-25 20:07"
---

# `v1/requests/scrape_builder.rs` File Test Plan

Follow the shared [guidance](README.md). Ledger row 5, slice S2. Status: **done**: the maintainer approved
this record (gate 1) on 2026-12-25 and the completed file (gate 2) on 2026-12-25. The sections up to the questions are the
approved plan.

## Current State

- **Unit-only coverage:** 24 / 69 lines, measured 2026-12-25 on the S2 branch (package 1,778 / 2,005 lines, 227 unit
  tests). The file has no tests; its 24 lines are reached by the fixture of the scrape-cap tests in `scrape.rs`.
  Stable Rust 1.100.1, `cargo-llvm-cov` 0.9.1.
- **Users:** `tracker-client` sends `Query`; the console client builds it with both `TryFrom` conversions (the `scrape`
  command from what the user typed). `QueryBuilder` is used only by the `axum-http-server` contract tests.
- **Hypothesis:** the text of the query is protected only through another file's fixture, and the conversions and the
  builder are not protected at all.

## Mutants Tried On The Existing Tests (2026-12-25)

Ten mutants, each applied alone, the file restored and checked with `cmp`. Six survive:

| Mutant | Existing tests |
| --- | --- |
| B1 an info-hash is sent as hexadecimal text | killed, only by the `scrape.rs` cap tests |
| B2 the separator is `;` | killed, only by the `scrape.rs` cap tests |
| B3 the param is named `infohash` | killed, only by the `scrape.rs` cap tests |
| B4 `with_one_info_hash` adds instead of replacing | **survived** |
| B5 `add_info_hash` replaces instead of adding | **survived** |
| B6 the slice conversion skips an invalid info-hash | **survived** |
| B7 the `Vec` conversion skips an invalid info-hash | **survived** |
| B8 the info-hashes are sent in reverse order | killed, only by the `scrape.rs` cap tests |
| B9 the conversion error does not name the value | **survived** |
| B10 `set_one_info_hash_param` adds instead of replacing | **survived** |

B6 and B7 matter most: a user who mistypes one info-hash would get the results of the others and no error.

## Coverage And Decision Analysis

| Behavior group | Classification | Decision |
| --- | --- | --- |
| The text of a query with two info-hashes | Unit | One test with the whole literal text (`info_hash=%3B%24U…&info_hash=%AA…`). It names the wire format here, and it breaks the circle in `scrape.rs`, whose fixture trusts this builder. |
| `TryFrom<&[String]>` and `TryFrom<Vec<String>>`, valid | Unit | One test each: two hexadecimal texts give the two info-hashes in order. The two are separate copies of the same loop, so each needs its own. |
| The same conversions, one invalid value among valid ones | Unit | One test each: the error text is `Invalid infohash: <value>`. Kills B6, B7 and B9. |
| `QueryBuilder::with_one_info_hash` | Unit | One test: the query holds only the given info-hash. Kills B4. |
| `QueryBuilder::add_info_hash` | Unit | One test, starting from `with_one_info_hash`: both info-hashes, in order. Kills B5. |
| `QueryBuilder::default()` | **Finding F8** (question 1) | Not tested until the maintainer decides. |
| `QueryParams::set_one_info_hash_param` | Unselected (question 2) | Nothing in the workspace calls it. |
| A query without info-hashes (an empty text) | Unselected | No caller chose it, and what the tracker answers to an empty query belongs to the empty-segments draft. |

## Property-Test Decision

None. A round trip from builder to `Scrape` would protect nothing that the examples miss: every byte value is
round-tripped in `percent_encoding.rs`, the order and the count are checked with 100 different info-hashes in `scrape.rs`,
and the format gets its literal test here. The round-trip property of this slice is the announce one.

## Questions For The Maintainer

1. **Finding F8: `QueryBuilder::default()` already holds a made-up info-hash** (`9c38…6422`), and `add_info_hash` keeps it.
   A caller who adds two info-hashes sends three. The contract test `should_accept_multiple_infohashes` does this today
   and does not notice, because its first info-hash is the same as the made-up one: it sends that one twice.
   Only tests use the builder, so no user is affected. Recommendation: do not pin it here; record it in the findings
   register and in `lessons.md`, to be changed in its own issue with question 2.
2. **Unused and repeated code.** `set_one_info_hash_param` has no caller, and the two `TryFrom` conversions repeat the
   same loop. Both are public API of a package meant for publishing, and this issue changes no production code.
   Recommendation: leave the setter untested and record both in `lessons.md` as candidates for the same issue as F8.

## Maintainer Decision (Gate 1, 2026-12-25)

Given in this issue's implementation session on 2026-12-25 ("Approve plan"), to the question "Approve the
scrape_builder.rs test plan with both recommendations?": the record is approved as proposed.

1. **F8** is not tested here. It is recorded in the findings register and in `lessons.md`, to be changed in its own issue.
2. `set_one_info_hash_param` stays untested, and the setter and the repeated `TryFrom` loop are recorded in `lessons.md`
   for the same issue as F8.

## Maintainer Decision (Gate 2, 2026-12-25)

Given in this issue's implementation session on 2026-12-25 ("Approve scrape_builder"): the completed `scrape_builder.rs`
result is approved as applied, and committed as its per-file commit.

## Results (2026-12-25)

Toolchains: stable Rust 1.100.1 for tests and coverage, `cargo-llvm-cov` 0.9.1, nightly rustfmt for formatting.

| Measure | Before | After |
| --- | ---: | ---: |
| Unit tests of the package (`--lib`) | 227 | 234 |
| `scrape_builder.rs` lines | 24 / 69 | 109 / 112 |
| Package unit-only lines | 1,778 / 2,005 (88.68%) | 1,863 / 2,048 (90.97%) |
| Package unit-only regions | 2,037 / 2,282 (89.26%) | 2,140 / 2,345 (91.26%) |
| Package unit-only functions | 267 / 310 (86.13%) | 283 / 317 (89.27%) |

Seven tests were added; no production code changed. The three lines still uncovered are `set_one_info_hash_param`
(question 2).

The ten mutants were applied again, each alone, and the file restored and checked with `cmp`. Nine are killed by the
tests of this file: B1, B2, B3 and B8 by the literal-text test (checked with only this file's tests running), B4 by both
builder tests, B5 by the `add_info_hash` test, B6 and B7 each only by the test of its own conversion, and B9 by both
invalid-value tests. B10 survives, as decided in question 2.

## Prose-First AAA Review (every added test)

| Test | Arrange (the one causal state) | Act | Assert (literal, independent) | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_repeat_the_info_hash_param_for_each_info_hash_in_order` | a query with two different info-hashes | `to_string` | the whole literal text | clean |
| `it_should_keep_every_info_hash_of_a_slice_in_order`, `it_should_keep_every_info_hash_of_a_vec_in_order` | two valid texts | `Query::try_from` | the two info-hashes, written as bytes | clean |
| `it_should_refuse_a_slice_with_one_invalid_info_hash_and_name_it`, `it_should_refuse_a_vec_with_one_invalid_info_hash_and_name_it` | one invalid text between two valid ones | `Query::try_from` | the literal error text | clean |
| `it_should_hold_only_the_given_info_hash_when_it_is_set_with_one` | the default builder | `with_one_info_hash` | the list of one | clean; it does not name what the default holds (F8) |
| `it_should_add_an_info_hash_after_the_one_it_already_holds` | a builder that holds one info-hash | `add_info_hash` | the list of two | clean |

## Validation

`cargo test -p torrust-tracker-http-protocol` (234 unit tests and the 12 + 2 doctests passed);
`cargo clippy -p torrust-tracker-http-protocol --all-targets` (no warnings); `cargo +nightly fmt --all -- --check`;
`git diff --check`; the pre-commit gate at commit.

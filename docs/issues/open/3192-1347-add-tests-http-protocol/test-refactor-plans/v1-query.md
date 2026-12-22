---
doc-type: file-test-plan
issue: 3192
package: torrust-tracker-http-protocol
target-file: packages/http-protocol/src/v1/query.rs
status: done
last-updated-utc: "2026-12-22 17:51"
---

# `v1/query.rs` File Test Plan

Follow the shared [guidance](README.md). Ledger row 2, slice S1. Status: **done**: the maintainer approved the record (gate 1) on 2026-12-14 and the completed file (gate 2) on 2026-12-15.

## Current State

- **Unit-only coverage:** 221 / 221 lines (100%), measured 2026-12-14 on the S1 branch rebased on
  `torrust/develop` `3cdbe509a` (package 1,693 / 1,922 lines, 215 unit tests). Stable Rust 1.100.1,
  `cargo-llvm-cov` 0.9.1.
- **Owners re-checked on 2026-12-14:** #3234 (repeated params) merged: `get_param` now refuses a repeated
  param, with 14 tests in `a_scalar_param`. Its behavior is owned and tested; this record does not touch it.
- **Hypothesis:** coverage is complete, so the work is breadth (edge cases no test sends) and test design.

## Behavior Probed On 2026-12-14 (throwaway test, not committed)

| Raw query | Result today |
| --- | --- |
| `""`, `?`, `a=1&`, `&a=1`, `a=1&&b=2` | refused with the text `malformed query param` and an empty echo: the message names nothing |
| `flag` (a name without `=`) | refused: `malformed query param flag` |
| `a=` | accepted, value `""` (`ip=` relies on it for `PeerIp::Empty`) |
| `=v` | accepted, a param with an empty name |
| `a=%`, `a=b c`, `a=1#frag` | accepted as raw text (decoding belongs to the callers; spaces and `#` cannot reach the parser through HTTP) |

## Review Of The Existing Tests

| Tests | Verdict | Smells and planned change |
| --- | --- | --- |
| `a_scalar_param` (14), the two message tests | clean | Precise, owned by #3234 and the echo ADR. No change. |
| `should_fail_parsing_an_invalid_query_string`, `param_name_value_pair::should_fail_parsing_an_invalid_query_param` | refactor | `is_err()` only. Assert `InvalidParam { raw_param }`; one `rstest` with two causes, an extra `=` and a bare name. |
| `should_be_displayed::with_multiple_values_for_the_same_param` | refactor | The `\|\|` accepts both orders, but the values of one name keep their insertion order (a `Vec` in the `MultiMap`). Assert the one literal text. |
| `should_be_displayed::with_multiple_params` | refactor | The `\|\|` is logic in the assert, needed because the order of names is not deterministic. Assert instead that the displayed text parses back to the same values of each name. |
| `should_allow_more_than_one_value_for_the_same_param::parsed_from_an_string` | remove | Duplicate of `it_should_still_return_every_value_of_a_repeated_param_as_a_vector` (#3234) and of the `get_param_vec` doctest. |
| The other `should_*` tests (8) and their 2 modules | refactor (names only) | Rename to `it_should_*`, as approved for `announce.rs`. Bodies unchanged. |

## Coverage And Decision Analysis

| Behavior group | Lines | Classification | Decision |
| --- | --- | --- | --- |
| A query param that is an empty value (`a=`) | covered | Unit | One test: `a=` gives `Ok(Some(""))`. It protects the `ip=` state of the announce parser. |
| A bare name and an extra `=` | covered | Unit | The refactored `rstest` above. |
| An empty segment (`a=1&`, `a=1&&b=2`, an empty query) | covered | **Finding F7** (question 1) | Not tested until the maintainer decides. |
| A param with an empty name (`=v`) | covered | Unselected | No caller reads an empty name; pinning it would pin a leniency nobody chose. |
| `#`, spaces and `%` in a value | covered | Unselected | Unreachable through HTTP (the request line has no spaces and no fragment); decoding is tested by the callers. |
| `Display` of `Query`, `NameValuePair`, `FieldValuePairSet` | covered | Unit | The two refactored display tests. |

## Property-Test Decision

The S1 plan puts the "parsers never panic" property here, at the entry of untrusted text. No mutant in this file
survives the examples today: the only indexing (`pair[0]`, `pair[1]`) is guarded by `pair.len() != 2`, and a
weaker guard is caught by the `numwant=1&numwant` and `name=value=value` examples. The keep rule of the guidance
would drop it. Question 2 asks the maintainer to choose.

## Questions For The Maintainer

1. **Finding F7: empty segments.** A trailing `&`, a doubled `&&` or an empty query refuses the whole announce
   or scrape with the text `malformed query param` and an empty echo, which tells the client nothing. The URL Standard's
   `application/x-www-form-urlencoded` parser skips empty sequences. Recommendation: hand it off as its own
   draft spec (client evidence first, under the inbound-value ADR, and a message that names the problem either
   way), and leave it untested here.
2. **The never-panics property.** No mutant I could find survives the examples: the guard above is covered, and
   a byte-slice cut in `echo` (the error text) is caught by `it_should_cut_on_a_character_boundary` (checked on
   2026-12-14). So the keep rule would drop it, and S1 would have no property. Recommendation: add it anyway,
   because the maintainer's Q2 answer (no fuzzing) relies on the never-panics properties standing in for a fuzz
   target, and AC4 assumes they exist. Its role is a guard against future changes, not a mutant killer, and the
   record would say so. It would feed arbitrary text, biased to `%`, `&`, `=`, `+`, digits and non-ASCII
   characters, through `Query::from_str`, `Announce::try_from` and `Scrape::try_from`, and format the error.

## Maintainer Decisions (Gate 1, 2026-12-14)

Given in this issue's implementation session on 2026-12-14 ("Approve both"): the record is approved as
proposed, with both recommendations.

1. **F7** is handed off as its own draft spec, in a separate session; it stays untested here.
2. **The never-panics property is added** as the fuzz substitute and future-change guard, even though no mutant
   survives the examples today.

## Maintainer Decision (Gate 2, 2026-12-15)

Given in this issue's implementation session on 2026-12-15 ("Approve, commit it"): the completed `query.rs`
result is approved as applied and committed as its per-file commit.

## Results (2026-12-14)

Toolchains: stable Rust 1.100.1 for tests and coverage, `cargo-llvm-cov` 0.9.1, nightly rustfmt 1.12.0
(2026-12-08).

| Measure | Before | After |
| --- | ---: | ---: |
| Unit tests of the package (`--lib`) | 215 | 216 |
| `query.rs` lines | 221 / 221 | 228 / 231 |
| Package unit-only lines | 1,693 / 1,922 (88.09%) | 1,700 / 1,932 (87.99%) |
| Package unit-only regions | 1,949 / 2,195 (88.79%) | 1,962 / 2,210 (88.78%) |
| Package unit-only functions | 250 / 293 (85.32%) | 253 / 297 (85.19%) |

The three uncovered lines (553-555) are the `shrink` of the property's generator, which `quickcheck` calls only
after a failure. The test count rises by one: three tests were removed (the `NameValuePair` and `Query`
`is_err()` tests, merged into one two-case `rstest`, and the duplicate `parsed_from_an_string`) and four were
added (the two `rstest` cases, the empty-value test and the property).

`quickcheck` 1.1.0 and `quickcheck_macros` 1.2.0 (the latest stable versions, already in the lockfile for four
packages) were added as dev-dependencies with `default-features = false` for `quickcheck`, as `primitives`,
`tracker-core` and `udp-core` do; `cargo machete --with-metadata` finds nothing unused. The `add-rust-dependency`
skill's `cargo update -p quickcheck` downgraded `rand` from 0.10.5 to 0.8.8 for two unrelated crates in the
lockfile; the lockfile was restored and resolved by a plain build, which adds only the two new entries (a
`lessons.md` candidate).

### Mutation Sample (4 mutants, each applied alone, the file restored and checked with `cmp`)

| Mutant | New tests | Old tests |
| --- | --- | --- |
| Q1 the values of one name are displayed in reverse | killed by the ordered display test | **survived** (the `\|\|` accepted both orders) |
| Q2 an invalid param is reported with an empty raw text | killed by both `rstest` cases and three message tests | killed by the three message tests |
| Q3 an empty value reads as absent | killed by the new empty-value test and three announce tests | killed by the three announce tests only |
| Q4 only the first value of a name is displayed | killed by the ordered display test | killed |

The property was checked against a planted panic (the guard `pair.len() != 2` weakened to `> 2`, so a bare name
indexes `pair[1]`): it fails, as do the bare-name `rstest` case and the bare `numwant` announce test. As
decided at gate 1, it guards future changes; no mutant is killed by it alone.

## Prose-First AAA Review (every added or changed test)

Temporary prose per test was written and compared with the code; the code expresses it.

| Test | Arrange (the one causal state) | Act | Assert (literal, independent) | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_fail_naming_the_raw_param_that_is_not_one_name_and_one_value` (2 cases) | a valid `port` param and one bad segment | `parse::<Query>` | `InvalidParam` with that segment | clean |
| `it_should_keep_an_empty_value_as_an_empty_string` | `ip=` | `parse` then `get_param` | `Ok(Some(""))` | clean |
| `it_should_be_displayed::with_multiple_params` | two names | `to_string`, then parse back | each name keeps its value | clean; the parse-back replaces the `\|\|` |
| `..._for_the_same_param_in_the_order_they_were_given` | two values of one name | `to_string` | the one literal text | clean |
| `when_instantiated_from_a_vector` (renamed, `query1` renamed to `query`) | two values from pairs | `get_param_vec` | both values in order | clean |
| `whatever_the_text_of_the_query::it_should_never_panic` | generated text, with or without valid mandatory params | parse as query, announce and scrape, format errors | returns | clean; the generator's pieces are listed in one constant |
| the 6 tests renamed to `it_should_*`, and the 2 `should_*` modules renamed | unchanged | unchanged | unchanged | names only |

Test smells found and fixed while writing: clippy refused the property's owned argument
(`needless_pass_by_value`); `quickcheck` needs it owned, so the text is moved out of it instead of allowing the
lint.

## Review Round 1 (PR #3300, 2026-12-15)

CodeRabbit reported that the property's generator joined fixed pieces only, so NUL, U+0080 and `ip=%A` could never
be generated (`review-finding:pr-3300-f1`). The approved record asks for arbitrary text with a bias, so the
finding is valid. Checking it showed a second gap: one segment without exactly one `=` refuses the whole query,
so the parsers of the announce params almost never received untrusted text.

The generator now makes one of two texts, with equal chance: separators and untrusted text in any order (for the
query parser), or a valid announce in which one param's value is untrusted text (for that param's parser).
Untrusted text mixes the listed pieces with any character. The property's statement is unchanged.

Each panic below was planted alone in production code and the property was run 20 times; the files were restored
afterwards. The figures are the runs that failed:

| Planted panic | Old generator | New generator |
| --- | ---: | ---: |
| none | 0 / 20 | 0 / 20 |
| query parser: NUL in the query | 0 / 20 | 20 / 20 |
| query parser: U+0080 in the query | 0 / 20 | 20 / 20 |
| `info_hash` decoder: not 20 bytes long | 0 / 20 | 16 / 20 |
| `peer_id` decoder: malformed escape | 0 / 20 | 19 / 20 |
| `ip` parser: malformed escape | 0 / 20 | 17 / 20 |
| `numwant` parser: not a number | 2 / 20 | 20 / 20 |
| `compact` parser: non-ASCII value | 0 / 20 | 19 / 20 |
| `echo`: cut at byte 64 instead of at a character | 8 / 20 | 19 / 20 |

`query.rs` is now at 253 / 256 lines; the three uncovered lines are still the generator's `shrink`. The test count
is unchanged (224).

## Validation

`cargo test -p torrust-tracker-http-protocol` (216 unit tests and the 12 + 2 doctests passed);
`cargo +nightly fmt --all -- --check`; `cargo clippy -p torrust-tracker-http-protocol --all-targets` (no
warnings); `cargo machete --with-metadata`; `git diff --check`; the pre-commit gate at commit.

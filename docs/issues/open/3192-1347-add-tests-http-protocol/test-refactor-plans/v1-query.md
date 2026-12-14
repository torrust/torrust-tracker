---
doc-type: file-test-plan
issue: 3192
package: torrust-tracker-http-protocol
target-file: packages/http-protocol/src/v1/query.rs
status: proposed
last-updated-utc: "2026-12-14 19:16"
---

# `v1/query.rs` File Test Plan

Follow the shared [guidance](README.md). Ledger row 2, slice S1. Status: **waiting for gate 1**.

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

## Results

To be written after gate 1.

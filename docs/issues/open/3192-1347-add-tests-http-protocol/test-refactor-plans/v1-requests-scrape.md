---
doc-type: file-test-plan
issue: 3192
package: torrust-tracker-http-protocol
target-file: packages/http-protocol/src/v1/requests/scrape.rs
status: proposed
last-updated-utc: "2026-12-23 10:45"
---

# `v1/requests/scrape.rs` File Test Plan

Follow the shared [guidance](README.md). Ledger row 4, slice S2. Status: **proposed**, waiting for the maintainer's
approval (gate 1). No test has been changed.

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

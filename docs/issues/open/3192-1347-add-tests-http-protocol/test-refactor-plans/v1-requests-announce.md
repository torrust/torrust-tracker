---
doc-type: file-test-plan
issue: 3192
package: torrust-tracker-http-protocol
target-file: packages/http-protocol/src/v1/requests/announce.rs
status: proposed
last-updated-utc: "2026-12-09 18:47"
---

# `v1/requests/announce.rs` File Test Plan

Follow the shared [guidance](README.md). Ledger row 1. This record covers the parse side (slice S1); the
client side (`AnnounceBuilder`, `Display for Announce`, `Display` of `Event` and `Compact`) is listed
below and gets its own decision section when S2 starts. Status: **waiting for gate 1**.

## Current State

- **Unit-only coverage:** 459 / 533 lines, measured 2026-12-09 at `torrust/develop` `789a8c815`
  (package 1,221 / 1,500 lines, the same as the spec baseline). Stable Rust 1.100.1, `cargo-llvm-cov` 0.9.1.
- **Owners re-checked on 2026-12-09:** #3187 (empty event, decision B) and #3198 (percent escapes, move
  PR #3199 open) own parser changes in this file; draft spec PR #3182 (repeated parameters) is open.
  #3169 (`port=0`), #3173 (`numwant`) and #3175 (`ip`) are open issues.
- **Hypothesis:** the parse side misses four decisions: the `stopped` and `completed` events, `compact=1`,
  the two `failure reason` conversions, and the accepted F5 values.

## Review Of The Existing Tests

| Tests | Verdict | Smells and planned change |
| --- | --- | --- |
| The 9 `it_should_fail_if_the_<param>_param_is_invalid` and the missing-param test | refactor | They assert only `is_err()`, so they pass when the query fails for any other reason. The missing-param test checks three cases in one test. Change: assert the variant and the param name (`MissingParam`, `InvalidParam`, `InvalidInfoHashParam`, `InvalidPeerIdParam`); split the missing-param test into an `rstest` with three cases. The `numwant` test is already precise. |
| `should_*` names (7 tests, lines 671-746) | refactor (names only) | Rename to `it_should_*`; add the AAA markers where the Act is hidden in a chain. Bodies unchanged. |
| `describing_a_rejected_query`, `when_a_number_of_bytes_param_is_parsed` | clean | Precise variant and literal text. |
| `it_should_preserve_all_peer_ip_parameter_states`, the `ip` encoding tests | clean (kept) | Owned by #3175 for the policy, but they pin the parser's classification, which #3175 does not change. |

## Coverage And Decision Analysis

| Behavior group | Lines | Classification | Decision |
| --- | --- | --- | --- |
| `Event` parses `stopped` and `completed` | 286-287 | Unit | One `rstest`: each word gives its variant (together with `started`). |
| `Event` parses `empty` | 288 | Collaborator-owned | #3187 T2 owns the `event=empty` and `event=` tests. Left uncovered. |
| `Compact` parses `1` | 340 | Unit | One `rstest`: `1` and `0` give their variants. |
| `failure reason` of a query error and of an announce error | 351-355, 359-363 | Unit | Two tests with the literal text: `Invalid request: malformed query param …` and `Invalid announce request: missing query params …` (`MissingParams` is produced only by the `axum-http-server` extractor, but its text lives here). |
| F5 values decided as accepted | none (behavior) | Unit | One `rstest`: `+1` and `007` for `port`, `downloaded`, `uploaded`, `left`. One test: `+` in an `info_hash` is the byte `0x2b`. `numwant` is left to #3173. |
| `NumberOfBytes::get` | 79-81 | Unit, S2 | Reached by `Display for Announce` in S2. |
| `Display` of `Event`, `Compact`, `Announce`; the builder setters | 301-303, 329, 394-414, 481-544 | Unit, S2 | Planned when S2 starts. |
| The `panic!` arm of the test helper `number_of_bytes_in` | 1072 | Unselected | A guard in test code; unreachable by design. |

## Property-Test Decision

One property, `quickcheck`: **the announce parser never panics**. Each of the ten params is absent or
holds a generated value drawn from characters that matter to the parsers (`%`, hex digits, `+`, `-`,
letters, `.`, `:`); the test builds the `Query` with `Query::from` and calls `Announce::try_from`. It is
kept because it protects a state the examples miss: replacing `index + 2 >= bytes.len()` with
`index + 2 > bytes.len()` in `percent_decode_ip_parameter` makes `ip=%A` panic, and no example sends a
`%` followed by one character. That mutant is the property's proof.

## Questions For The Maintainer

1. Is renaming the 7 `should_*` tests (names only) in scope for this record, or should names wait?
2. Is it right to leave `numwant=+1` to #3173 instead of testing it with the other integers?

## Results

To be written after gate 1.

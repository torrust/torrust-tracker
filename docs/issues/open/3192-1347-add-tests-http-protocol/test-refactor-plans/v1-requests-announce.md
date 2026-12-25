---
doc-type: file-test-plan
issue: 3192
package: torrust-tracker-http-protocol
target-file: packages/http-protocol/src/v1/requests/announce.rs
status: done
last-updated-utc: "2026-12-25 21:06"
---

# `v1/requests/announce.rs` File Test Plan

Follow the shared [guidance](README.md). Ledger row 1. This record covers the parse side (slice S1); the
client side (`AnnounceBuilder`, `Display for Announce`, `Display` of `Event` and `Compact`) is decided
in [Client Side (Slice S2)](#client-side-slice-s2), which is done too. Status: **done**: the maintainer approved this record on 2026-12-14
(gate 1), with the renames, and the completed parse side on 2026-12-14 (gate 2); the sections up to the questions are the
approved plan, and the deviations found after the rebase are in [Amendments](#amendments-after-the-rebase-2026-12-14).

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
| The 9 `it_should_fail_if_the_<param>_param_is_invalid` and the missing-param test | refactor | Nine of these ten (all but `numwant`) assert only `is_err()`, so they pass when the query fails for any other reason. The missing-param test checks three cases in one test. Change: assert the variant and the param name (`MissingParam`, `InvalidParam`, `InvalidInfoHashParam`, `InvalidPeerIdParam`); split the missing-param test into an `rstest` with three cases. The `numwant` test is already precise. |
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

## Amendments After The Rebase (2026-12-14)

The branch was rebased on `torrust/develop` `8d788161f` before any test was written; `develop` had moved 487
commits. Three merged fixes changed what this file does:

- **#3187 (`event=` as no event)** added a test for `event=` and `event=empty`, so line 288 of the plan is now
  covered by its owner. The `Event` row keeps only `stopped` and `completed`, as planned.
- **#3173 (`numwant`)** and **#3169 (`port=0`)** are closed. With #3173 merged, `numwant` has no other owner, so
  the F5 cases `+5` and `005` were added to its existing `rstest` (this answers question 2 the other way: the
  reason to wait was that #3173 was open).
- **#3198 (percent escapes)** moved the escape check of `ip` into `percent_encoding::check_percent_escapes`, which
  reads with `bytes.get(..)` and cannot panic. The mutant named in the property decision no longer exists, and the
  parse path of this file has no indexing, `unwrap` or `panic!` left. **The never-panics property is therefore
  not added here**: it would protect no state that the examples miss. The S1 property "parsers never panic" moves
  to the files that parse arbitrary text, `query.rs` and `percent_encoding.rs` (ledger rows 2 and 3), and is
  decided in their records.

Re-measured on the rebased branch before the tests: `announce.rs` 524 / 597 lines, package 1,537 / 1,778 lines
(86.45%).

## Results (2026-12-14)

Toolchains: stable Rust 1.100.1 for tests and coverage, `cargo-llvm-cov` 0.9.1, nightly rustfmt 1.12.0
(2026-12-08).

| Measure | Before | After |
| --- | ---: | ---: |
| Unit tests of the package (`--lib`) | 144 | 164 |
| `announce.rs` lines | 524 / 597 | 502 / 562 (the merged failure tests are shorter) |
| Package unit-only lines | 1,537 / 1,778 (86.45%) | 1,515 / 1,743 (86.92%) |
| Package unit-only regions | 1,718 / 1,963 (87.52%) | 1,690 / 1,927 (87.70%) |
| Package unit-only functions | 212 / 257 (82.49%) | 212 / 255 (83.14%) |

Every parse-side line of the plan is covered. The uncovered lines left are the S2 groups (`NumberOfBytes::get`,
the `Display` impls and the builder setters) and the unreachable `panic!` arm of the test helper.

### Mutation Sample (11 mutants, each applied alone, the file restored and checked with `cmp`)

| Mutant | Result | Killed by |
| --- | --- | --- |
| M1 `stopped` parses as `Completed` | killed | the event `rstest`, case `stopped` |
| M2 `compact=1` parses as `NotAccepted` | killed | the compact `rstest`, case `1` |
| M3 query `failure reason` prefix changed | killed | the malformed-query `failure reason` test |
| M4 announce `failure reason` prefix changed | killed | the rejected-announce `failure reason` test |
| M5 `port` refuses a leading `+` | killed | the port F5 `rstest`, case `+6881` |
| M6 byte counts refuse leading zeros | killed | the three cases of `it_should_accept_leading_zeros` |
| M7 a missing `info_hash` named `peer_id` | killed | the missing-param `rstest` and the existing message test |
| M8 an invalid `event` named `compact` | killed | the optional-param `rstest` and the existing message test |
| M9 an invalid `info_hash` echoes no value | killed | the `info_hash` test and the existing message test |
| M10 a missing `port` named `peer_id` | killed | the missing-param `rstest`, case `port`; **survived the old tests** |
| M11 an invalid `compact` named `event` | killed | the optional-param `rstest`, case `compact`; **survived the old tests** |

M10 and M11 prove the refactor of the `is_err()` tests: the old tests passed whatever error was returned.

## Prose-First AAA Review (every added or changed test)

Temporary prose per test was written and compared with the code; the code expresses it. Every test builds its
query inline, so the one causal param is visible in the Arrange, the Act is `Announce::try_from` (through
`parse_announce`, a named action with no logic) or `Error::from`, and the expected value is a literal.

| Test | Arrange (the one causal state) | Act | Assert (literal, independent) | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_fail_naming_the_mandatory_param_that_is_missing` (3 cases) | a query without that one param | `parse_announce` | `MissingParam` with that name | clean |
| `it_should_fail_if_the_info_hash_param_does_not_decode_to_20_bytes` | a 23-byte `info_hash` | `parse_announce` | `InvalidInfoHashParam` with the name and the raw value | clean |
| `it_should_fail_if_the_peer_id_param_does_not_decode_to_20_bytes` | a 21-byte `peer_id` | `parse_announce` | `InvalidPeerIdParam` with the name and the raw value | clean |
| `it_should_fail_if_the_port_param_is_not_a_16_bit_unsigned_integer` | `port=INVALID_PORT_VALUE` | `parse_announce` | `InvalidParam` for `port` with the value | clean |
| `it_should_fail_naming_the_optional_param_and_the_value_that_is_invalid` (5 cases) | one invalid optional param | `parse_announce` | `InvalidParam` with that name and value | clean |
| `it_should_parse_each_event_word_as_its_event` (3 cases) | `event=<word>` | `parse_announce` | `Some(Event::…)` | clean |
| `it_should_parse_the_compact_param` (2 cases) | `compact=1` or `0` | `parse_announce` | `Some(Compact::…)` | clean |
| `it_should_accept_a_port_with_a_leading_plus_sign_or_leading_zeros` (2 cases) | `port=+6881` or `06881` | `parse_announce` | port `6881` | clean |
| `it_should_read_a_plus_sign_in_the_info_hash_param_as_the_byte_0x2b` | 19 `a` and a `+` | `parse_announce` | the info-hash `61…612b` | clean |
| `it_should_accept_a_leading_plus_sign`, `it_should_accept_leading_zeros` (3 cases each) | `+16384`, `0016384` | `announce_with` (existing helper) | `NumberOfBytes::new(16_384)` | clean |
| numwant `rstest`, new cases `a_leading_plus_sign`, `leading_zeros` | `+5`, `005` | existing test | `5` | clean |
| `it_should_give_a_malformed_query_the_failure_reason_of_an_invalid_request` | the query `info_hash=a=b` | `Error::from` | the whole literal text | clean; the assertion was replaced, see [Review Round 2](#review-round-2-pr-3300-2026-12-22) |
| `it_should_give_a_rejected_announce_the_failure_reason_of_an_invalid_announce_request` | `MissingParams` | `Error::from` | the whole literal text | clean |
| the 7 renamed `it_should_*` tests | unchanged | unchanged | unchanged | names only; each Act is one visible call, so no markers were needed |

Test smells found and fixed while writing: a first draft of the `+` test used 19 `%2B` escapes and a `+`, which
hid the one causal byte among escapes; it was rewritten with 19 `a`.

## Review Round 2 (PR #3300, 2026-12-22)

`it_should_give_a_malformed_query_the_failure_reason_of_an_invalid_request` no longer writes out the text of
`ParseQueryError::InvalidParam`, because the merged draft spec for empty query segments (finding F7) changes that
text. It now expects the prefix `Invalid request:`, a space and the parse error's own text, which is all that this
conversion owns; `query.rs` tests the text itself.

| Mutant | Result | Killed by |
| --- | --- | --- |
| M3 query `failure reason` prefix changed (re-run) | killed | this test |
| M3b the query `failure reason` drops the parse error | killed | this test |

## Validation

`cargo test -p torrust-tracker-http-protocol` (164 unit tests and the 12 + 2 doctests passed);
`cargo +nightly fmt --all -- --check`; `cargo clippy -p torrust-tracker-http-protocol --all-targets` (no
warnings); `git diff --check`; the pre-commit gate at commit; unit-only coverage before and after in the table
above.

## Client Side (Slice S2)

Status: **applied**: the maintainer approved this section (gate 1) on 2026-12-25; and the completed file (gate 2)
on 2026-12-25. The parts up to the question are the approved plan.

### Current State Of The Client Side

- **Unit-only coverage:** 575 / 636 lines, measured 2026-12-25 on the S2 branch after `scrape_builder.rs` (234 unit tests).
  Stable Rust 1.100.1, `cargo-llvm-cov` 0.9.1.
- **Users:** the console client builds the announce from the options the user typed; the tracker checker sends the
  default values with an info-hash; `axum-http-server` contract tests use the builder throughout.
- **Owners re-checked on 2026-12-25:** no commit on `torrust/develop` touches this package since the S2 branch point.
  Empty query segments and the rejection counter are still drafts.
- **Existing test:** `it_should_serialize_an_empty_peer_ip_parameter` is the only one that writes an announce. Clean, no
  change.

### Mutants Tried On The Client Side (2026-12-25)

23 mutants, each applied alone, the file restored and checked with `cmp`. The existing 234 unit tests kill one (A4).
A throwaway draft of the tests below, not kept in the tree, kills all 23.

| Mutant | Existing tests | Draft tests |
| --- | --- | --- |
| A1 `downloaded` is written as `uploaded`; A2 `left` is not written; A3 `numwant` is misnamed; A5 the `ip` is not written; A6 the peer id is written as the info-hash | **survived** | killed: the every-param test and the property |
| A4 the separator is `;` | killed | killed |
| A7 `stopped` is written as `completed`; A8 `empty` is written as `none`; A9 `compact` accepted is written as `0` | **survived** | killed: the word tests and the property |
| A10 `with_uploaded` sets `downloaded`; A11, A13 to A16, A18: `with_event`, `with_port`, `with_numwant`, `with_peer_id`, `with_ip`, `with_info_hash` ignore their value | **survived** | killed: only the every-param test |
| A12 `without_compact` leaves a `compact` param | **survived** | killed: only its own test |
| A17 `left` is cut to 32 bits; A19 an IPv4-mapped IPv6 address is written as IPv4 | **survived** | killed: only the property |
| E1 to E4 a message repeats the value whole and unescaped (`InvalidParam`, `InvalidInfoHashParam`, `InvalidPeerIdParam`, `MalformedPercentEncoding`) | **survived** | killed: each only by its own case |

### Coverage And Decision Analysis Of The Client Side

| Behavior group | Classification | Decision |
| --- | --- | --- |
| The text of an announce with every param | Unit | One test through all the setters, with the whole literal text. Every value differs from the default and from the others, so an ignored or crossed setter fails it. |
| The text with no optional param | Unit | One test: only `info_hash`, `peer_id` and `port` are written. |
| `without_compact` | Unit | One test, starting from a builder that holds `compact`. |
| `Display` of `Event` and `Compact` | Unit | Two `rstest`s with the literal words (4 and 2 cases). |
| `NumberOfBytes::get` | Unit | Reached by the every-param test; no test of its own. |
| A message cuts and escapes the value it repeats | Unit | The four-case `rstest` approved at gate 1 of [`scrape.rs`](v1-requests-scrape.md). Each case checks only the cut and escaped value, not the text around it. |
| `AnnounceBuilder::with_default_values` | Unselected (question 1) | Not pinned. |
| `Display` drops `PeerIp::DnsName` and `PeerIp::Invalid` | Finding F6, noted | Not pinned; it limits the property's domain. |

### Property-Test Decision For The Client Side

One property, `quickcheck`: **an announce written by `Display` is read back by the parser as the same announce**, over
every state that can be written: any info-hash, peer id, port, byte count and `numwant`, an absent, empty, IPv4, IPv6
or IPv4-mapped IPv6 `ip`, and every `event` and `compact` value. It is kept because it protects states that the examples
miss: A17 and A19 survive the other draft tests, and the property killed both in each of three runs. It does not replace
the literal texts: a name misspelled in both the builder and the parser would still pass it.

### Question For The Maintainer (Client Side)

1. **The default values of the builder.** `with_default_values` sends a made-up peer id, port 17548, `event=started` and
   `compact=0`. Its documentation calls them "default test values", but the console client and the tracker checker send
   them too. Unlike F8 they surprise nobody: each setter replaces its own value. Recommendation: do not pin them, since a
   test would only repeat the constants.

### Maintainer Decision (Client Side, Gate 1, 2026-12-25)

Given in this issue's implementation session on 2026-12-25 ("Approve plan"), to the question "Approve the announce.rs
client-side test plan, leaving the defaults untested?": approved as proposed. The default values are not pinned.

### Maintainer Decision (Client Side, Gate 2, 2026-12-25)

Given in this issue's implementation session on 2026-12-25 ("Approve announce.rs"): the completed client side is approved
as applied, and committed as its per-file commit.

### Results Of The Client Side (2026-12-25)

Toolchains: stable Rust 1.100.1 for tests and coverage, `cargo-llvm-cov` 0.9.1, nightly rustfmt for formatting.

| Measure | Before | After |
| --- | ---: | ---: |
| Unit tests of the package (`--lib`) | 234 | 248 |
| `announce.rs` lines | 575 / 636 | 712 / 714 |
| Package unit-only lines | 1,863 / 2,048 (90.97%) | 2,000 / 2,126 (94.07%) |
| Package unit-only regions | 2,140 / 2,345 (91.26%) | 2,280 / 2,410 (94.61%) |
| Package unit-only functions | 283 / 317 (89.27%) | 302 / 324 (93.21%) |

Fourteen test cases were added and none was removed; no production code changed. The two lines still uncovered are the
unreachable `panic!` arms of two test helpers.

The 23 mutants were applied again to the finished file, each alone, and the file restored and checked with `cmp`. All
are killed, by the tests that the plan names. The property was also run five times with 20,000 announces each
(`QUICKCHECK_TESTS=20000`) and passed.

### Prose-First AAA Review Of The Client Side (every added test)

| Test | Arrange (the one causal state) | Act | Assert (literal, independent) | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_write_every_param_the_builder_was_given` | an announce built with every value setter, each value different from the default | `to_string` | the whole literal text | clean |
| `it_should_write_only_the_mandatory_params_when_the_optional_ones_are_absent` | an announce with no optional value | `to_string` | the whole literal text | clean |
| `it_should_remove_the_compact_param_that_the_builder_already_holds` | a builder that holds `compact` | `without_compact` | `None` | clean |
| `it_should_write_each_event_as_its_word` (4 cases), `it_should_write_the_compact_preference_as_one_or_zero` (2 cases) | one value | `to_string` | the literal word | clean |
| `it_should_cut_and_escape_the_value_that_a_message_repeats` (4 cases) | one value with a line break and over 64 characters | `rejection_message` (existing helper) | the message contains the cut and escaped value; the kept length (63 and 60) is counted by hand | clean |
| `it_should_be_read_back_by_the_parser_as_the_same_announce` | any announce that can be written | write it and parse it | equal to the original | clean; a property, so its expected value is its input |

### Validation Of The Client Side

`cargo test -p torrust-tracker-http-protocol` (248 unit tests and the 12 + 2 doctests passed);
`cargo clippy -p torrust-tracker-http-protocol --all-targets` (no warnings); `cargo +nightly fmt --all -- --check`;
`git diff --check`; the pre-commit gate at commit.

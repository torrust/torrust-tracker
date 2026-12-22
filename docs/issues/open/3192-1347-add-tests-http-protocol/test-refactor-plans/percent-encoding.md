---
doc-type: file-test-plan
issue: 3192
package: torrust-tracker-http-protocol
target-file: packages/http-protocol/src/percent_encoding.rs
status: done
last-updated-utc: "2026-12-22 18:42"
---

# `percent_encoding.rs` File Test Plan

Follow the shared [guidance](README.md). Ledger row 3, slice S1. Status: **done**: the maintainer approved this record (gate 1) and the completed file (gate 2) on 2026-12-15.

## Current State

- **Unit-only coverage:** 75 / 75 lines (100%), 103 / 103 regions, 11 / 11 functions, measured 2026-12-15 on the S1
  branch after the `query.rs` commit (package 1,700 / 1,932 lines, 216 unit tests). Stable Rust 1.100.1,
  `cargo-llvm-cov` 0.9.1. The ledger's 49 / 49 predates #3235, which added the shared escape check.
- **Owners re-checked on 2026-12-15:** F1 (a malformed `%` was passed through as a literal byte) is fixed:
  `check_percent_escapes` refuses it, with 6 cases per decoder in `malformed_percent_escape`. This record does not
  touch that behavior. The `+` policy of an `info_hash` is decided (F5, Q3) and tested in `announce.rs`.
- **Hypothesis:** coverage is complete, so the work is breadth and test design. The file is the one place where
  untrusted bytes become an info-hash or a peer id, so a wrong value here files a client under a swarm it did not
  ask for.

## Review Of The Existing Tests

| Tests | Verdict | Smells and planned change |
| --- | --- | --- |
| `it_should_encode_a_20_byte_array`, `it_should_decode_a_percent_encoded_info_hash`, `..._peer_id` | clean | Literal, independent examples that the doctests repeat. No change. |
| `it_should_decode_lower_and_upper_case_hexadecimal_escapes_alike`, `it_should_not_reject_a_well_formed_escape_at_the_very_end_of_the_value` | clean | No change. |
| `malformed_percent_escape` (2 `rstest`s, 6 cases each) | clean | Owned by the F1 fix; asserts the variant. No change. |
| `it_should_fail_decoding_an_invalid_percent_encoded_info_hash` | refactor | `is_err()` only, on text with spaces that fails only because it decodes to 32 bytes: the name says "invalid percent-encoded", the cause is the length. Replace by an `rstest` that asserts `InvalidLength` for 0, 19 and 21 bytes. |
| `it_should_fail_decoding_an_invalid_percent_encoded_peer_id` | refactor | Same: `is_err()` on a similar text of 31 bytes. Replace by an `rstest` that asserts `NotEnoughBytes { actual }` and `TooManyBytes { actual }` for 0, 19 and 21 bytes. |

All nine existing test names already use `it_should_*`: no rename.

## Coverage And Decision Analysis

| Behavior group | Lines | Classification | Decision |
| --- | --- | --- | --- |
| Decoding of a well-formed value (both decoders) | covered | Unit | Existing examples. |
| A malformed `%` (both decoders) | covered | Unit | Existing `rstest`s (F1 fix). |
| A wrong length: which variant, and the `actual` count of a peer id | covered | Unit | The two refactored `rstest`s above. Today the variant and the count are not asserted. |
| `+` in a value | covered | Unit (decided leniency) | `info_hash`: decided (F5) and tested in `announce.rs`. **`peer_id`: not tested anywhere**: see question 2. |
| The encoder: its output is safe to place in a query value | covered | Unit | One test over every byte value: see question 3. |
| Encode then decode returns the same 20 bytes | covered | Property candidate | See the property decision and question 1. |
| Characters outside ASCII in a value (`é`, `✓`) | covered | Unselected | The decoders work on bytes and the query layer owns the text; the never-panics property of `query.rs` already feeds both. |

## Property-Test Decision

The S1 plan puts the percent round trip here. Three findings from measuring:

1. **The domain is tiny and the encoding is per byte.** A byte becomes one character or one `%XX`, independent of
   the bytes next to it. Thirteen arrays of 20 bytes cover every one of the 256 byte values, as a plain loop, with no
   random input and no shrinking. A `quickcheck` property over random arrays would test the same per-byte
   behaviour 100 times at random; the exhaustive test cannot miss a byte the property would hit.
2. **The round trip alone is weak.** The decoder here does not read `+` as a space and does not care whether a
   byte was escaped, so an encoder that leaves `&`, `#`, `=` or `+` unescaped still round-trips. Those mutants
   corrupt a request only when the text goes through the query parser, which is the S2 property (the announce
   request through its `Display` and the parser). What this file can state is the encoder's contract: every byte
   that is not a letter or a digit comes out as `%XX` in capitals.
3. **No new dependency is needed.** `quickcheck` was added for `query.rs`; this file needs none.

Recommendation: no `quickcheck` property in this file. Add two exhaustive tests instead (decode what is encoded;
escape every byte that is not a letter or a digit). The keep rule of the guidance is met by the second test:
it is the only one that fails when the encoder leaves `+`, `#` or `=` unescaped. Question 1 asks the maintainer to
choose.

## Questions For The Maintainer

1. **Round trip: exhaustive test instead of a property?** The S1 plan lists "percent round trip" as a `quickcheck`
   property. Recommendation: two exhaustive tests over all 256 byte values, as measured above, and the announce
   round trip stays with the S2 property. This is a deviation from the plan's wording, not from its aim.
2. **`+` in a peer id.** `percent_decode_peer_id` reads `+` as the byte `0x2b`, exactly as the info-hash decoder
   does (decided in F5), but nothing tests it: the mutant that reads `+` as a space in the peer id survives the
   whole package. Recommendation: pin it with one test per decoder in this file, as the same decided leniency.
   The alternative is to leave the peer id's `+` unpinned and record it as unselected.
3. **Pin the encoder's escape set.** The encoder escapes everything except letters and digits (`NON_ALPHANUMERIC`),
   today. Recommendation: pin that, so a future change to the set is a decision, not an accident. The alternative
   is to pin only the round trip, which lets an encoder leave `&`, `#`, `=` or `+` raw without a failing test.

## Maintainer Decisions (Gate 1, 2026-12-15)

Given in this issue's implementation session on 2026-12-15 ("Approve all three"): the record is approved as
proposed, with the three recommendations.

1. **Round trip:** two exhaustive tests over all 256 byte values, no `quickcheck` property in this file.
2. **`+` in a peer id** is pinned as the byte `0x2b`, with one test per decoder.
3. **The encoder's escape set is pinned:** every byte that is not a letter or a digit is escaped as `%XX`.

## Maintainer Decision (Gate 2, 2026-12-15)

Given in this issue's implementation session on 2026-12-15 ("Approve, commit it"): the completed `percent_encoding.rs`
result is approved as applied and committed as its per-file commit.

## Planned Changes

| Change | Tests |
| --- | --- |
| Replace the two `is_err()` tests with length `rstest`s | `it_should_fail_decoding_an_info_hash_that_is_not_20_bytes_long` (0, 19, 21), `it_should_fail_decoding_a_peer_id_that_is_not_20_bytes_long` (0, 19, 21, with `actual`) |
| Exhaustive round trip (question 1) | `it_should_decode_what_it_encodes_for_every_byte_value` (both decoders) |
| Encoder escape set (question 3) | `it_should_escape_every_byte_that_is_not_a_letter_or_a_digit` |
| `+` pinned (question 2) | `it_should_read_a_plus_sign_in_an_info_hash_as_the_byte_0x2b`, `..._in_a_peer_id_...` |

A helper `blocks_covering_every_byte_value()` builds the thirteen arrays. No production code, no dependency and no
`Cargo.lock` change.

## Results (2026-12-15)

Toolchains: stable Rust 1.100.1 for tests and coverage, `cargo-llvm-cov` 0.9.1, nightly rustfmt 1.12.0.

| Measure | Before | After |
| --- | ---: | ---: |
| Unit tests of the package (`--lib`) | 216 | 224 |
| `percent_encoding.rs` lines | 75 / 75 | 99 / 99 |
| `percent_encoding.rs` regions | 103 / 103 | 132 / 132 |
| Package unit-only lines | 1,700 / 1,932 (87.99%) | 1,724 / 1,956 (88.14%) |
| Package unit-only regions | 1,962 / 2,210 (88.78%) | 1,991 / 2,239 (88.92%) |
| Package unit-only functions | 253 / 297 (85.19%) | 259 / 303 (85.48%) |

The added lines are test lines, all covered. The test count rises by eight: two `is_err()` tests became two
`rstest`s of three cases each (four more), and four tests were added. No production code, dependency or
`Cargo.lock` line changed. The mutants below were applied one at a time to a copy of the
production code, with the whole package run, then the file restored and checked with `cmp`. "This file" runs only
the tests of this module.

| Mutant | Old tests, this file | Old tests, whole package | New tests, this file |
| --- | --- | --- | --- |
| P1 the encoder leaves `%` unescaped | survives | killed (8 scrape tests, far away) | killed |
| P2 the encoder leaves `+` unescaped | survives | **survives** | killed |
| P3 the encoder leaves `&` unescaped | survives | killed (10 scrape tests) | killed |
| P15 the encoder leaves `#` unescaped | survives | (not run) | killed |
| P16 the encoder leaves `=` unescaped | survives | (not run) | killed |
| P4 the encoder drops its first byte | killed | killed | killed |
| P5 `NotEnoughBytes` reports 0 bytes | **survives** | **survives** | killed |
| P6 `TooManyBytes` reports 20 bytes | **survives** | **survives** | killed |
| P7 a wrong info-hash length is reported as a malformed escape | survives | killed (announce, scrape) | killed |
| P8, P9 a peer id of exactly 20 bytes is refused | killed | killed | killed |
| P10 an escape needs one hex digit, not two | killed | killed | killed |
| P12 the peer id is decoded reversed | killed | killed | killed |
| P13 the info-hash decoder reads `+` as a space | survives | killed (`announce.rs`) | killed |
| P14 the peer id decoder reads `+` as a space | survives | **survives** | killed |
| P11 the escape check skips two bytes, not three | survives | survives | survives |

P11 is equivalent: the second hex digit of an escape is never `%`, so skipping two or three bytes ends in the same
state. P2 survives the old package because the decoder does not read `+` as a space, so the unescaped `+`
round-trips; it is the contract test of question 3 that kills it. P2, P5, P6 and P14 survive the old tests of the whole
package; P15 and P16 were not run against it, so at least four mutants do.
The table was measured on the final tests (the escape-set test uses an independent expected string built byte by
byte, and the same mutants were re-run on it).

## Prose-First AAA Review (every added or changed test)

Temporary prose per test was written and compared with the code; the code expresses it.

| Test | Arrange (the one causal state) | Act | Assert (literal, independent) | Outcome |
| --- | --- | --- | --- | --- |
| `it_should_fail_decoding_an_info_hash_that_is_not_20_bytes_long` (3 cases) | text of 0, 19 or 21 plain letters | `percent_decode_info_hash` | the `InvalidLength` variant | clean; replaced by two tests, see [Review Round 2](#review-round-2-pr-3300-2026-12-22) |
| `it_should_fail_decoding_a_peer_id_that_is_not_20_bytes_long` (3 cases) | the same three texts | `percent_decode_peer_id` | the exact error with its `actual` count | clean |
| `it_should_read_a_plus_sign_in_an_info_hash_as_the_byte_0x2b`, `..._a_peer_id_...` | 19 letters and a `+` | the decoder | the 20 bytes, ending in `0x2b` | clean |
| `it_should_decode_what_it_encodes_for_every_byte_value` | thirteen arrays that together hold every byte value | encode, then both decoders | the decoded bytes equal the array | clean; the loop is the exhaustive domain, not logic |
| `it_should_escape_every_byte_that_is_not_a_letter_or_a_digit` | the same arrays | encode | the text built byte by byte from the rule (a letter or digit as itself, any other byte as `%XX`) | clean; the expected text is a second, independent statement of the rule |

Smell found and fixed while writing: a first version of the escape test walked the encoded text with a `while`
loop and `assert!`s in it; it was replaced by one equality against the expected text.

## Review Round 2 (PR #3300, 2026-12-22)

The info-hash length test asserted only `InvalidLength(_)`, so it did not say whether the value was too short or too
long. It is now two tests: `it_should_fail_decoding_an_info_hash_shorter_than_20_bytes_as_too_short` (0 and 19
bytes) and `it_should_fail_decoding_an_info_hash_longer_than_20_bytes_as_too_long` (21 bytes). Each asserts the
variant of the source error. The byte count is not asserted: it exists only inside the message text of the
`torrust-info-hash` crate, which this package does not own. The peer id tests do assert the count.

| Mutant | Result | Killed by |
| --- | --- | --- |
| R1 a short info-hash is reported as too long | killed | both cases of the too-short test |
| R2 a long info-hash is reported as too short | killed | the too-long test |

Prose-first review of both tests: Arrange is one text of plain letters whose length is the only cause, Act is
`percent_decode_info_hash`, Assert is the literal variant; clean. The file is now at 106 / 106 lines, 139 / 139
regions and 18 / 18 functions; the package still has 224 unit tests.

## Validation

`cargo test -p torrust-tracker-http-protocol --lib` (224 unit tests passed); `cargo +nightly fmt --all -- --check`;
`cargo clippy -p torrust-tracker-http-protocol --all-targets`; `cargo machete --with-metadata`;
`git diff --check`; `linter markdown` and `linter cspell` on the records; the pre-commit gate at commit.

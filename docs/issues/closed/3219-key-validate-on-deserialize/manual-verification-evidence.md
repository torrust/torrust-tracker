---
issue-spec: docs/issues/closed/3219-key-validate-on-deserialize/ISSUE.md
semantic-links:
  skill-links:
    - fix-bug
  related-artifacts:
    - docs/issues/closed/3219-key-validate-on-deserialize/ISSUE.md
---

# Manual verification evidence: validate `Key` on deserialization

## V2 - Initial reproduction (before the fix)

- Outcome: **Reproduced** (the wrong outcome itself was observed).
- Date: 2026-12-09, `develop` at `331f39615` plus the spec commits of this branch; stable Rust toolchain.
- Command: `cargo test -q -p torrust-tracker-core reproduction_f3 -- --nocapture`
- The test was temporary: appended to `packages/tracker-core/src/authentication/key/peer_key.rs`, run, and reverted.
  The code is the one in "Temporary test" below. It asserts the wrong behavior (both invalid values deserialize with
  `Ok`), so it passes before the fix and fails after it. T2 is therefore a new test with the opposite assertions (both
  must fail, and no error may hold the rejected value); it is red before the fix and green after. The final recheck
  (M2) confirms that both invalid values are rejected after the fix.

Observed output:

```text
Key from "x": Ok(Key([REDACTED])) / value = Ok("x")
PeerKey from an invalid key: Ok("not a valid key!")
string: expected 32 characters, got 1
number: invalid type: integer `1234567890123456789`, expected a string at line 1 column 19
```

What it shows:

- `serde_json::from_str::<Key>("\"x\"")` and a `PeerKey` with an invalid key both succeed today, while `Key::new("x")`
  fails: the bypass is real.
- The last two lines come from a prototype of option A (`#[serde(try_from = "String")]` over a `String` newtype whose
  `TryFrom` calls `Key::new`). A string input gives the `ParseKeyError` text without the value. A JSON number input
  makes serde print the number itself, which is the gap that makes option B the recommendation (finding F6 of
  [PR 3211](https://github.com/torrust/torrust-tracker/pull/3211)).

### Temporary test

```rust
#[cfg(test)]
mod reproduction_f3 {
    use super::{Key, PeerKey};

    #[test]
    fn invalid_key_deserializes() {
        let key = serde_json::from_str::<Key>("\"x\"");
        println!("Key from \"x\": {key:?} / value = {:?}", key.as_ref().map(Key::value));
        let peer_key = serde_json::from_str::<PeerKey>(r#"{"key":"not a valid key!","valid_until":null}"#);
        println!("PeerKey from an invalid key: {:?}", peer_key.as_ref().map(|k| k.key.value().to_owned()));
        assert!(key.is_ok() && peer_key.is_ok());
        assert!(Key::new("x").is_err());
    }

    #[derive(serde::Deserialize, Debug)]
    #[serde(try_from = "String")]
    struct TryFromKey(String);

    impl TryFrom<String> for TryFromKey {
        type Error = String;
        fn try_from(v: String) -> Result<Self, String> {
            Key::new(&v).map(|_| Self(v)).map_err(|e| e.to_string())
        }
    }

    #[test]
    fn option_a_prototype_error_texts() {
        println!("string: {}", serde_json::from_str::<TryFromKey>("\"x\"").unwrap_err());
        println!("number: {}", serde_json::from_str::<TryFromKey>("1234567890123456789").unwrap_err());
    }
}
```

### Dispatch method of option B

A second temporary test (not kept) compared a visitor that overrides the numeric `visit_*` with a fixed message, driven
two ways on `serde_json::from_str("1234567890123456789")`:

```text
deserialize_str: invalid type: integer `1234567890123456789`, expected a key at line 1 column 19
deserialize_any: a key must be a string at line 1 column 19
```

`deserialize_str` leaks the number before the visitor runs; `deserialize_any` reaches the override. Option B therefore
uses `deserialize_any` (finding F8 of PR 3211).

## V3 - Regression tests, red before the fix

- Date: 2026-12-11, on the code state of the commit `test(tracker-core): [#3219] add failing tests for validating a Key on deserialization`
  (the new tests on top of the derived `Deserialize`); stable Rust toolchain.
- Command: `cargo test -p torrust-tracker-core key_deserialization`
- Boundary: the unit tests of `peer_key.rs`, the smallest deterministic maintained test that fails on the derive and
  passes on the fix (see "Regression Test Strategy" of the spec).

```text
test ...key_deserialization::it_should_accept_a_peer_key_whose_key_is_valid ... ok
test ...key_deserialization::it_should_accept_a_valid_key ... ok
test ...key_deserialization::it_should_keep_the_serialized_form_of_a_key_as_a_plain_string ... ok
test ...key_deserialization::it_should_not_put_the_rejected_string_in_the_error ... FAILED
test ...key_deserialization::it_should_reject_a_peer_key_whose_key_is_invalid ... FAILED
test ...key_deserialization::it_should_reject_a_scalar_that_is_not_a_string_without_putting_it_in_the_error::case_1_an_unsigned_integer ... FAILED
test ...key_deserialization::it_should_reject_a_scalar_that_is_not_a_string_without_putting_it_in_the_error::case_2_a_negative_integer ... FAILED
test ...key_deserialization::it_should_reject_a_scalar_that_is_not_a_string_without_putting_it_in_the_error::case_3_an_integer_above_u64 ... FAILED
test ...key_deserialization::it_should_reject_a_scalar_that_is_not_a_string_without_putting_it_in_the_error::case_4_a_float ... FAILED
test ...key_deserialization::it_should_reject_a_scalar_that_is_not_a_string_without_putting_it_in_the_error::case_5_a_boolean ... FAILED
test ...key_deserialization::it_should_reject_a_string_that_key_new_rejects::case_1_one_character_short ... FAILED
test ...key_deserialization::it_should_reject_a_string_that_key_new_rejects::case_2_one_character_long ... FAILED
test ...key_deserialization::it_should_reject_a_string_that_key_new_rejects::case_3_empty ... FAILED
test ...key_deserialization::it_should_reject_a_string_that_key_new_rejects::case_4_a_hyphen ... FAILED
test ...key_deserialization::it_should_reject_a_string_that_key_new_rejects::case_5_a_32_character_value_with_a_multi_byte_character ... FAILED
test result: FAILED. 3 passed; 12 failed; 0 ignored; 0 measured; 419 filtered out
```

Excerpts of the failures:

```text
called `Result::unwrap_err()` on an `Ok` value: Key([REDACTED])          (every rejection case, the secrecy check)
the error holds the rejected value: invalid type: floating point `1234.5678`, expected a string at line 1 column 9
the error holds the rejected value: invalid type: boolean `true`, expected a string at line 1 column 4
```

The three tests that pass are the guards named in T2 (valid key, round trip, valid `PeerKey`). Every rejection test,
the `PeerKey` test, the secrecy test and the five scalar tests are red, as the plan expects.

## V4 - Regression tests, green after the fix

- Command: `cargo test -p torrust-tracker-core` on the code state of the commit
  `fix(tracker-core): [#3219] validate a Key when it is deserialized`.
- Result: `434 passed; 0 failed` (unit tests; the `key_deserialization` module is 15 of them), the doc tests and the
  other test targets pass too. The 12 tests of V3 are green.

## V5 - The tests added in review round 1 are red without their overrides

The commit `fix(tracker-core): [#3219] accept a Key handed over as bytes and pin the 128-bit paths` adds five tests
(module `key_deserialization_from_other_kinds_of_values`): the two 128-bit integers, valid bytes, bytes of the wrong
length and bytes that are not UTF-8. Mutate-then-restore: with `visit_i128`, `visit_u128` and `visit_bytes` removed
from the visitor (not staged, then restored), `cargo test -p torrust-tracker-core key_deserialization_from_other`
gives `0 passed; 5 failed`. With the production code in place the 20 `key_deserialization*` tests pass.

## V1 - A private tracker still accepts a valid key (M1)

- Outcome: **Passed.**
- Date: 2026-12-11 16:13 UTC, built from the commit `fix(tracker-core): [#3219] validate a Key when it is deserialized`;
  the later commit `fix(tracker-core): [#3219] accept a Key handed over as bytes and pin the 128-bit paths` adds
  `visit_bytes`, which no path of this run reaches (nothing deserializes a `Key`); stable Rust toolchain; SQLite
  database in the scratchpad.
- Configuration: `core.private = true`, `core.listed = false`, one HTTP tracker on `127.0.0.1:17070`, the REST API on
  `127.0.0.1:11212` with the repository's default development token (`MyAccessToken`), database `sqlite3`.
- Start: `TORRUST_TRACKER_CONFIG_TOML_PATH=<config> cargo run --bin torrust-tracker`.

Add a pre-generated key (a 32-character key; a first attempt with a 34-character key was rejected, which is the
existing behavior and a useful side check):

```text
$ curl -s -X POST "http://127.0.0.1:11212/api/v1/keys?token=MyAccessToken" -H 'Content-Type: application/json' \
    -d '{"key":"M1ValidKeyForTheDeserializeFix0001","seconds_valid":3600}'
Invalid URL: invalid auth key: expected 32 characters, got 34

$ curl -s -X POST "http://127.0.0.1:11212/api/v1/keys?token=MyAccessToken" -H 'Content-Type: application/json' \
    -d '{"key":"M1ValidKeyDeserializeFix00000001","seconds_valid":3600}'
{"key":"M1ValidKeyDeserializeFix00000001","valid_until":1797009207,"expiry_time":"2026-12-11 17:13:27 UTC"}
```

Announce with it, and with a bad key:

```text
$ curl -s -w "%{http_code}" "http://127.0.0.1:17070/announce/M1ValidKeyDeserializeFix00000001?info_hash=...&peer_id=-qB00000000000000001&port=17171&left=0&event=started&compact=1"
d8:completei1e10:incompletei0e8:intervali120e12:min intervali120e5:peers0:6:peers60:e   (HTTP 200)

$ curl -s "http://127.0.0.1:17070/announce/WrongKey?info_hash=...&peer_id=-qB00000000000000001&port=17171&left=0&compact=1"
d14:failure reason57:Invalid authentication key: expected 32 characters, got 8e
```

Conclusion: the valid key is accepted and the announce succeeds; nothing changed for the user. The tracker was stopped
by its process id afterwards. This run does not exercise `Deserialize` (nothing deserializes a `Key`); it shows the
change did not disturb the paths that parse a key.

## Final recheck (M2)

- Date: 2026-12-11, run after the last production change: the commit
  `fix(tracker-core): [#3219] accept a Key handed over as bytes and pin the 128-bit paths`, which answers review round 1
  of PR 3227 (the first run, on the commit `fix(tracker-core): [#3219] validate a Key when it is deserialized`, gave
  the same output). Same toolchain as V2.
- The temporary test below was appended to `peer_key.rs`, run once and reverted (`git status` clean afterwards).

### Check 1: the V2 inputs are rejected, and no error holds the rejected value

Command: `cargo test -q -p torrust-tracker-core reproduction_f3 -- --nocapture --test-threads=1` with a temporary
`rejection_check` test that prints the errors of the V2 inputs, of the distinctive value of Q2
(`SecretRejectedKey-0000000000042Z`: 32 characters with one hyphen) and of the number of V2:

```text
Key from x: expected 32 characters, got 1 at line 1 column 3
PeerKey from an invalid key: expected 32 characters, got 16 at line 1 column 25
distinctive value: only the characters 0-9, a-z and A-Z are allowed at line 1 column 34 / contains the value: false
number: a key must be a string at line 1 column 19
```

Both V2 inputs now return `Err`, naming the length or the rule. The distinctive value does not appear in its error,
and the number of V2, which option A printed, does not either. The only position serde adds is the column where the
input ends, which is the length of the caller's own input; no error names a character of the value or its position.

### Check 2: the original V2 reproduction test, once

The original temporary test (the one in "Temporary test" above, asserting the bug) on the fixed code:

```text
Key from "x": Err(Error("expected 32 characters, got 1", line: 1, column: 3)) / value = Err(Error("expected 32 characters, got 1", line: 1, column: 3))
PeerKey from an invalid key: Err(Error("expected 32 characters, got 16", line: 1, column: 25))
thread '...reproduction_f3::invalid_key_deserializes' panicked at ...:
assertion failed: key.is_ok() && peer_key.is_ok()
test result: FAILED. 1 passed; 1 failed
```

The test asserts the bug (`key.is_ok() && peer_key.is_ok()`), so its failure is the expected result: before the fix it
printed `Ok` for both and passed (V2); after it, both are `Err` and the assertion fails. This is the like-for-like proof
that the bypass is closed. The temporary test was reverted afterwards.

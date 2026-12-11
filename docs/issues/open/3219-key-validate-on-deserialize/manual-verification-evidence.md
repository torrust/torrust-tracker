---
issue-spec: docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md
semantic-links:
  skill-links:
    - fix-bug
  related-artifacts:
    - docs/issues/open/3219-key-validate-on-deserialize/ISSUE.md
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

## V1 - A private tracker still accepts a valid key

Not run yet: it runs after the implementation (spec-only PR).

## Final recheck

Not run yet: after the fix it runs two checks.

1. The V2 inputs as a rejection check. An invalid `Key` (`x`) and an invalid `PeerKey` must each return `Err`. The
   secrecy check does not use `x`: the length error text holds that letter (`expected 32 characters, got 1`), so a
   search for it would fail without any leak. It uses a third input, the distinctive 32-character value with one
   invalid character described in Q2 of the spec, and the recorded error must not contain that value.
2. The original V2 reproduction test (the temporary test above), once, in the same temporary way. It asserts the bug
   (`key.is_ok() && peer_key.is_ok()`), so it is expected to **fail** after the fix; record that failure and the
   printed `Err` values as the like-for-like proof that the bug is gone. The test is reverted afterwards, as before.

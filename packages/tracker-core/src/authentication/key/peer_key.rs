//! Authentication keys for private trackers.
//!
//! This module defines the types and functionality for managing authentication
//! keys used by the tracker. These keys, represented by the `Key` and `PeerKey`
//!  types, are essential for authenticating peers in private tracker
//! environments.
//!
//! A `Key` is a 32-character alphanumeric token, while a `PeerKey` couples a
//! `Key` with an optional expiration timestamp. If the expiration is set (via
//! `valid_until`), the key will become invalid after that time.
//!
//! Every way to build a `Key` validates it: [`Key::new`], [`FromStr`] and
//! `Deserialize` accept exactly the same inputs, so a `Key` that exists is always
//! a valid one.
use std::fmt;
use std::str::FromStr;

use derive_more::Display;
use rand::distr::Alphanumeric;
use rand::{RngExt, rng};
use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{AUTH_KEY_LENGTH, KeyExpiry};

/// A peer authentication key with an optional expiration time.
///
/// A `PeerKey` associates a generated `Key` (a 32-character alphanumeric string)
/// with an optional expiration time (`valid_until`, a [`KeyExpiry`]). If
/// `valid_until` is `None`, the key is considered permanent.
///
/// # Example
///
/// ```rust
/// use std::time::Duration;
/// use torrust_tracker_core::authentication::key::KeyExpiry;
/// use torrust_tracker_core::authentication::key::peer_key::{Key, PeerKey};
///
/// let expiring_key = PeerKey {
///     key: Key::random(),
///     valid_until: Some(KeyExpiry::new(Duration::from_secs(3600)).unwrap()), // Expires in 1 hour
/// };
///
/// let permanent_key = PeerKey {
///     key: Key::random(),
///     valid_until: None,
/// };
/// ```
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct PeerKey {
    /// A 32-character authentication key. For example: `YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ`
    pub key: Key,

    /// An optional expiration time. If set, the key becomes invalid after
    /// this time. A value of `None` indicates a permanent key. A [`KeyExpiry`]
    /// holds whole seconds, so two keys compare equal when they expire in the
    /// same second, which is all a store keeps.
    pub valid_until: Option<KeyExpiry>,
}

/// Describes the key without printing it: the key is a secret, and nothing needs the whole
/// `PeerKey` as text. Code that hands the key to its owner reads `PeerKey::key` instead.
impl fmt::Display for PeerKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.expiry_time() {
            Some(expire_time) => write!(f, "key: `[REDACTED]`, valid until `{expire_time}`"),
            None => write!(f, "key: `[REDACTED]`, permanent"),
        }
    }
}

impl PeerKey {
    #[must_use]
    pub fn key(&self) -> Key {
        self.key.clone()
    }

    /// Computes and returns the expiration time as a UTC `DateTime`, if one
    /// exists.
    ///
    /// The returned time is derived from the whole seconds since the Unix
    /// epoch that a [`KeyExpiry`] holds.
    #[must_use]
    pub fn expiry_time(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.valid_until.map(|valid_until| valid_until.date_time())
    }
}

/// A token used for authentication.
///
/// The `Key` type encapsulates a 32-character string that must consist solely
/// of ASCII alphanumeric characters (0-9, a-z, A-Z). This key is used by the
/// tracker to authenticate peers.
///
/// # Examples
///
/// Creating a key from a valid string:
///
/// ```
/// use torrust_tracker_core::authentication::key::peer_key::Key;
/// let key = Key::new("YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ").unwrap();
/// ```
///
/// Generating a random key:
///
/// ```
/// use torrust_tracker_core::authentication::key::peer_key::Key;
/// let random_key = Key::random();
/// ```
///
/// # Validation
///
/// A `Key` is valid by construction. [`Key::new`], [`FromStr`] and `Deserialize` accept exactly
/// the same inputs and reject the rest with the same [`ParseKeyError`]. A value that is not a
/// string (a number, a boolean) is rejected by `Deserialize` with the fixed message
/// `a key must be a string`; a byte string is read as text when it is UTF-8 and rejected with the
/// same message when it is not. `Deserialize` needs a self-describing format such as JSON or TOML.
///
/// # Secrecy
///
/// A key is a secret. `Debug` redacts it (`Key([REDACTED])`), so a type that derives `Debug` and
/// holds a `Key` cannot print one by accident. `Display` and `Serialize` print the key and stay
/// only where it is deliberately handed to its owner or persisted: the REST reply that returns a
/// generated or added key, the database store, and the REST client building a key delete URL.
///
/// No error that `Deserialize` builds holds the rejected input. A format may still quote its own
/// source when it renders the error, as the `toml` crate does.
#[derive(Serialize, Eq, PartialEq, Clone, Display, Hash)]
pub struct Key(String);

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key([REDACTED])")
    }
}

impl Key {
    /// Constructs a new `Key` from the given string.
    ///
    /// # Errors
    ///
    /// Returns a `ParseKeyError` if:
    ///
    /// - The input string does not have exactly 32 characters.
    /// - The input string contains characters that are not ASCII alphanumeric.
    pub fn new(value: &str) -> Result<Self, ParseKeyError> {
        let length = value.chars().count();

        if length != AUTH_KEY_LENGTH {
            return Err(ParseKeyError::InvalidKeyLength { length });
        }

        if !value.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(ParseKeyError::InvalidChars);
        }

        Ok(Self(value.to_owned()))
    }

    /// Generates a new random authentication key.
    ///
    /// The random key is generated by sampling 32 ASCII alphanumeric characters.
    ///
    /// # Panics
    ///
    /// Panics if the random number generator fails to produce a valid key
    /// (extremely unlikely).
    pub fn random() -> Self {
        let random_id: String = rng()
            .sample_iter(&Alphanumeric)
            .take(AUTH_KEY_LENGTH)
            .map(char::from)
            .collect();
        random_id.parse::<Self>().expect("Failed to generate a valid random key")
    }

    #[must_use]
    pub fn value(&self) -> &str {
        &self.0
    }
}

/// Errors that can occur when parsing a string into a `Key`.
///
/// # Examples
///
/// ```rust
/// use torrust_tracker_core::authentication::Key;
/// use std::str::FromStr;
///
/// let key_string = "YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ";
/// let key = Key::from_str(key_string);
///
/// assert!(key.is_ok());
/// assert_eq!(key.unwrap().to_string(), key_string);
/// ```
///
/// If the string does not contains a valid key, the parser function will return
/// this error. The error never holds the rejected string, because a malformed
/// key is still the user's secret: it states the received length or the
/// allowed characters instead.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseKeyError {
    /// The provided key does not have exactly 32 characters. It keeps the
    /// number of characters received, never the key: the key is a secret.
    #[error("expected 32 characters, got {length}")]
    InvalidKeyLength {
        /// The number of characters (not bytes) of the rejected key.
        length: usize,
    },

    /// The provided key contains invalid characters. Only ASCII alphanumeric
    /// characters are allowed.
    #[error("only the characters 0-9, a-z and A-Z are allowed")]
    InvalidChars,
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // `deserialize_any`, not `deserialize_str`: with `deserialize_str` a self-describing format
        // such as JSON raises its own type error for a number before the visitor runs, and that
        // error prints the number, which can be a secret.
        deserializer.deserialize_any(KeyVisitor)
    }
}

/// Builds a [`Key`] through [`Key::new`], so deserialization accepts and rejects the same inputs
/// as [`Key::new`] and [`FromStr`], with the same [`ParseKeyError`].
///
/// A key is a secret, so no error holds the rejected input: a string is rejected with the
/// [`ParseKeyError`] text, which holds no character of it, and every other scalar with a fixed
/// message.
struct KeyVisitor;

impl KeyVisitor {
    const NOT_A_STRING: &'static str = "a key must be a string";
}

impl Visitor<'_> for KeyVisitor {
    type Value = Key;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a string of 32 ASCII alphanumeric characters")
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Key::new(value).map_err(E::custom)
    }

    // A format that hands a string over as bytes (bencode does) reaches `visit_bytes`; the derived
    // `Deserialize` accepted it through `String`'s visitor, so a key serialized to such a format
    // still reads back. Bytes that are not UTF-8 cannot be a key and get the fixed message.
    fn visit_bytes<E>(self, value: &[u8]) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        std::str::from_utf8(value).map_or_else(|_| Err(E::custom(Self::NOT_A_STRING)), |string| self.visit_str(string))
    }

    // The default of each of these scalars is a serde type error that prints the value.

    fn visit_bool<E>(self, _value: bool) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Err(E::custom(Self::NOT_A_STRING))
    }

    fn visit_i64<E>(self, _value: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Err(E::custom(Self::NOT_A_STRING))
    }

    fn visit_i128<E>(self, _value: i128) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Err(E::custom(Self::NOT_A_STRING))
    }

    fn visit_u64<E>(self, _value: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Err(E::custom(Self::NOT_A_STRING))
    }

    fn visit_u128<E>(self, _value: u128) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Err(E::custom(Self::NOT_A_STRING))
    }

    fn visit_f64<E>(self, _value: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Err(E::custom(Self::NOT_A_STRING))
    }
}

impl FromStr for Key {
    type Err = ParseKeyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)?;
        Ok(Self(s.to_string()))
    }
}

#[cfg(test)]
mod tests {

    mod key {
        use std::str::FromStr;

        use crate::authentication::Key;

        #[test]
        fn should_be_parsed_from_an_string() {
            let key_string = "YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ";
            let key = Key::from_str(key_string);

            assert!(key.is_ok());
            assert_eq!(key.unwrap().to_string(), key_string);
        }

        #[test]
        fn it_should_be_redacted_in_its_debug_output() {
            let secret = "TestPeerKeyForDebugOutput0000001";
            let key = Key::new(secret).unwrap();

            let debug = format!("{key:?}");

            assert_eq!(debug, "Key([REDACTED])");
            assert!(!debug.contains(secret), "the Debug output holds the test secret");
        }

        #[test]
        fn should_be_generated_randomly() {
            let _key = Key::random();
        }

        #[test]
        fn length_should_be_32() {
            let key = Key::new("");
            assert!(key.is_err());

            let string_longer_than_32 = "012345678901234567890123456789012"; // DevSkim: ignore  DS173237
            let key = Key::new(string_longer_than_32);
            assert!(key.is_err());
        }

        #[test]
        fn should_only_include_alphanumeric_chars() {
            let key = Key::new("%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%");
            assert!(key.is_err());
        }

        #[test]
        fn it_should_name_the_received_length_when_the_key_has_the_wrong_length() {
            let fourteen_characters = "ShortTestKey01";

            let error = Key::new(fourteen_characters).unwrap_err();

            assert_eq!(error.to_string(), "expected 32 characters, got 14");
        }

        #[test]
        fn it_should_count_characters_not_bytes_when_naming_the_received_length() {
            // 30 ASCII characters and one two-byte character: 31 characters, 32 bytes. Counting
            // bytes would accept the length and reject the characters instead.
            let thirty_one_characters = "TestPeerKeyWithAccent000000000é";

            let error = Key::new(thirty_one_characters).unwrap_err();

            assert_eq!(error.to_string(), "expected 32 characters, got 31");
        }

        #[test]
        fn it_should_reject_a_32_character_key_with_a_non_ascii_character_for_its_characters() {
            // 31 ASCII characters and one two-byte character: 32 characters, 33 bytes.
            let thirty_two_characters = "TestPeerKeyWithAccent0000000000é";

            let error = Key::new(thirty_two_characters).unwrap_err();

            assert_eq!(error.to_string(), "only the characters 0-9, a-z and A-Z are allowed");
        }

        #[test]
        fn it_should_name_the_allowed_characters_when_the_key_has_another_character() {
            let key_with_a_dash = "TestPeerKey-00000000000000000001";

            let error = Key::new(key_with_a_dash).unwrap_err();

            assert_eq!(error.to_string(), "only the characters 0-9, a-z and A-Z are allowed");
        }

        #[test]
        fn should_return_a_reference_to_the_inner_string() {
            let key = Key::new("YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ").unwrap(); // DevSkim: ignore  DS173237

            assert_eq!(key.value(), "YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ"); // DevSkim: ignore  DS173237
        }
    }

    mod peer_key {

        use crate::authentication::key::peer_key::{Key, PeerKey};
        use crate::test_helpers::tests::key_expiry;

        #[test]
        fn could_have_an_expiration_time() {
            let expiring_key = PeerKey {
                key: Key::random(),
                valid_until: Some(key_expiry(100)),
            };

            assert_eq!(expiring_key.expiry_time().unwrap().to_string(), "1970-01-01 00:01:40 UTC");
        }

        #[test]
        fn could_be_permanent() {
            let permanent_key = PeerKey {
                key: Key::random(),
                valid_until: None,
            };

            assert_eq!(permanent_key.expiry_time(), None);
        }

        #[test]
        fn it_should_not_print_its_key_in_debug_or_display_output() {
            let secret = "TestPeerKeyForPeerKeyOutput00001";
            let peer_key = PeerKey {
                key: Key::new(secret).unwrap(),
                valid_until: Some(key_expiry(100)),
            };

            let debug = format!("{peer_key:?}");
            let display = peer_key.to_string();

            assert!(!debug.contains(secret), "the Debug output holds the test secret");
            assert!(!display.contains(secret), "the Display output holds the test secret");
            assert!(debug.contains("Key([REDACTED])"), "{debug}");
        }

        mod expiring {

            use crate::authentication::key::peer_key::{Key, PeerKey};
            use crate::test_helpers::tests::key_expiry;

            #[test]
            fn should_be_displayed_when_it_is_expiring() {
                let expiring_key = PeerKey {
                    key: Key::random(),
                    valid_until: Some(key_expiry(100)),
                };

                assert_eq!(
                    expiring_key.to_string(),
                    "key: `[REDACTED]`, valid until `1970-01-01 00:01:40 UTC`" // cspell:disable-line
                );
            }
        }

        mod permanent {

            use crate::authentication::key::peer_key::{Key, PeerKey};

            #[test]
            fn should_be_displayed_when_it_is_permanent() {
                let permanent_key = PeerKey {
                    key: Key::random(),
                    valid_until: None,
                };

                assert_eq!(permanent_key.to_string(), "key: `[REDACTED]`, permanent"); // cspell:disable-line
            }
        }
    }

    mod peer_key_with_a_bounded_expiry {
        use crate::authentication::key::{MAX_KEY_EXPIRY, PeerKey};
        use crate::test_helpers::tests::key_expiry;

        const KEY: &str = "YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ";

        #[test]
        fn it_should_keep_the_serialized_form_of_an_expiring_key() {
            let peer_key = PeerKey {
                key: KEY.parse().unwrap(),
                valid_until: Some(key_expiry(100)),
            };

            let json = serde_json::to_string(&peer_key).unwrap();

            assert_eq!(json, format!(r#"{{"key":"{KEY}","valid_until":{{"secs":100,"nanos":0}}}}"#));
            assert_eq!(serde_json::from_str::<PeerKey>(&json).unwrap(), peer_key);
        }

        #[test]
        fn it_should_deserialize_a_permanent_key() {
            let json = format!(r#"{{"key":"{KEY}","valid_until":null}}"#);

            let peer_key = serde_json::from_str::<PeerKey>(&json).unwrap();

            assert_eq!(peer_key.valid_until, None);
        }

        #[test]
        fn it_should_fail_to_deserialize_a_key_that_expires_after_the_maximum() {
            let json = format!(
                r#"{{"key":"{KEY}","valid_until":{{"secs":{},"nanos":0}}}}"#,
                MAX_KEY_EXPIRY.as_secs() + 1
            );

            let result = serde_json::from_str::<PeerKey>(&json);

            assert!(result.is_err(), "got {result:?}");
        }

        #[test]
        fn it_should_format_a_key_that_expires_at_the_maximum_without_panicking() {
            let peer_key = PeerKey {
                key: KEY.parse().unwrap(),
                valid_until: Some(key_expiry(MAX_KEY_EXPIRY.as_secs())),
            };

            assert_eq!(
                peer_key.to_string(),
                "key: `[REDACTED]`, valid until `+262142-12-31 23:59:59 UTC`" // cspell:disable-line
            );
        }
    }

    mod key_validation {
        use std::str::FromStr;

        use quickcheck::TestResult;
        use quickcheck_macros::quickcheck;
        use rstest::rstest;

        use crate::authentication::Key;
        use crate::authentication::key::peer_key::ParseKeyError;

        #[rstest]
        #[case::letters_and_digits("YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ", None)]
        #[case::only_digits("01234567890123456789012345678901", None)]
        #[case::one_character_short("YZSl4lMZupRuOpSRC3krIKR5BPB14nr", Some(ParseKeyError::InvalidKeyLength { length: 31 }))]
        #[case::one_character_long("YZSl4lMZupRuOpSRC3krIKR5BPB14nrJx", Some(ParseKeyError::InvalidKeyLength { length: 33 }))]
        #[case::empty("", Some(ParseKeyError::InvalidKeyLength { length: 0 }))]
        #[case::a_hyphen("YZSl4lMZupRuOpSRC3krIKR5BPB14n-J", Some(ParseKeyError::InvalidChars))]
        #[case::a_space("YZSl4lMZupRuOpSRC3krIKR5BPB14n J", Some(ParseKeyError::InvalidChars))]
        #[case::sixteen_two_byte_letters(
            "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}",
            Some(ParseKeyError::InvalidKeyLength { length: 16 })
        )]
        #[case::thirty_two_two_byte_letters(
            "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}",
            Some(ParseKeyError::InvalidChars)
        )]
        #[case::too_long_and_with_a_hyphen("YZSl4lMZupRuOpSRC3krIKR5BPB14n-Jx", Some(ParseKeyError::InvalidKeyLength { length: 33 }))]
        fn it_should_accept_only_thirty_two_ascii_alphanumeric_characters(
            #[case] input: &str,
            #[case] expected: Option<ParseKeyError>,
        ) {
            // Act
            let from_new = Key::new(input).err();
            let from_str = Key::from_str(input).err();

            // Assert
            assert_eq!(from_new, expected, "Key::new({input:?})");
            assert_eq!(from_str, expected, "Key::from_str({input:?}) should agree with Key::new");
        }

        #[quickcheck]
        #[expect(
            clippy::needless_pass_by_value,
            reason = "quickcheck passes each generated argument by value"
        )]
        fn it_should_accept_a_string_exactly_when_it_is_thirty_two_ascii_alphanumeric_characters(
            seed: Vec<u8>,
            extra: u8,
        ) -> TestResult {
            // Strings of 31 to 33 characters from an alphabet that is mostly valid, so the accepted and the
            // rejected cases both come up often.
            const ALPHABET: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789- \u{e9}";
            if seed.is_empty() {
                return TestResult::discard();
            }
            let alphabet: Vec<char> = ALPHABET.chars().collect();
            let input: String = seed
                .iter()
                .cycle()
                .take(31 + usize::from(extra % 3))
                .map(|byte| alphabet[usize::from(*byte) % alphabet.len()])
                .collect();
            let is_valid = input.chars().count() == 32 && input.chars().all(|c| c.is_ascii_alphanumeric());

            TestResult::from_bool(Key::new(&input).map_or(!is_valid, |key| is_valid && key.value() == input))
        }

        #[test]
        fn it_should_generate_only_valid_random_keys() {
            for _ in 0..100 {
                // Act
                let key = Key::random();

                // Assert
                assert!(Key::new(key.value()).is_ok(), "a random key should be valid: {}", key.value());
            }
        }
    }

    mod key_deserialization {
        use rstest::rstest;

        use crate::authentication::{Key, PeerKey};
        use crate::test_helpers::tests::key_expiry;

        const KEY: &str = "YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ";

        // A 32-character value with one invalid character (the hyphen). Every character of it is
        // absent from the fixed error texts, so finding it in an error proves the error holds the
        // rejected value. A short value such as `x` would match a letter of the error text.
        const REJECTED_SECRET: &str = "SecretRejectedKey-0000000000042Z";

        #[rstest]
        #[case::one_character_short("YZSl4lMZupRuOpSRC3krIKR5BPB14nr", "expected 32 characters, got 31")]
        #[case::one_character_long("YZSl4lMZupRuOpSRC3krIKR5BPB14nrJx", "expected 32 characters, got 33")]
        #[case::empty("", "expected 32 characters, got 0")]
        #[case::a_hyphen("YZSl4lMZupRuOpSRC3krIKR5BPB14n-J", "only the characters 0-9, a-z and A-Z are allowed")]
        #[case::a_32_character_value_with_a_multi_byte_character(
            "TestPeerKeyWithAccent0000000000\u{e9}",
            "only the characters 0-9, a-z and A-Z are allowed"
        )]
        fn it_should_reject_a_string_that_key_new_rejects(#[case] input: &str, #[case] expected_reason: &str) {
            // Arrange
            let json = serde_json::to_string(input).unwrap();

            // Act
            let error = serde_json::from_str::<Key>(&json).unwrap_err();

            // Assert
            assert!(
                error.to_string().starts_with(expected_reason),
                "the error should start with {expected_reason:?}, got {error}"
            );
        }

        #[test]
        fn it_should_accept_a_valid_key() {
            // Arrange
            let json = format!(r#""{KEY}""#);

            // Act
            let key = serde_json::from_str::<Key>(&json).unwrap();

            // Assert
            assert_eq!(key, Key::new(KEY).unwrap());
        }

        #[test]
        fn it_should_keep_the_serialized_form_of_a_key_as_a_plain_string() {
            // Arrange
            let key = Key::new(KEY).unwrap();

            // Act
            let json = serde_json::to_string(&key).unwrap();

            // Assert
            assert_eq!(json, format!(r#""{KEY}""#));
            assert_eq!(serde_json::from_str::<Key>(&json).unwrap(), key);
        }

        #[test]
        fn it_should_reject_a_peer_key_whose_key_is_invalid() {
            // Arrange
            let json = r#"{"key":"x","valid_until":null}"#;

            // Act
            let result = serde_json::from_str::<PeerKey>(json);

            // Assert
            assert!(result.is_err(), "got {result:?}");
        }

        #[test]
        fn it_should_accept_a_peer_key_whose_key_is_valid() {
            // Arrange
            let peer_key = PeerKey {
                key: Key::new(KEY).unwrap(),
                valid_until: Some(key_expiry(100)),
            };
            let json = serde_json::to_string(&peer_key).unwrap();

            // Act
            let deserialized = serde_json::from_str::<PeerKey>(&json).unwrap();

            // Assert
            assert_eq!(deserialized, peer_key);
        }

        #[test]
        fn it_should_not_put_the_rejected_string_in_the_error() {
            // Arrange
            let json = serde_json::to_string(REJECTED_SECRET).unwrap();

            // Act
            let error = serde_json::from_str::<Key>(&json).unwrap_err().to_string();

            // Assert
            assert!(
                !error.contains(REJECTED_SECRET),
                "the error holds the rejected value: {error}"
            );
            assert!(
                !error.contains("Secret"),
                "the error holds part of the rejected value: {error}"
            );
        }

        #[rstest]
        #[case::an_unsigned_integer("1234567890123456789", "1234567890123456789")]
        #[case::a_negative_integer("-1234567890123456789", "1234567890123456789")]
        #[case::an_integer_above_u64_read_as_a_float("123456789012345678901234567890", "123456789012345678901234567890")]
        #[case::a_float("1234.5678", "1234.5678")]
        #[case::a_boolean("true", "true")]
        fn it_should_reject_a_scalar_that_is_not_a_string_without_putting_it_in_the_error(
            #[case] json: &str,
            #[case] secret: &str,
        ) {
            // Act
            let error = serde_json::from_str::<Key>(json).unwrap_err().to_string();

            // Assert
            assert!(!error.contains(secret), "the error holds the rejected value: {error}");
            assert!(error.starts_with("a key must be a string"), "got {error}");
        }
    }

    mod key_deserialization_from_other_kinds_of_values {
        use serde::Deserialize;
        use serde::de::IntoDeserializer;
        use serde::de::value::{BytesDeserializer, Error};

        use crate::authentication::Key;

        const KEY: &str = "YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ";

        // serde_json reads an integer above `u64::MAX` as a float (it has no `arbitrary_precision`
        // feature here), so these values come from serde's own deserializers to reach the 128-bit
        // paths of the visitor.
        #[test]
        fn it_should_reject_an_unsigned_128_bit_integer_without_putting_it_in_the_error() {
            // Arrange
            let secret: u128 = 123_456_789_012_345_678_901_234_567_890;

            // Act
            let error = Key::deserialize(IntoDeserializer::<Error>::into_deserializer(secret))
                .unwrap_err()
                .to_string();

            // Assert
            assert!(
                !error.contains(&secret.to_string()),
                "the error holds the rejected value: {error}"
            );
            assert_eq!(error, "a key must be a string");
        }

        #[test]
        fn it_should_reject_a_signed_128_bit_integer_without_putting_it_in_the_error() {
            // Arrange
            let secret: i128 = -123_456_789_012_345_678_901_234_567_890;

            // Act
            let error = Key::deserialize(IntoDeserializer::<Error>::into_deserializer(secret))
                .unwrap_err()
                .to_string();

            // Assert
            assert!(
                !error.contains(&secret.to_string()),
                "the error holds the rejected value: {error}"
            );
            assert_eq!(error, "a key must be a string");
        }

        #[test]
        fn it_should_accept_a_valid_key_handed_over_as_bytes() {
            // Arrange: a format such as bencode hands a string over as bytes
            let deserializer = BytesDeserializer::<Error>::new(KEY.as_bytes());

            // Act
            let key = Key::deserialize(deserializer).unwrap();

            // Assert
            assert_eq!(key, Key::new(KEY).unwrap());
        }

        #[test]
        fn it_should_reject_bytes_of_the_wrong_length_with_the_length_error() {
            // Arrange
            let deserializer = BytesDeserializer::<Error>::new(b"short");

            // Act
            let error = Key::deserialize(deserializer).unwrap_err().to_string();

            // Assert
            assert_eq!(error, "expected 32 characters, got 5");
        }

        #[test]
        fn it_should_reject_bytes_that_are_not_utf_8_with_the_fixed_message() {
            // Arrange: 32 bytes that are not UTF-8
            let bytes = [0xff_u8; 32];
            let deserializer = BytesDeserializer::<Error>::new(&bytes);

            // Act
            let error = Key::deserialize(deserializer).unwrap_err().to_string();

            // Assert
            assert_eq!(error, "a key must be a string");
        }
    }

    mod peer_key_equality {
        use std::time::Duration;

        use rstest::rstest;

        use crate::authentication::{Key, PeerKey};
        use crate::test_helpers::tests::key_expiry_at;

        const KEY: &str = "YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ";
        const OTHER_KEY: &str = "ZYSl4lMZupRuOpSRC3krIKR5BPB14nrJ";

        fn a_peer_key(key: &str, valid_until: Option<Duration>) -> PeerKey {
            PeerKey {
                key: key.parse::<Key>().unwrap(),
                valid_until: valid_until.map(key_expiry_at),
            }
        }

        #[rstest]
        #[case::the_same_key_and_expiry(KEY, Some(Duration::new(100, 0)), KEY, Some(Duration::new(100, 0)), true)]
        #[case::the_same_second_with_other_nanoseconds(
            KEY,
            Some(Duration::new(100, 1)),
            KEY,
            Some(Duration::new(100, 999)),
            true
        )]
        #[case::another_second(KEY, Some(Duration::new(100, 0)), KEY, Some(Duration::new(101, 0)), false)]
        #[case::permanent_and_expiring(KEY, None, KEY, Some(Duration::new(100, 0)), false)]
        #[case::expiring_and_permanent(KEY, Some(Duration::new(100, 0)), KEY, None, false)]
        #[case::another_key(KEY, Some(Duration::new(100, 0)), OTHER_KEY, Some(Duration::new(100, 0)), false)]
        #[case::both_permanent(KEY, None, KEY, None, true)]
        fn it_should_compare_the_key_and_the_expiry_in_whole_seconds(
            #[case] key: &str,
            #[case] valid_until: Option<Duration>,
            #[case] other_key: &str,
            #[case] other_valid_until: Option<Duration>,
            #[case] expected: bool,
        ) {
            // Arrange
            let peer_key = a_peer_key(key, valid_until);
            let other = a_peer_key(other_key, other_valid_until);

            // Act
            let equal = peer_key == other;

            // Assert
            assert_eq!(equal, expected, "{peer_key} == {other}");
        }
    }
}

//! This module contains functions for percent decoding infohashes and peer IDs.
//!
//! Percent encoding is an encoding format used to encode arbitrary data in a
//! format that is safe to use in URLs. It is used by the HTTP tracker protocol
//! to encode infohashes and peer ids in the URLs of requests.
//!
//! `BitTorrent` infohashes and peer ids are percent encoded like any other
//! arbitrary URL parameter. But they are encoded from binary data (byte arrays)
//! which may not be valid UTF-8. That makes hard to use the `percent_encoding`
//! crate to decode them because all of them expect a well-formed UTF-8 string.
//! However, percent encoding is not limited to UTF-8 strings.
//!
//! More information about "Percent Encoding" can be found here:
//!
//! - <https://datatracker.ietf.org/doc/html/rfc3986#section-2.1>
//! - <https://en.wikipedia.org/wiki/URL_encoding>
//! - <https://developer.mozilla.org/en-US/docs/Glossary/percent-encoding>
use torrust_info_hash::InfoHash;
use torrust_peer_id::PeerId;

/// A `%` that is not followed by two hexadecimal digits.
///
/// [RFC 3986, section 2.1](https://datatracker.ietf.org/doc/html/rfc3986#section-2.1) defines a
/// percent escape as a `%` followed by two hexadecimal digits. Any other `%` is not an escape, and the
/// decoders refuse the value instead of passing the `%` through as a literal byte, which would file
/// the client under a value it did not send.
#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq)]
#[error("a '%' must be followed by two hexadecimal digits")]
pub struct MalformedPercentEncoding;

/// Why a percent-encoded info-hash could not be decoded.
#[derive(thiserror::Error, Debug)]
#[non_exhaustive]
pub enum InfoHashDecodeError {
    /// The value holds a `%` that is not followed by two hexadecimal digits.
    #[error(transparent)]
    MalformedPercentEncoding(#[from] MalformedPercentEncoding),
    /// The decoded bytes are not a valid [`InfoHash`] (they are not exactly 20).
    #[error("the decoded bytes are not a valid info-hash")]
    InvalidLength(#[source] torrust_info_hash::ConversionError),
}

#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeerIdConversionError {
    #[error("Peer id too short: expected 20 bytes, got {actual}")]
    NotEnoughBytes { actual: usize },
    #[error("Peer id too long: expected 20 bytes, got {actual}")]
    TooManyBytes { actual: usize },
    /// The value holds a `%` that is not followed by two hexadecimal digits.
    #[error(transparent)]
    MalformedPercentEncoding(#[from] MalformedPercentEncoding),
}

/// Checks that every `%` of `raw` starts a percent escape: it is followed by two hexadecimal digits.
///
/// This is the one place that decides what a well-formed escape is. The decoders of the `info_hash`,
/// the `peer_id` and the `ip` parameter share it, so that the three refuse the same values.
///
/// # Errors
///
/// Returns [`MalformedPercentEncoding`] for the first `%` that is not followed by two hexadecimal digits.
pub(crate) fn check_percent_escapes(raw: &str) -> Result<(), MalformedPercentEncoding> {
    let bytes = raw.as_bytes();
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%' {
            match bytes.get(index + 1..index + 3) {
                Some([high, low]) if high.is_ascii_hexdigit() && low.is_ascii_hexdigit() => index += 3,
                _ => return Err(MalformedPercentEncoding),
            }
        } else {
            index += 1;
        }
    }

    Ok(())
}

/// Percent decodes a percent encoded infohash. Internally an
/// [`InfoHash`] is a 20-byte array.
///
/// For example, given the infohash `3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0`,
/// it's percent encoded representation is `%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0`.
///
/// ```rust
/// use std::str::FromStr;
/// use torrust_tracker_http_protocol::percent_encoding::percent_decode_info_hash;
/// use torrust_info_hash::InfoHash;
///
/// let encoded_infohash = "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0";
///
/// let info_hash = percent_decode_info_hash(encoded_infohash).unwrap();
///
/// assert_eq!(
///     info_hash,
///     InfoHash::from_str("3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0").unwrap()
/// );
/// ```
///
/// # Errors
///
/// Will return `Err` if the value holds a `%` that is not followed by two hexadecimal digits
/// ([`InfoHashDecodeError::MalformedPercentEncoding`]), or if the decoded bytes do not represent a valid
/// [`InfoHash`] ([`InfoHashDecodeError::InvalidLength`]).
pub fn percent_decode_info_hash(raw_info_hash: &str) -> Result<InfoHash, InfoHashDecodeError> {
    check_percent_escapes(raw_info_hash)?;

    let bytes = percent_encoding::percent_decode_str(raw_info_hash).collect::<Vec<u8>>();
    InfoHash::try_from(bytes).map_err(InfoHashDecodeError::InvalidLength)
}

/// Percent decodes a percent encoded peer id. Internally a peer [`Id`](PeerId)
/// is a 20-byte array.
///
/// For example, given the peer id `*b"-qB00000000000000000"`,
/// it's percent encoded representation is `%2DqB00000000000000000`.
///
/// ```rust
/// use std::str::FromStr;
///
/// use torrust_tracker_http_protocol::percent_encoding::percent_decode_peer_id;
/// use torrust_info_hash::InfoHash;
/// use torrust_peer_id::PeerId;
///
/// let encoded_peer_id = "%2DqB00000000000000000";
///
/// let peer_id = percent_decode_peer_id(encoded_peer_id).unwrap();
///
/// assert_eq!(peer_id, PeerId(*b"-qB00000000000000000"));
/// ```
///
/// # Errors
///
/// Will return `Err` if the value holds a `%` that is not followed by two hexadecimal digits
/// ([`PeerIdConversionError::MalformedPercentEncoding`]), or if the decoded bytes do not represent a valid
/// [`PeerId`].
pub fn percent_decode_peer_id(raw_peer_id: &str) -> Result<PeerId, PeerIdConversionError> {
    check_percent_escapes(raw_peer_id)?;

    let bytes = percent_encoding::percent_decode_str(raw_peer_id).collect::<Vec<u8>>();

    if bytes.len() < 20 {
        return Err(PeerIdConversionError::NotEnoughBytes { actual: bytes.len() });
    }

    if bytes.len() > 20 {
        return Err(PeerIdConversionError::TooManyBytes { actual: bytes.len() });
    }

    let mut peer_id = [0_u8; 20];
    peer_id.copy_from_slice(&bytes);

    Ok(PeerId(peer_id))
}

/// Percent encodes a 20-byte array.
///
/// For example, given the info hash bytes
/// `[0x3b, 0x24, 0x55, 0x04, 0xcf, 0x5f, 0x11, 0xbb, 0xdb, 0xe1, 0x20, 0x1c, 0xea, 0x6a, 0x6b, 0xf4, 0x5a, 0xee, 0x1b, 0xc0]`,
/// the percent-encoded representation is `%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0`.
#[must_use]
pub fn percent_encode_byte_array(bytes: &[u8; 20]) -> String {
    percent_encoding::percent_encode(bytes, percent_encoding::NON_ALPHANUMERIC).to_string()
}

#[cfg(test)]
mod tests {
    // cspell:ignore eajk zaaaaaaaaaaaaaaaaa zaaaaaaaa
    use std::str::FromStr;

    use rstest::rstest;
    use torrust_info_hash::{ConversionError, InfoHash};
    use torrust_peer_id::PeerId;

    use crate::percent_encoding::{
        InfoHashDecodeError, PeerIdConversionError, percent_decode_info_hash, percent_decode_peer_id, percent_encode_byte_array,
    };

    #[test]
    fn it_should_encode_a_20_byte_array() {
        let bytes: [u8; 20] = [
            0x3b, 0x24, 0x55, 0x04, 0xcf, 0x5f, 0x11, 0xbb, 0xdb, 0xe1, 0x20, 0x1c, 0xea, 0x6a, 0x6b, 0xf4, 0x5a, 0xee, 0x1b,
            0xc0,
        ];

        let encoded = percent_encode_byte_array(&bytes);

        assert_eq!(encoded, "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0");
    }

    #[test]
    fn it_should_decode_a_percent_encoded_info_hash() {
        let encoded_infohash = "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0";

        let info_hash = percent_decode_info_hash(encoded_infohash).unwrap();

        assert_eq!(
            info_hash,
            InfoHash::from_str("3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0").unwrap() // DevSkim: ignore DS173237
        );
    }

    #[rstest]
    #[case::empty("")]
    #[case::one_byte_short("aaaaaaaaaaaaaaaaaaa")]
    fn it_should_fail_decoding_an_info_hash_shorter_than_20_bytes_as_too_short(#[case] raw_info_hash: &str) {
        let result = percent_decode_info_hash(raw_info_hash);

        assert!(
            matches!(
                result,
                Err(InfoHashDecodeError::InvalidLength(ConversionError::NotEnoughBytes { .. }))
            ),
            "got {result:?}"
        );
    }

    #[test]
    fn it_should_fail_decoding_an_info_hash_longer_than_20_bytes_as_too_long() {
        let one_byte_long = "aaaaaaaaaaaaaaaaaaaaa";

        let result = percent_decode_info_hash(one_byte_long);

        assert!(
            matches!(
                result,
                Err(InfoHashDecodeError::InvalidLength(ConversionError::TooManyBytes { .. }))
            ),
            "got {result:?}"
        );
    }

    #[test]
    fn it_should_decode_a_percent_encoded_peer_id() {
        let encoded_peer_id = "%2DqB00000000000000000";

        let peer_id = percent_decode_peer_id(encoded_peer_id).unwrap();

        assert_eq!(peer_id, PeerId(*b"-qB00000000000000000"));
    }

    #[rstest]
    #[case::empty("", PeerIdConversionError::NotEnoughBytes { actual: 0 })]
    #[case::one_byte_short("aaaaaaaaaaaaaaaaaaa", PeerIdConversionError::NotEnoughBytes { actual: 19 })]
    #[case::one_byte_long("aaaaaaaaaaaaaaaaaaaaa", PeerIdConversionError::TooManyBytes { actual: 21 })]
    fn it_should_fail_decoding_a_peer_id_that_is_not_20_bytes_long(
        #[case] raw_peer_id: &str,
        #[case] expected: PeerIdConversionError,
    ) {
        assert_eq!(percent_decode_peer_id(raw_peer_id), Err(expected));
    }

    #[test]
    fn it_should_decode_lower_and_upper_case_hexadecimal_escapes_alike() {
        let upper_case = "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0";
        let lower_case = "%3b%24U%04%cf%5f%11%bb%db%e1%20%1c%eajk%f4Z%ee%1b%c0";

        assert_eq!(
            percent_decode_info_hash(lower_case).unwrap(),
            percent_decode_info_hash(upper_case).unwrap()
        );
    }

    #[test]
    fn it_should_not_reject_a_well_formed_escape_at_the_very_end_of_the_value() {
        let escape_at_the_end = "aaaaaaaaaaaaaaaaaaa%41";

        assert_eq!(
            percent_decode_peer_id(escape_at_the_end).unwrap(),
            PeerId(*b"aaaaaaaaaaaaaaaaaaaA")
        );
    }

    #[test]
    fn it_should_read_a_plus_sign_in_an_info_hash_as_the_byte_0x2b() {
        let info_hash = percent_decode_info_hash("aaaaaaaaaaaaaaaaaaa+").unwrap();

        assert_eq!(
            info_hash,
            InfoHash::from_str("616161616161616161616161616161616161612b").unwrap() // DevSkim: ignore DS173237
        );
    }

    #[test]
    fn it_should_read_a_plus_sign_in_a_peer_id_as_the_byte_0x2b() {
        let peer_id = percent_decode_peer_id("aaaaaaaaaaaaaaaaaaa+").unwrap();

        assert_eq!(peer_id, PeerId(*b"aaaaaaaaaaaaaaaaaaa+"));
    }

    fn blocks_covering_every_byte_value() -> Vec<[u8; 20]> {
        (0..13_usize)
            .map(|block| std::array::from_fn(|index| u8::try_from((block * 20 + index) % 256).unwrap()))
            .collect()
    }

    #[test]
    fn it_should_decode_what_it_encodes_for_every_byte_value() {
        for bytes in blocks_covering_every_byte_value() {
            let encoded = percent_encode_byte_array(&bytes);

            assert_eq!(
                percent_decode_info_hash(&encoded).unwrap().bytes(),
                bytes,
                "info_hash {encoded}"
            );
            assert_eq!(percent_decode_peer_id(&encoded).unwrap().0, bytes, "peer_id {encoded}");
        }
    }

    #[test]
    fn it_should_escape_every_byte_that_is_not_a_letter_or_a_digit() {
        for bytes in blocks_covering_every_byte_value() {
            let expected: String = bytes
                .iter()
                .map(|byte| {
                    if byte.is_ascii_alphanumeric() {
                        char::from(*byte).to_string()
                    } else {
                        format!("%{byte:02X}")
                    }
                })
                .collect();

            assert_eq!(percent_encode_byte_array(&bytes), expected);
        }
    }

    mod malformed_percent_escape {
        use rstest::rstest;

        use crate::percent_encoding::{
            InfoHashDecodeError, MalformedPercentEncoding, PeerIdConversionError, percent_decode_info_hash,
            percent_decode_peer_id,
        };

        // Every case is exactly 20 characters long and holds a `%` that is not followed by two hexadecimal digits.
        // If the decoder passed the malformed escape through as literal bytes, the value would decode to exactly
        // 20 bytes and the length check could not reject it: only the escape check can.
        const TWO_NON_HEX_DIGITS: &str = "%zzaaaaaaaaaaaaaaaaa";
        const NON_HEX_DIGIT_THEN_HEX_DIGIT: &str = "%z1aaaaaaaaaaaaaaaaa";
        const HEX_DIGIT_THEN_NON_HEX_DIGIT: &str = "%1zaaaaaaaaaaaaaaaaa";
        const NON_HEX_DIGIT_IN_THE_MIDDLE: &str = "aaaaaaaaaa%zaaaaaaaa";
        const ONE_HEX_DIGIT_AT_THE_END: &str = "aaaaaaaaaaaaaaaaaa%4";
        const BARE_PERCENT_AT_THE_END: &str = "aaaaaaaaaaaaaaaaaaa%";

        #[rstest]
        #[case::two_non_hex_digits(TWO_NON_HEX_DIGITS)]
        #[case::non_hex_digit_then_hex_digit(NON_HEX_DIGIT_THEN_HEX_DIGIT)]
        #[case::hex_digit_then_non_hex_digit(HEX_DIGIT_THEN_NON_HEX_DIGIT)]
        #[case::non_hex_digit_in_the_middle(NON_HEX_DIGIT_IN_THE_MIDDLE)]
        #[case::one_hex_digit_at_the_end(ONE_HEX_DIGIT_AT_THE_END)]
        #[case::bare_percent_at_the_end(BARE_PERCENT_AT_THE_END)]
        fn it_should_reject_a_malformed_percent_escape_in_an_info_hash(#[case] raw_info_hash: &str) {
            let result = percent_decode_info_hash(raw_info_hash);

            assert!(
                matches!(
                    result,
                    Err(InfoHashDecodeError::MalformedPercentEncoding(MalformedPercentEncoding))
                ),
                "a malformed percent escape in the info_hash {raw_info_hash:?} must be rejected as such, got {result:?}"
            );
        }

        #[rstest]
        #[case::two_non_hex_digits(TWO_NON_HEX_DIGITS)]
        #[case::non_hex_digit_then_hex_digit(NON_HEX_DIGIT_THEN_HEX_DIGIT)]
        #[case::hex_digit_then_non_hex_digit(HEX_DIGIT_THEN_NON_HEX_DIGIT)]
        #[case::non_hex_digit_in_the_middle(NON_HEX_DIGIT_IN_THE_MIDDLE)]
        #[case::one_hex_digit_at_the_end(ONE_HEX_DIGIT_AT_THE_END)]
        #[case::bare_percent_at_the_end(BARE_PERCENT_AT_THE_END)]
        fn it_should_reject_a_malformed_percent_escape_in_a_peer_id(#[case] raw_peer_id: &str) {
            let result = percent_decode_peer_id(raw_peer_id);

            assert!(
                matches!(
                    result,
                    Err(PeerIdConversionError::MalformedPercentEncoding(MalformedPercentEncoding))
                ),
                "a malformed percent escape in the peer_id {raw_peer_id:?} must be rejected as such, got {result:?}"
            );
        }
    }
}

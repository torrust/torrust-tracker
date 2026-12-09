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

#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeerIdConversionError {
    #[error("Peer id too short: expected 20 bytes, got {actual}")]
    NotEnoughBytes { actual: usize },
    #[error("Peer id too long: expected 20 bytes, got {actual}")]
    TooManyBytes { actual: usize },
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
/// Will return `Err` if the decoded bytes do not represent a valid
/// [`InfoHash`].
pub fn percent_decode_info_hash(raw_info_hash: &str) -> Result<InfoHash, torrust_info_hash::ConversionError> {
    let bytes = percent_encoding::percent_decode_str(raw_info_hash).collect::<Vec<u8>>();
    InfoHash::try_from(bytes)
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
/// Will return `Err` if if the decoded bytes do not represent a valid [`PeerId`].
pub fn percent_decode_peer_id(raw_peer_id: &str) -> Result<PeerId, PeerIdConversionError> {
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
    use std::str::FromStr;

    use torrust_info_hash::InfoHash;
    use torrust_peer_id::PeerId;

    use crate::percent_encoding::{percent_decode_info_hash, percent_decode_peer_id, percent_encode_byte_array};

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

    #[test]
    fn it_should_fail_decoding_an_invalid_percent_encoded_info_hash() {
        let invalid_encoded_infohash = "invalid percent-encoded infohash";

        let info_hash = percent_decode_info_hash(invalid_encoded_infohash);

        assert!(info_hash.is_err());
    }

    #[test]
    fn it_should_decode_a_percent_encoded_peer_id() {
        let encoded_peer_id = "%2DqB00000000000000000";

        let peer_id = percent_decode_peer_id(encoded_peer_id).unwrap();

        assert_eq!(peer_id, PeerId(*b"-qB00000000000000000"));
    }

    #[test]
    fn it_should_fail_decoding_an_invalid_percent_encoded_peer_id() {
        let invalid_encoded_peer_id = "invalid percent-encoded peer id";

        let peer_id = percent_decode_peer_id(invalid_encoded_peer_id);

        assert!(peer_id.is_err());
    }

    mod malformed_percent_escape {
        use rstest::rstest;

        use crate::percent_encoding::{percent_decode_info_hash, percent_decode_peer_id};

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
                result.is_err(),
                "a malformed percent escape in the info_hash {raw_info_hash:?} must be rejected, but it decoded to {result:?}"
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
                result.is_err(),
                "a malformed percent escape in the peer_id {raw_peer_id:?} must be rejected, but it decoded to {result:?}"
            );
        }
    }
}

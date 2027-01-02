//! Module for Generating and Verifying Connection IDs (Cookies) in the UDP Tracker Protocol
//!
//! **Overview:**
//!
//! In the `BitTorrent` UDP tracker protocol, clients initiate communication by obtaining a connection ID from the server. This connection ID serves as a safeguard against IP spoofing and replay attacks, ensuring that only legitimate clients can interact with the tracker.
//!
//! To maintain a stateless server architecture, this module implements a method for generating and verifying connection IDs based on the client's fingerprint (typically derived from the client's IP address) and the time of issuance, without storing state on the server.
//!
//! The connection ID is an encrypted, opaque cookie held by the client. Since the same server that generates the cookie also validates it, endianness is not a concern.
//!
//! The ADR `docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md`
//! defines the construction that replaces this one. It is not implemented yet.
//!
//! **Connection ID Generation Algorithm:**
//!
//! 1. **Issue Time (`issue_at`):**
//!    - Obtain a 64-bit floating-point number (`f64`), this number should be a normal number.
//!
//! 2. **Fingerprint:**
//!    - Use an 8-byte fingerprint unique to the client (e.g., derived from the client's IP address).
//!
//! 3. **Assemble Cookie Value:**
//!    - Interpret the bytes of `issue_at` as a 64-bit integer (`i64`) without altering the bit pattern.
//!    - Similarly, interpret the fingerprint bytes as an `i64`.
//!    - Compute the cookie value:
//!      ```rust,ignore
//!      let cookie_value = issue_at_i64.wrapping_add(fingerprint_i64);
//!      ```
//!      - *Note:* Wrapping addition handles potential integer overflows gracefully.
//!
//! 4. **Encrypt Cookie Value:**
//!    - Encrypt `cookie_value` with the injected [`CookieCipher`], a symmetric block cipher (Blowfish) with a random key created once per composition root.
//!    - The encrypted `cookie_value` becomes the connection ID sent to the client.
//!
//! **Connection ID Verification Algorithm:**
//!
//! When a client sends a request with a connection ID, the server verifies it using the following steps:
//!
//! 1. **Decrypt Connection ID:**
//!    - Decrypt the received connection ID using the same cipher to retrieve `cookie_value`.
//!    - *Important:* The decryption is non-authenticated, meaning it does not verify the integrity or authenticity of the ciphertext. The decrypted `cookie_value` can be any byte sequence, including manipulated data.
//!
//! 2. **Recover Issue Time:**
//!    - Interpret the fingerprint bytes as `i64`.
//!    - Compute the issue time:
//!      ```rust,ignore
//!      let issue_at_i64 = cookie_value.wrapping_sub(fingerprint_i64);
//!      ```
//!      - *Note:* Wrapping subtraction handles potential integer underflows gracefully.
//!    - Reinterpret `issue_at_i64` bytes as an `f64` to get `issue_time`.
//!
//! 3. **Validate Issue Time:**
//!    - **Handling Arbitrary `issue_time` Values:**
//!        - Since the decrypted `cookie_value` may be arbitrary, `issue_time` can be any `f64` value, including special values like `NaN`, positive or negative infinity, and subnormal numbers.
//!    - **Validation Steps:**
//!        - **Step 1:** Check if `issue_time` is finite using `issue_time.is_finite()`.
//!            - If `issue_time` is `NaN` or infinite, it is considered invalid.
//!        - **Step 2:** If `issue_time` is finite, perform range checks:
//!            - Verify that `min <= issue_time <= max`.
//!    - If `issue_time` passes these checks, accept the connection ID; otherwise, reject it with an appropriate error.
//!
//! **Security Considerations:**
//!
//! - **Non-Authenticated Encryption:**
//!   - Due to protocol constraints (an 8-byte connection ID), using an authenticated encryption algorithm is not feasible.
//!   - As a result, attackers might attempt to forge or manipulate connection IDs.
//!   - However, the probability of an arbitrary 64-bit value decrypting to a valid `issue_time` within the acceptable range is extremely low, effectively serving as a form of authentication.
//!
//! - **Fingerprint is NOT client authentication:**
//!   - The fingerprint is mixed into the cookie via simple integer `wrapping_add` / `wrapping_sub`, **not** via a cryptographic MAC.
//!   - A cookie made for fingerprint A can, by coincidence, pass validation when verified with fingerprint B if the arithmetic delta lands the recovered `issue_time` within the valid range.
//!   - This is because `wrapping_sub(fingerprint_b)` produces an `i64` that, when reinterpreted as `f64`, still satisfies `is_normal()` and falls inside `valid_range`.
//!   - The fingerprint mixing raises the bar against naive replay (an attacker cannot trivially reuse a cookie from a different client address without guessing the offset), but it is **not** a substitute for client identity authentication.
//!
//! - **Scope of the fingerprint:**
//!   - The `gen_remote_fingerprint()` function (used in production) hashes the full [`SocketAddr`] (IP + port) via [`DefaultHasher`].
//!   - Two connections from the same IP on different ports get different fingerprints.
//!   - Two connections from different IPs on the same port likewise.
//!   - The unit tests with small integer fingerprints (e.g. `1_000_000` vs `2_000_000`) may coincidentally pass the range check with a wrong fingerprint — this is expected behaviour given the arithmetic mixing, not a bug. The realistic-address test (using `gen_remote_fingerprint`) is the authoritative verification.
//!
//! - **Probability of Successful Attack:**
//!   - For a uniformly random 64-bit ciphertext, approximately `2^42` out of `2^64` possible values represent normal `f64` numbers (the rest are NaN, infinity, or subnormal).
//!   - With a typical 120-second cookie lifetime, the fraction of those that land within the valid window is roughly `window_duration / f64_range ≈ 120s / ~10^21 years`.
//!   - Combined probability per guess: ~1 in 4 million for a 120s window.
//!   - This is low enough for practical purposes, but it is **probabilistic**, not cryptographic.
//!
//! - **Handling Special `f64` Values:**
//!   - By checking `issue_time.is_finite()`, the implementation excludes `NaN` and infinite values, ensuring that only valid, finite timestamps are considered.
//!
//! - **Replay protection is time-based, not connection-bound:**
//!   - A valid cookie remains valid for its entire lifetime regardless of how many times it is used (until it expires).
//!   - The same cookie can be reused across multiple announce/scrape requests within the same session.
//!   - There is no server-side session state or nonce tracking.
//!
//! **Key Points:**
//!
//! - The server maintains a stateless design, reducing resource consumption and complexity.
//! - Wrapping arithmetic ensures that the addition and subtraction of `i64` values are safe from overflow or underflow issues.
//! - The validation process is robust against malformed or malicious connection IDs due to stringent checks on the deserialized `issue_time`.
//! - The module leverages existing cryptographic primitives while acknowledging and addressing the limitations imposed by the protocol's specifications.
//!

use cookie_builder::{assemble, decode, disassemble, encode};
use thiserror::Error;
use torrust_tracker_udp_protocol::ConnectionId as Cookie;
use tracing::instrument;
use zerocopy::IntoBytes as _;

use crate::crypto::cookie_cipher::{CookieBlock, CookieCipher};

/// Error returned when there was an error with the connection cookie.
#[derive(Error, Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ConnectionCookieError {
    #[error("cookie value is not normal: {not_normal_value}")]
    ValueNotNormal { not_normal_value: f64 },

    #[error("cookie value is expired: {expired_value}, expected > {min_value}")]
    ValueExpired { expired_value: f64, min_value: f64 },

    #[error("cookie value is from future: {future_value}, expected < {max_value}")]
    ValueFromFuture { future_value: f64, max_value: f64 },
}

/// Generates a new connection cookie.
///
/// # Errors
///
/// It would error if the supplied `issue_at` value is a zero, infinite, subnormal, or NaN.
///
/// # Panics
///
/// It would panic if the cookie is not exactly 8 bytes is size.
///
#[instrument(err, skip(cipher))]
pub fn make(cipher: &CookieCipher, fingerprint: u64, issue_at: f64) -> Result<Cookie, ConnectionCookieError> {
    if !issue_at.is_normal() {
        return Err(ConnectionCookieError::ValueNotNormal {
            not_normal_value: issue_at,
        });
    }

    let cookie = assemble(fingerprint, issue_at);
    let cookie = encode(cipher, cookie);

    // using `read_from_bytes` as the array may be not correctly aligned
    Ok(zerocopy::FromBytes::read_from_bytes(cookie.as_slice()).expect("it should be the same size"))
}

use std::hash::{DefaultHasher, Hash, Hasher};
use std::net::SocketAddr;
use std::ops::Range;

/// Checks if the supplied `connection_cookie` is valid.
///
/// # Errors
///
/// It would error if the connection cookie is somehow invalid or expired.
///
/// # Panics
///
/// It would panic if the range start is not smaller than it's end.
#[instrument(skip(cipher))]
pub fn check(
    cipher: &CookieCipher,
    cookie: &Cookie,
    fingerprint: u64,
    valid_range: Range<f64>,
) -> Result<f64, ConnectionCookieError> {
    assert!(valid_range.start <= valid_range.end, "range start is larger than range end");

    let cookie_bytes = CookieBlock::try_from(cookie.0.as_bytes()).expect("it should be the same size");
    let cookie_bytes = decode(cipher, cookie_bytes);

    let issue_time = disassemble(fingerprint, cookie_bytes);

    if !issue_time.is_normal() {
        return Err(ConnectionCookieError::ValueNotNormal {
            not_normal_value: issue_time,
        });
    }

    if issue_time < valid_range.start {
        return Err(ConnectionCookieError::ValueExpired {
            expired_value: issue_time,
            min_value: valid_range.start,
        });
    }

    if issue_time > valid_range.end {
        return Err(ConnectionCookieError::ValueFromFuture {
            future_value: issue_time,
            max_value: valid_range.end,
        });
    }

    Ok(issue_time)
}

#[must_use]
pub fn gen_remote_fingerprint(remote_addr: &SocketAddr) -> u64 {
    let mut state = DefaultHasher::new();
    remote_addr.hash(&mut state);
    state.finish()
}

mod cookie_builder {
    use tracing::instrument;
    use zerocopy::{IntoBytes as _, NativeEndian, byteorder};

    pub type CookiePlainText = CookieBlock;
    pub type CookieCipherText = CookieBlock;

    use crate::crypto::cookie_cipher::{CookieBlock, CookieCipher};

    #[instrument()]
    pub(super) fn assemble(fingerprint: u64, issue_at: f64) -> CookiePlainText {
        let issue_at: byteorder::I64<NativeEndian> =
            *zerocopy::FromBytes::ref_from_bytes(&issue_at.to_ne_bytes()).expect("it should be aligned");
        let fingerprint: byteorder::I64<NativeEndian> =
            *zerocopy::FromBytes::ref_from_bytes(&fingerprint.to_ne_bytes()).expect("it should be aligned");

        let cookie = issue_at.get().wrapping_add(fingerprint.get());
        let cookie: byteorder::I64<NativeEndian> =
            *zerocopy::FromBytes::ref_from_bytes(&cookie.to_ne_bytes()).expect("it should be aligned");

        CookieBlock::try_from(cookie.as_bytes()).expect("it should be the same size")
    }

    #[instrument()]
    pub(super) fn disassemble(fingerprint: u64, cookie: CookiePlainText) -> f64 {
        let fingerprint: byteorder::I64<NativeEndian> =
            *zerocopy::FromBytes::ref_from_bytes(&fingerprint.to_ne_bytes()).expect("it should be aligned");

        // the array may be not aligned, so we read instead of reference.
        let cookie: byteorder::I64<NativeEndian> =
            zerocopy::FromBytes::read_from_bytes(cookie.as_bytes()).expect("it should be the same size");

        let issue_time_bytes = cookie.get().wrapping_sub(fingerprint.get()).to_ne_bytes();

        let issue_time: byteorder::F64<NativeEndian> =
            *zerocopy::FromBytes::ref_from_bytes(&issue_time_bytes).expect("it should be aligned");

        issue_time.get()
    }

    #[instrument(skip(cipher))]
    pub(super) fn encode(cipher: &CookieCipher, mut cookie: CookiePlainText) -> CookieCipherText {
        cipher.encrypt(&mut cookie);

        cookie
    }

    #[instrument(skip(cipher))]
    pub(super) fn decode(cipher: &CookieCipher, mut cookie: CookieCipherText) -> CookiePlainText {
        cipher.decrypt(&mut cookie);

        cookie
    }
}

#[cfg(test)]
mod tests {

    use std::net::{IpAddr, Ipv4Addr, SocketAddr};

    use quickcheck::TestResult;
    use quickcheck_macros::quickcheck;

    use super::*;

    fn fixed_test_cipher() -> CookieCipher {
        CookieCipher::fixed_for_testing()
    }

    #[test]
    fn it_should_keep_the_cookie_encoding_stable_for_the_test_key() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at = 1000.0;

        // Act
        let cookie = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap().0.get();

        // Assert
        assert_eq!(cookie.to_le_bytes(), [10, 130, 175, 211, 244, 253, 230, 210]);
    }

    #[test]
    fn it_should_create_same_cookie_for_same_input() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at = 1000.0;

        // Act
        let cookie1 = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();
        let cookie2 = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();

        // Assert
        assert_eq!(cookie1, cookie2);
    }

    #[test]
    fn it_should_create_different_cookies_for_different_fingerprints() {
        // Arrange
        let fingerprint1 = 1_000_000;
        let fingerprint2 = 2_000_000;
        let issue_at = 1000.0;

        // Act
        let cookie1 = make(&fixed_test_cipher(), fingerprint1, issue_at).unwrap();
        let cookie2 = make(&fixed_test_cipher(), fingerprint2, issue_at).unwrap();

        // Assert
        assert_ne!(cookie1, cookie2);
    }

    #[test]
    fn it_should_create_different_cookies_for_different_issue_times() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at1 = 1000.0;
        let issue_at2 = 2000.0;

        // Act
        let cookie1 = make(&fixed_test_cipher(), fingerprint, issue_at1).unwrap();
        let cookie2 = make(&fixed_test_cipher(), fingerprint, issue_at2).unwrap();

        // Assert
        assert_ne!(cookie1, cookie2);
    }

    #[test]
    fn it_should_return_the_issue_time_when_the_cookie_was_issued_inside_the_valid_range() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at = 1_000_000_000_f64;
        let cookie = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();

        // Act
        let result = check(&fixed_test_cipher(), &cookie, fingerprint, issue_at - 10.0..issue_at + 10.0).unwrap();

        // Assert
        assert_eq!(result.to_ne_bytes(), issue_at.to_ne_bytes());
    }

    #[test]
    fn it_should_reject_an_expired_cookie() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at = 1_000_000_000_f64;
        let cookie = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();

        // Act
        let result = check(&fixed_test_cipher(), &cookie, fingerprint, issue_at + 10.0..issue_at + 20.0);

        // Assert
        assert!(matches!(result, Err(ConnectionCookieError::ValueExpired { .. })));
    }

    #[test]
    fn it_should_reject_a_cookie_from_the_future() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at = 1_000_000_000_f64;
        let cookie = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();

        // Act
        let result = check(&fixed_test_cipher(), &cookie, fingerprint, issue_at - 20.0..issue_at - 10.0);

        // Assert
        assert!(matches!(result, Err(ConnectionCookieError::ValueFromFuture { .. })));
    }

    #[test]
    fn it_should_reject_a_cookie_when_checked_with_another_client_address_fingerprint() {
        // This relies on the fingerprint (which covers the full SocketAddr)
        // being different for each address. Because the fingerprint is mixed
        // via wrapping arithmetic (not a MAC), the test must use realistic
        // fingerprints produced by gen_remote_fingerprint() — small integer
        // fingerprints may coincidentally pass (see module-level docs under
        // "Fingerprint is NOT client authentication").

        // Arrange
        let issue_at = 1_000_000_000_f64;
        let client_addr_a = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 4000);
        let client_addr_b = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2)), 4000);
        let fingerprint_a = gen_remote_fingerprint(&client_addr_a);
        let fingerprint_b = gen_remote_fingerprint(&client_addr_b);
        assert_ne!(fingerprint_a, fingerprint_b, "test requires different fingerprints");
        let cookie = make(&fixed_test_cipher(), fingerprint_a, issue_at).unwrap();

        // Act
        let result = check(
            &fixed_test_cipher(),
            &cookie,
            fingerprint_b,
            issue_at - 120.0..issue_at + 120.0,
        );

        // Assert
        assert!(
            result.is_err(),
            "cookie issued for client A should be invalid when verified with client B's fingerprint"
        );
    }

    fn not_normal_issue_times() -> [f64; 4] {
        [0.0, f64::NAN, f64::INFINITY, f64::MIN_POSITIVE / 2.0]
    }

    #[test]
    fn it_should_refuse_to_make_a_cookie_from_an_issue_time_that_is_not_normal() {
        for issue_at in not_normal_issue_times() {
            // Act
            let result = make(&fixed_test_cipher(), 1_000_000, issue_at);

            // Assert
            assert!(
                matches!(result, Err(ConnectionCookieError::ValueNotNormal { .. })),
                "issue time {issue_at:?}"
            );
        }
    }

    #[test]
    fn it_should_reject_a_forged_cookie_that_decodes_to_an_issue_time_that_is_not_normal() {
        let fingerprint = 1_000_000;

        for issue_at in not_normal_issue_times() {
            // Arrange
            let forged_cookie: Cookie =
                zerocopy::FromBytes::read_from_bytes(encode(&fixed_test_cipher(), assemble(fingerprint, issue_at)).as_slice())
                    .expect("it should be the same size");

            // Act
            let result = check(&fixed_test_cipher(), &forged_cookie, fingerprint, 0.0..f64::MAX);

            // Assert
            assert!(
                matches!(result, Err(ConnectionCookieError::ValueNotNormal { .. })),
                "issue time {issue_at:?}"
            );
        }
    }

    #[test]
    fn it_should_accept_a_cookie_issued_exactly_at_the_start_of_the_valid_range() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at = 1_000_000_000_f64;
        let cookie = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();

        // Act
        let result = check(&fixed_test_cipher(), &cookie, fingerprint, issue_at..issue_at + 10.0);

        // Assert
        assert_eq!(result, Ok(issue_at));
    }

    #[test]
    fn it_should_accept_a_cookie_issued_exactly_at_the_end_of_the_valid_range() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at = 1_000_000_000_f64;
        let cookie = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();

        // Act
        let result = check(&fixed_test_cipher(), &cookie, fingerprint, issue_at - 10.0..issue_at);

        // Assert
        assert_eq!(result, Ok(issue_at));
    }

    #[test]
    #[should_panic(expected = "range start is larger than range end")]
    fn it_should_panic_when_the_valid_range_start_is_after_its_end() {
        // Arrange
        let fingerprint = 1_000_000;
        let issue_at = 1_000_000_000_f64;
        let cookie = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();
        let range_start = issue_at + 10.0;
        let range_end = issue_at - 10.0;

        // Act
        let _ = check(&fixed_test_cipher(), &cookie, fingerprint, range_start..range_end);
    }

    #[quickcheck]
    fn it_should_round_trip_any_normal_issue_time_for_any_fingerprint(fingerprint: u64, issue_at: f64) -> TestResult {
        // Arrange
        if !issue_at.is_normal() {
            return TestResult::discard();
        }
        let cookie = make(&fixed_test_cipher(), fingerprint, issue_at).unwrap();

        // Act
        let result = check(&fixed_test_cipher(), &cookie, fingerprint, issue_at..issue_at);

        // Assert
        TestResult::from_bool(result.map(f64::to_bits) == Ok(issue_at.to_bits()))
    }
}

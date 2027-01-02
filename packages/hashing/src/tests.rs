//! First 32 output bytes from BLAKE3-team/BLAKE3, tag 1.8.9, `test_vectors/test_vectors.json`.
//! Inputs repeat the byte sequence from 0 through 250.

use zeroize::{ZeroizeOnDrop, Zeroizing};

use super::{Key, hash};

const TEST_KEY: [u8; 32] = *b"whats the Elvish word for friend";

#[test]
fn it_should_return_the_published_digest_when_the_input_is_empty() {
    // Arrange
    let expected = [
        0xaf, 0x13, 0x49, 0xb9, 0xf5, 0xf9, 0xa1, 0xa6, 0xa0, 0x40, 0x4d, 0xea, 0x36, 0xdc, 0xc9, 0x49, 0x9b, 0xcb, 0x25, 0xc9,
        0xad, 0xc1, 0x12, 0xb7, 0xcc, 0x9a, 0x93, 0xca, 0xe4, 0x1f, 0x32, 0x62,
    ];

    // Act
    let digest = hash(b"");

    // Assert
    assert_eq!(digest, expected);
}

#[test]
fn it_should_return_the_published_tag_when_authenticating_one_byte() {
    // Arrange
    let key = Key::new(Zeroizing::new(TEST_KEY));
    let expected = [
        0x6d, 0x78, 0x78, 0xdf, 0xff, 0x2f, 0x48, 0x56, 0x35, 0xd3, 0x90, 0x13, 0x27, 0x8a, 0xe1, 0x4f, 0x14, 0x54, 0xb8, 0xc0,
        0xa3, 0xa2, 0xd3, 0x4b, 0xc1, 0xab, 0x38, 0x22, 0x8a, 0x80, 0xc9, 0x5b,
    ];

    // Act
    let mut mac = key.start();
    mac.update(&[0]);
    let tag = mac.finalize();

    // Assert
    assert_eq!(tag, expected);
}

#[test]
fn it_should_guard_both_secret_fields_when_their_owners_drop() {
    fn requires_wipe<T: ZeroizeOnDrop>(_: &T) {}

    // Arrange
    let key = Key::new(Zeroizing::new(TEST_KEY));

    // Act
    let mac = key.start();

    // Assert the drop contracts at compile time.
    requires_wipe(&key.0);
    requires_wipe(&mac.0);
}

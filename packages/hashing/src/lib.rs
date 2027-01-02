//! Shared BLAKE3 hashing for the utility layer of Torrust Tracker.
//!
//! Use [`hash`] for digests and [`Key::start`] for message authentication or pseudorandom output.
//! Each purpose needs an independent random key.

use secrecy::{ExposeSecret, SecretBox};
use zeroize::Zeroizing;

#[cfg(test)]
mod tests;

/// Returns the 32-byte BLAKE3 digest of the input.
///
/// Use a password hash for passwords and other guessable secrets.
#[must_use]
pub fn hash(input: &[u8]) -> [u8; 32] {
    blake3::hash(input).into()
}

/// A secret key for one purpose. Dropping the key wipes its boxed bytes.
pub struct Key(SecretBox<[u8; 32]>);

impl Key {
    /// Takes a uniformly random 32-byte key and wipes the parameter's buffer before returning.
    #[must_use]
    pub fn new(bytes: Zeroizing<[u8; 32]>) -> Self {
        let key = SecretBox::new(Box::new(*bytes));
        drop(bytes);
        Self(key)
    }

    /// Starts a fresh keyed BLAKE3 computation.
    #[must_use]
    pub fn start(&self) -> Mac {
        Mac(Zeroizing::new(blake3::Hasher::new_keyed(self.0.expose_secret())))
    }
}

/// A keyed computation. Clone after a shared prefix to authenticate several suffixes.
/// Each copy wipes its own hasher on drop. Temporary copies can outlive it.
#[derive(Clone)]
pub struct Mac(Zeroizing<blake3::Hasher>);

impl Mac {
    /// Appends bytes to the message. Callers supply any field boundaries they need.
    pub fn update(&mut self, input: &[u8]) {
        self.0.update(input);
    }

    /// Returns the full 32-byte keyed output. The consuming format determines truncation.
    /// Compare authentication tags in constant time, for example with `subtle::ConstantTimeEq`.
    #[must_use]
    pub fn finalize(self) -> [u8; 32] {
        self.0.finalize().into()
    }
}

//! Section 3. Only startup and maintenance expand keys.

use std::net::{IpAddr, SocketAddr};

use blowfish::Blowfish;
use cipher::{Block, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::Error;

pub(super) struct Key {
    cipher: Blowfish,
    address_mac: Hmac<Sha256>,
}

impl Key {
    pub(super) fn random() -> Result<Self, Error> {
        let mut encryption = Zeroizing::new([0; 32]);
        let mut fingerprint = Zeroizing::new([0; 32]);
        getrandom::fill(encryption.as_mut()).map_err(|_| Error::Entropy)?;
        getrandom::fill(fingerprint.as_mut()).map_err(|_| Error::Entropy)?;
        Self::expand(&encryption, &fingerprint)
    }

    fn expand(encryption: &[u8; 32], fingerprint: &[u8; 32]) -> Result<Self, Error> {
        let cipher = Blowfish::new_from_slice(encryption).map_err(|_| Error::KeySetup)?;
        let address_mac = Hmac::new_from_slice(fingerprint).map_err(|_| Error::KeySetup)?;
        Ok(Self { cipher, address_mac })
    }

    #[cfg(test)]
    pub(super) fn fixture(byte: u8) -> Self {
        Self::expand(&[byte; 32], &[byte.wrapping_add(1); 32]).expect("valid test keys")
    }

    fn tweak(&self, address: SocketAddr) -> u64 {
        let mut mac = self.address_mac.clone();
        encode(&mut mac, address);
        let tag = mac.finalize().into_bytes();
        let mut prefix = [0; 8];
        prefix.copy_from_slice(&tag[..8]);
        u64::from_be_bytes(prefix)
    }

    pub(super) fn issue(&self, address: SocketAddr, tick: u64) -> u64 {
        let tweak = self.tweak(address);
        let mut block = Block::<Blowfish>::from((tick ^ tweak).to_be_bytes());
        self.cipher.encrypt_block(&mut block);
        u64::from_be_bytes(block.into()) ^ tweak
    }

    pub(super) fn recover(&self, address: SocketAddr, id: u64) -> u64 {
        let tweak = self.tweak(address);
        let mut block = Block::<Blowfish>::from((id ^ tweak).to_be_bytes());
        self.cipher.decrypt_block(&mut block);
        u64::from_be_bytes(block.into()) ^ tweak
    }
}

// Feed the exact family-specific length, with no padding, flow label or zone.
fn encode(mac: &mut Hmac<Sha256>, address: SocketAddr) {
    match address.ip().to_canonical() {
        IpAddr::V4(ip) => {
            mac.update(&[4]);
            mac.update(&ip.octets());
        }
        IpAddr::V6(ip) => {
            mac.update(&[6]);
            mac.update(&ip.octets());
        }
    }
    mac.update(&address.port().to_be_bytes());
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};

    use blowfish::Blowfish;
    use cipher::{Block, BlockCipherEncrypt};
    use hmac::{Hmac, KeyInit, Mac};
    use sha2::Sha256;
    use zeroize::ZeroizeOnDrop;

    use super::Key;

    #[test]
    fn it_should_use_the_big_endian_blowfish_schedule_and_wipe_it_on_drop() {
        fn requires_wipe<T: ZeroizeOnDrop>(_: &T) {}

        let key = Key::fixture(0);
        let mut block = Block::<Blowfish>::default();

        key.cipher.encrypt_block(&mut block);

        requires_wipe(&key.cipher);
        assert_eq!(u64::from_be_bytes(block.into()), 0x4ef9_9745_6198_dd78);
    }

    #[test]
    fn it_should_bind_both_sides_of_the_permutation_to_the_canonical_endpoint() {
        let key = Key::fixture(0);
        let ip = Ipv4Addr::new(192, 0, 2, 1);
        let address = SocketAddr::from((ip, 0x1234));
        let mapped = SocketAddr::from((ip.to_ipv6_mapped(), 0x1234));
        let mut mac = Hmac::<Sha256>::new_from_slice(&[1; 32]).expect("valid test key");
        mac.update(&[4, 192, 0, 2, 1, 0x12, 0x34]);
        let tag = mac.finalize().into_bytes();
        let tweak = u64::from_be_bytes(tag[..8].try_into().expect("eight bytes"));

        let id = key.issue(address, tweak);

        assert_eq!(id, 0x4ef9_9745_6198_dd78 ^ tweak);
        assert_eq!(key.recover(mapped, id), tweak);
        assert_ne!(key.recover(SocketAddr::from((ip, 1)), id), tweak);
    }

    #[test]
    fn it_should_encode_ipv6_in_network_order_without_scope_or_flow() {
        let address = SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 258, 3, 4));
        let key = Key::fixture(0);
        let mut mac = Hmac::<Sha256>::new_from_slice(&[1; 32]).expect("valid test key");
        mac.update(&[6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2]);

        let tweak = key.tweak(address);

        assert_eq!(tweak.to_be_bytes().as_slice(), &mac.finalize().into_bytes()[..8]);
    }
}

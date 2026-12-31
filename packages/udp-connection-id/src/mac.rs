//! UDP connection ID ADR, Section 8.4. One independent key per service. The address prefix is
//! absorbed once per packet, including for a full bucket scan.

use std::net::{IpAddr, SocketAddr};
use std::ops::RangeInclusive;

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use subtle::{Choice, ConstantTimeEq};
use zeroize::Zeroizing;

use crate::Error;

pub struct Authenticator {
    key: Hmac<Sha256>,
    layout: Option<Layout>,
}

impl Authenticator {
    pub(super) fn random(explicit_window: Option<u64>) -> Result<Self, Error> {
        let mut bytes = Zeroizing::new([0; 32]);
        getrandom::fill(bytes.as_mut())?;
        let key = Hmac::<Sha256>::new_from_slice(bytes.as_ref()).map_err(|_| Error::KeySetup)?;
        Ok(Self {
            key,
            layout: explicit_window.map(Layout::new),
        })
    }

    pub(super) const fn has_explicit_tick(&self) -> bool {
        self.layout.is_some()
    }

    pub(super) fn issue(&self, address: SocketAddr, tick: u64) -> u64 {
        let prefix = tag(endpoint(&self.key, address), tick);
        self.layout.map_or(prefix, |layout| layout.pack(tick, prefix))
    }

    pub(super) fn verify(&self, address: SocketAddr, id: u64, now: u64, window: u64) -> bool {
        let mac = endpoint(&self.key, address);
        if let Some(layout) = self.layout {
            // The low bits are public. Keep one MAC and one constant-time
            // comparison even for a tick outside the window or before startup.
            let candidate = layout.candidate(id, now, window);
            let tick = candidate.unwrap_or(0);
            let expected = layout.pack(tick, tag(mac, tick));
            return candidate.is_some() & bool::from(expected.ct_eq(&id));
        }

        bool::from(scan(candidates(now, window), id, |tick| tag(mac.clone(), tick)))
    }
}

pub fn endpoint(key: &Hmac<Sha256>, address: SocketAddr) -> Hmac<Sha256> {
    let mut mac = key.clone();
    encode(&mut mac, address);
    mac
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

fn tag(mut mac: Hmac<Sha256>, tick: u64) -> u64 {
    mac.update(&tick.to_be_bytes());
    prefix(mac)
}

pub fn prefix(mac: Hmac<Sha256>) -> u64 {
    let digest = mac.finalize().into_bytes();
    let mut prefix = [0; 8];
    prefix.copy_from_slice(&digest[..8]);
    u64::from_be_bytes(prefix)
}

const fn candidates(now: u64, window: u64) -> RangeInclusive<u64> {
    now.saturating_sub(window)..=now
}

// Accumulate every comparison, including the ones after a matching tag.
fn scan(ticks: RangeInclusive<u64>, id: u64, mut compute: impl FnMut(u64) -> u64) -> Choice {
    ticks.fold(Choice::from(0_u8), |found, tick| found | compute(tick).ct_eq(&id))
}

#[derive(Clone, Copy)]
struct Layout {
    bits: u32,
}

impl Layout {
    // TMAC startup guarantees 1 <= W <= 2^63 - 1. The bit length
    // of W equals ceil(log2(W + 1)), including at powers of two.
    const fn new(maximum_window: u64) -> Self {
        Self {
            bits: maximum_window.bit_width(),
        }
    }

    const fn pack(self, tick: u64, prefix: u64) -> u64 {
        (tick << (64 - self.bits)) | (prefix >> self.bits)
    }

    const fn candidate(self, id: u64, now: u64, window: u64) -> Option<u64> {
        let low = id >> (64 - self.bits);
        let age = now.wrapping_sub(low) & ((1_u64 << self.bits) - 1);
        if age > window { None } else { now.checked_sub(age) }
    }
}

#[cfg(test)]
mod tests;

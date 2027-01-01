use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use hmac::{Hmac, KeyInit};
use sha2::Sha256;

use super::{Authenticator, Layout, candidates, scan};
use crate::{Config, ConnectionIds, Construction};

fn fixture(width: Option<u32>) -> Authenticator {
    let bytes: [u8; 32] = std::array::from_fn(|index| u8::try_from(index).expect("key index"));
    Authenticator {
        key: Hmac::<Sha256>::new_from_slice(&bytes).expect("valid key"),
        layout: width.map(|bits| Layout { bits }),
    }
}

fn endpoint() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, 6881))
}

// Independent HMAC-SHA-256 vectors for the key 00..1f. The literal input
// octets include the family, IP, port and full big-endian tick. Concatenate
// the last b tick bits and the first 64 - b digest bits as bit strings.
#[test]
fn it_should_match_independent_ipv4_and_ipv6_vectors_at_fractional_byte_widths() {
    // 04 c0000201 1234 0102030405060708
    let ipv4 = "192.0.2.1:4660".parse().expect("IPv4 endpoint");
    let tick = 0x0102_0304_0506_0708;
    let buckets = fixture(None);
    let explicit = fixture(Some(7));

    assert_eq!(buckets.issue(ipv4, tick), 0x5bdc_b303_4a40_681a);
    assert_eq!(explicit.issue(ipv4, tick), 0x10b7_b966_0694_80d0);
    assert!(explicit.verify(ipv4, 0x10b7_b966_0694_80d0, tick + 120, 120));

    // 06 20010db8000000000000000000000001 1ae1 0000000000000009
    let ipv6 = "[2001:db8::1]:6881".parse().expect("IPv6 endpoint");
    let short = fixture(Some(3));

    assert_eq!(buckets.issue(ipv6, 9), 0x29f5_54ea_a860_f5a6);
    assert_eq!(short.issue(ipv6, 9), 0x253e_aa9d_550c_1eb4);
    assert!(buckets.verify(ipv6, 0x29f5_54ea_a860_f5a6, 12, 3));
}

// Theorem 1 applies to the candidate ticks. Truncation permits coincident
// tags, so test the interval independently of every cryptographic comparison.
#[test]
fn it_should_enumerate_exactly_the_live_ticks_for_every_small_window_and_residue() {
    for ceiling in 1_u64..=16 {
        let layout = Layout {
            bits: ceiling.bit_width(),
        };
        let modulus = 1_u64 << layout.bits;
        assert!(modulus > ceiling && modulus / 2 <= ceiling);

        for window in 1..=ceiling {
            for now in 0..=2 * modulus {
                let expected: Vec<_> = (0..=now).filter(|&tick| now - tick <= window).collect();
                assert_eq!(candidates(now, window).collect::<Vec<_>>(), expected);
                for low in 0..modulus {
                    let found = layout.candidate(low << (64 - layout.bits), now, window);
                    assert_eq!(found, expected.iter().copied().find(|&tick| tick % modulus == low));
                }
            }
        }
    }
}

#[test]
fn it_should_scan_every_bucket_even_when_the_first_tag_matches() {
    for id in [5, 6, 7, 8, 9] {
        let mut visited = Vec::new();

        let accepted = scan(candidates(8, 3), id, |tick| {
            visited.push(tick);
            tick
        });

        assert_eq!(visited, [5, 6, 7, 8]);
        assert_eq!(bool::from(accepted), id <= 8);
    }
}

#[test]
fn it_should_preserve_the_full_tick_across_wrap_and_reject_pre_start_candidates() {
    let layout = Layout { bits: 3 };
    let mac = fixture(Some(3));
    let address = endpoint();

    assert_eq!(layout.candidate(layout.pack(7, 0), 0, 7), None);
    assert_eq!(layout.candidate(layout.pack(7, 0), 8, 1), Some(7));
    assert_eq!(layout.candidate(layout.pack(0, 0), u64::MAX, 7), Some(u64::MAX - 7));
    assert_eq!(candidates(u64::MAX, 1).collect::<Vec<_>>(), [u64::MAX - 1, u64::MAX]);
    let id = mac.issue(address, 7);
    assert!(mac.verify(address, id, 14, 7));
    assert!(!mac.verify(address, id, 15, 7));
}

#[test]
fn it_should_reuse_the_reserved_layout_when_a_listener_changes_its_window() {
    let second = Duration::from_secs(1);
    let policy = Config::new(second, 8 * second).expect("valid policy");
    for construction in [Construction::Bmac, Construction::Tmac] {
        let service = ConnectionIds::with_construction(policy, construction).expect("service");
        let short = service.listener(second).expect("short lifetime");
        let long = service.listener(8 * second).expect("long lifetime");
        let crate::Backend::Mac(mac) = &service.inner.backend else {
            panic!("expected MAC service");
        };

        let id = mac.issue(endpoint(), 15);
        assert!(mac.verify(endpoint(), id, 16, short.window));
        assert!(!mac.verify(endpoint(), id, 17, short.window));
        assert!(mac.verify(endpoint(), id, 23, long.window));
        assert!(!mac.verify(endpoint(), id, 24, long.window));
        let issued = short.issue(endpoint()).expect("issue");
        assert!(long.verify(endpoint(), issued).expect("verify"));
    }
}

#[test]
fn it_should_check_every_tag_bit_and_bind_the_endpoint_for_both_constructions() {
    let address = endpoint();
    let mapped = SocketAddr::from((Ipv4Addr::LOCALHOST.to_ipv6_mapped(), address.port()));
    let other = SocketAddr::from((Ipv4Addr::LOCALHOST, 1));
    for mac in [fixture(None), fixture(Some(7))] {
        let id = mac.issue(address, 127);

        assert!(mac.verify(mapped, id, 128, 120));
        assert!(!mac.verify(other, id, 128, 120));
        for bit in 0..64 {
            assert!(!mac.verify(address, id ^ (1_u64 << bit), 127, 120));
        }
    }
}

#[test]
fn it_should_keep_one_tag_bit_at_the_section_eight_layout_limit() {
    let ceiling = (1_u64 << 63) - 1;
    let layout = Layout {
        bits: ceiling.bit_width(),
    };

    let id = layout.pack(ceiling, 1_u64 << 63);

    assert_eq!(layout.bits, 63);
    assert_eq!(id, u64::MAX);
    assert_eq!(layout.candidate(id, 1_u64 << 63, 1), Some(ceiling));
    assert_eq!(layout.candidate(id, 1, ceiling), None);
}

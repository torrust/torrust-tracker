//! Encoding layer for the HTTP tracker announce response.
//!
//! Types for encoding announce responses into bencoded bytes.
//! Supports two encoding forms: [`Normal`] (dictionary-based) and [`Compact`] (packed binary).
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use derive_more::{AsRef, Constructor, From};
use torrust_bencode::{BMutAccess, BencodeMut, ben_bytes, ben_int, ben_list, ben_map};

use crate::v1::responses::announce::data::{AnnounceData, Peer};

/// An [`Announce`] response, that can be anything that is convertible from [`AnnounceData`].
///
/// The [`Announce`] can built from any data that implements: [`From<AnnounceData>`] and [`Into<Vec<u8>>`].
///
/// The two standard forms of an announce response are: [`Normal`] and [`Compact`].
///
///
/// _"To reduce the size of tracker responses and to reduce memory and
/// computational requirements in trackers, trackers may return peers as a
/// packed string rather than as a bencoded list."_
///
/// Refer to the official BEPs for more information:
///
/// - [BEP 03: The `BitTorrent` Protocol Specification](https://www.bittorrent.org/beps/bep_0003.html)
/// - [BEP 23: Tracker Returns Compact Peer Lists](https://www.bittorrent.org/beps/bep_0023.html)
/// - [BEP 07: IPv6 Tracker Extension](https://www.bittorrent.org/beps/bep_0007.html)
// `derive_more::Constructor` generates `field: field` initializers on this MSRV-compatible version.
// Nightly Clippy diagnoses that proc-macro expansion; remove this allowance once derive_more emits
// field-init shorthand.
#[allow(
    clippy::redundant_field_names,
    reason = "derive_more::Constructor emits field initializers on this MSRV-compatible version"
)]
#[derive(Debug, AsRef, PartialEq, Eq, Constructor)]
pub struct Announce<E>
where
    E: From<AnnounceData> + Into<Vec<u8>>,
{
    pub data: E,
}

/// Build any [`Announce`] from an [`AnnounceData`].
impl<E: From<AnnounceData> + Into<Vec<u8>>> From<AnnounceData> for Announce<E> {
    fn from(data: AnnounceData) -> Self {
        Self::new(data.into())
    }
}

/// Format of the [`Normal`] (Non-Compact) Encoding
pub struct Normal {
    complete: i64,
    incomplete: i64,
    interval: i64,
    min_interval: i64,
    peers: Vec<NormalPeer>,
}

impl From<AnnounceData> for Normal {
    fn from(data: AnnounceData) -> Self {
        Self {
            complete: data.stats.complete.into(),
            incomplete: data.stats.incomplete.into(),
            interval: data.policy.interval.into(),
            min_interval: data.policy.interval_min.into(),
            peers: data.peers.into_iter().map(NormalPeer::from).collect(),
        }
    }
}

impl From<Normal> for Vec<u8> {
    fn from(normal: Normal) -> Self {
        let peers_list = encode_normal_peers(&normal.peers);

        (ben_map! {
            "complete" => ben_int!(normal.complete),
            "incomplete" => ben_int!(normal.incomplete),
            "interval" => ben_int!(normal.interval),
            "min interval" => ben_int!(normal.min_interval),
            "peers" => peers_list.clone()
        })
        .encode()
    }
}

fn encode_normal_peers(peers: &[NormalPeer]) -> BencodeMut<'_> {
    let mut peers_list = ben_list!();
    let peers_list_mut = peers_list.list_mut().unwrap();
    for peer in peers {
        peers_list_mut.push(peer.into());
    }

    peers_list
}

/// Format of the [`Compact`] Encoding
pub struct Compact {
    complete: i64,
    incomplete: i64,
    interval: i64,
    min_interval: i64,
    peers: Vec<u8>,
    peers6: Vec<u8>,
}

impl From<AnnounceData> for Compact {
    fn from(data: AnnounceData) -> Self {
        let (peers, peers6): (Vec<CompactPeerData<Ipv4Addr>>, Vec<CompactPeerData<Ipv6Addr>>) =
            data.peers.into_iter().map(CompactPeer::from).collect();

        let peers_encoded: CompactPeersEncoded = peers.into_iter().collect();
        let peers_encoded_6: CompactPeersEncoded = peers6.into_iter().collect();

        Self {
            complete: data.stats.complete.into(),
            incomplete: data.stats.incomplete.into(),
            interval: data.policy.interval.into(),
            min_interval: data.policy.interval_min.into(),
            peers: peers_encoded.0,
            peers6: peers_encoded_6.0,
        }
    }
}

impl From<Compact> for Vec<u8> {
    fn from(compact: Compact) -> Self {
        (ben_map! {
            "complete" => ben_int!(compact.complete),
            "incomplete" => ben_int!(compact.incomplete),
            "interval" => ben_int!(compact.interval),
            "min interval" => ben_int!(compact.min_interval),
            "peers" => ben_bytes!(compact.peers),
            "peers6" => ben_bytes!(compact.peers6)
        })
        .encode()
    }
}

/// A [`NormalPeer`], for the [`Normal`] form.
///
/// ```rust
/// use std::net::{IpAddr, Ipv4Addr};
/// use torrust_tracker_http_protocol::v1::responses::announce::{Normal, NormalPeer};
///
/// let peer = NormalPeer {
///     peer_id: *b"-RC3000-000000000001",
///     ip: IpAddr::V4(Ipv4Addr::new(0x69, 0x69, 0x69, 0x69)), // 105.105.105.105
///     port: 0x7070,                                          // 28784
/// };
///
///  ```
#[derive(Debug, PartialEq, Eq)]
pub struct NormalPeer {
    /// The peer's ID.
    pub peer_id: [u8; 20],
    /// The peer's IP address.
    pub ip: IpAddr,
    /// The peer's port number.
    pub port: u16,
}

impl From<Peer> for NormalPeer {
    fn from(peer: Peer) -> Self {
        Self {
            peer_id: peer.peer_id.0,
            ip: peer.peer_addr.ip(),
            port: peer.peer_addr.port(),
        }
    }
}

impl From<&NormalPeer> for BencodeMut<'_> {
    fn from(value: &NormalPeer) -> Self {
        ben_map! {
            "peer id" => ben_bytes!(value.peer_id.clone().to_vec()),
            "ip" => ben_bytes!(value.ip.to_string()),
            "port" => ben_int!(i64::from(value.port))
        }
    }
}

/// A [`CompactPeer`], for the [`Compact`] form.
///
///  _"To reduce the size of tracker responses and to reduce memory and
/// computational requirements in trackers, trackers may return peers as a
/// packed string rather than as a bencoded list."_
///
/// A part from reducing the size of the response, this format does not contain
/// the peer's ID.
///
/// ```rust
///  use std::net::{IpAddr, Ipv4Addr};
///  use torrust_tracker_http_protocol::v1::responses::announce::{Compact, CompactPeer, CompactPeerData};
///
///  let peer = CompactPeer::V4(CompactPeerData {
///     ip: Ipv4Addr::new(0x69, 0x69, 0x69, 0x69), // 105.105.105.105
///     port: 0x7070, // 28784
/// });
///
///  ```
///
/// Refer to [BEP 23: Tracker Returns Compact Peer Lists](https://www.bittorrent.org/beps/bep_0023.html)
/// for more information.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompactPeer {
    /// The peer's IP address.
    V4(CompactPeerData<Ipv4Addr>),
    /// The peer's port number.
    V6(CompactPeerData<Ipv6Addr>),
}

impl CompactPeer {
    /// Creates a compact peer from a socket address.
    #[must_use]
    pub const fn new(socket_addr: &SocketAddr) -> Self {
        match socket_addr.ip() {
            IpAddr::V4(ip) => Self::V4(CompactPeerData {
                ip,
                port: socket_addr.port(),
            }),
            IpAddr::V6(ip) => Self::V6(CompactPeerData {
                ip,
                port: socket_addr.port(),
            }),
        }
    }

    /// Creates an IPv4 compact peer from one 6-byte BEP 23 entry: 4 bytes of
    /// address followed by 2 bytes of port, both in network byte order.
    #[must_use]
    pub const fn from_ipv4_bytes(bytes: &[u8; 6]) -> Self {
        let ip = Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]);
        let port = u16::from_be_bytes([bytes[4], bytes[5]]);
        Self::V4(CompactPeerData { ip, port })
    }

    /// Creates an IPv6 compact peer from one 18-byte BEP 7 entry: 16 bytes of
    /// address followed by 2 bytes of port, both in network byte order.
    #[must_use]
    pub const fn from_ipv6_bytes(bytes: &[u8; 18]) -> Self {
        let ip = Ipv6Addr::new(
            u16::from_be_bytes([bytes[0], bytes[1]]),
            u16::from_be_bytes([bytes[2], bytes[3]]),
            u16::from_be_bytes([bytes[4], bytes[5]]),
            u16::from_be_bytes([bytes[6], bytes[7]]),
            u16::from_be_bytes([bytes[8], bytes[9]]),
            u16::from_be_bytes([bytes[10], bytes[11]]),
            u16::from_be_bytes([bytes[12], bytes[13]]),
            u16::from_be_bytes([bytes[14], bytes[15]]),
        );
        let port = u16::from_be_bytes([bytes[16], bytes[17]]);
        Self::V6(CompactPeerData { ip, port })
    }
}

impl From<Peer> for CompactPeer {
    fn from(peer: Peer) -> Self {
        match (peer.peer_addr.ip(), peer.peer_addr.port()) {
            (IpAddr::V4(ip), port) => Self::V4(CompactPeerData { ip, port }),
            (IpAddr::V6(ip), port) => Self::V6(CompactPeerData { ip, port }),
        }
    }
}

/// The [`CompactPeerData`], that made with either a [`Ipv4Addr`], or [`Ipv6Addr`] along with a `port`.
///
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactPeerData<V> {
    /// The peer's IP address.
    pub ip: V,
    /// The peer's port number.
    pub port: u16,
}

impl FromIterator<CompactPeer> for (Vec<CompactPeerData<Ipv4Addr>>, Vec<CompactPeerData<Ipv6Addr>>) {
    fn from_iter<T: IntoIterator<Item = CompactPeer>>(iter: T) -> Self {
        let mut peers_v4: Vec<CompactPeerData<Ipv4Addr>> = vec![];
        let mut peers_v6: Vec<CompactPeerData<Ipv6Addr>> = vec![];

        for peer in iter {
            match peer {
                CompactPeer::V4(peer) => peers_v4.push(peer),
                CompactPeer::V6(peer6) => peers_v6.push(peer6),
            }
        }

        (peers_v4, peers_v6)
    }
}

#[derive(From, PartialEq)]
struct CompactPeersEncoded(Vec<u8>);

impl FromIterator<CompactPeerData<Ipv4Addr>> for CompactPeersEncoded {
    fn from_iter<T: IntoIterator<Item = CompactPeerData<Ipv4Addr>>>(iter: T) -> Self {
        let mut bytes: Vec<u8> = vec![];

        for peer in iter {
            bytes
                .write_all(&u32::from(peer.ip).to_be_bytes())
                .expect("it should write peer ip");
            bytes.write_all(&peer.port.to_be_bytes()).expect("it should write peer port");
        }

        bytes.into()
    }
}

impl FromIterator<CompactPeerData<Ipv6Addr>> for CompactPeersEncoded {
    fn from_iter<T: IntoIterator<Item = CompactPeerData<Ipv6Addr>>>(iter: T) -> Self {
        let mut bytes: Vec<u8> = Vec::new();

        for peer in iter {
            bytes
                .write_all(&u128::from(peer.ip).to_be_bytes())
                .expect("it should write peer ip");
            bytes.write_all(&peer.port.to_be_bytes()).expect("it should write peer port");
        }
        bytes.into()
    }
}

#[cfg(test)]
mod tests {

    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

    use torrust_peer_id::PeerId;

    use super::CompactPeersEncoded;
    use crate::v1::responses::announce::{
        Announce, AnnounceData, AnnouncePolicy, Compact, CompactPeer, CompactPeerData, Normal, Peer, SwarmMetadata,
    };

    // Some ascii values used in tests:
    //
    // +-----------------+
    // | Dec | Hex | Chr |
    // +-----------------+
    // | 105 | 69  | i   |
    // | 112 | 70  | p   |
    // +-----------------+
    //
    // IP addresses and port numbers used in tests are chosen so that their bencoded representation
    // is also a valid string which makes asserts more readable.

    fn setup_announce_data() -> AnnounceData {
        let policy = AnnouncePolicy::new(111, 222);

        let peer_ipv4 = Peer {
            peer_id: PeerId(*b"-RC3000-000000000001"),
            peer_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0x69, 0x69, 0x69, 0x69)), 0x7070),
        };

        let peer_ipv6 = Peer {
            peer_id: PeerId(*b"-RC3000-000000000002"),
            peer_addr: SocketAddr::new(
                IpAddr::V6(Ipv6Addr::new(0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969)),
                0x7070,
            ),
        };

        let peers = vec![peer_ipv4, peer_ipv6];
        let stats = SwarmMetadata::new(333, 333, 444);

        AnnounceData::new(peers, stats, policy)
    }

    #[test]
    fn non_compact_announce_response_can_be_bencoded() {
        let response: Announce<Normal> = setup_announce_data().into();
        let bytes = response.data.into();

        // cspell:disable-next-line
        let expected_bytes = b"d8:completei333e10:incompletei444e8:intervali111e12:min intervali222e5:peersld2:ip15:105.105.105.1057:peer id20:-RC3000-0000000000014:porti28784eed2:ip39:6969:6969:6969:6969:6969:6969:6969:69697:peer id20:-RC3000-0000000000024:porti28784eeee";

        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            String::from_utf8(expected_bytes.to_vec()).unwrap()
        );
    }

    #[test]
    fn compact_announce_response_can_be_bencoded() {
        let response: Announce<Compact> = setup_announce_data().into();
        let bytes = response.data.into();

        let expected_bytes =
            // cspell:disable-next-line
            b"d8:completei333e10:incompletei444e8:intervali111e12:min intervali222e5:peers6:iiiipp6:peers618:iiiiiiiiiiiiiiiippe";

        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            String::from_utf8(expected_bytes.to_vec()).unwrap()
        );
    }

    #[test]
    fn a_compact_peer_can_be_built_from_a_6_byte_ipv4_entry() {
        let peer = CompactPeer::from_ipv4_bytes(&[127, 0, 0, 1, 0x1F, 0x90]);

        assert_eq!(
            peer,
            CompactPeer::V4(CompactPeerData {
                ip: Ipv4Addr::LOCALHOST,
                port: 8080
            })
        );
    }

    #[test]
    fn a_compact_peer_can_be_built_from_an_18_byte_ipv6_entry() {
        let mut bytes = [0u8; 18];
        bytes[..16].copy_from_slice(&Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1).octets());
        bytes[16..].copy_from_slice(&8081u16.to_be_bytes());

        let peer = CompactPeer::from_ipv6_bytes(&bytes);

        assert_eq!(
            peer,
            CompactPeer::V6(CompactPeerData {
                ip: Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1),
                port: 8081
            })
        );
    }

    #[test]
    fn a_compact_peer_decoded_from_the_encoder_output_round_trips() {
        let v4 = CompactPeerData {
            ip: Ipv4Addr::new(1, 2, 3, 4),
            port: 6881,
        };
        let v6 = CompactPeerData {
            ip: Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1),
            port: 6882,
        };

        let encoded_v4: CompactPeersEncoded = std::iter::once(v4.clone()).collect();
        let encoded_v6: CompactPeersEncoded = std::iter::once(v6.clone()).collect();

        assert_eq!(
            CompactPeer::from_ipv4_bytes(&encoded_v4.0.as_slice().try_into().unwrap()),
            CompactPeer::V4(v4)
        );
        assert_eq!(
            CompactPeer::from_ipv6_bytes(&encoded_v6.0.as_slice().try_into().unwrap()),
            CompactPeer::V6(v6)
        );
    }
}

//! Client-side announce response deserialization types.
//!
//! These types are the reverse of the DTO layer — they deserialize bencoded
//! announce responses from the wire. Use wire-friendly types (`Vec<u8>`, `String`).

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Non-compact announce response (BEP 3 dictionary format).
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct DeserializedNormal {
    pub complete: u32,
    pub incomplete: u32,
    pub interval: u32,
    #[serde(rename = "min interval")]
    pub min_interval: u32,
    pub peers: Vec<DictionaryPeer>,
}

/// A peer in dictionary format (BEP 3).
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct DictionaryPeer {
    pub ip: String,
    #[serde(rename = "peer id")]
    #[serde(with = "serde_bytes")]
    pub peer_id: Vec<u8>,
    pub port: u16,
}

/// Raw compact announce response (BEP 23) from serde deserialization.
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct DeserializedCompact {
    pub complete: u32,
    pub incomplete: u32,
    pub interval: u32,
    #[serde(rename = "min interval")]
    pub min_interval: u32,
    #[serde(with = "serde_bytes")]
    pub peers: Vec<u8>,
    /// IPv6 compact peer list (BEP 7). Raw bytes from deserialization.
    #[serde(default)]
    #[serde(with = "serde_bytes")]
    pub peers6: Vec<u8>,
}

impl DeserializedCompact {
    /// # Errors
    ///
    /// Will return an error if bytes can't be deserialized.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, serde_bencode::Error> {
        serde_bencode::from_bytes::<Self>(bytes)
    }
}

/// Parsed compact announce response with peer entries extracted.
#[derive(Debug, PartialEq, Eq)]
pub struct DeserializedCompactParsed {
    pub complete: u32,
    pub incomplete: u32,
    pub interval: u32,
    pub min_interval: u32,
    pub peers: CompactPeerList,
}

pub use crate::v1::responses::announce::encoding::CompactPeer;

/// A list of compact peer entries.
#[derive(Debug, PartialEq, Eq)]
pub struct CompactPeerList {
    peers: Vec<CompactPeer>,
}

impl CompactPeerList {
    #[must_use]
    pub const fn new(peers: Vec<CompactPeer>) -> Self {
        Self { peers }
    }

    /// The decoded peers: IPv4 entries (`peers`) first, then IPv6 entries
    /// (`peers6`), each group in wire order.
    #[must_use]
    pub fn peers(&self) -> &[CompactPeer] {
        &self.peers
    }
}

/// Error decoding the compact peer strings of an announce response.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CompactPeersError {
    /// The byte string ends with a partial entry.
    #[error("Compact peer list `{field}` has {length} bytes, which is not a multiple of {entry_size}")]
    PartialEntry {
        /// The response key: `peers` (BEP 23) or `peers6` (BEP 7).
        field: &'static str,
        /// The length of the whole byte string.
        length: usize,
        /// The size of one entry in that list.
        entry_size: usize,
    },
}

impl TryFrom<DeserializedCompact> for DeserializedCompactParsed {
    type Error = CompactPeersError;

    /// Decodes `peers` (6-byte IPv4 entries, BEP 23) and `peers6` (18-byte
    /// IPv6 entries, BEP 7) into one list, IPv4 entries first.
    ///
    /// # Errors
    ///
    /// Returns [`CompactPeersError::PartialEntry`] if either string ends with
    /// a partial entry.
    fn try_from(compact_announce: DeserializedCompact) -> Result<Self, Self::Error> {
        let (v4_entries, v4_rest) = compact_announce.peers.as_chunks::<6>();
        if !v4_rest.is_empty() {
            return Err(CompactPeersError::PartialEntry {
                field: "peers",
                length: compact_announce.peers.len(),
                entry_size: 6,
            });
        }

        let (v6_entries, v6_rest) = compact_announce.peers6.as_chunks::<18>();
        if !v6_rest.is_empty() {
            return Err(CompactPeersError::PartialEntry {
                field: "peers6",
                length: compact_announce.peers6.len(),
                entry_size: 18,
            });
        }

        let peers = v4_entries
            .iter()
            .map(CompactPeer::from_ipv4_bytes)
            .chain(v6_entries.iter().map(CompactPeer::from_ipv6_bytes))
            .collect();

        Ok(Self {
            complete: compact_announce.complete,
            incomplete: compact_announce.incomplete,
            interval: compact_announce.interval,
            min_interval: compact_announce.min_interval,
            peers: CompactPeerList::new(peers),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, Ipv6Addr};

    use super::*;
    use crate::v1::responses::announce::CompactPeerData;

    fn compact(peers: Vec<u8>, peers6: Vec<u8>) -> DeserializedCompact {
        DeserializedCompact {
            complete: 1,
            incomplete: 1,
            interval: 120,
            min_interval: 60,
            peers,
            peers6,
        }
    }

    fn v4_entry() -> Vec<u8> {
        vec![127, 0, 0, 1, 0x1F, 0x90]
    }

    fn v6_entry() -> Vec<u8> {
        let mut entry = Ipv6Addr::LOCALHOST.octets().to_vec();
        entry.extend_from_slice(&8081u16.to_be_bytes());
        entry
    }

    fn v4_peer() -> CompactPeer {
        CompactPeer::V4(CompactPeerData {
            ip: Ipv4Addr::LOCALHOST,
            port: 8080,
        })
    }

    fn v6_peer() -> CompactPeer {
        CompactPeer::V6(CompactPeerData {
            ip: Ipv6Addr::LOCALHOST,
            port: 8081,
        })
    }

    #[test]
    fn it_should_decode_both_ipv4_and_ipv6_compact_peers() {
        let parsed = DeserializedCompactParsed::try_from(compact(v4_entry(), v6_entry())).unwrap();

        assert_eq!(parsed.peers, CompactPeerList::new(vec![v4_peer(), v6_peer()]));
    }

    #[test]
    fn it_should_list_ipv4_peers_before_ipv6_peers_in_wire_order() {
        let mut peers = v4_entry();
        peers.extend_from_slice(&[10, 0, 0, 2, 0x1F, 0x91]);

        let mut second_v6 = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1).octets().to_vec();
        second_v6.extend_from_slice(&8082u16.to_be_bytes());
        let mut peers6 = v6_entry();
        peers6.extend_from_slice(&second_v6);

        let parsed = DeserializedCompactParsed::try_from(compact(peers, peers6)).unwrap();

        assert_eq!(
            parsed.peers,
            CompactPeerList::new(vec![
                v4_peer(),
                CompactPeer::V4(CompactPeerData {
                    ip: Ipv4Addr::new(10, 0, 0, 2),
                    port: 8081
                }),
                v6_peer(),
                CompactPeer::V6(CompactPeerData {
                    ip: Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1),
                    port: 8082
                }),
            ])
        );
    }

    #[test]
    fn it_should_deserialize_a_response_without_the_peers6_key_as_an_empty_ipv6_list() {
        let bytes = b"d8:completei1e10:incompletei0e8:intervali120e12:min intervali60e5:peers6:\x7f\x00\x00\x01\x1f\x90e";

        let compact = DeserializedCompact::from_bytes(bytes).unwrap();

        assert_eq!(compact.peers6, Vec::<u8>::new());
        assert_eq!(
            DeserializedCompactParsed::try_from(compact).unwrap().peers,
            CompactPeerList::new(vec![v4_peer()])
        );
    }

    #[test]
    fn it_should_decode_an_ipv6_only_response() {
        let parsed = DeserializedCompactParsed::try_from(compact(vec![], v6_entry())).unwrap();

        assert_eq!(parsed.peers.peers(), [v6_peer()]);
    }

    #[test]
    fn it_should_decode_an_empty_peer_list() {
        let parsed = DeserializedCompactParsed::try_from(compact(vec![], vec![])).unwrap();

        assert_eq!(parsed.peers.peers(), []);
    }

    #[test]
    fn it_should_reject_a_trailing_partial_ipv4_entry() {
        let mut peers = v4_entry();
        peers.extend_from_slice(&[1, 2, 3]);

        let error = DeserializedCompactParsed::try_from(compact(peers, v6_entry())).unwrap_err();

        assert_eq!(
            error,
            CompactPeersError::PartialEntry {
                field: "peers",
                length: 9,
                entry_size: 6
            }
        );
    }

    #[test]
    fn it_should_reject_a_trailing_partial_ipv6_entry() {
        let mut peers6 = v6_entry();
        peers6.push(0);

        let error = DeserializedCompactParsed::try_from(compact(v4_entry(), peers6)).unwrap_err();

        assert_eq!(
            error,
            CompactPeersError::PartialEntry {
                field: "peers6",
                length: 19,
                entry_size: 18
            }
        );
    }

    #[test]
    fn it_should_reject_a_string_shorter_than_one_entry() {
        let error = DeserializedCompactParsed::try_from(compact(vec![1, 2, 3, 4, 5], vec![])).unwrap_err();

        assert!(matches!(error, CompactPeersError::PartialEntry { field: "peers", .. }));
    }
}

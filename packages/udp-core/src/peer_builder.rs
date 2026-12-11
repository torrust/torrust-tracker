//! Logic to extract the peer info from the announce request.
use std::fmt;
use std::net::{IpAddr, SocketAddr};

use torrust_clock::clock::Time;
use torrust_tracker_core::announce_handler::PeersWanted;
use torrust_tracker_primitives::{NumberOfBytes, peer};

use crate::CurrentClock;

/// Extracts the [`peer::Peer`] info from the
/// announce request.
///
/// This is the conversion from the BEP 15 wire request into the domain peer,
/// the first type the project owns. BEP 15 sends the byte counts as signed
/// 64-bit integers, so the wire type can hold a negative count; the domain
/// cannot, and the count is refused here. BEP 15 can also send port 0, where
/// no peer can be reached; it is refused here too, as the HTTP tracker does.
///
/// # Arguments
///
/// * `peer_ip` - The real IP address of the peer, not the one in the announce request.
///
/// # Errors
///
/// It returns [`FromRequestError::NegativeNumberOfBytes`] if `left`,
/// `uploaded` or `downloaded` is negative, and [`FromRequestError::ZeroPort`]
/// if the port is 0.
// adr: docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
pub fn from_request(
    announce_request: &torrust_tracker_udp_protocol::AnnounceRequest,
    peer_ip: &IpAddr,
) -> Result<peer::Peer, FromRequestError> {
    let wire_event = torrust_tracker_udp_protocol::AnnounceEvent::from(announce_request.event);

    let port = announce_request.port.0.get();
    if port == 0 {
        return Err(FromRequestError::ZeroPort);
    }

    Ok(peer::Peer {
        peer_id: torrust_tracker_primitives::PeerId(announce_request.peer_id.0),
        peer_addr: SocketAddr::new(*peer_ip, port),
        updated: CurrentClock::now(),
        uploaded: number_of_bytes(ByteCountField::Uploaded, announce_request.bytes_uploaded)?,
        downloaded: number_of_bytes(ByteCountField::Downloaded, announce_request.bytes_downloaded)?,
        left: number_of_bytes(ByteCountField::Left, announce_request.bytes_left)?,
        event: match wire_event {
            torrust_tracker_udp_protocol::AnnounceEvent::Completed => torrust_tracker_primitives::AnnounceEvent::Completed,
            torrust_tracker_udp_protocol::AnnounceEvent::Started => torrust_tracker_primitives::AnnounceEvent::Started,
            torrust_tracker_udp_protocol::AnnounceEvent::Stopped => torrust_tracker_primitives::AnnounceEvent::Stopped,
            torrust_tracker_udp_protocol::AnnounceEvent::None => torrust_tracker_primitives::AnnounceEvent::None,
        },
    })
}

/// Converts the wire `num_want` field into the number of peers the client wants.
///
/// BEP 15 sends `num_want` as a signed 32-bit integer and lists one negative value: `-1`, the default. The domain
/// type [`PeersWanted`] holds only what the tracker understands: as many peers as possible, or a count. So:
///
/// - `-1` becomes [`PeersWanted::AsManyAsPossible`];
/// - `0` becomes a count of zero, which is a request for no peers (the announce is still processed);
/// - a positive value becomes a count, capped later at `max_peers_per_announce`, never refused;
/// - any other negative value has no meaning in BEP 15 and is refused here, so the domain never sees it.
///
/// The wire layer (`udp-protocol`) parses every `i32` and does not narrow it, because it follows BEP 15; the
/// refusal belongs to this layer. See `it_should_parse_every_value_of_the_peers_wanted_field_unchanged` in
/// `packages/udp-protocol/src/request.rs` for the counterpart that accepts the value, and
/// `tests/num_want_parity.rs` for the comparison with HTTP, whose `numwant` is parsed as a `u32` and so never
/// carries a negative value at all.
///
/// # Errors
///
/// It returns [`FromRequestError::PeersWantedBelowDefault`] if the value is negative and not `-1`.
// adr: docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
pub fn peers_wanted(wire_peers_wanted: torrust_tracker_udp_protocol::NumberOfPeers) -> Result<PeersWanted, FromRequestError> {
    match wire_peers_wanted.0.get() {
        -1 => Ok(PeersWanted::AsManyAsPossible),
        value => u32::try_from(value)
            .map(PeersWanted::only)
            .map_err(|_| FromRequestError::PeersWantedBelowDefault { value }),
    }
}

/// Converts one wire byte count into the domain type.
fn number_of_bytes(
    field: ByteCountField,
    wire_number_of_bytes: torrust_tracker_udp_protocol::NumberOfBytes,
) -> Result<NumberOfBytes, FromRequestError> {
    let value = wire_number_of_bytes.0.get();

    u64::try_from(value)
        .map(NumberOfBytes::new)
        .map_err(|_| FromRequestError::NegativeNumberOfBytes { field, value })
}

/// Errors of the conversion from a wire announce request into a domain peer.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FromRequestError {
    /// A byte count is negative. BEP 15 sends it as a signed integer, but a
    /// number of bytes cannot be negative.
    #[error("`{field}` must not be negative, got {value}")]
    NegativeNumberOfBytes { field: ByteCountField, value: i64 },

    /// `num_want` is negative and is not `-1`. BEP 15 sends it as a signed integer and defines only `-1`, the
    /// default; a value below it has no meaning.
    #[error("`num_want` must be -1 (the default) or not negative, got {value}")]
    PeersWantedBelowDefault { value: i32 },

    /// The announced port is 0. BEP 15 can send it, but no peer can be
    /// reached at port 0.
    #[error("`port` must not be 0")]
    ZeroPort,
}

/// The byte-count fields of an announce request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteCountField {
    Left,
    Uploaded,
    Downloaded,
}

impl fmt::Display for ByteCountField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Left => "left",
            Self::Uploaded => "uploaded",
            Self::Downloaded => "downloaded",
        })
    }
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::num::NonZeroU16;
    use std::time::Duration;

    use rstest::rstest;
    use torrust_clock::clock::stopped::Stopped as _;
    use torrust_tracker_core::announce_handler::PeersWanted;
    use torrust_tracker_primitives::{AnnounceEvent, NumberOfBytes, PeerId};
    use torrust_tracker_udp_protocol::{
        AnnounceActionPlaceholder, AnnounceEvent as WireAnnounceEvent, AnnounceRequest, ConnectionId, InfoHash, NumberOfPeers,
        PeerKey, Port, TransactionId,
    };

    use super::{ByteCountField, FromRequestError, from_request, peers_wanted};
    use crate::CurrentClock;

    fn announce_request() -> AnnounceRequest {
        AnnounceRequest {
            connection_id: ConnectionId(0i64.into()),
            action_placeholder: AnnounceActionPlaceholder::default(),
            transaction_id: TransactionId(0i32.into()),
            info_hash: InfoHash([0x11; 20]),
            peer_id: PeerId([0x2d; 20]),
            bytes_downloaded: torrust_tracker_udp_protocol::NumberOfBytes(0i64.into()),
            bytes_uploaded: torrust_tracker_udp_protocol::NumberOfBytes(0i64.into()),
            bytes_left: torrust_tracker_udp_protocol::NumberOfBytes(0i64.into()),
            event: WireAnnounceEvent::Started.into(),
            ip_address: Ipv4Addr::UNSPECIFIED.into(),
            key: PeerKey::new(0i32),
            peers_wanted: NumberOfPeers::new(1i32),
            port: Port::new(NonZeroU16::new(6881).unwrap()),
        }
    }

    fn peer_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10))
    }

    #[test]
    fn it_should_carry_the_request_peer_id() {
        // Arrange
        let mut request = announce_request();
        request.peer_id = PeerId(*b"-qB4650-abcdefghijkl");

        // Act
        let peer = from_request(&request, &peer_ip()).unwrap();

        // Assert
        assert_eq!(peer.peer_id, PeerId(*b"-qB4650-abcdefghijkl"));
    }

    #[test]
    fn it_should_use_the_supplied_ip_and_the_request_port_instead_of_the_ip_in_the_request() {
        // Arrange
        let mut request = announce_request();
        request.ip_address = Ipv4Addr::new(198, 51, 100, 77).into();
        request.port = Port::new(NonZeroU16::new(51_413).unwrap());

        // Act
        let peer = from_request(&request, &peer_ip()).unwrap();

        // Assert
        assert_eq!(peer.peer_addr, SocketAddr::new(peer_ip(), 51_413));
    }

    #[test]
    fn it_should_map_each_transfer_counter_to_the_matching_peer_field() {
        // Arrange
        let mut request = announce_request();
        request.bytes_uploaded = torrust_tracker_udp_protocol::NumberOfBytes(100i64.into());
        request.bytes_downloaded = torrust_tracker_udp_protocol::NumberOfBytes(200i64.into());
        request.bytes_left = torrust_tracker_udp_protocol::NumberOfBytes(300i64.into());

        // Act
        let peer = from_request(&request, &peer_ip()).unwrap();

        // Assert
        assert_eq!(
            (peer.uploaded, peer.downloaded, peer.left),
            (NumberOfBytes::new(100), NumberOfBytes::new(200), NumberOfBytes::new(300))
        );
    }

    #[rstest]
    #[case::started(WireAnnounceEvent::Started, AnnounceEvent::Started)]
    #[case::stopped(WireAnnounceEvent::Stopped, AnnounceEvent::Stopped)]
    #[case::completed(WireAnnounceEvent::Completed, AnnounceEvent::Completed)]
    #[case::none(WireAnnounceEvent::None, AnnounceEvent::None)]
    fn it_should_map_each_wire_announce_event_to_the_matching_domain_event(
        #[case] wire_event: WireAnnounceEvent,
        #[case] expected_event: AnnounceEvent,
    ) {
        // Arrange
        let mut request = announce_request();
        request.event = wire_event.into();

        // Act
        let peer = from_request(&request, &peer_ip()).unwrap();

        // Assert
        assert_eq!(peer.event, expected_event);
    }

    #[test]
    fn it_should_stamp_the_peer_with_the_current_time() {
        // Arrange
        let announce_time = Duration::from_secs(1_700_000_000);
        CurrentClock::local_set(&announce_time);

        // Act
        let peer = from_request(&announce_request(), &peer_ip()).unwrap();

        // Assert
        assert_eq!(peer.updated, announce_time);
    }

    #[rstest]
    #[case::left(ByteCountField::Left, -1)]
    #[case::left_min(ByteCountField::Left, i64::MIN)]
    #[case::uploaded(ByteCountField::Uploaded, -1)]
    #[case::downloaded(ByteCountField::Downloaded, -1)]
    fn it_should_reject_a_negative_number_of_bytes(#[case] field: ByteCountField, #[case] value: i64) {
        // Arrange
        let mut request = announce_request();
        let bytes = torrust_tracker_udp_protocol::NumberOfBytes(value.into());
        match field {
            ByteCountField::Left => request.bytes_left = bytes,
            ByteCountField::Uploaded => request.bytes_uploaded = bytes,
            ByteCountField::Downloaded => request.bytes_downloaded = bytes,
        }

        // Act
        let result = from_request(&request, &peer_ip());

        // Assert
        assert_eq!(result, Err(FromRequestError::NegativeNumberOfBytes { field, value }));
    }

    #[test]
    fn it_should_reject_port_zero() {
        // Arrange
        let mut request = announce_request();
        request.port = Port(0u16.into());

        // Act
        let result = from_request(&request, &peer_ip());

        // Assert
        assert_eq!(result, Err(FromRequestError::ZeroPort));
    }

    #[rstest]
    #[case::lowest(1)]
    #[case::highest(65535)]
    fn it_should_keep_a_non_zero_port(#[case] port: u16) {
        // Arrange
        let mut request = announce_request();
        request.port = Port(port.into());

        // Act
        let peer = from_request(&request, &peer_ip()).unwrap();

        // Assert
        assert_eq!(peer.peer_addr.port(), port);
    }

    #[rstest]
    #[case::zero(0, 0)]
    #[case::unknown_size_of_libtorrent(16 * 1024, 16 * 1024)]
    #[case::unknown_size_of_transmission(i64::MAX, 9_223_372_036_854_775_807)]
    fn it_should_accept_a_non_negative_number_of_bytes_left(#[case] left: i64, #[case] expected_left: u64) {
        // Arrange
        let mut request = announce_request();
        request.bytes_left = torrust_tracker_udp_protocol::NumberOfBytes(left.into());

        // Act
        let peer = from_request(&request, &peer_ip()).unwrap();

        // Assert
        assert_eq!(peer.left, NumberOfBytes::new(expected_left));
    }

    // Number of peers wanted (`num_want`), issue #3173: the primary regression tests of the conversion. Counterparts:
    // the wire layer, `packages/udp-protocol/src/request.rs`, accepts every `i32` and does not narrow it; the domain,
    // `packages/tracker-core/src/announce_handler.rs`, never receives a negative value; the service tests in
    // `packages/udp-core/src/services/announce.rs` prove the refusal happens before the peer is registered; and
    // `tests/num_want_parity.rs` compares the verdict with HTTP.

    #[rstest]
    #[case::the_default_sentinel(-1, PeersWanted::AsManyAsPossible)]
    #[case::zero_peers(0, PeersWanted::only(0))]
    #[case::one_peer(1, PeersWanted::only(1))]
    #[case::the_default_cap(74, PeersWanted::only(74))]
    #[case::above_the_default_cap(75, PeersWanted::only(75))]
    #[case::the_largest_value(i32::MAX, PeersWanted::only(i32::MAX.unsigned_abs()))]
    fn it_should_convert_the_wire_number_of_peers_wanted_into_the_domain_value(#[case] wire: i32, #[case] expected: PeersWanted) {
        // Act
        let peers_wanted = peers_wanted(NumberOfPeers::new(wire));

        // Assert
        assert_eq!(peers_wanted, Ok(expected));
    }

    #[rstest]
    #[case::just_below_the_default_sentinel(-2)]
    #[case::minus_one_hundred(-100)]
    #[case::the_smallest_value(i32::MIN)]
    fn it_should_refuse_a_wire_number_of_peers_wanted_below_the_default_sentinel(#[case] wire: i32) {
        // Act
        let peers_wanted = peers_wanted(NumberOfPeers::new(wire));

        // Assert
        assert_eq!(peers_wanted, Err(FromRequestError::PeersWantedBelowDefault { value: wire }));
    }

    #[test]
    fn it_should_name_the_field_and_the_value_when_it_refuses_a_number_of_peers_wanted_and_hold_no_source_path() {
        // Arrange
        let error = FromRequestError::PeersWantedBelowDefault { value: -2 };

        // Act
        let message = error.to_string();

        // Assert
        assert_eq!(message, "`num_want` must be -1 (the default) or not negative, got -2");
    }
}

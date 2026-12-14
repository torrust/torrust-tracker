//! Parity test of the announce peer-count field: `num_want` over UDP and `numwant` over HTTP (issue #3173).
//!
//! The [inbound tolerance ADR](../docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
//! (rule 7) asks for a test that sends the same values through both protocols, up to the point where the request is
//! accepted or refused, and compares the verdicts. This is that test. It lives in the root crate because the root
//! crate is the one that sees both protocol cores; it uses only public APIs, so no visibility is widened.
//!
//! For every value of the table, the test:
//!
//! 1. builds the UDP request from the wire value (`i32`), and the HTTP request from the query text, which goes through
//!    the public `Query` and `Announce` parser of `http-protocol` (the point where HTTP refuses what is not a `u32`);
//! 2. runs each request through the public `handle_announce` of its protocol core (`udp-core`, `http-core`), against
//!    the same swarm and as the same peer (same address, port and peer id), so that the peer list the tracker returns
//!    does not depend on which protocol announced first; and
//! 3. compares what comes back: the number of peers in the `AnnounceData`, or the refusal.
//!
//! `http-core`'s `peers_wanted` is private, so the `PeersWanted` value itself is compared in the unit tests of each
//! layer, where it is visible. The counterparts of this test, one per layer, are:
//!
//! - `packages/udp-protocol/src/request.rs`: `it_should_parse_every_value_of_the_peers_wanted_field_unchanged`;
//! - `packages/http-protocol/src/v1/requests/announce.rs`:
//!   `it_should_fail_if_the_numwant_param_is_not_an_unsigned_32_bit_integer`;
//! - `packages/udp-core/src/peer_builder.rs`: `it_should_convert_the_wire_number_of_peers_wanted_into_the_domain_value`
//!   and `it_should_refuse_a_wire_number_of_peers_wanted_below_the_default_sentinel` (the UDP conversion and refusal);
//!   `packages/udp-core/src/services/announce.rs`: the refusal before the peer is registered or the whitelist is checked;
//! - `packages/http-core/src/services/announce.rs`: `it_should_translate_numwant_into_the_number_of_peers_wanted`;
//! - `packages/tracker-core/src/announce_handler.rs`: the zero-peers tests of the domain;
//! - `packages/udp-server/tests/server/contract.rs` and
//!   `packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs`: the
//!   same values over real sockets.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::num::NonZeroU16;
use std::sync::Arc;

use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
use torrust_tracker_core::container::TrackerCoreContainer;
use torrust_tracker_http_core::container::HttpTrackerCoreContainer;
use torrust_tracker_http_protocol::v1::query::Query;
use torrust_tracker_http_protocol::v1::requests::announce::{Announce, ParseAnnounceQueryError};
use torrust_tracker_http_protocol::v1::services::peer_ip_resolver::ClientIpSources;
use torrust_tracker_primitives::{ConfigurationInstanceId, PeerId, ServiceRole};
use torrust_tracker_swarm_coordination_registry::container::SwarmCoordinationRegistryContainer;
use torrust_tracker_test_helpers::configuration;
use torrust_tracker_udp_core::container::UdpTrackerCoreContainer;
use torrust_tracker_udp_core::peer_builder::FromRequestError;
use torrust_tracker_udp_core::services::announce::UdpAnnounceError;
use torrust_tracker_udp_protocol::{
    AnnounceActionPlaceholder, AnnounceEvent, AnnounceRequest, ConnectionId, InfoHash, NumberOfBytes, NumberOfPeers, PeerKey,
    Port, TransactionId,
};

/// The info-hash of the torrent every request announces: twenty `0x11` bytes.
const INFO_HASH_BYTE: u8 = 0x11;
/// The peer under test: the same address, port and peer id over both protocols.
const PEER_PORT: u16 = 6881;
const PEER_ID: &[u8; 20] = b"-qB00000000000000099";
/// More other peers than the default cap (`max_peers_per_announce`, 74), so the cap is visible in the answers.
const OTHER_PEERS: u8 = 80;
const DEFAULT_CAP: usize = 74;

/// What a protocol answered to the announce: a peer list of this length, or a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Peers(usize),
    Refused,
}

/// One tracker core with a UDP and an HTTP service on the same swarm.
struct SharedSwarm {
    udp: Arc<UdpTrackerCoreContainer>,
    http: Arc<HttpTrackerCoreContainer>,
}

impl SharedSwarm {
    /// A public tracker whose swarm already holds [`OTHER_PEERS`] peers other than the peer under test.
    async fn with_other_peers() -> Self {
        let configuration = configuration::ephemeral_public();
        let core_config = Arc::new(configuration.core.clone());
        let udp_tracker_config = Arc::new(configuration.udp_trackers.clone().expect("a UDP tracker")[0].clone());
        let http_tracker_config = Arc::new(configuration.http_trackers.clone().expect("an HTTP tracker")[0].clone());

        let swarm_coordination_registry_container = Arc::new(SwarmCoordinationRegistryContainer::initialize(
            core_config.tracker_usage_statistics.into(),
        ));
        let tracker_core_container = Arc::new(
            TrackerCoreContainer::initialize_from(
                &core_config,
                &swarm_coordination_registry_container,
                core_config.database.as_ref(),
            )
            .await
            .expect("a valid tracker core composition"),
        );

        let swarm = Self {
            udp: UdpTrackerCoreContainer::initialize_from_tracker_core(
                &tracker_core_container,
                &udp_tracker_config,
                configuration.udp_tracker_server.max_connection_id_errors_per_ip,
                ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
            ),
            http: HttpTrackerCoreContainer::initialize_from_tracker_core(
                &tracker_core_container,
                &http_tracker_config,
                ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0),
            ),
        };

        for n in 0..OTHER_PEERS {
            let client = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, n)), 40_000);
            let verdict = swarm.udp_verdict_for(client, PeerId([n; 20]), 1).await;
            assert_eq!(verdict, Verdict::Peers(usize::from(n).min(1)), "seeding peer {n}");
        }

        swarm
    }

    fn peer_address() -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)), 51_000)
    }

    /// The verdict of the UDP path for the peer under test asking for `num_want` peers on the wire.
    async fn udp_verdict(&self, num_want: i32) -> Verdict {
        self.udp_verdict_for(Self::peer_address(), PeerId(*PEER_ID), num_want).await
    }

    async fn udp_verdict_for(&self, client: SocketAddr, peer_id: PeerId, num_want: i32) -> Verdict {
        let request = AnnounceRequest {
            connection_id: ConnectionId(0i64.into()),
            action_placeholder: AnnounceActionPlaceholder::default(),
            transaction_id: TransactionId(0i32.into()),
            info_hash: InfoHash([INFO_HASH_BYTE; 20]),
            peer_id,
            bytes_downloaded: NumberOfBytes(0i64.into()),
            bytes_uploaded: NumberOfBytes(0i64.into()),
            bytes_left: NumberOfBytes(0i64.into()),
            event: AnnounceEvent::Started.into(),
            ip_address: Ipv4Addr::UNSPECIFIED.into(),
            key: PeerKey::new(0i32),
            peers_wanted: NumberOfPeers::new(num_want),
            port: Port::new(NonZeroU16::new(PEER_PORT).expect("a non-zero port")),
        };
        let server_binding = ServiceBinding::new(
            Protocol::UDP,
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969),
        )
        .expect("a valid UDP binding");

        // The connection ID is not under test: skip its validation, as the service allows.
        let result = self
            .udp
            .announce_service
            .handle_announce(client, server_binding, &request, 0.0..1.0, false)
            .await;

        match result {
            Ok(announce_data) => Verdict::Peers(announce_data.peers.len()),
            Err(UdpAnnounceError::InvalidAnnounceRequest {
                source: FromRequestError::PeersWantedBelowDefault { .. },
            }) => Verdict::Refused,
            Err(error) => panic!("unexpected UDP announce error for num_want {num_want}: {error}"),
        }
    }

    /// The verdict of the HTTP path for the peer under test, from the wire text of the `numwant` parameter
    /// (`None`: the parameter is absent).
    async fn http_verdict(&self, numwant: Option<&str>) -> Verdict {
        let info_hash = "%11".repeat(20);
        let peer_id = std::str::from_utf8(PEER_ID).expect("an ASCII peer id");
        let mut raw_query = format!("info_hash={info_hash}&peer_id={peer_id}&port={PEER_PORT}");
        if let Some(numwant) = numwant {
            raw_query.push_str("&numwant=");
            raw_query.push_str(numwant);
        }

        // The accept-or-refuse point of HTTP for a malformed value is the parser of `http-protocol`.
        let announce = match raw_query.parse::<Query>().map(Announce::try_from) {
            Ok(Ok(announce)) => announce,
            Ok(Err(ParseAnnounceQueryError::InvalidParam { param_name, .. })) if param_name == "numwant" => {
                return Verdict::Refused;
            }
            Ok(Err(error)) => panic!("the query should only be refused for its numwant param: {error}"),
            Err(error) => panic!("the query text should parse: {error}"),
        };

        let client = ClientIpSources {
            right_most_x_forwarded_for: None,
            connection_info_socket_address: Some(Self::peer_address()),
        };
        let server_binding = ServiceBinding::new(
            Protocol::HTTP,
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 7070),
        )
        .expect("a valid HTTP binding");

        match self
            .http
            .announce_service
            .handle_announce(&announce, &client, &server_binding, None)
            .await
        {
            Ok(announce_data) => Verdict::Peers(announce_data.peers.len()),
            Err(error) => panic!("unexpected HTTP announce error for numwant {numwant:?}: {error}"),
        }
    }
}

/// One value of the table, with the verdict each protocol must give.
///
/// `wire_value` is the `i32` UDP sends; HTTP sends its decimal text. The two verdicts differ in one place only, on
/// purpose (decision D4): the literal `-1` is the BEP 15 default over UDP, while HTTP has no such convention and keeps
/// refusing it.
struct Row {
    wire_value: i32,
    udp: Verdict,
    http: Verdict,
}

const fn row(wire_value: i32, udp: Verdict, http: Verdict) -> Row {
    Row { wire_value, udp, http }
}

fn table() -> [Row; 8] {
    [
        // Refused by both: the HTTP parser takes a `u32`, and UDP refuses what BEP 15 does not define.
        row(i32::MIN, Verdict::Refused, Verdict::Refused),
        row(-2, Verdict::Refused, Verdict::Refused),
        // The one intended difference: the BEP 15 default over UDP, refused by the HTTP parser (D4).
        row(-1, Verdict::Peers(DEFAULT_CAP), Verdict::Refused),
        // Zero means zero peers on both protocols (D1); the announce is still processed.
        row(0, Verdict::Peers(0), Verdict::Peers(0)),
        row(1, Verdict::Peers(1), Verdict::Peers(1)),
        // The cap is a policy, not a malformed value: a larger request the wire can carry is capped, never refused, on both.
        row(74, Verdict::Peers(DEFAULT_CAP), Verdict::Peers(DEFAULT_CAP)),
        row(75, Verdict::Peers(DEFAULT_CAP), Verdict::Peers(DEFAULT_CAP)),
        row(i32::MAX, Verdict::Peers(DEFAULT_CAP), Verdict::Peers(DEFAULT_CAP)),
    ]
}

#[tokio::test]
async fn both_protocols_give_the_documented_verdict_for_every_value_of_the_table() {
    let swarm = SharedSwarm::with_other_peers().await;

    // Collect every disagreement, so one run shows all the rows that differ from the table.
    let mut mismatches = Vec::new();
    for Row { wire_value, udp, http } in table() {
        let actual_udp = swarm.udp_verdict(wire_value).await;
        if actual_udp != udp {
            mismatches.push(format!("UDP num_want = {wire_value}: expected {udp:?}, got {actual_udp:?}"));
        }

        let actual_http = swarm.http_verdict(Some(&wire_value.to_string())).await;
        if actual_http != http {
            mismatches.push(format!("HTTP numwant = {wire_value}: expected {http:?}, got {actual_http:?}"));
        }
    }

    assert!(
        mismatches.is_empty(),
        "the verdicts differ from the table:\n{}",
        mismatches.join("\n")
    );
}

#[tokio::test]
async fn an_absent_numwant_over_http_gives_the_same_answer_as_the_default_num_want_over_udp() {
    let swarm = SharedSwarm::with_other_peers().await;

    let udp_default = swarm.udp_verdict(-1).await;
    let http_absent = swarm.http_verdict(None).await;

    assert_eq!(udp_default, Verdict::Peers(DEFAULT_CAP));
    assert_eq!(http_absent, udp_default);
}

/// The values only the HTTP text can carry. UDP cannot express them (its field is a signed 32-bit integer on the
/// wire), so there is no UDP request to compare with: each is listed with the verdict HTTP must give and the reason.
#[tokio::test]
async fn http_refuses_the_values_that_udp_cannot_express() {
    let swarm = SharedSwarm::with_other_peers().await;

    let http_only = [
        ("1.1", "a decimal is not an integer"),
        ("a", "not a number"),
        ("4294967296", "one above `u32::MAX`; UDP's field cannot hold it"),
    ];

    for (numwant, reason) in http_only {
        assert_eq!(
            swarm.http_verdict(Some(numwant)).await,
            Verdict::Refused,
            "HTTP, numwant = {numwant}: {reason}"
        );
    }
}

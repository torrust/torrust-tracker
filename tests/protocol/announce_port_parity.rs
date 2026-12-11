//! Announce `port` parity between the HTTP and UDP trackers.
//!
//! Both wire formats can carry any 16-bit announce port, including `0`. The
//! tracker must give the same verdict for the same port on both protocols
//! (rule 7 of the ADR
//! `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`):
//! port `0` is refused, because a peer at port `0` cannot be reached, and every
//! other port is accepted.
//!
//! The requests go through running trackers, so the verdict covers the wire
//! parser and the conversion into the domain peer on each protocol. Issue
//! #3169.
//!
//! ```text
//! cargo test --test protocol-announce-port-parity
//! ```
#[path = "../common/mod.rs"]
mod common;

use std::fmt;
use std::net::SocketAddr;
use std::time::Duration;

use torrust_tracker_client::http::client::Client as HttpTrackerClient;
use torrust_tracker_client::udp::client::UdpTrackerClient;
use torrust_tracker_http_protocol::v1::requests::announce::{Announce, Compact, Event, PeerIp};
use torrust_tracker_http_protocol::v1::responses::announce::DeserializedCompact;
use torrust_tracker_http_protocol::v1::responses::error::Error as HttpErrorResponse;
use torrust_tracker_udp_protocol::{
    AnnounceActionPlaceholder, AnnounceEvent, AnnounceRequest, ConnectRequest, NumberOfBytes, NumberOfPeers, PeerKey, Port,
    Response as UdpResponse, TransactionId,
};
use url::Url;

/// Configuration: one HTTP and one UDP tracker on OS-assigned ports.
const CONFIG: &str = r#"
    [metadata]
    app = "torrust-tracker"
    purpose = "configuration"
    schema_version = "3.0.0"

    [logging]
    trace_filter = "off"

    [core]
    listed = false
    private = false

    [core.database]
    driver = "sqlite3"
    path = "{STORAGE_PATH}/sqlite3.db"

    [[http_trackers]]
    bind_address = "0.0.0.0:0"

    [[udp_trackers]]
    bind_address = "0.0.0.0:0"
"#;

const INFO_HASH: [u8; 20] = [0x9c; 20];
const PEER_ID: [u8; 20] = *b"-qB00000000000000001";

/// The verdict the ADR asks for, specified apart from what the tracker answers.
#[derive(Clone, Copy, Debug)]
enum ExpectedVerdict {
    Accepted,
    Refused,
}

/// What the tracker answered to an announce.
enum Verdict {
    Accepted,
    Refused { reason: String },
}

impl Verdict {
    fn matches(&self, expected: ExpectedVerdict) -> bool {
        matches!(
            (self, expected),
            (Self::Accepted, ExpectedVerdict::Accepted) | (Self::Refused { .. }, ExpectedVerdict::Refused)
        )
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Accepted => f.write_str("accepted"),
            Self::Refused { reason } => write!(f, "refused: {reason}"),
        }
    }
}

#[tokio::test]
async fn it_should_give_the_same_announce_port_verdict_on_both_protocols() {
    // Arrange
    let fixture = common::TrackerApplicationFixture::start(CONFIG).await;
    let app_container = fixture.app_container();
    let trackers = Trackers {
        http_url: common::http_tracker_urls(app_container)
            .await
            .into_iter()
            .next()
            .expect("expected one HTTP tracker"),
        udp_addr: common::udp_socket_addr(
            common::udp_tracker_urls(app_container)
                .await
                .first()
                .expect("expected one UDP tracker"),
        ),
    };

    // Act and Assert
    an_announce_with_port_should_get_the_same_verdict_on_both_protocols(&trackers, 0, ExpectedVerdict::Refused).await;
    an_announce_with_port_should_get_the_same_verdict_on_both_protocols(&trackers, 1, ExpectedVerdict::Accepted).await;
    an_announce_with_port_should_get_the_same_verdict_on_both_protocols(&trackers, 65535, ExpectedVerdict::Accepted).await;

    fixture.shutdown().await;
}

/// The two running trackers the announces go to.
struct Trackers {
    http_url: Url,
    udp_addr: SocketAddr,
}

async fn an_announce_with_port_should_get_the_same_verdict_on_both_protocols(
    trackers: &Trackers,
    port: u16,
    expected: ExpectedVerdict,
) {
    // Act
    let http_verdict = http_announce_verdict(&trackers.http_url, port).await;
    let udp_verdict = udp_announce_verdict(trackers.udp_addr, port).await;

    // Assert
    assert!(
        http_verdict.matches(expected),
        "HTTP announce with port {port}: expected {expected:?}, got {http_verdict}"
    );
    assert!(
        udp_verdict.matches(expected),
        "UDP announce with port {port}: expected {expected:?}, got {udp_verdict}"
    );
}

/// Sends an HTTP announce with the given port and reads the verdict from the
/// bencoded body: a `failure reason` dictionary is a refusal, a compact
/// announce response is an acceptance.
async fn http_announce_verdict(tracker_url: &Url, port: u16) -> Verdict {
    let client = HttpTrackerClient::new(tracker_url.clone(), Duration::from_secs(5)).expect("failed to create HTTP client");

    let query = Announce {
        info_hash: torrust_info_hash::InfoHash(INFO_HASH),
        peer_id: torrust_peer_id::PeerId(PEER_ID),
        port,
        ip: PeerIp::Absent,
        downloaded: None,
        uploaded: None,
        left: None,
        event: Some(Event::Started),
        compact: Some(Compact::Accepted),
        numwant: None,
    };

    let response = client.announce(&query).await.expect("HTTP announce should get a response");
    let body = response
        .bytes()
        .await
        .expect("HTTP announce response body should be readable");

    if let Ok(error) = serde_bencode::from_bytes::<HttpErrorResponse>(&body) {
        return Verdict::Refused {
            reason: error.failure_reason,
        };
    }

    DeserializedCompact::from_bytes(&body).unwrap_or_else(|error| {
        panic!(
            "HTTP announce response is neither a failure nor a compact announce response ({error}): {}",
            String::from_utf8_lossy(&body)
        )
    });

    Verdict::Accepted
}

/// Sends a UDP connect and an announce with the given port and reads the
/// verdict from the announce response: a BEP 15 error packet is a refusal, an
/// announce response is an acceptance.
async fn udp_announce_verdict(tracker_addr: SocketAddr, port: u16) -> Verdict {
    let client = UdpTrackerClient::new(tracker_addr, Duration::from_secs(5))
        .await
        .expect("failed to create UDP client");

    client
        .send(
            ConnectRequest {
                transaction_id: TransactionId::new(1),
            }
            .into(),
        )
        .await
        .expect("failed to send UDP connect request");
    let connection_id = match client.receive().await.expect("failed to receive UDP connect response") {
        UdpResponse::Connect(response) => response.connection_id,
        other => panic!("expected a UDP connect response, got: {other:?}"),
    };

    let request = AnnounceRequest {
        connection_id,
        action_placeholder: AnnounceActionPlaceholder::default(),
        transaction_id: TransactionId::new(2),
        info_hash: torrust_tracker_udp_protocol::common::InfoHash(INFO_HASH),
        peer_id: torrust_peer_id::PeerId(PEER_ID),
        bytes_downloaded: NumberOfBytes::new(0),
        bytes_uploaded: NumberOfBytes::new(0),
        bytes_left: NumberOfBytes::new(0),
        event: AnnounceEvent::Started.into(),
        ip_address: std::net::Ipv4Addr::UNSPECIFIED.into(),
        key: PeerKey::new(0),
        peers_wanted: NumberOfPeers::new(1),
        // The wire type can hold port 0; `Port::new` takes a non-zero port.
        port: Port(port.into()),
    };

    client
        .send(request.into())
        .await
        .expect("failed to send UDP announce request");

    match client.receive().await.expect("failed to receive UDP announce response") {
        UdpResponse::AnnounceIpv4(_) | UdpResponse::AnnounceIpv6(_) => Verdict::Accepted,
        UdpResponse::Error(error) => Verdict::Refused {
            reason: error.message.into_owned(),
        },
        other => panic!("expected a UDP announce or error response, got: {other:?}"),
    }
}

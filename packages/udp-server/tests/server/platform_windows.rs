//! Behaviour that is specific to Windows.
//!
//! The platform-behaviour workflow runs only these tests, with
//! `cargo test -p torrust-tracker-udp-server --test integration platform_windows`.
//! On other platforms the module is not compiled.

use torrust_tracker_client::udp::client::UdpTrackerClient;
use torrust_tracker_test_helpers::logging;
use torrust_tracker_udp_protocol::{MAX_PACKET_SIZE, TransactionId};

use crate::server::contract::{DEFAULT_UDP_TIMEOUT, send_connection_request, start_ephemeral_udp_tracker};

/// On Windows, `recv_from` into a buffer smaller than the datagram fails with `WSAEMSGSIZE` instead
/// of truncating the datagram as Linux and macOS do. One oversized datagram must not stop the
/// listener.
#[tokio::test]
async fn should_keep_answering_after_receiving_a_datagram_larger_than_the_receive_buffer() {
    logging::setup();

    // Arrange
    let tracker = start_ephemeral_udp_tracker().await;
    // Two clients, so that a reply to the oversized datagram (Linux sends an error reply for the
    // truncated bytes; Windows sends none) is never mistaken for the reply to the connect request.
    let oversized_sender = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
        .await
        .expect("UDP client should connect to the ephemeral tracker");
    let client = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
        .await
        .expect("UDP client should connect to the ephemeral tracker");

    // Act
    oversized_sender
        .client
        .send(&[0u8; MAX_PACKET_SIZE + 1])
        .await
        .expect("UDP client should send the oversized datagram");

    // Assert: the listener still answers a valid connect request.
    send_connection_request(TransactionId::new(1), &client).await;
}

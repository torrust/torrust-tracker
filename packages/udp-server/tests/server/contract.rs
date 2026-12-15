// UDP tracker documentation:
//
// BEP 15. UDP Tracker Protocol for BitTorrent
// https://www.bittorrent.org/beps/bep_0015.html

use core::panic;
use std::sync::Arc;
use std::time::Duration;

use torrust_tracker_client::udp::client::UdpTrackerClient;
use torrust_tracker_test_helpers::{configuration, logging};
use torrust_tracker_udp_protocol::{ConnectRequest, ConnectionId, MAX_PACKET_SIZE, Response, TransactionId};

use crate::server::asserts::get_error_response_message;

pub const DEFAULT_UDP_TIMEOUT: Duration = Duration::from_secs(5);

const fn empty_udp_datagram() -> [u8; MAX_PACKET_SIZE] {
    [0; MAX_PACKET_SIZE]
}

pub async fn start_ephemeral_udp_tracker() -> torrust_tracker_udp_server::testing::environment::Started {
    let configuration = configuration::ephemeral();
    let core_config = Arc::new(configuration.core.clone());
    let udp_tracker_config = Arc::new(
        configuration
            .udp_trackers
            .expect("UDP test configuration should include a tracker")[0]
            .clone(),
    );

    torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await
}

pub async fn send_connection_request(transaction_id: TransactionId, client: &UdpTrackerClient) -> ConnectionId {
    let connect_request = ConnectRequest { transaction_id };

    match client.send(connect_request.into()).await {
        Ok(_) => (),
        Err(err) => panic!("{err}"),
    }

    let response = match client.receive().await {
        Ok(response) => response,
        Err(err) => panic!("{err}"),
    };

    match response {
        Response::Connect(connect_response) => connect_response.connection_id,
        _ => panic!("error connecting to udp server {response:?}"),
    }
}

#[tokio::test]
async fn should_return_a_bad_request_response_when_the_client_sends_an_empty_request() {
    logging::setup();

    // Arrange
    let tracker = start_ephemeral_udp_tracker().await;
    let client = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
        .await
        .expect("UDP client should connect to the ephemeral tracker");

    // Act
    client
        .client
        .send(&empty_udp_datagram())
        .await
        .expect("UDP client should send the empty datagram");
    let response_bytes = client
        .client
        .receive()
        .await
        .expect("UDP tracker should respond to the empty datagram");
    let response = Response::parse_bytes(&response_bytes, true).expect("UDP tracker response should be valid");

    // Assert
    assert!(
        get_error_response_message(&response)
            .unwrap()
            .contains("Invalid request: Protocol identifier missing")
    );

    tracker.stop().await;
}

#[tokio::test]
async fn should_name_the_parser_message_and_no_type_name_when_the_client_sends_a_three_byte_packet() {
    logging::setup();

    // Arrange
    let tracker = start_ephemeral_udp_tracker().await;
    let client = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
        .await
        .expect("UDP client should connect to the ephemeral tracker");

    // Act
    client
        .client
        .send(&[0u8, 1, 2])
        .await
        .expect("UDP client should send the short datagram");
    let response_bytes = client
        .client
        .receive()
        .await
        .expect("UDP tracker should respond to the short datagram");
    let response = Response::parse_bytes(&response_bytes, true).expect("UDP tracker response should be valid");

    // Assert
    assert_eq!(
        get_error_response_message(&response).expect("an error response"),
        "Invalid request: Couldn't parse action"
    );

    tracker.stop().await;
}

mod receiving_a_connection_request {
    use torrust_tracker_client::udp::client::UdpTrackerClient;
    use torrust_tracker_test_helpers::logging;
    use torrust_tracker_udp_protocol::{ConnectRequest, TransactionId};

    use super::{DEFAULT_UDP_TIMEOUT, start_ephemeral_udp_tracker};
    use crate::server::asserts::is_connect_response;

    #[tokio::test]
    async fn should_return_a_connect_response() {
        logging::setup();

        // Arrange
        let tracker = start_ephemeral_udp_tracker().await;
        let client = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
            .await
            .expect("UDP client should connect to the ephemeral tracker");
        let transaction_id = TransactionId::new(123);
        let connect_request = ConnectRequest { transaction_id };

        // Act
        client
            .send(connect_request.into())
            .await
            .expect("UDP client should send the connect request");

        let response = client
            .receive()
            .await
            .expect("UDP tracker should respond to the connect request");

        // Assert
        assert!(is_connect_response(&response, transaction_id));

        tracker.stop().await;
    }
}

mod receiving_an_announce_request {
    use std::net::Ipv4Addr;
    use std::sync::Arc;

    use torrust_peer_id::PeerId;
    use torrust_tracker_client::udp::client::UdpTrackerClient;
    use torrust_tracker_test_helpers::assertions::assert_names_no_source_path;
    use torrust_tracker_test_helpers::logging::logs_contains_a_line_with;
    use torrust_tracker_test_helpers::{configuration, logging};
    use torrust_tracker_udp_protocol::{
        AnnounceActionPlaceholder, AnnounceEvent, AnnounceRequest, ConnectionId, InfoHash, NumberOfBytes, NumberOfPeers, PeerKey,
        Port, Response, TransactionId,
    };
    use torrust_tracker_udp_server::statistics::metrics::Metrics;

    use super::DEFAULT_UDP_TIMEOUT;
    use crate::common::fixtures::{random_info_hash, random_transaction_id};
    use crate::server::asserts::{get_error_response_message, is_ipv4_announce_response};
    use crate::server::contract::send_connection_request;

    pub async fn assert_send_and_get_announce(
        tx_id: TransactionId,
        c_id: ConnectionId,
        info_hash: torrust_info_hash::InfoHash,
        client: &UdpTrackerClient,
    ) {
        let response = send_and_get_announce(tx_id, c_id, info_hash, client).await;
        assert!(is_ipv4_announce_response(&response));
    }

    pub async fn send_and_get_announce(
        tx_id: TransactionId,
        c_id: ConnectionId,
        info_hash: torrust_info_hash::InfoHash,
        client: &UdpTrackerClient,
    ) -> torrust_tracker_udp_protocol::Response {
        let announce_request =
            build_sample_announce_request(tx_id, c_id, client.client.socket.local_addr().unwrap().port(), info_hash);

        match client.send(announce_request.into()).await {
            Ok(_) => (),
            Err(err) => panic!("{err}"),
        }

        match client.receive().await {
            Ok(response) => response,
            Err(err) => panic!("{err}"),
        }
    }

    fn build_sample_announce_request(
        tx_id: TransactionId,
        c_id: ConnectionId,
        port: u16,
        info_hash: torrust_info_hash::InfoHash,
    ) -> AnnounceRequest {
        build_announce_request_wanting(tx_id, c_id, port, info_hash, 1)
    }

    fn build_announce_request_wanting(
        tx_id: TransactionId,
        c_id: ConnectionId,
        port: u16,
        info_hash: torrust_info_hash::InfoHash,
        num_want: i32,
    ) -> AnnounceRequest {
        AnnounceRequest {
            connection_id: ConnectionId(c_id.0),
            action_placeholder: AnnounceActionPlaceholder::default(),
            transaction_id: tx_id,
            info_hash: InfoHash(info_hash.0),
            peer_id: PeerId([255u8; 20]),
            bytes_downloaded: NumberOfBytes(0i64.into()),
            bytes_uploaded: NumberOfBytes(0i64.into()),
            bytes_left: NumberOfBytes(0i64.into()),
            event: AnnounceEvent::Started.into(),
            ip_address: Ipv4Addr::UNSPECIFIED.into(),
            key: PeerKey::new(0i32),
            peers_wanted: NumberOfPeers(num_want.into()),
            port: Port(port.into()),
        }
    }

    #[tokio::test]
    async fn should_return_an_announce_response() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;

        let client = match UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await {
            Ok(udp_tracker_client) => udp_tracker_client,
            Err(err) => panic!("{err}"),
        };

        let tx_id = TransactionId::new(123);

        let c_id = send_connection_request(tx_id, &client).await;

        let info_hash = random_info_hash();

        assert_send_and_get_announce(tx_id, c_id, info_hash, &client).await;

        env.stop().await;
    }

    async fn send_and_get_announce_wanting(
        tx_id: TransactionId,
        c_id: ConnectionId,
        info_hash: torrust_info_hash::InfoHash,
        client: &UdpTrackerClient,
        num_want: i32,
    ) -> Response {
        let announce_request = build_announce_request_wanting(
            tx_id,
            c_id,
            client.client.socket.local_addr().unwrap().port(),
            info_hash,
            num_want,
        );

        client.send(announce_request.into()).await.unwrap();
        client.receive().await.unwrap()
    }

    // Number of peers wanted (`num_want`), issue #3173. The HTTP counterparts, in
    // `packages/axum-http-server/tests/server/v1/contract/for_all_config_modes/receiving_an_announce_request.rs`,
    // are `should_return_no_peers_but_the_swarm_counts_when_numwant_is_zero` and
    // `should_fail_when_the_numwant_param_is_invalid`.

    #[tokio::test]
    async fn it_should_return_no_peers_but_the_swarm_counts_when_the_client_wants_zero_peers() {
        logging::setup();

        // Arrange
        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;
        let first_client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();
        let second_client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();
        let tx_id = TransactionId::new(123);
        let first_connection_id = send_connection_request(tx_id, &first_client).await;
        let second_connection_id = send_connection_request(tx_id, &second_client).await;
        let info_hash = random_info_hash();
        assert_send_and_get_announce(tx_id, first_connection_id, info_hash, &first_client).await;

        // Act
        let response = send_and_get_announce_wanting(tx_id, second_connection_id, info_hash, &second_client, 0).await;

        // Assert
        let Response::AnnounceIpv4(announce_response) = response else {
            panic!("expected an IPv4 announce response, got {response:?}");
        };
        assert_eq!(announce_response.peers, []);
        assert_eq!(announce_response.fixed.seeders.0.get(), 2);
        assert_eq!(announce_response.fixed.leechers.0.get(), 0);

        env.stop().await;
    }

    #[tokio::test]
    async fn it_should_return_the_other_peers_when_the_client_wants_the_default_number_of_peers() {
        logging::setup();

        // Arrange
        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;
        let first_client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();
        let second_client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();
        let tx_id = TransactionId::new(123);
        let first_connection_id = send_connection_request(tx_id, &first_client).await;
        let second_connection_id = send_connection_request(tx_id, &second_client).await;
        let info_hash = random_info_hash();
        assert_send_and_get_announce(tx_id, first_connection_id, info_hash, &first_client).await;

        // Act: -1 is the BEP 15 default
        let response = send_and_get_announce_wanting(tx_id, second_connection_id, info_hash, &second_client, -1).await;

        // Assert
        let Response::AnnounceIpv4(announce_response) = response else {
            panic!("expected an IPv4 announce response, got {response:?}");
        };
        assert_eq!(announce_response.peers.len(), 1);

        env.stop().await;
    }

    #[tokio::test]
    async fn it_should_reject_a_number_of_peers_wanted_below_the_default_sentinel_with_a_message_that_names_the_field_and_holds_no_source_path()
     {
        logging::setup();

        // Arrange
        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;
        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();
        let tx_id = TransactionId::new(123);
        let connection_id = send_connection_request(tx_id, &client).await;

        for num_want in [-2, i32::MIN] {
            // Act
            let response = send_and_get_announce_wanting(tx_id, connection_id, random_info_hash(), &client, num_want).await;

            // Assert
            let message = get_error_response_message(&response)
                .unwrap_or_else(|| panic!("expected an error response for num_want {num_want}, got {response:?}"));
            assert_names_no_source_path(&message);
            assert!(
                message.starts_with("Invalid announce request:")
                    && message.contains("num_want")
                    && message.contains(&num_want.to_string()),
                "{message:?}"
            );
        }

        env.stop().await;
    }

    #[tokio::test]
    async fn should_reject_a_torrent_that_is_not_whitelisted_with_a_message_that_holds_no_source_path() {
        logging::setup();

        let cfg = configuration::ephemeral_listed();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;
        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT)
            .await
            .expect("UDP client should connect to the ephemeral tracker");
        let tx_id = TransactionId::new(123);
        let c_id = send_connection_request(tx_id, &client).await;
        let info_hash = random_info_hash();

        let response = send_and_get_announce(tx_id, c_id, info_hash, &client).await;

        let message = get_error_response_message(&response).expect("an error response");
        assert_names_no_source_path(&message);
        assert!(
            message == format!("The torrent {info_hash} is not whitelisted on this tracker"),
            "{message:?}"
        );

        env.stop().await;
    }

    #[tokio::test]
    async fn should_tell_the_client_to_send_a_new_connect_request_and_no_clock_value_when_the_connection_id_is_wrong() {
        logging::setup();

        // Arrange
        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;
        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT)
            .await
            .expect("UDP client should connect to the ephemeral tracker");
        let tx_id = TransactionId::new(123);
        let c_id = send_connection_request(tx_id, &client).await;
        let wrong_connection_id = ConnectionId(c_id.0.get().wrapping_add(255).into());

        // Act
        let response = send_and_get_announce(tx_id, wrong_connection_id, random_info_hash(), &client).await;

        // Assert
        assert_eq!(
            get_error_response_message(&response).expect("an error response"),
            "Invalid or expired connection id: send a new connect request"
        );

        env.stop().await;
    }

    #[tokio::test]
    async fn should_return_many_announce_response() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;

        let client = match UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await {
            Ok(udp_tracker_client) => udp_tracker_client,
            Err(err) => panic!("{err}"),
        };

        let tx_id = TransactionId::new(123);

        let c_id = send_connection_request(tx_id, &client).await;

        let info_hash = random_info_hash();

        for x in 0..1000 {
            tracing::info!("req no: {x}");
            assert_send_and_get_announce(tx_id, c_id, info_hash, &client).await;
        }

        env.stop().await;
    }

    #[tokio::test]
    async fn should_ban_the_client_ip_if_it_sends_more_than_10_requests_with_a_cookie_value_not_normal() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;
        let ban_service = env.container.udp_tracker_core_container.ban_service.clone();

        let client = match UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await {
            Ok(udp_tracker_client) => udp_tracker_client,
            Err(err) => panic!("{err}"),
        };

        let udp_banned_ips_total_before = ban_service.read().await.get_banned_ips_total();

        // The eleven first requests should be fine

        let invalid_connection_id = ConnectionId::new(0); // Zero is one of the not normal values.

        let info_hash = random_info_hash();

        for x in 0..=10 {
            tracing::info!("req no: {x}");

            let tx_id = random_transaction_id();

            send_and_get_announce(tx_id, invalid_connection_id, info_hash, &client).await;

            let transaction_id = tx_id.0.to_string();

            assert!(
                logs_contains_a_line_with(&["WARN", "UDP TRACKER", &transaction_id]),
                "Expected logs to contain: WARN ... UDP TRACKER ... transaction_id={transaction_id}"
            );
        }

        // The twelfth request should be banned (timeout error)

        let tx_id = random_transaction_id();

        let announce_request = build_sample_announce_request(
            tx_id,
            invalid_connection_id,
            client.client.socket.local_addr().unwrap().port(),
            info_hash,
        );

        let udp_requests_banned_before = env
            .container
            .udp_tracker_server_container
            .stats_repository
            .read_metrics(Metrics::udp_requests_banned_total)
            .await;

        // This should return a timeout error
        match client.send(announce_request.into()).await {
            Ok(_) => (),
            Err(err) => panic!("{err}"),
        }

        assert!(client.receive().await.is_err());

        let udp_requests_banned_after = env
            .container
            .udp_tracker_server_container
            .stats_repository
            .read_metrics(Metrics::udp_requests_banned_total)
            .await;
        let udp_banned_ips_total_after = ban_service.read().await.get_banned_ips_total();

        // UDP counter for banned requests should be increased by 1
        assert_eq!(udp_requests_banned_after, udp_requests_banned_before + 1);

        // UDP counter for banned IPs should be increased by 1
        assert_eq!(udp_banned_ips_total_after, udp_banned_ips_total_before + 1);

        env.stop().await;
    }
}

mod receiving_an_scrape_request {
    use std::sync::Arc;

    use torrust_tracker_client::udp::client::UdpTrackerClient;
    use torrust_tracker_test_helpers::{configuration, logging};
    use torrust_tracker_udp_protocol::{ConnectionId, InfoHash, ScrapeRequest, TransactionId};

    use super::DEFAULT_UDP_TIMEOUT;
    use crate::server::asserts::is_scrape_response;
    use crate::server::contract::send_connection_request;

    #[tokio::test]
    async fn should_return_a_scrape_response() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;

        let client = match UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await {
            Ok(udp_tracker_client) => udp_tracker_client,
            Err(err) => panic!("{err}"),
        };

        let connection_id = send_connection_request(TransactionId::new(123), &client).await;

        // Send scrape request

        // Full scrapes are not allowed you need to pass an array of info hashes otherwise
        // it will return "bad request" error with empty vector

        let empty_info_hash = vec![InfoHash([0u8; 20])];

        let scrape_request = ScrapeRequest {
            connection_id: ConnectionId(connection_id.0),
            transaction_id: TransactionId::new(123i32),
            info_hashes: empty_info_hash,
        };

        match client.send(scrape_request.into()).await {
            Ok(_) => (),
            Err(err) => panic!("{err}"),
        }

        let response = match client.receive().await {
            Ok(response) => response,
            Err(err) => panic!("{err}"),
        };

        assert!(is_scrape_response(&response));

        env.stop().await;
    }

    /// End-to-end UDP contract: 74 info hashes per scrape, because no more fit
    /// in one packet. The receive buffer and the parser cap both truncate here;
    /// the `handle_packet` unit test isolates the parser cap. See
    /// `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`.
    ///
    /// Linux and macOS only: they cut a datagram larger than the receive buffer to the buffer.
    /// Windows refuses it (`WSAEMSGSIZE`) and the server drops it, so no reply comes. That case is
    /// covered by the `platform_windows` tests.
    #[cfg(not(windows))]
    #[tokio::test]
    async fn should_return_only_the_first_74_torrent_stats_when_the_request_has_75_info_hashes() {
        // Imported here: the test is not compiled on Windows, where nothing else in this module uses it.
        use torrust_tracker_udp_protocol::Response;

        logging::setup();

        // Arrange
        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;
        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT)
            .await
            .expect("UDP client should connect to the ephemeral tracker");
        let connection_id = send_connection_request(TransactionId::new(123), &client).await;
        let scrape_request = ScrapeRequest {
            connection_id: ConnectionId(connection_id.0),
            transaction_id: TransactionId::new(123i32),
            info_hashes: (0..75u8).map(|index| InfoHash([index; 20])).collect(),
        };

        // Act
        client
            .send(scrape_request.into())
            .await
            .expect("UDP client should send the scrape request");
        let response = client
            .receive()
            .await
            .expect("UDP tracker should respond to the scrape request");

        // Assert
        match response {
            Response::Scrape(scrape_response) => assert_eq!(scrape_response.torrent_stats.len(), 74),
            other => panic!("expected a scrape response, got {other:?}"),
        }

        env.stop().await;
    }
}

mod using_ipv6_v6only {
    use std::net::{IpAddr, Ipv6Addr, SocketAddr};
    use std::sync::Arc;

    use torrust_tracker_client::udp::client::UdpTrackerClient;
    use torrust_tracker_test_helpers::{configuration, logging};
    use torrust_tracker_udp_protocol::{ConnectRequest, TransactionId};

    use super::DEFAULT_UDP_TIMEOUT;
    use crate::server::asserts::is_connect_response;

    #[tokio::test]
    async fn should_accept_ipv6_connections_with_ipv6_v6only_enabled() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let mut udp_tracker_config = cfg.udp_trackers.unwrap()[0].clone();
        udp_tracker_config.bind_address = SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0);
        udp_tracker_config.network.ipv6_v6only = true;
        let udp_tracker_config = Arc::new(udp_tracker_config);
        let env = torrust_tracker_udp_server::testing::environment::Started::new(&core_config, &udp_tracker_config).await;

        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();

        let connect_request = ConnectRequest {
            transaction_id: TransactionId::new(123),
        };

        client.send(connect_request.into()).await.unwrap();

        let response = client.receive().await.unwrap();

        assert!(is_connect_response(&response, TransactionId::new(123)));

        env.stop().await;
    }
}

/// Tests for the disabled connection ID validation policy.
///
/// When `connection_id_validation = "disabled"`, announce and scrape requests
/// succeed even with arbitrary/invalid connection IDs. Connect requests still
/// issue valid connection IDs. The IP-ban enforcement is also disabled.
///
/// See ADR-20260727000000 (events are objective facts) and
/// issue #1136 for the full rationale.
mod using_disabled_connection_id_validation {
    use std::sync::Arc;

    use torrust_peer_id::PeerId;
    use torrust_tracker_client::udp::client::UdpTrackerClient;
    use torrust_tracker_test_helpers::{configuration, logging};
    use torrust_tracker_udp_core::ConnectionIdValidationPolicy;
    use torrust_tracker_udp_protocol::{
        AnnounceActionPlaceholder, AnnounceEvent, AnnounceRequest, ConnectRequest, ConnectionId, InfoHash, NumberOfBytes,
        NumberOfPeers, PeerKey, Port, ScrapeRequest, TransactionId,
    };

    use super::DEFAULT_UDP_TIMEOUT;
    use crate::common::fixtures::random_info_hash;
    use crate::server::asserts::is_connect_response;

    #[tokio::test]
    async fn connect_still_issues_a_valid_connection_id() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Unstarted::new(&core_config, &udp_tracker_config)
            .await
            .with_connection_id_validation(ConnectionIdValidationPolicy::Disabled)
            .start()
            .await;

        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();

        let connect_request = ConnectRequest {
            transaction_id: TransactionId::new(123),
        };

        client.send(connect_request.into()).await.unwrap();
        let response = client.receive().await.unwrap();

        assert!(is_connect_response(&response, TransactionId::new(123)));

        env.stop().await;
    }

    #[tokio::test]
    async fn announce_succeeds_with_an_arbitrary_connection_id() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Unstarted::new(&core_config, &udp_tracker_config)
            .await
            .with_connection_id_validation(ConnectionIdValidationPolicy::Disabled)
            .start()
            .await;

        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();

        let info_hash = random_info_hash();

        // An arbitrary connection ID that would fail strict validation (zero
        // is a "not normal" value that triggers a cookie error).
        let invalid_connection_id = ConnectionId::new(0);

        let announce_request = AnnounceRequest {
            connection_id: invalid_connection_id,
            action_placeholder: AnnounceActionPlaceholder::default(),
            transaction_id: TransactionId::new(1),
            info_hash: InfoHash(info_hash.0),
            peer_id: PeerId([255u8; 20]),
            bytes_downloaded: NumberOfBytes(0i64.into()),
            bytes_uploaded: NumberOfBytes(0i64.into()),
            bytes_left: NumberOfBytes(0i64.into()),
            event: AnnounceEvent::Started.into(),
            ip_address: std::net::Ipv4Addr::UNSPECIFIED.into(),
            key: PeerKey::new(0i32),
            peers_wanted: NumberOfPeers(1i32.into()),
            port: Port(client.client.socket.local_addr().unwrap().port().into()),
        };

        client.send(announce_request.into()).await.unwrap();

        let response = client.receive().await.unwrap();

        assert!(
            crate::server::asserts::is_ipv4_announce_response(&response),
            "announce should succeed with a valid announce response even with an invalid connection ID when validation is disabled"
        );

        env.stop().await;
    }

    #[tokio::test]
    async fn scrape_succeeds_with_an_arbitrary_connection_id() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Unstarted::new(&core_config, &udp_tracker_config)
            .await
            .with_connection_id_validation(ConnectionIdValidationPolicy::Disabled)
            .start()
            .await;

        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();

        // An arbitrary connection ID that would fail strict validation.
        let invalid_connection_id = ConnectionId::new(0);

        let empty_info_hash = vec![InfoHash([0u8; 20])];

        let scrape_request = ScrapeRequest {
            connection_id: invalid_connection_id,
            transaction_id: TransactionId::new(1),
            info_hashes: empty_info_hash,
        };

        client.send(scrape_request.into()).await.unwrap();

        let response = client.receive().await.unwrap();

        assert!(
            crate::server::asserts::is_scrape_response(&response),
            "scrape should succeed with a valid scrape response even with an invalid connection ID when validation is disabled"
        );

        env.stop().await;
    }

    #[tokio::test]
    async fn many_invalid_connection_ids_do_not_cause_ban_in_disabled_mode() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let udp_tracker_config = Arc::new(cfg.udp_trackers.unwrap()[0].clone());
        let env = torrust_tracker_udp_server::testing::environment::Unstarted::new(&core_config, &udp_tracker_config)
            .await
            .with_connection_id_validation(ConnectionIdValidationPolicy::Disabled)
            .start()
            .await;

        let client = UdpTrackerClient::new(env.bind_address(), DEFAULT_UDP_TIMEOUT).await.unwrap();

        // Send more than the ban threshold (10) of invalid connection IDs.
        // In strict mode this would trigger a ban on request 12; in disabled mode
        // enforcement is skipped and requests should all succeed without timeout.
        let invalid_connection_id = ConnectionId::new(0);
        let info_hash = random_info_hash();

        for x in 0i32..=15 {
            tracing::info!("req no: {x}");

            let tx_id = TransactionId::new(x);

            let announce_request = AnnounceRequest {
                connection_id: invalid_connection_id,
                action_placeholder: AnnounceActionPlaceholder::default(),
                transaction_id: tx_id,
                info_hash: InfoHash(info_hash.0),
                peer_id: PeerId([255u8; 20]),
                bytes_downloaded: NumberOfBytes(0i64.into()),
                bytes_uploaded: NumberOfBytes(0i64.into()),
                bytes_left: NumberOfBytes(0i64.into()),
                event: AnnounceEvent::Started.into(),
                ip_address: std::net::Ipv4Addr::UNSPECIFIED.into(),
                key: PeerKey::new(0i32),
                peers_wanted: NumberOfPeers(1i32.into()),
                port: Port(client.client.socket.local_addr().unwrap().port().into()),
            };

            client.send(announce_request.into()).await.unwrap();

            let response = client.receive().await;

            assert!(
                response.is_ok(),
                "request {x} should not time out even after exceeding ban threshold — ban enforcement is disabled"
            );
        }

        env.stop().await;
    }
}

mod publishing_the_banned_ips_total {
    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::Arc;
    use std::time::Duration;

    use tokio::time::{Instant, sleep};
    use torrust_tracker_client::udp::client::UdpTrackerClient;
    use torrust_tracker_configuration::v3_0_0::udp_tracker_server::{ConnectionIdValidationPolicy, UdpTrackerServer};
    use torrust_tracker_test_helpers::configuration;
    use torrust_tracker_udp_protocol::{ConnectionId, TransactionId};
    use torrust_tracker_udp_server::statistics::metrics::Metrics;
    use torrust_tracker_udp_server::testing::environment::Started;

    use super::DEFAULT_UDP_TIMEOUT;
    use super::receiving_an_announce_request::send_and_get_announce;
    use crate::common::fixtures::random_info_hash;

    const CONNECTION_ID_ERROR_LIMIT: u32 = 2;

    /// The test client binds to `0.0.0.0` and sends to the tracker on the
    /// loopback interface, so the tracker sees it as `127.0.0.1`.
    const CLIENT_IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

    const EVENT_PROCESSING_DEADLINE: Duration = Duration::from_secs(5);

    async fn start_tracker_with_connection_id_validation(connection_id_validation: ConnectionIdValidationPolicy) -> Started {
        let configuration = configuration::ephemeral();
        let core_config = Arc::new(configuration.core.clone());
        let udp_tracker_config = Arc::new(
            configuration
                .udp_trackers
                .expect("UDP test configuration should include a tracker")[0]
                .clone(),
        );
        let udp_tracker_server_config = UdpTrackerServer {
            max_connection_id_errors_per_ip: CONNECTION_ID_ERROR_LIMIT,
            connection_id_validation,
            ..UdpTrackerServer::default()
        };

        Started::new_with_udp_tracker_server_config(&core_config, &udp_tracker_config, &udp_tracker_server_config).await
    }

    /// Sends `count` announces with an invalid connection ID and waits until
    /// the banning listener has recorded every one of them.
    ///
    /// The listener handles events one at a time and publishes the gauge after
    /// each one, so when it has recorded `count` errors the gauge already holds
    /// the value published for the previous error at least.
    async fn send_invalid_connection_ids(tracker: &Started, client: &UdpTrackerClient, count: u32) {
        let invalid_connection_id = ConnectionId::new(0);

        for request_number in 0..count {
            let transaction_id = TransactionId::new(i32::try_from(request_number).expect("request number should fit in i32"));
            send_and_get_announce(transaction_id, invalid_connection_id, random_info_hash(), client).await;
        }

        let deadline = Instant::now() + EVENT_PROCESSING_DEADLINE;
        loop {
            let recorded_errors = tracker
                .container
                .udp_tracker_core_container
                .ban_service
                .read()
                .await
                .get_count(&CLIENT_IP);

            if recorded_errors == Some(count) {
                return;
            }

            assert!(
                Instant::now() < deadline,
                "the banning listener recorded {recorded_errors:?} connection ID errors for {CLIENT_IP} \
                 within {EVENT_PROCESSING_DEADLINE:?}, expected {count}"
            );

            sleep(Duration::from_millis(10)).await;
        }
    }

    async fn published_banned_ips_total(tracker: &Started) -> u64 {
        tracker
            .container
            .udp_tracker_server_container
            .stats_repository
            .read_metrics(Metrics::udp_banned_ips_total)
            .await
    }

    /// Waits until the published banned-IPs total equals `expected`, returning
    /// the last value read when the deadline passes.
    async fn published_banned_ips_total_once_it_reaches(tracker: &Started, expected: u64) -> u64 {
        let deadline = Instant::now() + EVENT_PROCESSING_DEADLINE;
        loop {
            let total = published_banned_ips_total(tracker).await;

            if total == expected || Instant::now() >= deadline {
                return total;
            }

            sleep(Duration::from_millis(10)).await;
        }
    }

    mod with_strict_connection_id_validation {
        use torrust_tracker_client::udp::client::UdpTrackerClient;
        use torrust_tracker_configuration::v3_0_0::udp_tracker_server::ConnectionIdValidationPolicy;
        use torrust_tracker_test_helpers::logging;

        use super::{
            CONNECTION_ID_ERROR_LIMIT, DEFAULT_UDP_TIMEOUT, EVENT_PROCESSING_DEADLINE, published_banned_ips_total,
            published_banned_ips_total_once_it_reaches, send_invalid_connection_ids, start_tracker_with_connection_id_validation,
        };

        #[tokio::test]
        async fn should_not_publish_a_client_as_banned_before_it_exceeds_the_connection_id_error_limit() {
            logging::setup();

            // Arrange
            let tracker = start_tracker_with_connection_id_validation(ConnectionIdValidationPolicy::Strict).await;
            let client = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
                .await
                .expect("the UDP tracker client should bind");

            // Act
            send_invalid_connection_ids(&tracker, &client, CONNECTION_ID_ERROR_LIMIT).await;

            // Assert
            assert_eq!(
                published_banned_ips_total(&tracker).await,
                0,
                "published banned IPs total after {CONNECTION_ID_ERROR_LIMIT} invalid connection IDs from one client \
                 with a limit of {CONNECTION_ID_ERROR_LIMIT} (strict validation)"
            );

            tracker.stop().await;
        }

        #[tokio::test]
        async fn should_publish_a_client_as_banned_once_it_exceeds_the_connection_id_error_limit() {
            logging::setup();

            // Arrange
            let tracker = start_tracker_with_connection_id_validation(ConnectionIdValidationPolicy::Strict).await;
            let client = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
                .await
                .expect("the UDP tracker client should bind");

            // Act
            send_invalid_connection_ids(&tracker, &client, CONNECTION_ID_ERROR_LIMIT + 1).await;

            // Assert
            assert_eq!(
                published_banned_ips_total_once_it_reaches(&tracker, 1).await,
                1,
                "published banned IPs total within {EVENT_PROCESSING_DEADLINE:?} after {} invalid connection IDs \
                 from one client with a limit of {CONNECTION_ID_ERROR_LIMIT} (strict validation)",
                CONNECTION_ID_ERROR_LIMIT + 1
            );

            tracker.stop().await;
        }
    }

    mod with_disabled_connection_id_validation {
        use torrust_tracker_client::udp::client::UdpTrackerClient;
        use torrust_tracker_configuration::v3_0_0::udp_tracker_server::ConnectionIdValidationPolicy;
        use torrust_tracker_test_helpers::logging;

        use super::{
            CONNECTION_ID_ERROR_LIMIT, DEFAULT_UDP_TIMEOUT, EVENT_PROCESSING_DEADLINE, published_banned_ips_total,
            published_banned_ips_total_once_it_reaches, send_invalid_connection_ids, start_tracker_with_connection_id_validation,
        };

        #[tokio::test]
        async fn should_not_publish_a_client_as_banned_before_it_exceeds_the_connection_id_error_limit() {
            logging::setup();

            // Arrange
            let tracker = start_tracker_with_connection_id_validation(ConnectionIdValidationPolicy::Disabled).await;
            let client = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
                .await
                .expect("the UDP tracker client should bind");

            // Act
            send_invalid_connection_ids(&tracker, &client, CONNECTION_ID_ERROR_LIMIT).await;

            // Assert
            assert_eq!(
                published_banned_ips_total(&tracker).await,
                0,
                "published banned IPs total after {CONNECTION_ID_ERROR_LIMIT} invalid connection IDs from one client \
                 with a limit of {CONNECTION_ID_ERROR_LIMIT} (disabled validation)"
            );

            tracker.stop().await;
        }

        #[tokio::test]
        async fn should_publish_a_client_that_exceeds_the_connection_id_error_limit_as_would_be_banned() {
            logging::setup();

            // Arrange
            let tracker = start_tracker_with_connection_id_validation(ConnectionIdValidationPolicy::Disabled).await;
            let client = UdpTrackerClient::new(tracker.bind_address(), DEFAULT_UDP_TIMEOUT)
                .await
                .expect("the UDP tracker client should bind");

            // Act
            send_invalid_connection_ids(&tracker, &client, CONNECTION_ID_ERROR_LIMIT + 1).await;

            // Assert
            assert_eq!(
                published_banned_ips_total_once_it_reaches(&tracker, 1).await,
                1,
                "published banned IPs total within {EVENT_PROCESSING_DEADLINE:?} after {} invalid connection IDs \
                 from one client with a limit of {CONNECTION_ID_ERROR_LIMIT} (disabled validation: not enforced)",
                CONNECTION_ID_ERROR_LIMIT + 1
            );

            tracker.stop().await;
        }
    }
}

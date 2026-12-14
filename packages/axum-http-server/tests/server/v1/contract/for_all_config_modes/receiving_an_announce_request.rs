// Announce request documentation:
//
// BEP 03. The BitTorrent Protocol Specification
// https://www.bittorrent.org/beps/bep_0003.html
//
// BEP 23. Tracker Returns Compact Peer Lists
// https://www.bittorrent.org/beps/bep_0023.html
//
// Vuze (bittorrent client) docs:
// https://wiki.vuze.com/w/Announce

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use reqwest::{Response, StatusCode};
use tokio::net::TcpListener;
use torrust_info_hash::InfoHash;
use torrust_peer_id::PeerId;
use torrust_tracker_axum_http_server::testing::environment::Started;
use torrust_tracker_client::http::client::Client;
use torrust_tracker_http_core::statistics::metrics::Metrics;
use torrust_tracker_http_protocol::percent_encoding::percent_encode_byte_array;
use torrust_tracker_http_protocol::v1::requests::announce::{AnnounceBuilder, Compact};
use torrust_tracker_http_protocol::v1::responses::announce::deserialization::{
    CompactPeer, CompactPeerList, DeserializedNormal, DictionaryPeer,
};
use torrust_tracker_primitives::peer::fixture::PeerBuilder;
use torrust_tracker_primitives::{AnnounceEvent, PeerId as DomainPeerId};
use torrust_tracker_test_helpers::{configuration, logging};

use crate::common::fixtures::invalid_info_hashes;
use crate::server::asserts::{
    assert_announce_response, assert_bad_announce_request_error_response, assert_cannot_parse_query_param_error_response,
    assert_compact_announce_response, assert_failure_reason_contains, assert_invalid_request_error_response,
    assert_is_announce_response, assert_missing_query_params_for_announce_request_error_response,
};

#[tokio::test]
async fn it_should_start_and_stop() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;
    env.stop().await;
}

#[tokio::test]
async fn should_respond_if_only_the_mandatory_fields_are_provided() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    // Build a URL with only mandatory fields (info_hash, peer_id, port)
    let params = format!(
        "info_hash={}&peer_id={}&port={}",
        percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes()),
        percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0),
        AnnounceBuilder::default().query().port,
    );

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .get(&format!("announce?{params}"))
        .await
        .unwrap();

    assert_is_announce_response(response).await;

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_url_query_component_is_empty() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .get("announce")
        .await
        .unwrap();

    assert_missing_query_params_for_announce_request_error_response(response).await;

    env.stop().await;
}

#[tokio::test]
async fn it_should_return_a_failure_response_for_a_non_empty_peer_ip_when_overrides_are_disabled() {
    // Arrange
    logging::setup();
    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;
    let announce = AnnounceBuilder::default().with_ip("192.0.2.1".parse().unwrap()).query();

    // Act
    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(&announce)
        .await
        .unwrap();

    // Assert
    let response_body = String::from_utf8(response.bytes().await.unwrap().to_vec()).unwrap();
    assert!(response_body.contains("Client-supplied peer IPs are disabled"));
    env.stop().await;
}

#[tokio::test]
async fn it_should_return_a_failure_response_for_an_empty_peer_ip_when_overrides_are_enabled() {
    // Arrange
    logging::setup();
    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let mut http_tracker_config = cfg.http_trackers.unwrap()[0].clone();
    http_tracker_config.use_ip_from_query_string = true;
    let env = Started::new(&core_config, &Arc::new(http_tracker_config)).await;
    let required_parameters = format!(
        "info_hash={}&peer_id={}&port={}",
        percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes()),
        percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0),
        AnnounceBuilder::default().query().port,
    );

    // Act
    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .get(&format!("announce?{required_parameters}&ip="))
        .await
        .unwrap();

    // Assert
    let response_body = String::from_utf8(response.bytes().await.unwrap().to_vec()).unwrap();
    assert!(response_body.contains("The announce ip parameter must be an IPv4 or IPv6 literal"));
    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_url_query_parameters_are_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let invalid_query_param = "a=b=c";

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .get(&format!("announce?{invalid_query_param}"))
        .await
        .unwrap();

    assert_cannot_parse_query_param_error_response(response, "malformed query param a=b=c").await;

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_a_mandatory_field_is_missing() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    // Without `info_hash` param
    let params = format!(
        "peer_id={}&port={}",
        percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0),
        AnnounceBuilder::default().query().port,
    );

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .get(&format!("announce?{params}"))
        .await
        .unwrap();

    assert_bad_announce_request_error_response(response, "missing param info_hash").await;

    // Without `peer_id` param
    let params = format!(
        "info_hash={}&port={}",
        percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes()),
        AnnounceBuilder::default().query().port,
    );

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .get(&format!("announce?{params}"))
        .await
        .unwrap();

    assert_bad_announce_request_error_response(response, "missing param peer_id").await;

    // Without `port` param
    let params = format!(
        "info_hash={}&peer_id={}",
        percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes()),
        percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0),
    );

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .get(&format!("announce?{params}"))
        .await
        .unwrap();

    assert_bad_announce_request_error_response(response, "missing param port").await;

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_info_hash_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    for invalid_value in &invalid_info_hashes() {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&event=started&compact=0",
            invalid_value,
            percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0),
            AnnounceBuilder::default().query().port,
            "192.168.1.88",
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_invalid_request_error_response(response).await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_reject_an_invalid_peer_ip_parameter() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let url = format!(
        "announce?info_hash={}&peer_id={}&port={}&ip={}&event=started&compact=0",
        percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes()),
        percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0),
        AnnounceBuilder::default().query().port,
        "invalid_ip",
    );

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .get(&url)
        .await
        .unwrap();

    let response_body = String::from_utf8(response.bytes().await.unwrap().to_vec()).unwrap();
    assert!(response_body.contains("The announce ip parameter must be an IPv4 or IPv6 literal"));

    env.stop().await;
}

#[tokio::test]
async fn it_should_return_distinct_failure_reasons_for_non_literal_peer_ip_parameters() {
    // Arrange
    logging::setup();
    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;
    let required_parameters = format!(
        "info_hash={}&peer_id={}&port={}",
        percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes()),
        percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0),
        AnnounceBuilder::default().query().port,
    );

    // Act / Assert
    for (ip, expected_failure_reason) in [
        ("", "The announce ip parameter must be an IPv4 or IPv6 literal"),
        ("localhost", "DNS names are not supported for the announce ip parameter"),
        ("tracker", "DNS names are not supported for the announce ip parameter"),
        ("example.com", "DNS names are not supported for the announce ip parameter"),
        ("999.999.999.999", "The announce ip parameter must be an IPv4 or IPv6 literal"),
        (
            "%ZZ",
            "Invalid announce request: malformed percent encoding or invalid UTF-8 for ip",
        ),
    ] {
        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&format!("announce?{required_parameters}&ip={ip}"))
            .await
            .unwrap();

        let response_body = String::from_utf8(response.bytes().await.unwrap().to_vec()).unwrap();
        assert!(response_body.contains(expected_failure_reason), "ip={ip}");
    }

    env.stop().await;
}

/// A malformed percent escape is refused, as the `ip` parameter already does, instead of being passed through as
/// literal bytes that file the peer under a different info-hash (see the spec of issue #3198).
#[tokio::test]
async fn it_should_refuse_a_malformed_percent_escape_in_the_info_hash_or_the_peer_id() {
    // Arrange
    logging::setup();
    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;
    let valid_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let valid_peer_id = percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0);

    // Act / Assert
    for (raw_query, expected_failure_reason) in [
        (
            format!("info_hash=%zzaaaaaaaaaaaaaaaaa&peer_id={valid_peer_id}&port=17548"),
            "Invalid announce request: invalid param value %zzaaaaaaaaaaaaaaaaa for info_hash: a '%' must be followed by two hexadecimal digits",
        ),
        (
            format!("info_hash={valid_info_hash}&peer_id=aaaaaaaaaaaaaaaaaaa%&port=17548"),
            "Invalid announce request: invalid param value aaaaaaaaaaaaaaaaaaa% for peer_id: a '%' must be followed by two hexadecimal digits",
        ),
    ] {
        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&format!("announce?{raw_query}"))
            .await
            .unwrap();

        assert_failure_reason_contains(response, expected_failure_reason).await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_downloaded_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let default_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let default_peer_id = percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0);
    let default_port = AnnounceBuilder::default().query().port;

    let invalid_values = ["-1", "1.1", "a"];

    for invalid_value in invalid_values {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&downloaded={}&event=started&compact=0",
            default_info_hash, default_peer_id, default_port, "192.168.1.88", invalid_value,
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_bad_announce_request_error_response(response, "invalid param value").await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_uploaded_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let default_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let default_peer_id = percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0);
    let default_port = AnnounceBuilder::default().query().port;

    let invalid_values = ["-1", "1.1", "a"];

    for invalid_value in invalid_values {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&uploaded={}&event=started&compact=0",
            default_info_hash, default_peer_id, default_port, "192.168.1.88", invalid_value,
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_bad_announce_request_error_response(response, "invalid param value").await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_peer_id_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let default_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let default_port = AnnounceBuilder::default().query().port;

    let invalid_values = [
        "0",
        "-1",
        "1.1",
        "a",
        "-qB0000000000000000",   // 19 bytes
        "-qB000000000000000000", // 21 bytes
    ];

    for invalid_value in invalid_values {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&event=started&compact=0",
            default_info_hash, invalid_value, default_port, "192.168.1.88",
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_bad_announce_request_error_response(response, "invalid param value").await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_port_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let default_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let default_peer_id = percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0);

    let invalid_values = ["-1", "1.1", "a"];

    for invalid_value in invalid_values {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&event=started&compact=0",
            default_info_hash, default_peer_id, invalid_value, "192.168.1.88",
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_bad_announce_request_error_response(response, "invalid param value").await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_left_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let default_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let default_peer_id = percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0);
    let default_port = AnnounceBuilder::default().query().port;

    let invalid_values = ["-1", "1.1", "a"];

    for invalid_value in invalid_values {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&left={}&event=started&compact=0",
            default_info_hash, default_peer_id, default_port, "192.168.1.88", invalid_value,
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_bad_announce_request_error_response(response, "invalid param value").await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_event_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let default_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let default_peer_id = percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0);
    let default_port = AnnounceBuilder::default().query().port;

    let invalid_values = [
        "0",
        "-1",
        "1.1",
        "a",
        "Started",   // It should be lowercase to be valid: `started`
        "Stopped",   // It should be lowercase to be valid: `stopped`
        "Completed", // It should be lowercase to be valid: `completed`
    ];

    for invalid_value in invalid_values {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&event={}&compact=0",
            default_info_hash, default_peer_id, default_port, "192.168.1.88", invalid_value,
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_bad_announce_request_error_response(response, "invalid param value").await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_treat_an_empty_event_value_and_the_word_empty_as_an_announce_without_the_event_key() {
    // BEP 3: `empty` "is the same as not being present". Issue #3187.
    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237
    let mut replies = vec![];

    for event_param in ["", "&event=", "&event=empty"] {
        logging::setup();

        let cfg = configuration::ephemeral_public();
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&left=1&compact=0{event_param}",
            percent_encode_byte_array(&info_hash.bytes()),
            percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0),
            AnnounceBuilder::default().query().port,
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK, "event param {event_param:?}");
        let body = response.bytes().await.unwrap();
        replies.push(body);

        let peers = env
            .container
            .tracker_core_container
            .in_memory_torrent_repository
            .get_torrent_peers(&info_hash, usize::MAX)
            .await;
        assert_eq!(peers.len(), 1, "event param {event_param:?}");
        assert_eq!(peers[0].event, AnnounceEvent::None, "event param {event_param:?}");

        env.stop().await;
    }

    assert_eq!(
        replies[0], replies[1],
        "`event=` must get the reply of an announce without the key"
    );
    assert_eq!(
        replies[0], replies[2],
        "`event=empty` must get the reply of an announce without the key"
    );
}

#[tokio::test]
async fn should_fail_when_the_compact_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let default_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let default_peer_id = percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0);
    let default_port = AnnounceBuilder::default().query().port;

    let invalid_values = ["-1", "1.1", "a"];

    for invalid_value in invalid_values {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&event=started&compact={}",
            default_info_hash, default_peer_id, default_port, "192.168.1.88", invalid_value,
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_bad_announce_request_error_response(response, "invalid param value").await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_fail_when_the_numwant_param_is_invalid() {
    logging::setup();

    let cfg = configuration::ephemeral();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let default_info_hash = percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes());
    let default_peer_id = percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0);
    let default_port = AnnounceBuilder::default().query().port;

    // Number of peers wanted, issue #3173 (decision D4): `numwant` is parsed as an unsigned 32-bit integer, so every
    // negative value is refused, `-1` included. The UDP counterpart accepts `-1` as the BEP 15 default and refuses the
    // values below it: see `receiving_an_announce_request` in `packages/udp-server/tests/server/contract.rs`.
    let invalid_values = ["-1", "-2", "-2147483648", "1.1", "a", "4294967296"];

    for invalid_value in invalid_values {
        let url = format!(
            "announce?info_hash={}&peer_id={}&port={}&ip={}&event=started&compact=0&numwant={}",
            default_info_hash, default_peer_id, default_port, "192.168.1.88", invalid_value,
        );

        let response = Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(&url)
            .await
            .unwrap();

        assert_bad_announce_request_error_response(response, "invalid param value").await;
    }

    env.stop().await;
}

#[tokio::test]
async fn should_return_no_peers_if_the_announced_peer_is_the_first_one() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(
            &AnnounceBuilder::default()
                .with_info_hash(&InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap()) // DevSkim: ignore DS173237
                .query(),
        )
        .await
        .unwrap();

    let announce_policy = env.container.tracker_core_container.core_config.announce_policy;

    assert_announce_response(
        response,
        &DeserializedNormal {
            complete: 1, // the peer for this test
            incomplete: 0,
            interval: announce_policy.interval.get(),
            min_interval: announce_policy.interval_min.get(),
            peers: vec![],
        },
    )
    .await;

    env.stop().await;
}

#[tokio::test]
async fn should_accept_a_number_of_bytes_left_above_the_largest_signed_64_bit_value() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    // One above `i64::MAX`: refused with an overflow error before issue #2850.
    let left = 9_223_372_036_854_775_808;

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(
            &AnnounceBuilder::default()
                .with_info_hash(&InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap()) // DevSkim: ignore DS173237
                .with_left(left)
                .query(),
        )
        .await
        .unwrap();

    let announce_policy = env.container.tracker_core_container.core_config.announce_policy;

    assert_announce_response(
        response,
        &DeserializedNormal {
            complete: 0,
            incomplete: 1, // the peer for this test, a leecher
            interval: announce_policy.interval.get(),
            min_interval: announce_policy.interval_min.get(),
            peers: vec![],
        },
    )
    .await;

    env.stop().await;
}

#[tokio::test]
async fn should_return_the_list_of_previously_announced_peers() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237

    // Peer 1
    let previously_announced_peer = PeerBuilder::default()
        .with_peer_id(&DomainPeerId(*b"-qB00000000000000001"))
        .build();

    // Add the Peer 1
    env.add_torrent_peer(&info_hash, &previously_announced_peer).await;

    // Announce the new Peer 2. This new peer is non included on the response peer list
    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(
            &AnnounceBuilder::default()
                .with_info_hash(&info_hash)
                .with_peer_id(&PeerId(*b"-qB00000000000000002"))
                .query(),
        )
        .await
        .unwrap();

    let announce_policy = env.container.tracker_core_container.core_config.announce_policy;

    // It should only contain the previously announced peer
    assert_announce_response(
        response,
        &DeserializedNormal {
            complete: 2,
            incomplete: 0,
            interval: announce_policy.interval.get(),
            min_interval: announce_policy.interval_min.get(),
            peers: vec![DictionaryPeer {
                peer_id: previously_announced_peer.peer_id.as_bytes().to_vec(),
                ip: previously_announced_peer.peer_addr.ip().to_string(),
                port: previously_announced_peer.peer_addr.port(),
            }],
        },
    )
    .await;

    env.stop().await;
}

/// Number of peers wanted, issue #3173 (decision D1): zero means zero peers. The announce is still processed, so the
/// swarm counts include the announcing peer. The UDP counterpart is
/// `it_should_return_no_peers_but_the_swarm_counts_when_the_client_wants_zero_peers` in `packages/udp-server/tests/server/contract.rs`.
#[tokio::test]
async fn should_return_no_peers_but_the_swarm_counts_when_numwant_is_zero() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237

    let previously_announced_peer = PeerBuilder::default()
        .with_peer_id(&DomainPeerId(*b"-qB00000000000000001"))
        .build();
    env.add_torrent_peer(&info_hash, &previously_announced_peer).await;

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(
            &AnnounceBuilder::default()
                .with_info_hash(&info_hash)
                .with_peer_id(&PeerId(*b"-qB00000000000000002"))
                .with_numwant(0)
                .query(),
        )
        .await
        .unwrap();

    let announce_policy = env.container.tracker_core_container.core_config.announce_policy;

    assert_announce_response(
        response,
        &DeserializedNormal {
            complete: 2,
            incomplete: 0,
            interval: announce_policy.interval.get(),
            min_interval: announce_policy.interval_min.get(),
            peers: vec![],
        },
    )
    .await;

    env.stop().await;
}

#[tokio::test]
async fn should_return_the_list_of_previously_announced_peers_including_peers_using_ipv4_and_ipv6() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237

    // Announce a peer using IPV4
    let peer_using_ipv4 = PeerBuilder::default()
        .with_peer_id(&DomainPeerId(*b"-qB00000000000000001"))
        .with_peer_addr(&SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0x69, 0x69, 0x69, 0x69)), 8080))
        .build();
    env.add_torrent_peer(&info_hash, &peer_using_ipv4).await;

    // Announce a peer using IPV6
    let peer_using_ipv6 = PeerBuilder::default()
        .with_peer_id(&DomainPeerId(*b"-qB00000000000000002"))
        .with_peer_addr(&SocketAddr::new(
            IpAddr::V6(Ipv6Addr::new(0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969)),
            8080,
        ))
        .build();
    env.add_torrent_peer(&info_hash, &peer_using_ipv6).await;

    // Announce the new Peer.
    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(
            &AnnounceBuilder::default()
                .with_info_hash(&info_hash)
                .with_peer_id(&PeerId(*b"-qB00000000000000003"))
                .query(),
        )
        .await
        .unwrap();

    let announce_policy = env.container.tracker_core_container.core_config.announce_policy;

    // The newly announced peer is not included on the response peer list,
    // but all the previously announced peers should be included regardless the IP version they are using.
    assert_announce_response(
        response,
        &DeserializedNormal {
            complete: 3,
            incomplete: 0,
            interval: announce_policy.interval.get(),
            min_interval: announce_policy.interval_min.get(),
            peers: vec![
                DictionaryPeer {
                    peer_id: peer_using_ipv4.peer_id.as_bytes().to_vec(),
                    ip: peer_using_ipv4.peer_addr.ip().to_string(),
                    port: peer_using_ipv4.peer_addr.port(),
                },
                DictionaryPeer {
                    peer_id: peer_using_ipv6.peer_id.as_bytes().to_vec(),
                    ip: peer_using_ipv6.peer_addr.ip().to_string(),
                    port: peer_using_ipv6.peer_addr.port(),
                },
            ],
        },
    )
    .await;

    env.stop().await;
}

#[tokio::test]
async fn should_consider_two_peers_to_be_the_same_when_they_have_the_same_connection_socket_address_even_if_the_peer_id_is_different()
 {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237
    let peer = PeerBuilder::default().build();

    let announce_query_1 = AnnounceBuilder::default()
        .with_info_hash(&info_hash)
        .with_peer_id(&PeerId(peer.peer_id.0))
        .with_port(peer.peer_addr.port())
        .query();

    let announce_query_2 = AnnounceBuilder::default()
        .with_info_hash(&info_hash)
        .with_peer_id(&PeerId(*b"-qB00000000000000002")) // Different peer ID
        .with_port(peer.peer_addr.port())
        .query();

    // Same connection peer socket address.
    assert_eq!(announce_query_1.port, announce_query_2.port);

    // Different peer ID
    assert_ne!(announce_query_1.peer_id, announce_query_2.peer_id);

    let _response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(&announce_query_1)
        .await
        .unwrap();
    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(&announce_query_2)
        .await
        .unwrap();

    let announce_policy = env.container.tracker_core_container.core_config.announce_policy;

    // The response should contain only the first peer.
    assert_announce_response(
        response,
        &DeserializedNormal {
            complete: 1,
            incomplete: 0,
            interval: announce_policy.interval.get(),
            min_interval: announce_policy.interval_min.get(),
            peers: vec![],
        },
    )
    .await;

    env.stop().await;
}

#[tokio::test]
async fn should_return_the_compact_response() {
    logging::setup();

    // Tracker Returns Compact Peer Lists
    // https://www.bittorrent.org/beps/bep_0023.html

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237

    // Peer 1
    let previously_announced_peer = PeerBuilder::default()
        .with_peer_id(&DomainPeerId(*b"-qB00000000000000001"))
        .build();

    // Add the Peer 1
    env.add_torrent_peer(&info_hash, &previously_announced_peer).await;

    // Announce the new Peer 2 accepting compact responses
    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(
            &AnnounceBuilder::default()
                .with_info_hash(&info_hash)
                .with_peer_id(&PeerId(*b"-qB00000000000000002"))
                .with_compact(Compact::Accepted)
                .query(),
        )
        .await
        .unwrap();

    let expected_response = torrust_tracker_http_protocol::v1::responses::announce::deserialization::DeserializedCompactParsed {
        complete: 2,
        incomplete: 0,
        interval: 120,
        min_interval: 120,
        peers: CompactPeerList::new([CompactPeer::new(&previously_announced_peer.peer_addr)].to_vec()),
    };

    assert_compact_announce_response(response, &expected_response).await;

    env.stop().await;
}

#[tokio::test]
async fn should_return_both_ipv4_and_ipv6_peers_in_the_compact_response() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237

    let ipv4_peer = PeerBuilder::default()
        .with_peer_id(&DomainPeerId(*b"-qB00000000000000001"))
        .with_peer_addr(&SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0x69, 0x69, 0x69, 0x69)), 8080))
        .build();
    let ipv6_peer = PeerBuilder::default()
        .with_peer_id(&DomainPeerId(*b"-qB00000000000000002"))
        .with_peer_addr(&SocketAddr::new(
            IpAddr::V6(Ipv6Addr::new(0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969, 0x6969)),
            8081,
        ))
        .build();

    env.add_torrent_peer(&info_hash, &ipv4_peer).await;
    env.add_torrent_peer(&info_hash, &ipv6_peer).await;

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(
            &AnnounceBuilder::default()
                .with_info_hash(&info_hash)
                .with_peer_id(&PeerId(*b"-qB00000000000000003"))
                .with_compact(Compact::Accepted)
                .query(),
        )
        .await
        .unwrap();

    let expected_response = torrust_tracker_http_protocol::v1::responses::announce::deserialization::DeserializedCompactParsed {
        complete: 3,
        incomplete: 0,
        interval: 120,
        min_interval: 120,
        peers: CompactPeerList::new(vec![
            CompactPeer::new(&ipv4_peer.peer_addr),
            CompactPeer::new(&ipv6_peer.peer_addr),
        ]),
    };

    assert_compact_announce_response(response, &expected_response).await;

    env.stop().await;
}

#[tokio::test]
async fn should_return_the_compact_response_by_default() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237

    // Peer 1
    let previously_announced_peer = PeerBuilder::default()
        .with_peer_id(&DomainPeerId(*b"-qB00000000000000001"))
        .build();

    // Add the Peer 1
    env.add_torrent_peer(&info_hash, &previously_announced_peer).await;

    // Announce the new Peer 2 without passing the "compact" param
    // By default it should respond with the compact peer list
    // https://www.bittorrent.org/beps/bep_0023.html
    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(
            &AnnounceBuilder::default()
                .with_info_hash(&info_hash)
                .with_peer_id(&PeerId(*b"-qB00000000000000002"))
                .without_compact()
                .query(),
        )
        .await
        .unwrap();

    assert!(is_a_compact_announce_response(response).await);

    env.stop().await;
}

async fn is_a_compact_announce_response(response: Response) -> bool {
    let bytes = response.bytes().await.unwrap();
    let compact_announce = serde_bencode::from_bytes::<
        torrust_tracker_http_protocol::v1::responses::announce::deserialization::DeserializedCompact,
    >(&bytes);
    compact_announce.is_ok()
}

#[tokio::test]
async fn should_increase_the_number_of_tcp4_announce_requests_handled_in_statistics() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(&AnnounceBuilder::default().query())
        .await
        .unwrap();

    let tcp4_announces_handled = env
        .container
        .http_tracker_core_container
        .stats_repository
        .read_metrics(Metrics::tcp4_announces_handled)
        .await;

    assert_eq!(tcp4_announces_handled, 1);

    env.stop().await;
}

#[tokio::test]
async fn should_increase_the_number_of_tcp6_announce_requests_handled_in_statistics() {
    logging::setup();

    if TcpListener::bind(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 0, 0, 0))
        .await
        .is_err()
    {
        return; // we cannot bind to a ipv6 socket, so we will skip this test
    }

    let cfg = configuration::ephemeral_ipv6();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    Client::bind(env.base_url(), Duration::from_secs(5), IpAddr::from_str("::1").unwrap())
        .unwrap()
        .announce(&AnnounceBuilder::default().query())
        .await
        .unwrap();

    let tcp6_announces_handled = env
        .container
        .http_tracker_core_container
        .stats_repository
        .read_metrics(Metrics::tcp6_announces_handled)
        .await;

    assert_eq!(tcp6_announces_handled, 1);

    env.stop().await;
}

#[tokio::test]
async fn should_reject_a_valid_ipv6_peer_ip_when_overrides_are_disabled() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let response = Client::new(env.base_url(), Duration::from_secs(5))
        .unwrap()
        .announce(&AnnounceBuilder::default().with_ip(IpAddr::V6(Ipv6Addr::LOCALHOST)).query())
        .await
        .unwrap();

    let response_body = String::from_utf8(response.bytes().await.unwrap().to_vec()).unwrap();
    assert!(response_body.contains("Client-supplied peer IPs are disabled"));

    env.stop().await;
}

#[tokio::test]
async fn should_reject_a_valid_ipv4_peer_ip_when_overrides_are_disabled() {
    logging::setup();

    let cfg = configuration::ephemeral_public();
    let core_config = Arc::new(cfg.core.clone());
    let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
    let env = Started::new(&core_config, &http_tracker_config).await;

    let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237
    let announce_query = AnnounceBuilder::default()
        .with_info_hash(&info_hash)
        .with_ip(IpAddr::from_str("2.2.2.2").unwrap())
        .query();

    {
        let client = Client::new(env.base_url(), Duration::from_secs(5)).unwrap();
        let response = client.announce(&announce_query).await.unwrap();
        let response_body = String::from_utf8(response.bytes().await.unwrap().to_vec()).unwrap();

        assert!(response_body.contains("Client-supplied peer IPs are disabled"));
    }

    env.stop().await;
}

mod when_the_ip_parameter_is_not_accepted {
    use super::*;

    // TODO(#1980, #1987): Add `when_the_ip_parameter_is_accepted` after schema
    // v3.0.0 becomes runtime-active. Cover query-IP precedence over `external_ip`
    // for loopback clients, absent/empty fallback to `external_ip`, and the
    // remaining enabled-policy HTTP contract scenarios.

    #[tokio::test]
    async fn a_loopback_ipv4_client_uses_the_external_ip_when_ip_is_absent() {
        logging::setup();

        /*  We assume that both the client and tracker share the same public IP.

            client     <-> tracker                      <-> Internet
            127.0.0.1      external_ip = "2.137.87.41"
        */
        let cfg = configuration::ephemeral_with_external_ip(IpAddr::from_str("2.137.87.41").unwrap());
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237
        let loopback_ip = IpAddr::from_str("127.0.0.1").unwrap();
        let client_ip = loopback_ip;

        let announce_query = AnnounceBuilder::default().with_info_hash(&info_hash).query();

        {
            let client = Client::bind(env.base_url(), Duration::from_secs(5), client_ip).unwrap();
            let status = client.announce(&announce_query).await.unwrap().status();

            assert_eq!(status, StatusCode::OK);
        }

        let peers = env
            .container
            .tracker_core_container
            .in_memory_torrent_repository
            .get_torrent_peers(&info_hash, usize::MAX)
            .await;
        let peer_addr = peers[0].peer_addr;

        let ext_ip: IpAddr = http_tracker_config.network.external_ip.unwrap().into();
        assert_eq!(peer_addr.ip(), ext_ip);

        env.stop().await;
    }

    #[tokio::test]
    async fn a_loopback_ipv6_client_uses_the_external_ip_when_ip_is_absent() {
        logging::setup();

        if TcpListener::bind(SocketAddrV6::new(Ipv6Addr::LOCALHOST, 0, 0, 0))
            .await
            .is_err()
        {
            return; // the environment does not support IPv6 loopback connections
        }

        /* We assume that both the client and tracker share the same public IP.

           client     <-> tracker                                                  <-> Internet
           ::1            external_ip = "2345:0425:2CA1:0000:0000:0567:5673:23b5"
        */

        let mut cfg =
            configuration::ephemeral_with_external_ip(IpAddr::from_str("2345:0425:2CA1:0000:0000:0567:5673:23b5").unwrap());
        cfg.http_trackers
            .as_mut()
            .expect("test configuration should contain an HTTP tracker")[0]
            .bind_address = SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0);
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237
        let loopback_ip = IpAddr::V6(Ipv6Addr::LOCALHOST);
        let client_ip = loopback_ip;

        let announce_query = AnnounceBuilder::default().with_info_hash(&info_hash).query();

        {
            let client = Client::bind(env.base_url(), Duration::from_secs(5), client_ip).unwrap();
            let status = client.announce(&announce_query).await.unwrap().status();

            assert_eq!(status, StatusCode::OK);
        }

        let peers = env
            .container
            .tracker_core_container
            .in_memory_torrent_repository
            .get_torrent_peers(&info_hash, usize::MAX)
            .await;
        let peer_addr = peers[0].peer_addr;

        let ext_ip: IpAddr = http_tracker_config.network.external_ip.unwrap().into();
        assert_eq!(peer_addr.ip(), ext_ip);

        env.stop().await;
    }

    #[tokio::test]
    async fn a_reverse_proxy_client_uses_the_x_forwarded_for_ip_when_ip_is_absent() {
        logging::setup();

        /*
        client          <-> http proxy                       <-> tracker                   <-> Internet
        ip:                 header:                              config:                       peer addr:
        145.254.214.256     X-Forwarded-For = 145.254.214.256    on_reverse_proxy = true       145.254.214.256
        */

        let cfg = configuration::ephemeral_with_reverse_proxy();
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let info_hash = InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(); // DevSkim: ignore DS173237

        let announce_query = AnnounceBuilder::default().with_info_hash(&info_hash).query();

        {
            let client = Client::new(env.base_url(), Duration::from_secs(5)).unwrap();
            let status = client
                .announce_with_header(
                    &announce_query,
                    "X-Forwarded-For",
                    "203.0.113.195,2001:db8:85a3:8d3:1319:8a2e:370:7348,150.172.238.178",
                )
                .await
                .unwrap()
                .status();

            assert_eq!(status, StatusCode::OK);
        }

        let peers = env
            .container
            .tracker_core_container
            .in_memory_torrent_repository
            .get_torrent_peers(&info_hash, usize::MAX)
            .await;
        let peer_addr = peers[0].peer_addr;

        assert_eq!(peer_addr.ip(), IpAddr::from_str("150.172.238.178").unwrap());

        env.stop().await;
    }
}

mod when_a_scalar_param_is_repeated {
    use std::sync::Arc;
    use std::time::Duration;

    use torrust_tracker_axum_http_server::testing::environment::Started;
    use torrust_tracker_client::http::client::Client;
    use torrust_tracker_http_protocol::percent_encoding::percent_encode_byte_array;
    use torrust_tracker_http_protocol::v1::requests::announce::AnnounceBuilder;
    use torrust_tracker_http_protocol::v1::responses::announce::deserialization::DeserializedNormal;
    use torrust_tracker_test_helpers::{configuration, logging};

    use crate::server::asserts::{
        assert_announce_response, assert_bad_announce_request_error_response, assert_is_announce_response,
    };

    const OTHER_INFO_HASH: &str = "%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA";

    async fn get(env: &Started, url: &str) -> reqwest::Response {
        Client::new(env.base_url(), Duration::from_secs(5))
            .unwrap()
            .get(url)
            .await
            .unwrap()
    }

    fn default_info_hash() -> String {
        percent_encode_byte_array(&AnnounceBuilder::default().query().info_hash.bytes())
    }

    fn default_peer_id() -> String {
        percent_encode_byte_array(&AnnounceBuilder::default().query().peer_id.0)
    }

    #[tokio::test]
    async fn it_should_refuse_a_repeated_port_with_a_failure_reason_that_names_it() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let response = get(
            &env,
            &format!(
                "announce?info_hash={}&peer_id={}&port=1111&port=2222",
                default_info_hash(),
                default_peer_id()
            ),
        )
        .await;

        assert_bad_announce_request_error_response(response, "param port is repeated").await;

        env.stop().await;
    }

    #[tokio::test]
    async fn it_should_refuse_a_repeated_port_even_when_the_values_are_identical() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let response = get(
            &env,
            &format!(
                "announce?info_hash={}&peer_id={}&port=1111&port=1111",
                default_info_hash(),
                default_peer_id()
            ),
        )
        .await;

        assert_bad_announce_request_error_response(response, "param port is repeated").await;

        env.stop().await;
    }

    #[tokio::test]
    async fn it_should_refuse_a_repeated_info_hash_and_register_the_peer_under_neither_hash() {
        logging::setup();

        let cfg = configuration::ephemeral_public();
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let refused = get(
            &env,
            &format!(
                "announce?info_hash={}&info_hash={OTHER_INFO_HASH}&peer_id={}&port=1111&left=100",
                default_info_hash(),
                default_peer_id()
            ),
        )
        .await;

        assert_bad_announce_request_error_response(refused, "param info_hash is repeated").await;

        // A later announce of another peer for the first hash sees an empty swarm.
        let other_peer = "-qB00000000000000002";
        let accepted = get(
            &env,
            &format!(
                "announce?info_hash={}&peer_id={other_peer}&port=2222&left=100&compact=0",
                default_info_hash()
            ),
        )
        .await;

        let announce_policy = env.container.tracker_core_container.core_config.announce_policy;
        assert_announce_response(
            accepted,
            &DeserializedNormal {
                complete: 0,
                incomplete: 1, // only the second peer
                interval: announce_policy.interval.get(),
                min_interval: announce_policy.interval_min.get(),
                peers: vec![],
            },
        )
        .await;

        env.stop().await;
    }

    #[tokio::test]
    async fn it_should_accept_an_announce_whose_params_appear_once() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let response = get(
            &env,
            &format!(
                "announce?info_hash={}&peer_id={}&port=1111",
                default_info_hash(),
                default_peer_id()
            ),
        )
        .await;

        assert_is_announce_response(response).await;

        env.stop().await;
    }

    #[tokio::test]
    async fn it_should_accept_an_unknown_param_that_appears_twice() {
        logging::setup();

        let cfg = configuration::ephemeral();
        let core_config = Arc::new(cfg.core.clone());
        let http_tracker_config = Arc::new(cfg.http_trackers.unwrap()[0].clone());
        let env = Started::new(&core_config, &http_tracker_config).await;

        let response = get(
            &env,
            &format!(
                "announce?info_hash={}&peer_id={}&port=1111&foo=1&foo=2",
                default_info_hash(),
                default_peer_id()
            ),
        )
        .await;

        assert_is_announce_response(response).await;

        env.stop().await;
    }
}

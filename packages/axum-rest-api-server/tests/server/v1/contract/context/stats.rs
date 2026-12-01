use std::str::FromStr;

use torrust_info_hash::InfoHash;
use torrust_tracker_axum_rest_api_server::testing::environment::Started;
use torrust_tracker_primitives::peer::fixture::PeerBuilder;
use torrust_tracker_rest_api_client::common::http::{Query, QueryParam};
use torrust_tracker_rest_api_client::v1::client::{ApiHttpClient, headers_with_request_id};
use torrust_tracker_rest_api_protocol::v1::context::stats::resources::stats::Stats;
use torrust_tracker_test_helpers::logging::logs_contains_a_line_with;
use torrust_tracker_test_helpers::{configuration, logging};
use uuid::Uuid;

use crate::server::connection_info::{connection_with_invalid_token, connection_with_no_token};
use crate::server::v1::asserts::{assert_stats, assert_token_not_valid, assert_unauthorized};

#[tokio::test]
async fn should_allow_getting_tracker_statistics() {
    logging::setup();

    let env = Started::new(&configuration::ephemeral().into()).await;

    env.add_torrent_peer(
        &InfoHash::from_str("9e0217d0fa71c87332cd8bf9dbeabcb2c2cf3c4d").unwrap(), // DevSkim: ignore DS173237
        &PeerBuilder::default().into(),
    )
    .await;

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(env.get_connection_info())
        .unwrap()
        .get_tracker_statistics(Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_stats(
        response,
        Stats {
            torrents: 1,
            seeders: 1,
            completed: 0,
            completed_in_session: 0,
            completed_persisted: 0,
            completed_persisted_enabled: false,
            leechers: 0,
            // TCP
            tcp4_connections_handled: 0,
            tcp4_announces_handled: 0,
            tcp4_scrapes_handled: 0,
            tcp6_connections_handled: 0,
            tcp6_announces_handled: 0,
            tcp6_scrapes_handled: 0,
            // UDP
            udp_requests_discarded: 0,
            udp_requests_aborted: 0,
            udp_requests_banned: 0,
            udp_banned_ips_total: 0,
            udp_avg_connect_processing_time_ns: 0,
            udp_avg_announce_processing_time_ns: 0,
            udp_avg_scrape_processing_time_ns: 0,
            // UDPv4
            udp4_requests: 0,
            udp4_connections_handled: 0,
            udp4_announces_handled: 0,
            udp4_scrapes_handled: 0,
            udp4_responses: 0,
            udp4_errors_handled: 0,
            // UDPv6
            udp6_requests: 0,
            udp6_connections_handled: 0,
            udp6_announces_handled: 0,
            udp6_scrapes_handled: 0,
            udp6_responses: 0,
            udp6_errors_handled: 0,
        },
    )
    .await;

    env.stop().await;
}

#[tokio::test]
async fn should_expose_completed_download_availability_and_omit_the_persisted_metric_when_disabled() {
    // Arrange
    logging::setup();
    let mut configuration = configuration::ephemeral();
    configuration.core.database = None;
    let env = Started::new(&configuration.into()).await;
    let connection = env.get_connection_info();
    let client = ApiHttpClient::new(connection).unwrap();

    // Act
    let stats = client
        .get_request_with_query("stats", Query::default(), None)
        .await
        .unwrap()
        .json::<Stats>()
        .await
        .unwrap();
    let metrics = client
        .get_request_with_query("metrics", Query::params(vec![QueryParam::new("format", "prometheus")]), None)
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    // Assert
    assert_eq!(stats.completed_persisted, 0);
    assert!(!stats.completed_persisted_enabled);
    assert_metric_is_exported(&metrics, "tracker_core_persistent_torrents_downloads_total");
    assert_metric_is_exported(&metrics, "tracker_core_in_session_torrents_downloads_total");
    assert_metric_is_not_exported(&metrics, "tracker_core_persisted_torrents_downloads_total");

    env.stop().await;
}

#[tokio::test]
async fn should_expose_an_enabled_zero_value_persisted_metric() {
    // Arrange
    logging::setup();
    let (mut configuration, _database_guard) = configuration::ephemeral_with_sqlite_database();
    configuration.core.tracker_policy.persistent_torrent_completed_stat = true;
    let env = Started::new(&configuration.into()).await;
    let connection = env.get_connection_info();
    let client = ApiHttpClient::new(connection).unwrap();

    // Act
    let stats = client
        .get_request_with_query("stats", Query::default(), None)
        .await
        .unwrap()
        .json::<Stats>()
        .await
        .unwrap();
    let metrics = client
        .get_request_with_query("metrics", Query::params(vec![QueryParam::new("format", "prometheus")]), None)
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    // Assert
    assert_eq!(stats.completed_persisted, 0);
    assert!(stats.completed_persisted_enabled);
    assert_metric_is_exported(&metrics, "tracker_core_persisted_torrents_downloads_total");

    env.stop().await;
}

fn assert_metric_is_exported(metrics: &str, metric_name: &str) {
    assert!(
        metrics.lines().any(|line| line.starts_with(&format!("{metric_name} "))),
        "Expected metric {metric_name} to be exported"
    );
}

fn assert_metric_is_not_exported(metrics: &str, metric_name: &str) {
    assert!(
        !metrics.lines().any(|line| line.starts_with(&format!("{metric_name} "))),
        "Expected metric {metric_name} not to be exported"
    );
}

#[tokio::test]
async fn should_not_allow_getting_tracker_statistics_for_unauthenticated_users() {
    logging::setup();

    let env = Started::new(&configuration::ephemeral().into()).await;

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(connection_with_invalid_token(env.get_connection_info().origin))
        .unwrap()
        .get_tracker_statistics(Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_token_not_valid(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    let request_id = Uuid::new_v4();

    let response = ApiHttpClient::new(connection_with_no_token(env.get_connection_info().origin))
        .unwrap()
        .get_tracker_statistics(Some(headers_with_request_id(request_id)))
        .await
        .unwrap();

    assert_unauthorized(response).await;

    assert!(
        logs_contains_a_line_with(&["ERROR", "API", &format!("{request_id}")]),
        "Expected logs to contain: ERROR ... API ... request_id={request_id}"
    );

    env.stop().await;
}

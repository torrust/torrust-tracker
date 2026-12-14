//! Scrape protocol parity integration test (#3163).
//!
//! The HTTP and the UDP tracker limit the info hashes of one scrape at
//! different numbers: 100 on HTTP (a policy limit) and 74 on UDP (the
//! conventional reading of BEP 15). Up to the lower number the same request
//! must get the same answer on both protocols (rule 7, protocol parity, of
//! `docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md`).
//!
//! This binary starts one HTTP and one UDP tracker on the same core, announces
//! a peer to two torrents, and scrapes the same info hashes over both
//! protocols. The counts are literals so that changing a limit fails here.
//! The counters in the answers are small: the test does not cover a counter
//! above `i32::MAX`, which UDP reports as `i32::MAX` and HTTP in full.
//!
//! ```text
//! cargo test --test scrape-protocol-parity
//! ```
#[path = "../common/mod.rs"]
mod common;
// issue: #3163

use std::net::SocketAddr;

use torrust_tracker_lib::container::AppContainer;
use torrust_tracker_primitives::swarm_metadata::SwarmMetadata;
use url::Url;

const HTTP_AND_UDP_TRACKER_CONFIG: &str = r#"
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
    bind_address = "127.0.0.1:0"
    tracker_usage_statistics = false

    [[udp_trackers]]
    bind_address = "127.0.0.1:0"
    tracker_usage_statistics = false

    [health_check_api]
    bind_address = "127.0.0.1:0"
"#;

const PEER_ID: [u8; 20] = *b"-qB00000000000000001";
const PEER_PORT: u16 = 16881;

#[tokio::test]
async fn it_should_answer_the_same_scrape_in_the_same_way_over_http_and_udp() {
    // Arrange
    let fixture = common::TrackerApplicationFixture::start(HTTP_AND_UDP_TRACKER_CONFIG).await;
    let http_tracker_url = http_tracker_url(fixture.app_container()).await;
    let udp_tracker_addr = udp_tracker_addr(fixture.app_container()).await;
    let info_hashes = distinct_info_hashes(74);
    // The first and the last torrent have a peer, so an answer that drops or
    // reorders entries cannot pass as a list of zeros.
    common::http_announce(&http_tracker_url, &info_hashes[0], &PEER_ID, PEER_PORT).await;
    common::http_announce(&http_tracker_url, &info_hashes[73], &PEER_ID, PEER_PORT).await;

    // Act and Assert
    it_should_return_the_same_stats_over_http_and_udp_for_1_info_hash(&http_tracker_url, udp_tracker_addr, &info_hashes[..1])
        .await;
    it_should_return_the_same_stats_over_http_and_udp_for_74_info_hashes(&http_tracker_url, udp_tracker_addr, &info_hashes).await;

    fixture.shutdown().await;
}

async fn it_should_return_the_same_stats_over_http_and_udp_for_1_info_hash(
    http_tracker_url: &Url,
    udp_tracker_addr: SocketAddr,
    info_hashes: &[[u8; 20]],
) {
    // Act
    let http_scrape = common::http_scrape(http_tracker_url, info_hashes).await;
    let udp_scrape = common::udp_scrape(udp_tracker_addr, info_hashes).await;

    // Assert
    // `http_scrape` panics when a requested info hash is missing, so only the
    // UDP answer needs a count.
    assert_eq!(udp_scrape.len(), 1, "UDP scrape of 1 info hash should return 1 entry");
    assert_ne!(http_scrape[0], SwarmMetadata::zeroed(), "the torrent has a peer");
    assert_eq!(
        http_scrape, udp_scrape,
        "HTTP and UDP should answer a scrape of 1 info hash alike"
    );
}

async fn it_should_return_the_same_stats_over_http_and_udp_for_74_info_hashes(
    http_tracker_url: &Url,
    udp_tracker_addr: SocketAddr,
    info_hashes: &[[u8; 20]],
) {
    // Act
    let http_scrape = common::http_scrape(http_tracker_url, info_hashes).await;
    let udp_scrape = common::udp_scrape(udp_tracker_addr, info_hashes).await;

    // Assert
    // `http_scrape` panics when a requested info hash is missing, so only the
    // UDP answer needs a count.
    assert_eq!(udp_scrape.len(), 74, "UDP scrape of 74 info hashes should return 74 entries");
    assert_ne!(http_scrape[0], SwarmMetadata::zeroed(), "the first torrent has a peer");
    assert_ne!(http_scrape[73], SwarmMetadata::zeroed(), "the last torrent has a peer");
    assert_eq!(
        http_scrape, udp_scrape,
        "HTTP and UDP should answer a scrape of 74 info hashes alike"
    );
}

fn distinct_info_hashes(count: u8) -> Vec<[u8; 20]> {
    (0..count)
        .map(|index| {
            let mut info_hash = [0x5a; 20];
            info_hash[0] = index;
            info_hash
        })
        .collect()
}

async fn http_tracker_url(app_container: &AppContainer) -> Url {
    common::http_tracker_urls(app_container)
        .await
        .into_iter()
        .next()
        .expect("expected one HTTP tracker")
}

async fn udp_tracker_addr(app_container: &AppContainer) -> SocketAddr {
    let url = common::udp_tracker_urls(app_container)
        .await
        .into_iter()
        .next()
        .expect("expected one UDP tracker");
    common::udp_socket_addr(&url)
}

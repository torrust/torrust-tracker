//! Aggregate statistics integration test — fixed-port multi-instance scenarios.
//!
//! This binary starts a tracker with two HTTP and two UDP listeners on distinct
//! fixed ports. Each protocol has one metrics-disabled and one metrics-enabled
//! listener; aggregate statistics must count only the enabled listener.
//!
//! The ports are fixed on purpose: this binary covers listeners on configured
//! non-zero ports, which the port-zero binaries do not. A fixed port on
//! `0.0.0.0` would collide with a second run of this binary on the same
//! machine (several checkouts running the suite at once), so each run binds
//! the four ports on its own random loopback address `127.a.b.c` instead. Two
//! runs then use the same ports on different addresses, which do not conflict.
//! The test plays the other run itself: before the tracker starts it holds the
//! same four ports on a second loopback address, so a return to `0.0.0.0`
//! fails the test with `AddrInUse`.
//!
//! macOS and the BSDs configure only `127.0.0.1`, so the test runs on Linux
//! only; Windows is skipped conservatively.
//!
//! ```text
//! cargo test --test metrics-fixed-ports
//! ```
#[path = "../common/mod.rs"]
mod common;

use std::net::{Ipv4Addr, SocketAddr, TcpListener, UdpSocket};

use torrust_clock::clock;
use torrust_tracker_test_helpers::random;
use url::Url;

/// This code needs to be copied into each crate.
/// Working version, for production.
#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) type CurrentClock = clock::Working;

/// Stopped version, for testing.
#[cfg(test)]
#[allow(dead_code)]
pub(crate) type CurrentClock = clock::Stopped;

/// Configuration: two HTTP and two UDP listeners on distinct fixed ports of the
/// `{FIXED_PORTS_IP}` address, with the first listener for each protocol
/// metrics-disabled.
const FIXED_PORT_CONFIG: &str = r#"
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
    bind_address = "{FIXED_PORTS_IP}:17091"
    tracker_usage_statistics = false

    [[http_trackers]]
    bind_address = "{FIXED_PORTS_IP}:17092"
    tracker_usage_statistics = true

    [[udp_trackers]]
    bind_address = "{FIXED_PORTS_IP}:17093"
    tracker_usage_statistics = false

    [[udp_trackers]]
    bind_address = "{FIXED_PORTS_IP}:17094"
    tracker_usage_statistics = true

    [http_api]
    bind_address = "127.0.0.1:0"

    [http_api.access_tokens]
    admin = "MyAccessToken"

    [health_check_api]
    bind_address = "127.0.0.2:0"
"#;

/// Returns the fixed-port configuration with its listeners on `fixed_ports_ip`.
fn fixed_port_config(fixed_ports_ip: Ipv4Addr) -> String {
    FIXED_PORT_CONFIG.replace("{FIXED_PORTS_IP}", &fixed_ports_ip.to_string())
}

/// The fixed ports as another run of this binary holds them: the same four
/// ports, on that run's own loopback address.
///
/// The sockets stay bound until the value is dropped.
struct AnotherRunOnTheSameFixedPorts {
    _http_listeners: [TcpListener; 2],
    _udp_sockets: [UdpSocket; 2],
}

impl AnotherRunOnTheSameFixedPorts {
    /// Binds the four fixed ports on a random loopback address other than
    /// `fixed_ports_ip`.
    fn holding_them_on_an_address_other_than(fixed_ports_ip: Ipv4Addr) -> Self {
        let other_run_ip = loop {
            let candidate = random::loopback_ipv4();
            if candidate != fixed_ports_ip {
                break candidate;
            }
        };

        Self {
            _http_listeners: [17091, 17092]
                .map(|port| TcpListener::bind((other_run_ip, port)).expect("the other run should bind its HTTP port")),
            _udp_sockets: [17093, 17094]
                .map(|port| UdpSocket::bind((other_run_ip, port)).expect("the other run should bind its UDP port")),
        }
    }
}

/// Returns the socket addresses of the listener URLs, in ascending order.
fn listener_addresses(urls: &[Url]) -> Vec<SocketAddr> {
    let mut addresses: Vec<SocketAddr> = urls
        .iter()
        .map(|url| {
            let ip = url
                .host_str()
                .expect("listener URL should have a host")
                .parse()
                .expect("listener URL host should be an IP address");
            SocketAddr::new(ip, url.port().expect("listener URL should have a port"))
        })
        .collect();
    addresses.sort();
    addresses
}

#[tokio::test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs the Linux 127.0.0.0/8 loopback range, see #2906")]
async fn it_should_apply_metrics_policy_to_fixed_port_tracker_instances() {
    // Arrange
    let fixed_ports_ip = random::loopback_ipv4();
    let _another_run = AnotherRunOnTheSameFixedPorts::holding_them_on_an_address_other_than(fixed_ports_ip);
    let fixture = common::TrackerApplicationFixture::start(&fixed_port_config(fixed_ports_ip)).await;
    let app_container = fixture.app_container();

    // Act
    it_should_listen_on_the_configured_fixed_ports(app_container, fixed_ports_ip).await;
    it_should_aggregate_http_announces_only_from_metrics_enabled_listener(app_container).await;
    it_should_aggregate_udp_events_only_from_metrics_enabled_listener(app_container).await;

    // Assert
    fixture.shutdown().await;
}

/// The four listeners are on the configured fixed ports of the run's address,
/// not on ports the operating system chose.
async fn it_should_listen_on_the_configured_fixed_ports(
    app_container: &std::sync::Arc<torrust_tracker_lib::container::AppContainer>,
    fixed_ports_ip: Ipv4Addr,
) {
    // Act
    let http_addresses = listener_addresses(&common::http_tracker_urls(app_container).await);
    let udp_addresses = listener_addresses(&common::udp_tracker_urls(app_container).await);

    // Assert
    assert_eq!(
        http_addresses,
        [
            SocketAddr::from((fixed_ports_ip, 17091)),
            SocketAddr::from((fixed_ports_ip, 17092))
        ]
    );
    assert_eq!(
        udp_addresses,
        [
            SocketAddr::from((fixed_ports_ip, 17093)),
            SocketAddr::from((fixed_ports_ip, 17094))
        ]
    );
}

/// Both HTTP listeners are on distinct fixed ports, but only the
/// metrics-enabled listener contributes to aggregate HTTP statistics.
async fn it_should_aggregate_http_announces_only_from_metrics_enabled_listener(
    app_container: &std::sync::Arc<torrust_tracker_lib::container::AppContainer>,
) {
    // Arrange
    let tracker_urls = common::http_tracker_urls(app_container).await;
    assert_eq!(tracker_urls.len(), 2, "expected two HTTP trackers");

    let api_url = common::http_api_url(app_container).await.expect("expected an HTTP API URL");

    let info_hash = [
        0x9c, 0x8b, 0x22, 0x13, 0xe3, 0x0b, 0xff, 0x21, 0x2b, 0x0c, 0x36, 0x0d, 0x26, 0xf9, 0xa0, 0x21, 0x31, 0x64, 0x22, 0x00,
    ];
    let peer_id = *b"-qB00000000000000001";

    // Act
    for url in &tracker_urls {
        common::http_announce(url, &info_hash, &peer_id, 17548).await;
    }

    // Assert
    let global_stats = common::get_tracker_statistics(&api_url, "MyAccessToken").await;
    assert_eq!(global_stats.tcp4_announces_handled, 1);
}

/// Both UDP listeners are on distinct fixed ports, but only the
/// metrics-enabled listener contributes to aggregate UDP statistics.
async fn it_should_aggregate_udp_events_only_from_metrics_enabled_listener(
    app_container: &std::sync::Arc<torrust_tracker_lib::container::AppContainer>,
) {
    // Arrange
    let udp_urls = common::udp_tracker_urls(app_container).await;
    assert_eq!(udp_urls.len(), 2, "expected two UDP trackers");

    let api_url = common::http_api_url(app_container).await.expect("expected an HTTP API URL");

    let info_hash = [
        0x9c, 0x8b, 0x22, 0x13, 0xe3, 0x0b, 0xff, 0x21, 0x2b, 0x0c, 0x36, 0x0d, 0x26, 0xf9, 0xa0, 0x21, 0x31, 0x64, 0x22, 0x00,
    ];
    let peer_id = *b"-qB00000000000000001";

    // Act
    for url in &udp_urls {
        let addr = common::udp_socket_addr(url);
        common::udp_announce(addr, &info_hash, &peer_id, 17548).await;
    }

    // Assert
    let global_stats = common::get_tracker_statistics(&api_url, "MyAccessToken").await;
    assert_eq!(global_stats.udp4_announces_handled, 1);
    assert_eq!(global_stats.udp4_requests, 2);
    assert_eq!(global_stats.udp4_connections_handled, 1);
    assert_eq!(global_stats.udp4_responses, 2);
    assert_eq!(global_stats.udp4_errors_handled, 0);
    assert_eq!(global_stats.udp_requests_banned, 0);
    assert_eq!(global_stats.udp_banned_ips_total, 0);
}

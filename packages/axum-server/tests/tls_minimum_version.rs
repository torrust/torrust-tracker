//! Tests for the TLS configuration that [`make_rust_tls`] builds for a listener: the ALPN
//! protocols it offers and the protocol versions it accepts (issue #3357).
//!
//! Each handshake test starts a TLS listener whose configuration comes from [`make_rust_tls`] and
//! connects to it with a client that offers chosen TLS versions. Every connection is inside an
//! absolute test deadline, so a regression fails in a bounded time. A refused handshake is an
//! error the client returns, not a timeout.
use std::net::{SocketAddr, TcpListener};
use std::sync::{Arc, Once};
use std::time::Duration;

use axum::Router;
use axum::routing::get;
use axum_server::Handle;
use camino::Utf8PathBuf;
use rstest::rstest;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::version::{TLS12, TLS13};
use rustls::{AlertDescription, ProtocolVersion, RootCertStore, SupportedProtocolVersion};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use torrust_tracker_axum_server::custom_axum_server::{self, Timeouts};
use torrust_tracker_axum_server::tls::make_rust_tls;
use torrust_tracker_configuration::v3_0_0::tls::{MinTlsVersion, TlsConfig};

const CERTIFICATE: &[u8] = include_bytes!("fixtures/https-health-check-cert.pem");

/// Absolute bound for one connection attempt.
const TEST_DEADLINE: Duration = Duration::from_secs(5);

const TLS_1_2_ONLY: &[&SupportedProtocolVersion] = &[&TLS12];
const TLS_1_3_ONLY: &[&SupportedProtocolVersion] = &[&TLS13];
const TLS_1_2_AND_1_3: &[&SupportedProtocolVersion] = &[&TLS13, &TLS12];

fn install_crypto_provider() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .expect("aws-lc-rs should be the Rustls crypto provider for the tests");
    });
}

/// The path of a fixture, relative to the package directory.
///
/// The test runner starts each test in the package directory, also when the tests run from
/// another location than the one they were built in, as the container build does. An absolute
/// path taken from `CARGO_MANIFEST_DIR` at compile time would name the build location.
fn fixture(file_name: &str) -> Utf8PathBuf {
    Utf8PathBuf::from("tests/fixtures").join(file_name)
}

/// The TLS configuration of a listener that uses the test certificate and leaves
/// `min_tls_version` out, as a configuration file without the option does.
fn default_tls_config() -> TlsConfig {
    TlsConfig {
        ssl_cert_path: fixture("https-health-check-cert.pem"),
        ssl_key_path: fixture("https-health-check-key.pem"),
        ..TlsConfig::default()
    }
}

/// The same listener configuration with `min_tls_version = "1.2"`.
fn tls_config_that_allows_tls_1_2() -> TlsConfig {
    TlsConfig {
        min_tls_version: MinTlsVersion::V1_2,
        ..default_tls_config()
    }
}

/// A running TLS listener. It shuts down when the guard is dropped, also when the test fails.
struct TestServer {
    addr: SocketAddr,
    handle: Handle<SocketAddr>,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.handle.shutdown();
    }
}

/// Starts a TLS listener with the configuration that [`make_rust_tls`] builds from `tls_config`.
async fn start(tls_config: &TlsConfig) -> TestServer {
    install_crypto_provider();

    let socket = TcpListener::bind("127.0.0.1:0").expect("the test socket should bind");
    socket.set_nonblocking(true).expect("the socket should be non-blocking");
    let addr = socket.local_addr().expect("the socket should have an address");
    let handle = Handle::new();

    let tls = make_rust_tls(tls_config).await.expect("the test certificate should load");
    let server = custom_axum_server::from_tcp_rustls_with(socket, tls, Timeouts::default())
        .expect("the TLS server should be created")
        .handle(handle.clone());
    tokio::spawn(server.serve(Router::new().route("/", get(|| async { "OK" })).into_make_service()));

    TestServer { addr, handle }
}

impl TestServer {
    /// Makes a TLS handshake with a client that offers only `versions`.
    ///
    /// Returns the negotiated version, or the error `rustls` reports to the client.
    async fn handshake(&self, versions: &[&'static SupportedProtocolVersion]) -> Result<ProtocolVersion, rustls::Error> {
        let mut roots = RootCertStore::empty();
        roots
            .add(CertificateDer::from_pem_slice(CERTIFICATE).expect("the test certificate should parse"))
            .expect("the test certificate should be a valid root");
        let config = rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
            .with_protocol_versions(versions)
            .expect("aws-lc-rs should support the protocol versions of the test")
            .with_root_certificates(roots)
            .with_no_client_auth();
        let name = ServerName::try_from("127.0.0.1").expect("an IP address is a valid server name");

        let attempt = async {
            let tcp = TcpStream::connect(self.addr).await.expect("the server should accept");
            TlsConnector::from(Arc::new(config)).connect(name, tcp).await
        };

        match timeout(TEST_DEADLINE, attempt)
            .await
            .expect("the handshake should end before the test deadline")
        {
            Ok(stream) => Ok(stream
                .get_ref()
                .1
                .protocol_version()
                .expect("a completed handshake should have a protocol version")),
            Err(io_error) => Err(io_error
                .into_inner()
                .and_then(|source| source.downcast::<rustls::Error>().ok())
                .map(|rustls_error| *rustls_error)
                .expect("a failed handshake should carry the Rustls error")),
        }
    }
}

#[tokio::test]
async fn it_should_offer_http2_and_then_http1_1_as_alpn_protocols() {
    // Arrange
    install_crypto_provider();

    // Act
    let rustls_config = make_rust_tls(&default_tls_config())
        .await
        .expect("the test certificate should load");

    // Assert
    assert_eq!(
        rustls_config.get_inner().alpn_protocols,
        vec![b"h2".to_vec(), b"http/1.1".to_vec()]
    );
}

#[tokio::test]
async fn it_should_refuse_a_tls_1_2_client_with_the_protocol_version_alert_by_default() {
    // Arrange
    let server = start(&default_tls_config()).await;

    // Act
    let outcome = server.handshake(TLS_1_2_ONLY).await;

    // Assert
    assert_eq!(outcome, Err(rustls::Error::AlertReceived(AlertDescription::ProtocolVersion)));
}

#[tokio::test]
async fn it_should_accept_a_tls_1_3_client_by_default() {
    // Arrange
    let server = start(&default_tls_config()).await;

    // Act
    let outcome = server.handshake(TLS_1_3_ONLY).await;

    // Assert
    assert_eq!(outcome, Ok(ProtocolVersion::TLSv1_3));
}

#[rstest]
#[case::a_client_that_offers_only_tls_1_2(TLS_1_2_ONLY, ProtocolVersion::TLSv1_2)]
#[case::a_client_that_offers_only_tls_1_3(TLS_1_3_ONLY, ProtocolVersion::TLSv1_3)]
#[case::a_client_that_offers_both_versions(TLS_1_2_AND_1_3, ProtocolVersion::TLSv1_3)]
#[tokio::test]
async fn it_should_negotiate_the_newest_version_the_client_offers_when_tls_1_2_is_allowed(
    #[case] client_versions: &[&'static SupportedProtocolVersion],
    #[case] expected: ProtocolVersion,
) {
    // Arrange
    let server = start(&tls_config_that_allows_tls_1_2()).await;

    // Act
    let outcome = server.handshake(client_versions).await;

    // Assert
    assert_eq!(outcome, Ok(expected));
}

//! Tests for the TLS configuration that [`make_rust_tls`] builds for a listener: the ALPN
//! protocols it offers and the protocol versions it accepts (issue #3357).
use std::sync::Once;

use camino::Utf8PathBuf;
use torrust_tracker_axum_server::tls::make_rust_tls;
use torrust_tracker_configuration::v3_0_0::tls::TlsConfig;

fn install_crypto_provider() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .expect("aws-lc-rs should be the Rustls crypto provider for the tests");
    });
}

fn fixture(file_name: &str) -> Utf8PathBuf {
    Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file_name)
}

/// The TLS configuration of a listener that uses the test certificate.
fn tls_config() -> TlsConfig {
    TlsConfig {
        ssl_cert_path: fixture("https-health-check-cert.pem"),
        ssl_key_path: fixture("https-health-check-key.pem"),
        ..TlsConfig::default()
    }
}

#[tokio::test]
async fn it_should_offer_http2_and_then_http1_1_as_alpn_protocols() {
    // Arrange
    install_crypto_provider();

    // Act
    let rustls_config = make_rust_tls(&tls_config()).await.expect("the test certificate should load");

    // Assert
    assert_eq!(
        rustls_config.get_inner().alpn_protocols,
        vec![b"h2".to_vec(), b"http/1.1".to_vec()]
    );
}

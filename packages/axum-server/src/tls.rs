// adr: docs/adrs/20261228173119_require_tls_1_3_by_default_on_the_tls_listeners.md
// issue: #3357
//! The TLS configuration of the HTTP listeners: certificate, key and accepted protocol versions.
use std::sync::Arc;

use axum_server::tls_rustls::RustlsConfig;
use rustls::version::{TLS12, TLS13};
use rustls::{ServerConfig, SupportedProtocolVersion};
use thiserror::Error;
use torrust_tracker_configuration::v3_0_0::tls::{MinTlsVersion, TlsConfig};
use tracing::instrument;

/// Error returned by the Bootstrap Process.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum Error {
    /// Enabled tls but missing config.
    #[error("TLS certificate or key file does not exist: certificate={cert}, key={key}")]
    MissingTlsConfig {
        cert: camino::Utf8PathBuf,
        key: camino::Utf8PathBuf,
    },

    /// Unable to parse tls Config.
    #[error("bad tls config: {source}")]
    BadTlsConfig {
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}

/// Loads the certificate and the key of `tls_config` and builds the TLS configuration of a listener.
///
/// The PEM files are loaded by `axum-server`, as before. The configuration it returns cannot be
/// changed afterwards, because `rustls` fixes the protocol versions when a configuration is built.
/// So this function builds a second configuration with the protocol versions that
/// `min_tls_version` allows (TLS 1.3 only by default, TLS 1.2 as well when it is `"1.2"`), and takes
/// everything else from the first one: the crypto provider, the certificate and its key, and the
/// ALPN protocols.
///
/// This is the one place where the tracker builds a `rustls` server configuration.
///
/// # Errors
///
/// Returns [`Error::MissingTlsConfig`] when the certificate or key path does
/// not exist, and [`Error::BadTlsConfig`] when loading invalid PEM files
/// fails or the crypto provider has no cipher suite for the protocol versions.
#[instrument(skip(tls_config))]
pub async fn make_rust_tls(tls_config: &TlsConfig) -> Result<RustlsConfig, Error> {
    let cert = tls_config.ssl_cert_path.clone();
    let key = tls_config.ssl_key_path.clone();

    if !cert.exists() || !key.exists() {
        return Err(Error::MissingTlsConfig { cert, key });
    }

    tracing::info!("Using https: cert path: {cert}.");
    tracing::info!("Using https: key path: {key}.");

    let base = RustlsConfig::from_pem_file(cert, key)
        .await
        .map_err(|err| Error::BadTlsConfig { source: Box::new(err) })?
        .get_inner();

    let server_config = with_protocol_versions(&base, protocol_versions(tls_config.min_tls_version))
        .map_err(|err| Error::BadTlsConfig { source: Box::new(err) })?;

    Ok(RustlsConfig::from_config(Arc::new(server_config)))
}

/// The protocol versions a listener accepts for a minimum TLS version.
fn protocol_versions(min_tls_version: MinTlsVersion) -> &'static [&'static SupportedProtocolVersion] {
    static TLS_1_3_ONLY: [&SupportedProtocolVersion; 1] = [&TLS13];
    static TLS_1_3_AND_1_2: [&SupportedProtocolVersion; 2] = [&TLS13, &TLS12];

    match min_tls_version {
        MinTlsVersion::V1_3 => &TLS_1_3_ONLY,
        MinTlsVersion::V1_2 => &TLS_1_3_AND_1_2,
    }
}

/// Builds a server configuration that equals `base` except for its protocol versions.
fn with_protocol_versions(
    base: &ServerConfig,
    versions: &[&'static SupportedProtocolVersion],
) -> Result<ServerConfig, rustls::Error> {
    let mut server_config = ServerConfig::builder_with_provider(base.crypto_provider().clone())
        .with_protocol_versions(versions)?
        .with_no_client_auth()
        .with_cert_resolver(base.cert_resolver.clone());

    // The builder leaves the ALPN protocols empty.
    server_config.alpn_protocols.clone_from(&base.alpn_protocols);

    Ok(server_config)
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::PathBuf;

    use camino::Utf8PathBuf;
    use tempfile::{Builder, NamedTempFile};
    use torrust_tracker_configuration::v3_0_0::tls::TlsConfig;

    use super::{Error, make_rust_tls};

    /// Fails when `message` contains anything that looks like a source path: a workspace path, a
    /// registry checkout, the standard library sources, or a `file.rs:line` suffix, written with
    /// either path separator. It reports a failure at the caller's line.
    ///
    /// This definition is separate because this package has no dev-dependency on
    /// `torrust-tracker-test-helpers`, and none is added.
    /// Four other definitions exist; change all five together:
    ///
    /// - `packages/test-helpers/src/assertions.rs`
    /// - `packages/http-protocol/src/test_helpers.rs`
    /// - `packages/primitives/src/peer.rs`
    /// - `packages/configuration/src/lib.rs`
    #[track_caller]
    fn assert_names_no_source_path(message: &str) {
        for fragment in [
            ".rs:",
            "packages/",
            "packages\\",
            "src/",
            "src\\",
            ".cargo/registry",
            "rustlib/src",
        ] {
            assert!(
                !message.contains(fragment),
                "the error message must not hold a source path, but it contains {fragment:?}: {message:?}"
            );
        }
    }

    /// Writes `content` to a new `<prefix><random>.pem` file in the system temporary directory.
    ///
    /// The returned guard removes the file when it is dropped, also when the test holding it fails.
    fn make_temp_file(prefix: &str, content: &str) -> NamedTempFile {
        let mut file = Builder::new()
            .prefix(prefix)
            .suffix(".pem")
            .tempfile()
            .expect("it should create a temporary test file");
        file.write_all(content.as_bytes())
            .expect("it should write the temporary test file");
        file
    }

    fn utf8_path(file: &NamedTempFile) -> Utf8PathBuf {
        Utf8PathBuf::from_path_buf(file.path().to_path_buf()).expect("temporary test file path should be UTF-8")
    }

    #[tokio::test]
    async fn it_should_error_on_bad_tls_config() {
        let cert_file = make_temp_file("bad-cert", "not a valid certificate");
        let key_file = make_temp_file("bad-key", "not a valid private key");

        let err = make_rust_tls(&TlsConfig {
            ssl_cert_path: utf8_path(&cert_file),
            ssl_key_path: utf8_path(&key_file),
            ..TlsConfig::default()
        })
        .await
        .expect_err("bad_cert_and_key_files");

        assert!(matches!(err, Error::BadTlsConfig { source: _ }));
        assert_names_no_source_path(&err.to_string());
    }

    #[test]
    fn it_should_remove_the_temporary_file_when_its_guard_is_dropped() {
        // Arrange
        let file = make_temp_file("dropped", "content");
        let path = file.path().to_path_buf();

        // Act
        drop(file);

        // Assert
        assert!(!path.exists(), "{} should have been removed", path.display());
    }

    #[test]
    fn it_should_remove_the_temporary_file_when_the_test_using_it_fails() {
        // Arrange
        let mut path: Option<PathBuf> = None;

        // Act
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let file = make_temp_file("failing-test", "content");
            path = Some(file.path().to_path_buf());
            panic!("a test that fails while it holds the file");
        }));

        // Assert
        assert!(outcome.is_err(), "the closure stands for a failing test, so it should panic");
        let path = path.expect("the file was created before the panic");
        assert!(!path.exists(), "{} should have been removed", path.display());
    }

    #[tokio::test]
    async fn it_should_error_on_missing_cert_or_key_paths() {
        let err = make_rust_tls(&TlsConfig {
            ssl_cert_path: Utf8PathBuf::from(""),
            ssl_key_path: Utf8PathBuf::from(""),
            ..TlsConfig::default()
        })
        .await
        .expect_err("missing_config");

        assert!(matches!(err, Error::MissingTlsConfig { cert: _, key: _ }));
        assert_names_no_source_path(&err.to_string());
    }
}

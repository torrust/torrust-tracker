// adr: docs/adrs/20261228173119_require_tls_1_3_by_default_on_the_tls_listeners.md
// issue: #3357
//! The startup warning of a TLS listener that accepts TLS 1.2.
//!
//! The HTTP tracker job and the REST API job log the warning themselves, right after they build
//! the TLS configuration of their listener, because only the job knows which listener it starts:
//! the warning carries `service_role` and `instance_index` as event fields. Both jobs take the
//! decision and the message from this module, so the two listeners log the same text.
use torrust_tracker_configuration::v3_0_0::tls::{MinTlsVersion, TlsConfig};

/// The message of the warning a listener logs at startup when it accepts TLS 1.2.
pub const TLS_1_2_ALLOWED_WARNING: &str = "TLS 1.2 connections are accepted on this listener because its min_tls_version is \"1.2\". \
     They cannot use post-quantum key exchange. \
     Remove min_tls_version from its tls_config to require TLS 1.3.";

/// Whether a listener with this TLS configuration accepts TLS 1.2 connections.
#[must_use]
pub fn allows_tls_1_2(tls_config: &TlsConfig) -> bool {
    tls_config.min_tls_version == MinTlsVersion::V1_2
}

#[cfg(test)]
mod tests {
    use torrust_tracker_configuration::v3_0_0::tls::{MinTlsVersion, TlsConfig};

    use super::allows_tls_1_2;

    #[test]
    fn it_should_not_allow_tls_1_2_with_the_default_tls_configuration() {
        assert!(!allows_tls_1_2(&TlsConfig::default()));
    }

    #[test]
    fn it_should_allow_tls_1_2_when_it_is_the_minimum_version() {
        // Arrange
        let tls_config = TlsConfig {
            min_tls_version: MinTlsVersion::V1_2,
            ..TlsConfig::default()
        };

        // Act and assert
        assert!(allows_tls_1_2(&tls_config));
    }
}

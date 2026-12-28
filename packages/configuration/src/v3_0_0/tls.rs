// adr: docs/adrs/20261228173119_require_tls_1_3_by_default_on_the_tls_listeners.md
// issue: #3357
//! TLS certificate configuration for schema v3.
//!
//! **Field type convention**: use typed newtypes for fields with domain constraints —
//! not `String` or other unvalidated primitives. See [`crate::v3_0_0::public_url`].
use std::fmt;

use camino::Utf8PathBuf;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use serde_with::serde_as;

/// TLS certificate and private key paths, and the minimum TLS version of the listener.
#[serde_as]
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct TlsConfig {
    /// Path to the TLS certificate file.
    #[serde(default = "TlsConfig::default_ssl_cert_path")]
    pub ssl_cert_path: Utf8PathBuf,

    /// Path to the TLS private key file.
    #[serde(default = "TlsConfig::default_ssl_key_path")]
    pub ssl_key_path: Utf8PathBuf,

    /// The oldest TLS version the listener accepts: `"1.3"` (the default) or `"1.2"`.
    ///
    /// With the default, a client that offers only TLS 1.2 is refused during the handshake. Set
    /// `"1.2"` to accept TLS 1.2 clients as well as TLS 1.3 ones. A TLS 1.2 connection cannot use
    /// post-quantum key exchange, so the tracker logs a warning at startup for each listener that
    /// allows it.
    ///
    /// The value is a string and not a number: a version is not a number.
    #[serde(default = "TlsConfig::default_min_tls_version")]
    pub min_tls_version: MinTlsVersion,
}

impl TlsConfig {
    fn default_ssl_cert_path() -> Utf8PathBuf {
        Utf8PathBuf::default()
    }

    fn default_ssl_key_path() -> Utf8PathBuf {
        Utf8PathBuf::default()
    }

    const fn default_min_tls_version() -> MinTlsVersion {
        MinTlsVersion::V1_3
    }
}

/// The oldest TLS version a TLS listener accepts.
///
/// It is a minimum and not a list of versions: the tracker's TLS library implements TLS 1.2 and
/// TLS 1.3 only, so a minimum has exactly these two values and cannot express "TLS 1.2 only".
#[derive(PartialEq, Eq, Debug, Clone, Copy, Default)]
pub enum MinTlsVersion {
    /// TLS 1.2 and TLS 1.3 clients are accepted.
    V1_2,
    /// Only TLS 1.3 clients are accepted. This is the default.
    #[default]
    V1_3,
}

impl MinTlsVersion {
    /// What a configuration value must be, as the deserialization error says it.
    const EXPECTED: &'static str = r#"the string "1.2" or "1.3""#;

    /// The version as it is written in the configuration.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V1_2 => "1.2",
            Self::V1_3 => "1.3",
        }
    }

    /// Parses the version as it is written in the configuration.
    ///
    /// # Errors
    ///
    /// Returns an error string that names the valid values when `value` is not one of them.
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "1.2" => Ok(Self::V1_2),
            "1.3" => Ok(Self::V1_3),
            other => Err(format!("invalid minimum TLS version {other:?}, expected {}", Self::EXPECTED)),
        }
    }
}

impl fmt::Display for MinTlsVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for MinTlsVersion {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MinTlsVersion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// Accepts a string only, so that the error for a number (`1.2` without quotes) names the
        /// valid values as well.
        struct MinTlsVersionVisitor;

        impl de::Visitor<'_> for MinTlsVersionVisitor {
            type Value = MinTlsVersion;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(MinTlsVersion::EXPECTED)
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                MinTlsVersion::parse(value).map_err(E::custom)
            }
        }

        deserializer.deserialize_any(MinTlsVersionVisitor)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{MinTlsVersion, TlsConfig};

    fn tls_config_from(toml: &str) -> Result<TlsConfig, toml::de::Error> {
        toml::from_str(toml)
    }

    #[test]
    fn it_should_require_tls_1_3_when_the_minimum_version_is_omitted() {
        // Act
        let tls_config = tls_config_from(
            r#"
                ssl_cert_path = "certificate.pem"
                ssl_key_path = "private-key.pem"
            "#,
        )
        .expect("a TLS configuration without a minimum version should deserialize");

        // Assert
        assert_eq!(tls_config.min_tls_version, MinTlsVersion::V1_3);
    }

    #[test]
    fn it_should_require_tls_1_3_in_the_default_tls_configuration() {
        assert_eq!(TlsConfig::default().min_tls_version, MinTlsVersion::V1_3);
    }

    #[rstest]
    #[case::tls_1_2("1.2", MinTlsVersion::V1_2)]
    #[case::tls_1_3("1.3", MinTlsVersion::V1_3)]
    fn it_should_accept_a_supported_minimum_version(#[case] value: &str, #[case] expected: MinTlsVersion) {
        // Act
        let tls_config =
            tls_config_from(&format!("min_tls_version = \"{value}\"")).expect("a supported version should deserialize");

        // Assert
        assert_eq!(tls_config.min_tls_version, expected);
    }

    #[rstest]
    #[case::an_older_version("\"1.1\"")]
    #[case::a_version_that_does_not_exist("\"1.4\"")]
    #[case::a_version_with_a_prefix("\"tls1.2\"")]
    #[case::an_empty_string("\"\"")]
    #[case::a_float("1.2")]
    #[case::an_integer("13")]
    fn it_should_reject_any_other_minimum_version_and_name_the_valid_ones(#[case] toml_value: &str) {
        // Act
        let error = tls_config_from(&format!("min_tls_version = {toml_value}"))
            .expect_err("an unsupported version should not deserialize")
            .to_string();

        // Assert
        assert!(
            error.contains("\"1.2\"") && error.contains("\"1.3\""),
            "the error should name both valid values: {error}"
        );
    }

    #[rstest]
    #[case::tls_1_2(MinTlsVersion::V1_2, "1.2")]
    #[case::tls_1_3(MinTlsVersion::V1_3, "1.3")]
    fn it_should_serialize_the_minimum_version_as_the_string_it_accepts(#[case] version: MinTlsVersion, #[case] expected: &str) {
        // Arrange
        let tls_config = TlsConfig {
            min_tls_version: version,
            ..TlsConfig::default()
        };

        // Act
        let toml = toml::to_string(&tls_config).expect("the TLS configuration should serialize");

        // Assert
        assert!(
            toml.contains(&format!("min_tls_version = \"{expected}\"")),
            "unexpected TOML: {toml}"
        );
        assert_eq!(tls_config_from(&toml).expect("it should round-trip"), tls_config);
    }

    #[test]
    fn it_should_display_the_minimum_version_as_the_string_it_accepts() {
        assert_eq!(MinTlsVersion::V1_2.to_string(), "1.2");
        assert_eq!(MinTlsVersion::V1_3.to_string(), "1.3");
    }
}

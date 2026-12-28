//! TLS settings of a network database connection, `[core.database.tls]`, for schema v3.
//!
//! The mode is mandatory for `mysql` and `postgresql` and has no default, so an operator always
//! states whether the connection is encrypted and whether the server is verified.
use camino::{Utf8Path, Utf8PathBuf};
use serde::{Deserialize, Serialize};
use url::Url;

/// How the tracker protects the connection to a network database.
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum TlsMode {
    /// No encryption.
    Disabled,
    /// Encryption if the server offers it, plain text otherwise. The server is not verified.
    Preferred,
    /// Encryption, or the connection fails. The server is not verified.
    Required,
    /// Encryption, and the server certificate must chain to a trusted certificate authority.
    VerifyCa,
    /// Like [`TlsMode::VerifyCa`], and the certificate must also match the configured host name.
    VerifyFull,
}

impl TlsMode {
    /// Whether this mode checks the certificate chain of the server.
    #[must_use]
    pub const fn verifies_the_server(self) -> bool {
        matches!(self, Self::VerifyCa | Self::VerifyFull)
    }
}

/// An invalid combination of TLS settings.
#[derive(thiserror::Error, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DatabaseTlsError {
    /// A CA file was given with a mode that never uses it.
    #[error("`core.database.tls.ca_cert_path` is used only by the `verify_ca` and `verify_full` modes")]
    CaCertPathWithoutVerification,

    /// The CA file path is empty or holds the certificate itself.
    #[error("`core.database.tls.ca_cert_path` must be a path to a PEM file")]
    CaCertPathIsNotAPath,
}

/// TLS settings of a network database connection.
///
/// It can only be built in a valid combination: a CA file is accepted only with a mode that
/// verifies the server, so the file is never silently ignored.
#[derive(Serialize, PartialEq, Eq, Debug, Clone)]
pub struct DatabaseTls {
    mode: TlsMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    ca_cert_path: Option<Utf8PathBuf>,
}

impl DatabaseTls {
    /// Builds the TLS settings for `mode` with an optional CA file.
    ///
    /// The file is not read here.
    ///
    /// # Errors
    ///
    /// Returns an error when `ca_cert_path` is given with a mode that does not verify the server,
    /// or when it is empty or is PEM text instead of a path.
    pub fn new(mode: TlsMode, ca_cert_path: Option<Utf8PathBuf>) -> Result<Self, DatabaseTlsError> {
        if let Some(path) = &ca_cert_path {
            if !mode.verifies_the_server() {
                return Err(DatabaseTlsError::CaCertPathWithoutVerification);
            }

            if path.as_str().trim().is_empty() || path.as_str().trim_start().starts_with("-----BEGIN") {
                return Err(DatabaseTlsError::CaCertPathIsNotAPath);
            }
        }

        Ok(Self { mode, ca_cert_path })
    }

    /// The configured mode.
    #[must_use]
    pub const fn mode(&self) -> TlsMode {
        self.mode
    }

    /// Appends the `ssl-mode` and `ssl-ca` parameters that the `MySQL` driver reads from its URL.
    pub(super) fn append_mysql_parameters(&self, url: &mut Url) {
        let mode = match self.mode {
            TlsMode::Disabled => "disabled",
            TlsMode::Preferred => "preferred",
            TlsMode::Required => "required",
            TlsMode::VerifyCa => "verify_ca",
            TlsMode::VerifyFull => "verify_identity",
        };

        self.append_parameters(url, ("ssl-mode", mode), "ssl-ca");
    }

    /// Appends the `sslmode` and `sslrootcert` parameters that the `PostgreSQL` driver reads from
    /// its URL.
    pub(super) fn append_postgres_parameters(&self, url: &mut Url) {
        let mode = match self.mode {
            TlsMode::Disabled => "disable",
            TlsMode::Preferred => "prefer",
            TlsMode::Required => "require",
            TlsMode::VerifyCa => "verify-ca",
            TlsMode::VerifyFull => "verify-full",
        };

        self.append_parameters(url, ("sslmode", mode), "sslrootcert");
    }

    fn append_parameters(&self, url: &mut Url, (mode_name, mode): (&str, &str), ca_name: &str) {
        let mut parameters = url.query_pairs_mut();

        parameters.append_pair(mode_name, mode);

        if let Some(path) = &self.ca_cert_path {
            parameters.append_pair(ca_name, path.as_str());
        }
    }

    /// The CA file that is trusted in addition to the system roots, if one is configured.
    #[must_use]
    pub fn ca_cert_path(&self) -> Option<&Utf8Path> {
        self.ca_cert_path.as_deref()
    }
}

impl From<TlsMode> for DatabaseTls {
    /// The TLS settings for `mode` with no CA file, which are valid for every mode.
    fn from(mode: TlsMode) -> Self {
        Self {
            mode,
            ca_cert_path: None,
        }
    }
}

/// The `tls` table as written, before validation.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawDatabaseTls {
    mode: Option<TlsMode>,
    ca_cert_path: Option<Utf8PathBuf>,
}

/// What an operator reads when a network database has no TLS mode.
const MISSING_MODE: &str = "network database configuration requires `mode` in `[core.database.tls]`: \
     one of `disabled`, `preferred`, `required`, `verify_ca`, `verify_full` (`verify_full` is recommended). \
     See docs/database-tls.md in the tracker repository";

/// Validates the `tls` table of a network database, which may be absent.
pub(super) fn build_database_tls(raw: Option<RawDatabaseTls>) -> Result<DatabaseTls, String> {
    let Some(RawDatabaseTls {
        mode: Some(mode),
        ca_cert_path,
    }) = raw
    else {
        return Err(MISSING_MODE.to_string());
    };

    DatabaseTls::new(mode, ca_cert_path).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use camino::Utf8PathBuf;
    use rstest::rstest;

    use super::TlsMode;
    use crate::v3_0_0::database::Database;

    const CONNECTION: &str = "host = \"database\"\nuser = \"db_user\"\npassword = \"db_password\"\ndatabase = \"tracker\"";

    /// The result of loading a `[core.database]` table with `driver` and then `tls_table`.
    fn load(driver: &str, tls_table: &str) -> Result<Database, toml::de::Error> {
        toml::from_str(&format!("driver = \"{driver}\"\n{CONNECTION}\n{tls_table}"))
    }

    fn error_of(driver: &str, tls_table: &str) -> String {
        load(driver, tls_table)
            .expect_err("the configuration should be rejected")
            .to_string()
    }

    #[rstest]
    #[case::disabled("disabled", TlsMode::Disabled)]
    #[case::preferred("preferred", TlsMode::Preferred)]
    #[case::required("required", TlsMode::Required)]
    #[case::verify_ca("verify_ca", TlsMode::VerifyCa)]
    #[case::verify_full("verify_full", TlsMode::VerifyFull)]
    fn it_should_load_each_mode(#[values("mysql", "postgresql")] driver: &str, #[case] name: &str, #[case] mode: TlsMode) {
        // Arrange
        let tls_table = format!("[tls]\nmode = \"{name}\"");

        // Act
        let database = load(driver, &tls_table).expect("the mode should be accepted");

        // Assert
        let (Database::MySQL(connection) | Database::PostgreSQL(connection)) = database else {
            panic!("a network database was configured");
        };
        assert_eq!(connection.tls.mode(), mode);
        assert_eq!(connection.tls.ca_cert_path(), None);
    }

    #[rstest]
    fn it_should_load_a_ca_file_with_a_mode_that_verifies_the_server(#[values("verify_ca", "verify_full")] mode: &str) {
        // Arrange
        let tls_table = format!("[tls]\nmode = \"{mode}\"\nca_cert_path = \"/etc/db-ca.pem\"");

        // Act
        let database = load("postgresql", &tls_table).expect("the CA file should be accepted");

        // Assert
        let Database::PostgreSQL(connection) = database else {
            panic!("PostgreSQL was configured");
        };
        assert_eq!(
            connection.tls.ca_cert_path(),
            Some(Utf8PathBuf::from("/etc/db-ca.pem").as_path())
        );
    }

    #[rstest]
    #[case::no_table("")]
    #[case::no_mode("[tls]")]
    fn it_should_reject_a_network_database_without_a_mode(
        #[values("mysql", "postgresql")] driver: &str,
        #[case] tls_table: &str,
    ) {
        // Act
        let error = error_of(driver, tls_table);

        // Assert
        for expected in [
            "`mode` in `[core.database.tls]`",
            "`disabled`, `preferred`, `required`, `verify_ca`, `verify_full`",
            "`verify_full` is recommended",
            "docs/database-tls.md",
        ] {
            assert!(error.contains(expected), "error should contain {expected:?}: {error}");
        }
    }

    #[test]
    fn it_should_reject_an_unknown_mode_listing_the_five_modes() {
        // Act
        let error = error_of("mysql", "[tls]\nmode = \"verify_identity\"");

        // Assert
        for mode in ["disabled", "preferred", "required", "verify_ca", "verify_full"] {
            assert!(error.contains(mode), "error should list {mode}: {error}");
        }
    }

    #[rstest]
    fn it_should_reject_a_ca_file_with_a_mode_that_does_not_verify_the_server(
        #[values("disabled", "preferred", "required")] mode: &str,
    ) {
        // Arrange
        let tls_table = format!("[tls]\nmode = \"{mode}\"\nca_cert_path = \"/etc/db-ca.pem\"");

        // Act
        let error = error_of("mysql", &tls_table);

        // Assert
        assert!(
            error.contains("used only by the `verify_ca` and `verify_full` modes"),
            "{error}"
        );
    }

    #[rstest]
    #[case::empty("")]
    #[case::blank("  ")]
    #[case::pem_text("-----BEGIN CERTIFICATE-----")]
    fn it_should_reject_a_ca_cert_path_that_is_not_a_path(#[case] value: &str) {
        // Arrange
        let tls_table = format!("[tls]\nmode = \"verify_full\"\nca_cert_path = \"{value}\"");

        // Act
        let error = error_of("mysql", &tls_table);

        // Assert
        assert!(error.contains("must be a path to a PEM file"), "{error}");
    }

    #[test]
    fn it_should_reject_an_unknown_key_in_the_tls_table() {
        // Act
        let error = error_of("mysql", "[tls]\nmode = \"required\"\nca_cert = \"x\"");

        // Assert
        assert!(error.contains("ca_cert"), "{error}");
    }

    #[test]
    fn it_should_reject_a_tls_table_for_sqlite() {
        // Arrange
        let config = "driver = \"sqlite3\"\n[tls]\nmode = \"disabled\"";

        // Act
        let error = toml::from_str::<Database>(config)
            .expect_err("SQLite has no network connection")
            .to_string();

        // Assert
        assert!(error.contains("only accepts the `path` field"), "{error}");
    }
}

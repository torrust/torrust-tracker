//! Startup checks of the database TLS settings, made before the first connection.
//!
//! They live next to the drivers, not in the configuration package, because they look at what the
//! driver itself is about to read: the CA file and the `PostgreSQL` environment variables. See the
//! operator page `docs/database-tls.md`.
use std::sync::Arc;

use camino::Utf8Path;
use torrust_tracker_configuration::v3_0_0::database::Database;
use torrust_tracker_configuration::v3_0_0::database::tls::TlsMode;
use torrust_tracker_primitives::Driver;

use super::error::Error;

/// The variables the `PostgreSQL` driver reads that would change the TLS settings behind the back
/// of the configuration: an extra trusted CA, or a client certificate.
const REFUSED_POSTGRES_VARIABLES: [&str; 3] = ["PGSSLROOTCERT", "PGSSLCERT", "PGSSLKEY"];

/// Ignored by the driver, because the connection URL always states the mode.
const IGNORED_POSTGRES_VARIABLE: &str = "PGSSLMODE";

const IGNORED_VARIABLE_WARNING: &str = "PGSSLMODE is set and has no effect: the mode is `core.database.tls.mode`";

/// Checks the TLS settings of `database` and returns the warnings to log about them.
///
/// `is_set` says whether an environment variable is set.
///
/// # Errors
///
/// Returns an error when a `PostgreSQL` TLS variable that the driver would use is set, or when the
/// CA file cannot be read or does not hold exactly one certificate.
pub(super) fn check_before_connecting(database: &Database, is_set: impl Fn(&str) -> bool) -> Result<Vec<&'static str>, Error> {
    let (connection, driver) = match database {
        Database::Sqlite3 { .. } => return Ok(Vec::new()),
        Database::MySQL(connection) => (connection, Driver::MySQL),
        Database::PostgreSQL(connection) => (connection, Driver::PostgreSQL),
    };

    let mut warnings = Vec::new();

    if driver == Driver::PostgreSQL {
        warnings.extend(check_postgres_environment(&is_set)?);
    }

    if let Some(path) = connection.tls.ca_cert_path() {
        check_ca_file(path, driver)?;
    }

    warnings.extend(unverified_server_warning(connection.tls.mode()));

    Ok(warnings)
}

fn check_postgres_environment(is_set: impl Fn(&str) -> bool) -> Result<Option<&'static str>, Error> {
    if let Some(variable) = REFUSED_POSTGRES_VARIABLES.into_iter().find(|variable| is_set(variable)) {
        return Err(Error::PostgresTlsVariableSet { variable });
    }

    Ok(is_set(IGNORED_POSTGRES_VARIABLE).then_some(IGNORED_VARIABLE_WARNING))
}

/// The driver loads only the first certificate of the file and says nothing about the others, so
/// a file that does not hold exactly one is refused.
fn check_ca_file(path: &Utf8Path, driver: Driver) -> Result<(), Error> {
    let pem = match std::fs::read(path) {
        Ok(pem) => pem,
        Err(source) => {
            return Err(Error::UnreadableCaFile {
                path: path.to_owned(),
                source: Arc::new(source),
                driver,
            });
        }
    };

    match count_certificates(&pem) {
        1 => Ok(()),
        found => Err(Error::CaFileCertificateCount {
            path: path.to_owned(),
            found,
            driver,
        }),
    }
}

/// Counts the PEM certificate blocks of any label (`CERTIFICATE`, `X509 CERTIFICATE`,
/// `TRUSTED CERTIFICATE`).
///
/// The marker is searched anywhere in the line, so that a byte order mark or a missing newline
/// between two concatenated files cannot hide a certificate from the count.
fn count_certificates(pem: &[u8]) -> usize {
    const BEGIN: &[u8] = b"-----BEGIN ";

    pem.split(|byte| *byte == b'\n')
        .map(<[u8]>::trim_ascii_end)
        .filter(|line| line.ends_with(b"CERTIFICATE-----") && line.windows(BEGIN.len()).any(|window| window == BEGIN))
        .count()
}

const fn unverified_server_warning(mode: TlsMode) -> Option<&'static str> {
    match mode {
        TlsMode::Disabled => Some("database TLS mode `disabled`: the connection is not encrypted"),
        TlsMode::Preferred => {
            Some("database TLS mode `preferred`: the connection may fall back to plain text and the server is not verified")
        }
        TlsMode::Required => Some("database TLS mode `required`: the connection is encrypted but the server is not verified"),
        TlsMode::VerifyCa | TlsMode::VerifyFull => None,
    }
}

#[cfg(test)]
mod tests {
    use camino::Utf8PathBuf;
    use rstest::rstest;
    use secrecy::SecretString;
    use tempfile::{TempDir, tempdir};
    use torrust_tracker_configuration::v3_0_0::database::tls::{DatabaseTls, TlsMode};
    use torrust_tracker_configuration::v3_0_0::database::{ConnectionInfo, Database};

    use super::check_before_connecting;
    use crate::databases::error::Error;

    fn connection(tls: DatabaseTls) -> ConnectionInfo {
        ConnectionInfo {
            host: "database.example".to_string(),
            port: 1234,
            user: "db_user".to_string(),
            password: SecretString::from("db_password"),
            database: "tracker".to_string(),
            tls,
        }
    }

    fn verified_with(ca_cert_path: Utf8PathBuf) -> Database {
        Database::PostgreSQL(connection(
            DatabaseTls::new(TlsMode::VerifyFull, Some(ca_cert_path)).expect("valid TLS settings"),
        ))
    }

    fn no_variables(_name: &str) -> bool {
        false
    }

    /// A file with `certificates` PEM blocks. The check counts blocks and does not parse them.
    fn ca_file_with(certificates: usize) -> (Utf8PathBuf, TempDir) {
        let directory = tempdir().expect("a temporary directory can be created");
        let path = directory.path().join("db-ca.pem");
        let block = "-----BEGIN CERTIFICATE-----\r\nAAAA\r\n-----END CERTIFICATE-----\r\n";
        std::fs::write(&path, format!("# a comment\n{}", block.repeat(certificates))).expect("write the CA file");

        (
            Utf8PathBuf::from_path_buf(path).expect("the temporary path is UTF-8"),
            directory,
        )
    }

    const BLOCK: &str = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";

    fn ca_file_holding(content: &str) -> (Utf8PathBuf, TempDir) {
        let directory = tempdir().expect("a temporary directory can be created");
        let path = directory.path().join("db-ca.pem");
        std::fs::write(&path, content).expect("write the CA file");

        (
            Utf8PathBuf::from_path_buf(path).expect("the temporary path is UTF-8"),
            directory,
        )
    }

    #[test]
    fn it_should_accept_a_ca_file_with_one_certificate_after_a_byte_order_mark() {
        let (path, _directory) = ca_file_holding(&format!("\u{feff}{BLOCK}"));

        let result = check_before_connecting(&verified_with(path), no_variables);

        assert!(result.is_ok(), "{result:?}");
    }

    #[rstest]
    #[case::byte_order_mark_on_both(format!("\u{feff}{BLOCK}\u{feff}{BLOCK}"))]
    #[case::no_newline_between_blocks(format!("{}{BLOCK}", BLOCK.trim_end()))]
    #[case::trusted_certificate_first(format!("{}{BLOCK}", BLOCK.replace("CERTIFICATE", "TRUSTED CERTIFICATE")))]
    fn it_should_not_be_possible_to_hide_a_second_certificate(#[case] content: String) {
        let (path, _directory) = ca_file_holding(&content);

        let error = check_before_connecting(&verified_with(path), no_variables).expect_err("the file is refused");

        assert!(matches!(error, Error::CaFileCertificateCount { found: 2, .. }), "{error:?}");
    }

    #[test]
    fn it_should_accept_a_ca_file_with_one_certificate() {
        let (path, _directory) = ca_file_with(1);

        let result = check_before_connecting(&verified_with(path), no_variables);

        assert!(result.is_ok(), "{result:?}");
    }

    #[rstest]
    fn it_should_refuse_a_ca_file_without_exactly_one_certificate(#[values(0, 2)] certificates: usize) {
        let (path, _directory) = ca_file_with(certificates);

        let error = check_before_connecting(&verified_with(path.clone()), no_variables).expect_err("the file is refused");

        assert!(
            matches!(&error, Error::CaFileCertificateCount { found, .. } if *found == certificates),
            "{error:?}"
        );
        assert!(error.to_string().contains(path.as_str()), "{error}");
    }

    #[test]
    fn it_should_name_a_ca_file_that_cannot_be_read() {
        let path = Utf8PathBuf::from("/nonexistent/db-ca.pem");

        let error = check_before_connecting(&verified_with(path), no_variables).expect_err("the file does not exist");

        assert!(matches!(error, Error::UnreadableCaFile { .. }), "{error:?}");
        assert!(error.to_string().contains("/nonexistent/db-ca.pem"), "{error}");
    }

    #[rstest]
    fn it_should_refuse_a_postgres_tls_variable(#[values("PGSSLROOTCERT", "PGSSLCERT", "PGSSLKEY")] variable: &str) {
        let database = Database::PostgreSQL(connection(TlsMode::Required.into()));

        let error = check_before_connecting(&database, |name| name == variable).expect_err("the variable is refused");

        assert!(error.to_string().contains(variable), "{error}");
    }

    #[test]
    fn it_should_only_warn_about_the_pgsslmode_variable() {
        let database = Database::PostgreSQL(connection(TlsMode::VerifyFull.into()));

        let warnings = check_before_connecting(&database, |name| name == "PGSSLMODE").expect("only a warning");

        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].starts_with("PGSSLMODE"), "{warnings:?}");
    }

    #[test]
    fn it_should_not_look_at_the_postgres_variables_for_mysql() {
        let database = Database::MySQL(connection(TlsMode::Required.into()));

        let result = check_before_connecting(&database, |_name| true);

        assert!(result.is_ok(), "{result:?}");
    }

    #[rstest]
    #[case(TlsMode::Disabled, 1)]
    #[case(TlsMode::Preferred, 1)]
    #[case(TlsMode::Required, 1)]
    #[case(TlsMode::VerifyCa, 0)]
    #[case(TlsMode::VerifyFull, 0)]
    fn it_should_warn_once_when_the_mode_does_not_verify_the_server(#[case] mode: TlsMode, #[case] expected: usize) {
        let database = Database::MySQL(connection(mode.into()));

        let warnings = check_before_connecting(&database, no_variables).expect("the settings are valid");

        assert_eq!(warnings.len(), expected, "{warnings:?}");
    }
}

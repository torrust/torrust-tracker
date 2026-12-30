//! This module provides functionality for setting up databases.
//!
//! For the persistence trait boundary and wiring rationale, see ADR
//! [`20260429000000_keep_database_as_aggregate_supertrait`](../../../docs/adrs/20260429000000_keep_database_as_aggregate_supertrait.md).
use std::sync::Arc;

use torrust_tracker_configuration::v3_0_0::core::Core;
use torrust_tracker_configuration::v3_0_0::database::Database;

use super::driver::mysql::Mysql;
use super::driver::postgres::Postgres;
use super::driver::sqlite::Sqlite;
use super::tls::check_before_connecting;
use super::traits::{AuthKeyStore, SchemaMigrator, TorrentMetricsStore, WhitelistStore};

/// A bundle of narrow-trait store references, one per persistence context.
///
/// The factory (`initialize_database`) constructs the concrete driver once and
/// coerces it into each narrow `Arc<dyn XxxStore>`.  Individual services are
/// wired at construction time by passing the relevant field
/// (e.g. `database_stores.auth_key_store.clone()`) to each constructor.
/// Services themselves never hold a `DatabaseStores`; they only see the narrow
/// trait they need.
pub struct DatabaseStores {
    /// Schema lifecycle: create / drop tables.
    pub schema_migrator: Arc<dyn SchemaMigrator>,
    /// Per-torrent and global download counters.
    pub torrent_metrics_store: Arc<dyn TorrentMetricsStore>,
    /// Torrent infohash whitelist.
    pub whitelist_store: Arc<dyn WhitelistStore>,
    /// Authentication key persistence.
    pub auth_key_store: Arc<dyn AuthKeyStore>,
}

fn build_database_stores<T>(db: Arc<T>) -> DatabaseStores
where
    T: SchemaMigrator + TorrentMetricsStore + WhitelistStore + AuthKeyStore + Send + Sync + 'static,
{
    DatabaseStores {
        schema_migrator: db.clone(),
        torrent_metrics_store: db.clone(),
        whitelist_store: db.clone(),
        auth_key_store: db,
    }
}

/// Initializes and returns a [`DatabaseStores`] bundle based on the provided
/// configuration.
///
/// This function creates a new database driver according to the settings
/// defined in the [`Core`] configuration. It selects the appropriate driver
/// (either `Sqlite3` or `MySQL`) as specified in `config.database.driver` and
/// attempts to build the database connection using the path defined in
/// `config.database.path`.
///
/// The concrete driver is constructed once and coerced into four narrow
/// `Arc<dyn XxxStore>` references, one for each persistence context.
///
/// # Panics
///
/// This function will panic if the database cannot be initialized (i.e., if the
/// driver fails to build the connection). This is enforced by the use of
/// [`expect`](std::result::Result::expect) in the implementation.
///
/// In particular, schema initialization issues a query against the configured
/// database immediately after the driver is built. If the database service is
/// not yet ready to accept connections (for example, a freshly started `MySQL`
/// container that has not finished binding its TCP listener), the first query
/// can fail and this function will panic. The `sqlx` driver does not retry the
/// initial connection on its own, so callers are responsible for ensuring the
/// database is reachable before calling `initialize_database`.
///
/// Other panic causes include malformed connection URLs, authentication
/// failures, insufficient permissions to issue DDL, network errors, or any
/// other underlying `sqlx::Error` returned while creating the schema.
///
/// # Example
///
/// ```rust,no_run
/// use torrust_tracker_configuration::v3_0_0::core::Core;
/// use torrust_tracker_core::databases::setup::initialize_database;
///
/// // Create a default configuration (ensure it is properly set up for your environment)
/// let config = Core::default();
///
/// // Initialize the database; this will panic if initialization fails.
/// # async {
/// let stores = initialize_database(&config).await;
/// # };
/// ```
#[must_use]
pub async fn initialize_database(config: &Core) -> DatabaseStores {
    let database = config
        .database
        .as_ref()
        .expect("database configuration is required to initialize persistence");
    initialize_database_from_configuration(database)
        .await
        .expect("database initialization requested by this legacy convenience API must succeed")
}

/// Initializes and returns a [`DatabaseStores`] bundle for one selected
/// database configuration.
///
/// This factory is used at the optional persistence composition boundary, where
/// the selected database is already known to be present.
///
/// # Errors
///
/// Returns the typed driver or migration error when persistence cannot be
/// initialized, and before connecting, when the TLS settings cannot be applied
/// as written: see `docs/database-tls.md`.
pub async fn initialize_database_from_configuration(database: &Database) -> Result<DatabaseStores, super::error::Error> {
    for warning in check_before_connecting(database, |name| std::env::var_os(name).is_some())? {
        tracing::warn!("{warning}");
    }

    match database {
        Database::Sqlite3 { path } => {
            let db = Arc::new(Sqlite::new(path)?);
            db.create_database_tables().await?;
            Ok(build_database_stores(db))
        }
        Database::MySQL(connection) => {
            let database_url = Database::MySQL(connection.clone()).connection_url();
            let db = Arc::new(Mysql::new(&database_url)?);
            db.create_database_tables().await?;
            Ok(build_database_stores(db))
        }
        Database::PostgreSQL(connection) => {
            let database_url = Database::PostgreSQL(connection.clone()).connection_url();
            let db = Arc::new(Postgres::new(&database_url)?);
            db.create_database_tables().await?;
            Ok(build_database_stores(db))
        }
    }
}

#[cfg(test)]
mod tests {
    use tempfile::{TempDir, tempdir};
    use torrust_tracker_configuration::v3_0_0::core::Core;
    use torrust_tracker_configuration::v3_0_0::database::Database;

    use super::{initialize_database, initialize_database_from_configuration};
    use crate::authentication::{Key, PeerKey};
    use crate::test_helpers::tests::{ephemeral_configuration, sample_info_hash};

    /// A SQLite configuration whose database file sits in a directory that does not exist, so the
    /// database cannot be opened. The returned directory keeps the path unique to the test.
    fn sqlite_database_in_a_missing_directory() -> (Database, TempDir) {
        let directory = tempdir().expect("a temporary directory can be created");
        let path = directory.path().join("missing").join("data.db");

        (
            Database::Sqlite3 {
                path: path.to_str().expect("the temporary path is UTF-8").to_string(),
            },
            directory,
        )
    }

    #[tokio::test]
    async fn it_should_initialize_the_sqlite_database() {
        // Arrange
        let ephemeral = ephemeral_configuration();

        // Act
        let stores = initialize_database(&ephemeral.config).await;

        // Assert
        assert!(
            stores.whitelist_store.load_whitelist().await.unwrap().is_empty(),
            "a freshly initialized database has its tables and an empty whitelist"
        );
    }

    #[tokio::test]
    async fn it_should_hand_the_same_migrated_database_to_all_four_stores() {
        // Arrange
        let ephemeral = ephemeral_configuration();
        let stores = initialize_database(&ephemeral.config).await;
        let key = PeerKey {
            key: Key::new("YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ").unwrap(),
            valid_until: None,
        };

        // Act: every store writes and reads back, so the tables exist
        stores
            .whitelist_store
            .add_info_hash_to_whitelist(sample_info_hash())
            .await
            .unwrap();
        stores.auth_key_store.add_key_to_keys(&key).await.unwrap();
        stores.torrent_metrics_store.save_global_downloads(5).await.unwrap();

        // Assert
        assert_eq!(
            stores.whitelist_store.load_whitelist().await.unwrap(),
            vec![sample_info_hash()]
        );
        assert_eq!(stores.auth_key_store.load_keys().await.unwrap(), vec![key]);
        assert_eq!(stores.torrent_metrics_store.load_global_downloads().await.unwrap(), Some(5));

        // Act: the schema migrator drops the tables of the database it shares with the others
        stores.schema_migrator.drop_database_tables().await.unwrap();

        // Assert
        assert!(
            stores.whitelist_store.load_whitelist().await.is_err(),
            "the schema migrator and the whitelist store must share one database"
        );
        assert!(
            stores.auth_key_store.load_keys().await.is_err(),
            "the schema migrator and the key store must share one database"
        );
        assert!(
            stores.torrent_metrics_store.load_global_downloads().await.is_err(),
            "the schema migrator and the torrent metrics store must share one database"
        );
    }

    #[tokio::test]
    async fn it_should_return_an_error_instead_of_panicking_when_the_database_cannot_be_opened() {
        let (database, _directory) = sqlite_database_in_a_missing_directory();

        let result = initialize_database_from_configuration(&database).await;

        assert!(result.is_err(), "a database in a missing directory cannot be initialized");
    }

    #[tokio::test]
    #[should_panic(expected = "database configuration is required")]
    async fn it_should_panic_when_the_legacy_factory_gets_a_configuration_without_a_database() {
        let config = Core {
            database: None,
            ..ephemeral_configuration().config
        };

        let _stores = initialize_database(&config).await;
    }

    #[tokio::test]
    #[should_panic(expected = "database initialization requested")]
    async fn it_should_panic_when_the_legacy_factory_cannot_open_the_database() {
        let (database, _directory) = sqlite_database_in_a_missing_directory();
        let config = Core {
            database: Some(database),
            ..ephemeral_configuration().config
        };

        let _stores = initialize_database(&config).await;
    }
}

#[cfg(test)]
mod tls_url_tests {
    //! The connection URL, read by the parser of the driver that receives it.
    use std::str::FromStr;

    use ::sqlx::mysql::{MySqlConnectOptions, MySqlSslMode};
    use ::sqlx::postgres::{PgConnectOptions, PgSslMode};
    use rstest::rstest;
    use secrecy::SecretString;
    use torrust_tracker_configuration::v3_0_0::database::tls::{DatabaseTls, TlsMode};
    use torrust_tracker_configuration::v3_0_0::database::{ConnectionInfo, Database};

    fn connection(database: &str, tls: DatabaseTls) -> ConnectionInfo {
        ConnectionInfo {
            host: "database.example".to_string(),
            port: 1234,
            user: "db_user".to_string(),
            password: SecretString::from("db_password"),
            database: database.to_string(),
            tls,
        }
    }

    fn mysql_options(connection: ConnectionInfo) -> MySqlConnectOptions {
        MySqlConnectOptions::from_str(&Database::MySQL(connection).connection_url()).expect("the MySQL driver parses the URL")
    }

    fn postgres_options(connection: ConnectionInfo) -> PgConnectOptions {
        PgConnectOptions::from_str(&Database::PostgreSQL(connection).connection_url())
            .expect("the PostgreSQL driver parses the URL")
    }

    #[rstest]
    #[case(TlsMode::Disabled, MySqlSslMode::Disabled)]
    #[case(TlsMode::Preferred, MySqlSslMode::Preferred)]
    #[case(TlsMode::Required, MySqlSslMode::Required)]
    #[case(TlsMode::VerifyCa, MySqlSslMode::VerifyCa)]
    #[case(TlsMode::VerifyFull, MySqlSslMode::VerifyIdentity)]
    fn it_should_give_the_mysql_driver_the_configured_mode(#[case] mode: TlsMode, #[case] expected: MySqlSslMode) {
        let options = mysql_options(connection("tracker", mode.into()));

        assert_eq!(format!("{:?}", options.get_ssl_mode()), format!("{expected:?}"));
    }

    #[rstest]
    #[case(TlsMode::Disabled, PgSslMode::Disable)]
    #[case(TlsMode::Preferred, PgSslMode::Prefer)]
    #[case(TlsMode::Required, PgSslMode::Require)]
    #[case(TlsMode::VerifyCa, PgSslMode::VerifyCa)]
    #[case(TlsMode::VerifyFull, PgSslMode::VerifyFull)]
    fn it_should_give_the_postgres_driver_the_configured_mode(#[case] mode: TlsMode, #[case] expected: PgSslMode) {
        let options = postgres_options(connection("tracker", mode.into()));

        assert_eq!(format!("{:?}", options.get_ssl_mode()), format!("{expected:?}"));
    }

    /// A CA path with characters that must be encoded in a URL.
    const CA_PATH: &str = "/etc/torrust/a b+c&d#e/db-ca.pem";

    fn with_ca_file() -> DatabaseTls {
        DatabaseTls::new(TlsMode::VerifyFull, Some(CA_PATH.into())).expect("valid TLS settings")
    }

    #[test]
    fn it_should_give_the_mysql_driver_the_ca_file_as_root_certificate() {
        let options = mysql_options(connection("tracker", with_ca_file()));

        assert!(format!("{options:?}").contains(&format!("ssl_ca: Some(File({CA_PATH:?}))")));
    }

    #[test]
    fn it_should_give_the_postgres_driver_the_ca_file_as_root_certificate() {
        let options = postgres_options(connection("tracker", with_ca_file()));

        assert!(format!("{options:?}").contains(&format!("ssl_root_cert: Some(File({CA_PATH:?}))")));
    }

    #[test]
    fn it_should_keep_query_text_in_the_mysql_database_name_out_of_the_parameters() {
        let database = "tracker?ssl-mode=disabled";

        let options = mysql_options(connection(database, TlsMode::VerifyFull.into()));

        assert_eq!(format!("{:?}", options.get_ssl_mode()), "VerifyIdentity");
    }

    #[test]
    fn it_should_keep_query_text_in_the_postgres_database_name_out_of_the_parameters() {
        let database = "tracker?sslmode=disable";

        let options = postgres_options(connection(database, TlsMode::VerifyFull.into()));

        assert_eq!(format!("{:?}", options.get_ssl_mode()), "VerifyFull");
    }

    /// `PGSSLMODE` is read from the process environment, so the test runs itself again in a child
    /// process that has it, and no other test sees the variable.
    #[test]
    fn it_should_prefer_the_configured_mode_to_the_pgsslmode_variable() {
        const IN_CHILD: &str = "TORRUST_TRACKER_CORE_PGSSLMODE_TEST_CHILD";

        if std::env::var_os(IN_CHILD).is_some() {
            let without_a_mode = PgConnectOptions::from_str("postgresql://database.example/tracker").expect("a URL");
            assert_eq!(
                format!("{:?}", without_a_mode.get_ssl_mode()),
                "Disable",
                "the variable is read"
            );

            let options = postgres_options(connection("tracker", TlsMode::VerifyFull.into()));
            assert_eq!(format!("{:?}", options.get_ssl_mode()), "VerifyFull");

            return;
        }

        let output = std::process::Command::new(std::env::current_exe().expect("the path of the test binary"))
            .args([
                "--exact",
                "databases::setup::tls_url_tests::it_should_prefer_the_configured_mode_to_the_pgsslmode_variable",
            ])
            .env("PGSSLMODE", "disable")
            .env(IN_CHILD, "1")
            .output()
            .expect("run the test in a child process");
        let stdout = String::from_utf8_lossy(&output.stdout);

        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "the child test should pass: {stdout}"
        );
    }
}

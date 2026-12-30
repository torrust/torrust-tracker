//! The `MySQL` database driver.
use std::str::FromStr;

use ::sqlx::migrate::Migrator;
use ::sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};
use ::sqlx::{MySqlPool, Row};
use torrust_tracker_primitives::NumberOfDownloads;

use super::{Driver, Error};

mod auth_key_store;
mod schema_migrator;
mod torrent_metrics_store;
mod whitelist_store;

const DRIVER: Driver = Driver::MySQL;

/// Embedded `sqlx` migrator for the `MySQL` backend.
///
/// All `.sql` files under `migrations/mysql/` are compiled into the binary at
/// build time and applied in timestamp order by `MIGRATOR.run(&pool)`.
pub(super) static MIGRATOR: Migrator = ::sqlx::migrate!("migrations/mysql");

/// `MySQL` driver implementation.
///
/// This struct encapsulates an async `sqlx` connection pool for `MySQL`.
/// It implements the [`Database`] trait to provide persistence operations.
pub(crate) struct Mysql {
    pool: MySqlPool,
}

impl Mysql {
    pub fn new(db_path: &str) -> Result<Self, Error> {
        let options = MySqlConnectOptions::from_str(db_path).map_err(|e| (e, DRIVER))?;

        let pool = MySqlPoolOptions::new().connect_lazy_with(options);

        Ok(Self { pool })
    }

    async fn load_torrent_aggregate_metric(&self, metric_name: &str) -> Result<Option<NumberOfDownloads>, Error> {
        let maybe_row = ::sqlx::query("SELECT value FROM torrent_aggregate_metrics WHERE metric_name = ?")
            .bind(metric_name)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| (e, DRIVER))?;

        maybe_row
            .map(|row| {
                let value: i64 = row.try_get("value").map_err(|e| (e, DRIVER))?;
                u32::try_from(value).map_err(|e| Error::MalformedDatabaseRecord {
                    message: e.to_string(),
                    driver: DRIVER,
                })
            })
            .transpose()
    }

    async fn save_torrent_aggregate_metric(&self, metric_name: &str, completed: NumberOfDownloads) -> Result<(), Error> {
        // `ON DUPLICATE KEY UPDATE` may legitimately report `rows_affected() == 0`
        // when the row already exists with the same value (no-op update), so we
        // do not treat 0 as a failure here. A real failure surfaces as `Err`
        // from `execute()`.
        ::sqlx::query(
            "INSERT INTO torrent_aggregate_metrics (metric_name, value) VALUES (?, ?) ON DUPLICATE KEY UPDATE value = VALUES(value)",
        )
        .bind(metric_name)
        .bind(i64::from(completed))
        .execute(&self.pool)
        .await
        .map_err(|e| (e, DRIVER))?;

        Ok(())
    }
}

#[cfg(all(test, feature = "db-compatibility-tests"))]
mod tests {
    use std::sync::Arc;

    /*
    We run a MySQL container and run all the tests against the same container and database.

    Test for this driver are executed with:

    `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true \
     cargo test -p torrust-tracker-core --features db-compatibility-tests run_mysql_driver_tests`

    The `Database` trait is very simple and we only have one driver that needs
    a container. In the future we might want to use different approaches like:

    - https://github.com/testcontainers/testcontainers-rs/issues/707
    - https://www.infinyon.com/blog/2021/04/rust-custom-test-harness/
    - https://github.com/torrust/torrust-tracker/blob/develop/src/bin/e2e_tests_runner.rs

    If we increase the number of methods or the number or drivers.
    */
    use secrecy::SecretString;
    use testcontainers::core::{IntoContainerPort, WaitFor};
    use testcontainers::runners::AsyncRunner;
    use testcontainers::{ContainerAsync, GenericImage, ImageExt};
    use torrust_tracker_configuration::v3_0_0::core::Core;
    use torrust_tracker_configuration::v3_0_0::database::tls::TlsMode;
    use torrust_tracker_configuration::v3_0_0::database::{ConnectionInfo, Database as ConfigurationDatabase};

    use super::Mysql;
    use crate::databases::driver::tests::{
        run_maximum_key_expiry_test, run_stored_expiry_after_the_maximum_key_expiry_test, run_tests,
    };
    use crate::databases::traits::Database;
    use crate::test_helpers::tests::{key_expiry, random_info_hash};

    #[derive(Debug, Default)]
    struct StoppedMysqlContainer {}

    impl StoppedMysqlContainer {
        async fn run(self, config: &MysqlConfiguration) -> Result<RunningMysqlContainer, Box<dyn std::error::Error + 'static>> {
            let image_tag = std::env::var("TORRUST_TRACKER_CORE_MYSQL_DRIVER_IMAGE_TAG").unwrap_or_else(|_| "8.0".to_string());

            let container = GenericImage::new("mysql", image_tag.as_str())
                .with_exposed_port(config.internal_port.tcp())
                // MySQL 8.0 outputs "ready for connections" to stderr (not stdout).
                // The first occurrence is during internal init (port: 0); the second
                // includes "port: 3306" and indicates the server is ready for TCP
                // connections. We wait for the second message to avoid connecting
                // before MySQL accepts client traffic.
                .with_wait_for(WaitFor::message_on_stderr("port: 3306"))
                .with_env_var("MYSQL_ROOT_PASSWORD", config.db_root_password.clone())
                .with_env_var("MYSQL_DATABASE", config.database.clone())
                .with_env_var("MYSQL_ROOT_HOST", "%")
                .start()
                .await?;

            Ok(RunningMysqlContainer::new(container, config.internal_port))
        }
    }

    struct RunningMysqlContainer {
        container: ContainerAsync<GenericImage>,
        internal_port: u16,
    }

    impl RunningMysqlContainer {
        const fn new(container: ContainerAsync<GenericImage>, internal_port: u16) -> Self {
            Self {
                container,
                internal_port,
            }
        }

        async fn stop(self) {
            self.container.stop().await.unwrap();
        }

        async fn get_host(&self) -> url::Host {
            self.container.get_host().await.unwrap()
        }

        async fn get_host_port_ipv4(&self) -> u16 {
            self.container.get_host_port_ipv4(self.internal_port).await.unwrap()
        }
    }

    impl Default for MysqlConfiguration {
        fn default() -> Self {
            Self {
                internal_port: 3306,
                database: "torrust_tracker_test".to_string(),
                db_user: "root".to_string(),
                db_root_password: "test".to_string(),
            }
        }
    }

    struct MysqlConfiguration {
        pub internal_port: u16,
        pub database: String,
        pub db_user: String,
        pub db_root_password: String,
    }

    fn core_configuration(host: &url::Host, port: u16, mysql_configuration: &MysqlConfiguration) -> Core {
        Core {
            database: Some(ConfigurationDatabase::MySQL(ConnectionInfo {
                host: host.to_string(),
                port,
                user: mysql_configuration.db_user.clone(),
                password: SecretString::from(mysql_configuration.db_root_password.clone()),
                database: mysql_configuration.database.clone(),
                tls: TlsMode::Preferred.into(),
            })),
            ..Core::default()
        }
    }

    fn initialize_driver(config: &Core) -> Arc<Box<dyn Database>> {
        let database_url = config
            .database
            .as_ref()
            .expect("MySQL driver test configuration must include a database")
            .connection_url();
        Arc::new(Box::new(Mysql::new(&database_url).unwrap()))
    }

    // This test is invoked by `.github/workflows/testing.yaml` in the
    // `database-compatibility` job to validate supported MySQL versions.
    #[tokio::test]
    async fn run_mysql_driver_tests() -> Result<(), Box<dyn std::error::Error + 'static>> {
        if std::env::var("TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST").is_err() {
            tracing::info!("Skipping the MySQL driver tests.");
            return Ok(());
        }

        let mysql_configuration = MysqlConfiguration::default();

        let stopped_mysql_container = StoppedMysqlContainer::default();

        let mysql_container = stopped_mysql_container.run(&mysql_configuration).await.unwrap();

        let host = mysql_container.get_host().await;
        let port = mysql_container.get_host_port_ipv4().await;

        let config = core_configuration(&host, port, &mysql_configuration);

        let driver = initialize_driver(&config);

        run_tests(&driver).await;
        run_maximum_key_expiry_test(&driver).await;
        insert_a_key_that_expires_after_the_maximum_key_expiry(&config).await;
        run_stored_expiry_after_the_maximum_key_expiry_test(&driver, &KEY_THAT_EXPIRES_AFTER_THE_MAXIMUM.parse().unwrap()).await;

        // Idempotency: a second `create_database_tables()` call must be a
        // no-op (embedded `sqlx` migrator skips migrations already recorded
        // in `_sqlx_migrations`).
        driver
            .create_database_tables()
            .await
            .expect("second migration run should be a no-op");

        // Legacy bootstrap: simulate a pre-v4 database (no `_sqlx_migrations`
        // table, all four legacy tables present) and verify
        // `create_database_tables()` seeds the migration history without
        // re-running the embedded migrations.
        driver
            .drop_database_tables()
            .await
            .expect("drop tables before legacy bootstrap test");

        let raw_pool = ::sqlx::mysql::MySqlPoolOptions::new()
            .connect(
                &config
                    .database
                    .as_ref()
                    .expect("MySQL driver test configuration must include a database")
                    .connection_url(),
            )
            .await
            .expect("connect to mysql for raw DDL");
        create_legacy_pre_v4_schema(&raw_pool).await;

        insert_keys_before_the_upgrade(&raw_pool).await;

        driver
            .create_database_tables()
            .await
            .expect("legacy bootstrap should succeed");

        let recorded: i64 = ::sqlx::query_scalar("SELECT COUNT(*) FROM `_sqlx_migrations`")
            .fetch_one(&raw_pool)
            .await
            .expect("count _sqlx_migrations");
        assert_eq!(
            recorded, 5,
            "all migrations should be recorded after bootstrap + migrator run"
        );

        assert_mysql_column_type(&raw_pool, "torrents", "completed", "bigint").await;
        assert_mysql_column_type(&raw_pool, "torrent_aggregate_metrics", "value", "bigint").await;
        assert_keys_survived_the_upgrade(&driver, &raw_pool).await;

        let above_i32_max = 2_200_000_000_u32;
        let info_hash = random_info_hash();

        driver
            .save_torrent_downloads(&info_hash, above_i32_max)
            .await
            .expect("save torrent downloads above i32::MAX should succeed");
        let loaded_torrent_downloads = driver
            .load_torrent_downloads(&info_hash)
            .await
            .expect("load torrent downloads above i32::MAX should succeed");
        assert_eq!(loaded_torrent_downloads, Some(above_i32_max));

        driver
            .save_global_downloads(above_i32_max)
            .await
            .expect("save global downloads above i32::MAX should succeed");
        let loaded_global_downloads = driver
            .load_global_downloads()
            .await
            .expect("load global downloads above i32::MAX should succeed");
        assert_eq!(loaded_global_downloads, Some(above_i32_max));

        // Partial-state rejection: only two of four legacy tables present.
        driver
            .drop_database_tables()
            .await
            .expect("drop tables before partial-state test");
        for stmt in [
            "CREATE TABLE whitelist (id INTEGER PRIMARY KEY AUTO_INCREMENT)",
            "CREATE TABLE torrents (id INTEGER PRIMARY KEY AUTO_INCREMENT)",
        ] {
            ::sqlx::query(stmt).execute(&raw_pool).await.expect("partial DDL");
        }

        let err = driver
            .create_database_tables()
            .await
            .expect_err("partial legacy state must be rejected");
        match err {
            crate::databases::error::Error::LegacyDatabaseNotMigrated { reason, .. } => {
                assert!(reason.contains("apply every pre-v4 migration"));
            }
            other => panic!("unexpected error: {other:?}"),
        }
        drop(raw_pool);

        mysql_container.stop().await;

        Ok(())
    }

    /// Recreate the schema produced by the three pre-v4 manual migrations.
    ///
    /// This raw DDL mirrors the cumulative state of
    /// `migrations/mysql/2024073018*.sql` and
    /// `migrations/mysql/20250527093000_*.sql` after they have been applied
    /// in order. We build it by hand so the legacy-bootstrap test path
    /// can build a database that looks exactly like a pre-v4 tracker on disk
    /// (legacy tables present, no `_sqlx_migrations` row).
    ///
    /// # Legacy compatibility
    ///
    /// Drop this helper at the same time as the
    /// `bootstrap_legacy_schema` function in
    /// `mysql/schema_migrator.rs` — see the legacy-compatibility note on
    /// that function.
    async fn create_legacy_pre_v4_schema(pool: &::sqlx::MySqlPool) {
        for stmt in [
            "CREATE TABLE whitelist (id INTEGER PRIMARY KEY AUTO_INCREMENT, info_hash VARCHAR(40) NOT NULL UNIQUE)",
            "CREATE TABLE torrents (id INTEGER PRIMARY KEY AUTO_INCREMENT, info_hash VARCHAR(40) NOT NULL UNIQUE, completed INTEGER DEFAULT 0 NOT NULL)",
            "CREATE TABLE `keys` (`id` INT NOT NULL AUTO_INCREMENT, `key` VARCHAR(32) NOT NULL, `valid_until` INT(10), PRIMARY KEY (`id`), UNIQUE (`key`))",
            "CREATE TABLE torrent_aggregate_metrics (id INTEGER PRIMARY KEY AUTO_INCREMENT, metric_name VARCHAR(50) NOT NULL UNIQUE, value INTEGER DEFAULT 0 NOT NULL)",
        ] {
            ::sqlx::query(stmt).execute(pool).await.expect("legacy DDL");
        }
    }

    const KEY_THAT_EXPIRES_AFTER_THE_MAXIMUM: &str = "ExpiresAfterTheMaximumKey0000000";

    /// Issue 3095: stores, with raw SQL, a key whose `valid_until` is one second after `MAX_KEY_EXPIRY`: the store
    /// cannot write it, because a `PeerKey` cannot hold such an expiry.
    async fn insert_a_key_that_expires_after_the_maximum_key_expiry(config: &Core) {
        let pool = ::sqlx::mysql::MySqlPoolOptions::new()
            .connect(
                &config
                    .database
                    .as_ref()
                    .expect("MySQL driver test configuration must include a database")
                    .connection_url(),
            )
            .await
            .expect("connect to mysql for raw SQL");

        ::sqlx::query("INSERT INTO `keys` (`key`, `valid_until`) VALUES (?, ?)")
            .bind(KEY_THAT_EXPIRES_AFTER_THE_MAXIMUM)
            .bind(8_210_266_876_800_i64)
            .execute(&pool)
            .await
            .expect("insert a key that expires after the maximum key expiry");
    }

    const KEY_THAT_NEVER_EXPIRES: &str = "NeverExpiresKey00000000000000000";
    const KEY_AT_THE_32_BIT_LIMIT: &str = "ThirtyTwoBitLimitKey000000000000";
    /// The largest expiry, in seconds, that the legacy signed 32-bit column holds (2038-01-19 03:14:07 UTC).
    const LARGEST_EXPIRY_OF_THE_LEGACY_COLUMN: u64 = 2_147_483_647;

    /// Issue 3093: stores, in the pre-v4 schema, one permanent key and one key at the largest expiry
    /// the legacy signed 32-bit `valid_until` column holds.
    async fn insert_keys_before_the_upgrade(pool: &::sqlx::MySqlPool) {
        ::sqlx::query("INSERT INTO `keys` (`key`, `valid_until`) VALUES (?, NULL), (?, ?)")
            .bind(KEY_THAT_NEVER_EXPIRES)
            .bind(KEY_AT_THE_32_BIT_LIMIT)
            .bind(LARGEST_EXPIRY_OF_THE_LEGACY_COLUMN)
            .execute(pool)
            .await
            .expect("insert keys before the upgrade");
    }

    /// Issue 3093: after the upgrade `keys.valid_until` is a nullable `BIGINT`, the keys stored before it
    /// are kept unchanged, and a key that expires after 2038 can be stored.
    async fn assert_keys_survived_the_upgrade(driver: &Arc<Box<dyn Database>>, pool: &::sqlx::MySqlPool) {
        assert_mysql_column_type(pool, "keys", "valid_until", "bigint").await;
        let nullable: Vec<u8> = ::sqlx::query_scalar(
            "SELECT IS_NULLABLE FROM INFORMATION_SCHEMA.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'keys' AND COLUMN_NAME = 'valid_until'",
        )
        .fetch_one(pool)
        .await
        .expect("keys.valid_until nullability query");
        assert_eq!(
            String::from_utf8_lossy(&nullable),
            "YES",
            "keys.valid_until should stay nullable for permanent keys"
        );

        let kept_permanent_key = driver
            .get_key_from_keys(&KEY_THAT_NEVER_EXPIRES.parse().unwrap())
            .await
            .expect("load the permanent key stored before the upgrade")
            .expect("the permanent key stored before the upgrade should be kept");
        assert_eq!(kept_permanent_key.valid_until, None);
        let kept_key_at_the_limit = driver
            .get_key_from_keys(&KEY_AT_THE_32_BIT_LIMIT.parse().unwrap())
            .await
            .expect("load the key stored before the upgrade")
            .expect("the key stored before the upgrade should be kept");
        assert_eq!(
            kept_key_at_the_limit.valid_until,
            Some(key_expiry(LARGEST_EXPIRY_OF_THE_LEGACY_COLUMN))
        );

        let mut key_after_2038 = crate::authentication::key::generate_permanent_key();
        key_after_2038.valid_until = Some(key_expiry(4_294_967_296));
        driver
            .add_key_to_keys(&key_after_2038)
            .await
            .expect("a key that expires after 2038 should be stored after the upgrade");
    }

    async fn assert_mysql_column_type(pool: &::sqlx::MySqlPool, table: &str, column: &str, expected_type: &str) {
        let data_type_bytes: Vec<u8> = ::sqlx::query_scalar(
            "SELECT DATA_TYPE FROM INFORMATION_SCHEMA.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND COLUMN_NAME = ?",
        )
        .bind(table)
        .bind(column)
        .fetch_one(pool)
        .await
        .expect("column type query should succeed");

        let data_type = String::from_utf8_lossy(&data_type_bytes).to_lowercase();

        assert_eq!(data_type, expected_type, "{table}.{column} should be {expected_type}");
    }
}

#[cfg(test)]
mod constructor_tests {
    use rstest::rstest;
    use torrust_tracker_primitives::Driver;

    use super::Mysql;
    use crate::databases::error::Error;

    #[rstest]
    #[case::a_malformed_url("not a url")]
    #[case::a_port_that_is_not_a_number("mysql://user:password@127.0.0.1:port/db")]
    #[tokio::test]
    async fn it_should_report_a_connection_error_of_its_own_driver_when_the_url_cannot_be_parsed(#[case] url: &str) {
        // Act
        let error = Mysql::new(url).err();

        // Assert
        assert!(
            matches!(
                error,
                Some(Error::ConnectionError {
                    driver: Driver::MySQL,
                    ..
                })
            ),
            "an unparsable url should be a connection error of the MySQL driver, got {error:?}"
        );
    }

    #[tokio::test]
    async fn it_should_build_a_lazy_pool_without_connecting_when_the_url_is_well_formed() {
        // Act: nothing listens on port 1, so a constructor that connected would fail
        let driver = Mysql::new("mysql://user:password@127.0.0.1:1/db");

        // Assert
        assert!(
            driver.is_ok(),
            "a well-formed url should build the driver, got {:?}",
            driver.err()
        );
    }
}

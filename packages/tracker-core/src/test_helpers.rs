//! Some generic test helpers functions.

// `pub`, not `pub(crate)`: the parent module is private, and `clippy::redundant_pub_crate` rejects `pub(crate)` here.
#[cfg(test)]
pub mod tests {
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::sync::Arc;

    use rand::RngExt;
    #[cfg(test)]
    use tempfile::TempDir;
    use torrust_clock::DurationSinceUnixEpoch;
    use torrust_info_hash::InfoHash;
    use torrust_tracker_configuration::v3_0_0::Configuration;
    #[cfg(test)]
    use torrust_tracker_configuration::v3_0_0::{core::Core, database::Database};
    use torrust_tracker_primitives::peer::Peer;
    use torrust_tracker_primitives::{AnnounceEvent, NumberOfBytes, PeerId};

    use crate::announce_handler::AnnounceHandler;
    use crate::authentication::key::KeyExpiry;
    use crate::databases::setup::initialize_database;
    use crate::scrape_handler::ScrapeHandler;
    use crate::statistics::persisted::downloads::DatabaseDownloadsMetricRepository;
    use crate::torrent::repository::in_memory::InMemoryTorrentRepository;
    use crate::whitelist::repository::in_memory::InMemoryWhitelist;
    use crate::whitelist::{self};

    /// A key expiry at the given time since the Unix epoch, which the tests build as a literal.
    ///
    /// # Panics
    ///
    /// Panics if the time is after the maximum key expiry.
    #[must_use]
    pub fn key_expiry_at(since_unix_epoch: std::time::Duration) -> KeyExpiry {
        KeyExpiry::new(since_unix_epoch).expect("a test key expiry must not be after the maximum key expiry")
    }

    /// A key expiry of the given whole seconds since the Unix epoch.
    ///
    /// # Panics
    ///
    /// Panics if the seconds are after the maximum key expiry.
    #[must_use]
    pub fn key_expiry(seconds_since_unix_epoch: u64) -> KeyExpiry {
        key_expiry_at(std::time::Duration::from_secs(seconds_since_unix_epoch))
    }

    /// Generates a random `InfoHash`.
    #[must_use]
    pub fn random_info_hash() -> InfoHash {
        let mut rng = rand::rng();
        let mut random_bytes = [0u8; 20];
        rng.fill(&mut random_bytes);

        InfoHash::from_bytes(&random_bytes)
    }

    /// # Panics
    ///
    /// Will panic if the string representation of the info hash is not a valid info hash.
    #[must_use]
    pub fn sample_info_hash() -> InfoHash {
        "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0" // DevSkim: ignore DS173237
            .parse::<InfoHash>()
            .expect("String should be a valid info hash")
    }

    /// # Panics
    ///
    /// Will panic if the string representation of the info hash is not a valid info hash.
    #[must_use]
    pub fn sample_info_hash_one() -> InfoHash {
        "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0" // DevSkim: ignore DS173237
            .parse::<InfoHash>()
            .expect("String should be a valid info hash")
    }

    /// # Panics
    ///
    /// Will panic if the string representation of the info hash is not a valid info hash.
    #[must_use]
    pub fn sample_info_hash_two() -> InfoHash {
        "99c82bb73505a3c0b453f9fa0e881d6e5a32a0c1" // DevSkim: ignore DS173237
            .parse::<InfoHash>()
            .expect("String should be a valid info hash")
    }

    /// Sample peer whose state is not relevant for the tests.
    #[must_use]
    pub fn sample_peer() -> Peer {
        Peer {
            peer_id: PeerId(*b"-qB00000000000000000"),
            peer_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, 1)), 8080),
            updated: DurationSinceUnixEpoch::new(1_669_397_478_934, 0),
            uploaded: NumberOfBytes::new(0),
            downloaded: NumberOfBytes::new(0),
            left: NumberOfBytes::new(0), // No bytes left to download
            event: AnnounceEvent::Completed,
        }
    }

    #[must_use]
    pub fn seeder() -> Peer {
        complete_peer()
    }

    #[must_use]
    pub fn leecher() -> Peer {
        incomplete_peer()
    }

    #[must_use]
    pub fn started_peer() -> Peer {
        incomplete_peer()
    }

    #[must_use]
    pub fn completed_peer() -> Peer {
        complete_peer()
    }

    /// A peer that counts as `complete` is swarm metadata
    /// IMPORTANT!: it only counts if the it has been announce at least once before
    /// announcing the `AnnounceEvent::Completed` event.
    #[must_use]
    pub fn complete_peer() -> Peer {
        Peer {
            peer_id: PeerId(*b"-qB00000000000000001"),
            peer_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, 1)), 8080),
            updated: DurationSinceUnixEpoch::new(1_669_397_478_934, 0),
            uploaded: NumberOfBytes::new(0),
            downloaded: NumberOfBytes::new(0),
            left: NumberOfBytes::new(0), // No bytes left to download
            event: AnnounceEvent::Completed,
        }
    }

    /// A peer that counts as `incomplete` is swarm metadata
    #[must_use]
    pub fn incomplete_peer() -> Peer {
        Peer {
            peer_id: PeerId(*b"-qB00000000000000002"),
            peer_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, 2)), 8080),
            updated: DurationSinceUnixEpoch::new(1_669_397_478_934, 0),
            uploaded: NumberOfBytes::new(0),
            downloaded: NumberOfBytes::new(0),
            left: NumberOfBytes::new(1000), // Still bytes to download
            event: AnnounceEvent::Started,
        }
    }

    #[must_use]
    pub async fn initialize_handlers(config: &Configuration) -> (Arc<AnnounceHandler>, Arc<ScrapeHandler>) {
        let stores = initialize_database(&config.core).await;
        let in_memory_whitelist = Arc::new(InMemoryWhitelist::default());
        let whitelist_authorization = Arc::new(whitelist::authorization::WhitelistAuthorization::new(
            &config.core,
            &in_memory_whitelist,
        ));
        let in_memory_torrent_repository = Arc::new(InMemoryTorrentRepository::default());
        let db_downloads_metric_repository = Arc::new(DatabaseDownloadsMetricRepository::new(&stores.torrent_metrics_store));

        let (announce_handler, scrape_handler) = if config.core.tracker_policy.persistent_torrent_completed_stat {
            (
                Arc::new(AnnounceHandler::new_with_persistent_completed_statistics(
                    &config.core,
                    &whitelist_authorization,
                    &in_memory_torrent_repository,
                    &db_downloads_metric_repository,
                )),
                Arc::new(ScrapeHandler::new_with_persistent_completed_statistics(
                    &whitelist_authorization,
                    &in_memory_torrent_repository,
                    &db_downloads_metric_repository,
                )),
            )
        } else {
            (
                Arc::new(AnnounceHandler::new_public(
                    &config.core,
                    &whitelist_authorization,
                    &in_memory_torrent_repository,
                )),
                Arc::new(ScrapeHandler::new_public(
                    &whitelist_authorization,
                    &in_memory_torrent_repository,
                )),
            )
        };

        (announce_handler, scrape_handler)
    }

    /// A core configuration whose SQLite database lives in a temporary directory owned by this value.
    ///
    /// Dropping the value removes the directory and the database in it, also when the test fails by panicking, so a
    /// test run leaves no database file behind. Keep the value alive for as long as the configuration is used: once
    /// it is dropped, the database path points into a removed directory and opening it fails.
    #[cfg(test)]
    pub struct EphemeralConfiguration {
        pub config: Core,
        _database_directory: TempDir,
    }

    /// # Panics
    ///
    /// Will panic if the temporary directory cannot be created or its path is not valid UTF-8.
    #[cfg(test)]
    #[must_use]
    pub fn ephemeral_configuration() -> EphemeralConfiguration {
        with_ephemeral_database(Core::default())
    }

    /// # Panics
    ///
    /// Will panic if the temporary directory cannot be created or its path is not valid UTF-8.
    #[cfg(test)]
    #[must_use]
    pub fn ephemeral_configuration_for_listed_tracker() -> EphemeralConfiguration {
        with_ephemeral_database(Core {
            listed: true,
            ..Default::default()
        })
    }

    /// A tracker configuration whose SQLite database lives in a temporary directory owned by this value.
    ///
    /// The same lifetime rule as [`EphemeralConfiguration`] applies.
    #[cfg(test)]
    pub struct EphemeralTrackerConfiguration {
        pub config: Configuration,
        _database_directory: TempDir,
    }

    /// Moves the SQLite database of a tracker configuration, for example one from
    /// `torrust_tracker_test_helpers::configuration`, into a temporary directory owned by the returned value.
    ///
    /// # Panics
    ///
    /// Will panic if the temporary directory cannot be created or its path is not valid UTF-8.
    #[cfg(test)]
    #[must_use]
    pub fn ephemeral_tracker_configuration(mut config: Configuration) -> EphemeralTrackerConfiguration {
        let database_directory = tempfile::tempdir().expect("a temporary directory can be created");
        set_sqlite_database_path(&mut config.core, &database_directory.path().join("data.db"));
        EphemeralTrackerConfiguration {
            config,
            _database_directory: database_directory,
        }
    }

    #[cfg(test)]
    fn with_ephemeral_database(mut config: Core) -> EphemeralConfiguration {
        let database_directory = tempfile::tempdir().expect("a temporary directory can be created");
        set_sqlite_database_path(&mut config, &database_directory.path().join("data.db"));
        EphemeralConfiguration {
            config,
            _database_directory: database_directory,
        }
    }

    #[cfg(test)]
    fn set_sqlite_database_path(config: &mut Core, temp_file: &std::path::Path) {
        let database = config.database.get_or_insert_with(Database::default);
        let Database::Sqlite3 { path } = database else {
            unreachable!("default core configuration uses SQLite persistence");
        };
        temp_file.to_str().unwrap().clone_into(path);
    }

    /// Fails when `error` keeps or prints `secret`: in its `Display`, its `Debug`, or the
    /// `Display` of any error in its source chain. The failure message names where the secret
    /// was found but never prints the secret or the text that holds it.
    #[track_caller]
    pub fn assert_holds_no_secret(error: &(dyn std::error::Error + 'static), secret: &str) {
        assert!(!error.to_string().contains(secret), "the error Display holds the test secret");
        assert!(
            !format!("{error:?}").contains(secret),
            "the error Debug holds the test secret"
        );

        let mut source = error.source();
        let mut depth = 1;
        while let Some(error) = source {
            assert!(
                !error.to_string().contains(secret),
                "the Display of source {depth} in the error chain holds the test secret"
            );
            source = error.source();
            depth += 1;
        }
    }
}

//! Torrents manager.
use std::sync::Arc;
use std::time::Duration;

use torrust_clock::DurationSinceUnixEpoch;
use torrust_clock::clock::Time;
use torrust_tracker_configuration::v3_0_0::core::Core;

use super::repository::in_memory::InMemoryTorrentRepository;
use crate::statistics::persisted::downloads::DatabaseDownloadsMetricRepository;
use crate::{CurrentClock, databases};

/// Manages torrent entries in persistent storage and in-memory state.
///
/// It loads persisted torrent data into memory and periodically removes stale
/// peers or torrent entries without active peers.
///
/// This manager relies on two repositories:
///
/// - An **in-memory repository** to provide fast access to the current torrent
///   state.
/// - A **persistent repository** that stores aggregate torrent metrics (e.g.,
///   seeders count) across tracker restarts.
pub struct TorrentsManager {
    /// The tracker configuration.
    config: Core,

    /// The in-memory torrents repository.
    in_memory_torrent_repository: Arc<InMemoryTorrentRepository>,
}

impl TorrentsManager {
    /// Creates a new instance of `TorrentsManager`.
    ///
    /// # Arguments
    ///
    /// * `config` - A reference to the tracker configuration.
    /// * `in_memory_torrent_repository` - A shared reference to the in-memory
    ///   repository of torrents.
    /// # Returns
    ///
    /// A new `TorrentsManager` instance with cloned references of the provided dependencies.
    #[must_use]
    pub fn new(config: &Core, in_memory_torrent_repository: &Arc<InMemoryTorrentRepository>) -> Self {
        Self {
            config: config.clone(),
            in_memory_torrent_repository: in_memory_torrent_repository.clone(),
        }
    }

    /// Loads torrents from the database into the in-memory repository.
    ///
    /// This function retrieves the list of persistent torrent entries (which
    /// include only the aggregate metrics, not the detailed peer lists) from
    /// the database, and then imports that data into the in-memory repository.
    ///
    /// # Errors
    ///
    /// Returns a `databases::error::Error` if unable to load the persistent
    /// torrent data.
    ///
    pub async fn load_torrents_from_database(
        &self,
        db_downloads_metric_repository: &DatabaseDownloadsMetricRepository,
    ) -> Result<(), databases::error::Error> {
        let persistent_torrents = db_downloads_metric_repository.load_all_torrents_downloads().await?;

        self.in_memory_torrent_repository.import_persistent(&persistent_torrents);

        Ok(())
    }

    /// Cleans up torrent entries by removing inactive peers and, optionally,
    /// torrents with no active peers.
    ///
    /// This function performs two cleanup tasks:
    ///
    /// 1. It removes peers from torrent entries that have not been updated
    ///    within a cutoff time. The cutoff time is calculated as the current
    ///    time minus the maximum allowed peer timeout, as specified in the
    ///    tracker policy.
    /// 2. If the tracker is configured to remove peerless torrents
    ///    (`remove_peerless_torrents` is set), it removes entire torrent
    ///    entries that have no active peers.
    pub async fn cleanup_torrents(&self) {
        self.log_aggregate_swarm_metadata().await;

        self.remove_inactive_peers().await;

        self.log_aggregate_swarm_metadata().await;

        self.remove_peerless_torrents().await;

        self.log_aggregate_swarm_metadata().await;
    }

    async fn remove_inactive_peers(&self) {
        self.in_memory_torrent_repository
            .remove_inactive_peers(self.current_cutoff())
            .await;
    }

    fn current_cutoff(&self) -> DurationSinceUnixEpoch {
        CurrentClock::now_sub(&Duration::from_secs(u64::from(self.config.tracker_policy.max_peer_timeout))).unwrap_or_default()
    }

    async fn remove_peerless_torrents(&self) {
        if self.config.tracker_policy.remove_peerless_torrents {
            self.in_memory_torrent_repository
                .remove_peerless_torrents(&self.config.tracker_policy)
                .await;
        }
    }

    async fn log_aggregate_swarm_metadata(&self) {
        // Pre-calculated data
        let aggregate_swarm_metadata = self.in_memory_torrent_repository.get_aggregate_swarm_metadata().await;

        tracing::info!(name: "pre_calculated_aggregate_swarm_metadata",
            torrents = aggregate_swarm_metadata.total_torrents,
            downloads = aggregate_swarm_metadata.total_downloaded,
            seeders = aggregate_swarm_metadata.total_complete,
            leechers = aggregate_swarm_metadata.total_incomplete,
        );

        // Hot data (iterating over data structures)
        let peerless_torrents = self.in_memory_torrent_repository.count_peerless_torrents().await;
        let peers = self.in_memory_torrent_repository.count_peers().await;

        tracing::info!(name: "hot_aggregate_swarm_metadata",
            peerless_torrents = peerless_torrents,
            peers = peers,
        );
    }
}

#[cfg(test)]
mod tests {

    use std::sync::Arc;

    use torrust_tracker_configuration::v3_0_0::core::Core;
    use torrust_tracker_primitives::Driver;
    use torrust_tracker_swarm_coordination_registry::Registry;

    use super::{DatabaseDownloadsMetricRepository, TorrentsManager};
    use crate::databases::error::Error;
    use crate::databases::setup::initialize_database;
    use crate::databases::{MockTorrentMetricsStore, TorrentMetricsStore};
    use crate::test_helpers::tests::{ephemeral_configuration, sample_info_hash};
    use crate::torrent::repository::in_memory::InMemoryTorrentRepository;

    struct TorrentsManagerDeps {
        config: Arc<Core>,
        in_memory_torrent_repository: Arc<InMemoryTorrentRepository>,
        database_persistent_torrent_repository: Arc<DatabaseDownloadsMetricRepository>,
    }

    async fn initialize_torrents_manager(config: &Core) -> (Arc<TorrentsManager>, Arc<TorrentsManagerDeps>) {
        initialize_torrents_manager_with(config.clone()).await
    }

    async fn initialize_torrents_manager_with(config: Core) -> (Arc<TorrentsManager>, Arc<TorrentsManagerDeps>) {
        let swarms = Arc::new(Registry::default());
        let in_memory_torrent_repository = Arc::new(InMemoryTorrentRepository::new(swarms));
        let database = initialize_database(&config).await;
        let database_persistent_torrent_repository =
            Arc::new(DatabaseDownloadsMetricRepository::new(&database.torrent_metrics_store));

        let torrents_manager = Arc::new(TorrentsManager::new(&config, &in_memory_torrent_repository));

        (
            torrents_manager,
            Arc::new(TorrentsManagerDeps {
                config: Arc::new(config),
                in_memory_torrent_repository,
                database_persistent_torrent_repository,
            }),
        )
    }

    #[tokio::test]
    async fn it_should_load_the_numbers_of_downloads_for_all_torrents_from_the_database() {
        let ephemeral = ephemeral_configuration();
        let (torrents_manager, services) = initialize_torrents_manager(&ephemeral.config).await;

        let infohash = sample_info_hash();

        services
            .database_persistent_torrent_repository
            .save_torrent_downloads(&infohash, 1)
            .await
            .unwrap();

        torrents_manager
            .load_torrents_from_database(&services.database_persistent_torrent_repository)
            .await
            .unwrap();

        assert_eq!(
            services
                .in_memory_torrent_repository
                .get(&infohash)
                .unwrap()
                .lock()
                .await
                .metadata()
                .downloaded,
            1
        );
    }

    #[tokio::test]
    async fn it_should_return_the_error_when_loading_the_downloads_fails() {
        // Arrange
        let mut store = MockTorrentMetricsStore::new();
        store
            .expect_load_all_torrents_downloads()
            .returning(|| Box::pin(std::future::ready(Err(Error::UpdateFailed { driver: Driver::Sqlite3 }))));
        let store: Arc<dyn TorrentMetricsStore> = Arc::new(store);
        let downloads_repository = DatabaseDownloadsMetricRepository::new(&store);
        let in_memory_torrent_repository = Arc::new(InMemoryTorrentRepository::new(Arc::new(Registry::default())));
        let torrents_manager = TorrentsManager::new(&ephemeral_configuration().config, &in_memory_torrent_repository);

        // Act
        let result = torrents_manager.load_torrents_from_database(&downloads_repository).await;

        // Assert
        assert!(
            matches!(result, Err(Error::UpdateFailed { driver: Driver::Sqlite3 })),
            "the store's error should be returned unchanged"
        );
    }

    mod cleaning_torrents {
        use std::ops::Add;
        use std::sync::Arc;
        use std::time::Duration;

        use rstest::rstest;
        use torrust_clock::DurationSinceUnixEpoch;
        use torrust_clock::clock::stopped::Stopped;
        use torrust_clock::clock::{self};
        use torrust_info_hash::InfoHash;

        use crate::test_helpers::tests::{ephemeral_configuration, sample_info_hash, sample_peer};
        use crate::torrent::manager::tests::{initialize_torrents_manager, initialize_torrents_manager_with};
        use crate::torrent::repository::in_memory::InMemoryTorrentRepository;

        #[tokio::test]
        async fn it_should_remove_peers_that_have_not_been_updated_after_a_cutoff_time() {
            let ephemeral = ephemeral_configuration();
            let (torrents_manager, services) = initialize_torrents_manager(&ephemeral.config).await;

            let infohash = sample_info_hash();

            clock::Stopped::local_set(&Duration::from_secs(0));

            // Add a peer to the torrent
            let mut peer = sample_peer();
            peer.updated = DurationSinceUnixEpoch::new(0, 0);
            services
                .in_memory_torrent_repository
                .handle_announcement(&infohash, &peer, None)
                .await;

            // Simulate the time has passed 1 second more than the max peer timeout.
            clock::Stopped::local_add(&Duration::from_secs(
                (services.config.tracker_policy.max_peer_timeout + 1).into(),
            ))
            .unwrap();

            torrents_manager.cleanup_torrents().await;

            assert!(services.in_memory_torrent_repository.get(&infohash).is_none());
        }

        #[rstest]
        #[case::a_peer_updated_one_second_before_the_cutoff(-1, 0)]
        #[case::a_peer_updated_exactly_at_the_cutoff(0, 0)]
        #[case::a_peer_updated_one_second_after_the_cutoff(1, 1)]
        #[case::a_peer_updated_now(900, 1)]
        #[tokio::test]
        async fn it_should_keep_only_the_peers_updated_after_the_cutoff_of_the_peer_timeout(
            #[case] seconds_from_the_cutoff: i64,
            #[case] expected_peers: usize,
        ) {
            // Arrange
            let ephemeral = ephemeral_configuration();
            let (torrents_manager, services) = initialize_torrents_manager(&ephemeral.config).await;
            let timeout = u64::from(services.config.tracker_policy.max_peer_timeout);
            assert_eq!(timeout, 900, "the case that is updated now assumes the default timeout");
            let now = Duration::from_secs(10_000);
            clock::Stopped::local_set(&now);
            let cutoff = now.saturating_sub(Duration::from_secs(timeout));
            let mut peer = sample_peer();
            peer.updated = Duration::from_secs(cutoff.as_secs().checked_add_signed(seconds_from_the_cutoff).unwrap());
            services
                .in_memory_torrent_repository
                .handle_announcement(&sample_info_hash(), &peer, None)
                .await;

            // Act
            torrents_manager.cleanup_torrents().await;

            // Assert
            assert_eq!(services.in_memory_torrent_repository.count_peers().await, expected_peers);
        }

        async fn add_a_peerless_torrent(infohash: &InfoHash, in_memory_torrent_repository: &Arc<InMemoryTorrentRepository>) {
            // Add a peer to the torrent
            let mut peer = sample_peer();
            peer.updated = DurationSinceUnixEpoch::new(0, 0);
            in_memory_torrent_repository.handle_announcement(infohash, &peer, None).await;

            // Remove the peer. The torrent is now peerless.
            in_memory_torrent_repository
                .remove_inactive_peers(peer.updated.add(Duration::from_secs(1)))
                .await;
        }

        #[tokio::test]
        async fn it_should_remove_torrents_that_have_no_peers_when_it_is_configured_to_do_so() {
            let mut ephemeral = ephemeral_configuration();
            ephemeral.config.tracker_policy.remove_peerless_torrents = true;

            let (torrents_manager, services) = initialize_torrents_manager_with(ephemeral.config.clone()).await;

            let infohash = sample_info_hash();

            add_a_peerless_torrent(&infohash, &services.in_memory_torrent_repository).await;

            torrents_manager.cleanup_torrents().await;

            assert!(services.in_memory_torrent_repository.get(&infohash).is_none());
        }

        #[tokio::test]
        async fn it_should_retain_peerless_torrents_when_it_is_configured_to_do_so() {
            let mut ephemeral = ephemeral_configuration();
            ephemeral.config.tracker_policy.remove_peerless_torrents = false;

            let (torrents_manager, services) = initialize_torrents_manager_with(ephemeral.config.clone()).await;

            let infohash = sample_info_hash();

            add_a_peerless_torrent(&infohash, &services.in_memory_torrent_repository).await;

            torrents_manager.cleanup_torrents().await;

            assert!(services.in_memory_torrent_repository.get(&infohash).is_some());
        }
    }
}

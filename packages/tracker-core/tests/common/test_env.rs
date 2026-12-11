use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::task::{JoinHandle, yield_now};
use tokio::time::{Instant, sleep, timeout_at};
use tokio_util::sync::{CancellationToken, DropGuard};
use torrust_clock::DurationSinceUnixEpoch;
use torrust_info_hash::InfoHash;
use torrust_metrics::label::LabelSet;
use torrust_metrics::metric::MetricName;
use torrust_tracker_configuration::v3_0_0::core::Core;
use torrust_tracker_core::announce_handler::PeersWanted;
use torrust_tracker_core::container::TrackerCoreContainer;
use torrust_tracker_core::statistics::TRACKER_CORE_PERSISTED_TORRENTS_DOWNLOADS_TOTAL;
use torrust_tracker_core::statistics::persisted::load_persisted_metrics;
use torrust_tracker_events::drain::DEFAULT_DRAIN_TIMEOUT;
use torrust_tracker_primitives::peer::Peer;
use torrust_tracker_primitives::swarm_metadata::SwarmMetadata;
use torrust_tracker_primitives::{AnnounceData, AnnounceEvent, ScrapeData};
use torrust_tracker_swarm_coordination_registry::container::SwarmCoordinationRegistryContainer;

/// Time `TestEnv::stop` allows, in total, for every listener to finish after cancellation.
const LISTENERS_STOP_TIMEOUT: Duration = Duration::from_secs(5);

/// Time the waits of this fixture allow for the event they wait for.
pub const WAIT_TIMEOUT: Duration = Duration::from_secs(5);

/// Polls `condition` every `poll_interval` until it holds, and returns whether it was observed
/// to hold at or before the deadline of `timeout`.
///
/// One absolute deadline bounds the whole wait: the awaited reads of `condition` and the sleeps
/// between polls. `tokio::time::timeout_at` polls the wrapped future before it checks its deadline, so a
/// task woken late can see the condition hold after the deadline; the final comparison counts
/// that as not held.
pub async fn wait_until<F, Fut>(timeout: Duration, poll_interval: Duration, mut condition: F) -> bool
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let deadline = Instant::now() + timeout;

    let finished_in_time = timeout_at(deadline, async {
        while !condition().await {
            sleep(poll_interval).await;
        }
    })
    .await
    .is_ok();

    finished_in_time && Instant::now() <= deadline
}

pub struct TestEnv {
    pub swarm_coordination_registry_container: Arc<SwarmCoordinationRegistryContainer>,
    pub tracker_core_container: Arc<TrackerCoreContainer>,
    listeners: Listeners,
}

/// The listener tasks a [`TestEnv`] runs and the token that stops them.
///
/// Dropping a `CancellationToken` does not cancel it, so the token is held through a
/// `DropGuard`: an environment dropped without `stop()` still cancels its listeners.
struct Listeners {
    cancellation_token: CancellationToken,
    _cancel_on_drop: DropGuard,
    handles: Vec<(&'static str, JoinHandle<()>)>,
}

impl Listeners {
    fn new() -> Self {
        let cancellation_token = CancellationToken::new();

        Self {
            _cancel_on_drop: cancellation_token.clone().drop_guard(),
            cancellation_token,
            handles: Vec::new(),
        }
    }

    fn token(&self) -> CancellationToken {
        self.cancellation_token.clone()
    }

    fn add(&mut self, name: &'static str, handle: JoinHandle<()>) {
        self.handles.push((name, handle));
    }

    /// Cancels every listener, then joins all of them before the shared deadline.
    ///
    /// Every handle is joined before any failure is reported, so one listener that
    /// panics or hangs does not leave the others running.
    async fn stop(&mut self) -> Result<(), String> {
        self.cancellation_token.cancel();

        let deadline = Instant::now() + LISTENERS_STOP_TIMEOUT;
        let mut failures = Vec::new();

        for (name, mut handle) in std::mem::take(&mut self.handles) {
            match timeout_at(deadline, &mut handle).await {
                Ok(Ok(())) => {}
                Ok(Err(error)) => failures.push(format!("{name} listener failed: {error}")),
                Err(_elapsed) => {
                    handle.abort();
                    failures.push(format!(
                        "{name} listener did not stop within {LISTENERS_STOP_TIMEOUT:?} of cancellation"
                    ));
                }
            }
        }

        if failures.is_empty() {
            Ok(())
        } else {
            Err(failures.join("; "))
        }
    }
}

impl TestEnv {
    #[must_use]
    pub async fn started(core_config: Core) -> Self {
        let mut test_env = Self::new(core_config).await;
        test_env.start().await;
        test_env
    }

    #[must_use]
    pub async fn new(core_config: Core) -> Self {
        let core_config = Arc::new(core_config);

        let swarm_coordination_registry_container = Arc::new(SwarmCoordinationRegistryContainer::initialize(
            core_config.tracker_usage_statistics.into(),
        ));

        let tracker_core_container = Arc::new(
            TrackerCoreContainer::initialize_from(
                &core_config,
                &swarm_coordination_registry_container,
                core_config.database.as_ref(),
            )
            .await
            .expect("tracker core test environment requires valid composition"),
        );

        Self {
            swarm_coordination_registry_container,
            tracker_core_container,
            listeners: Listeners::new(),
        }
    }

    pub async fn start(&mut self) {
        let now = DurationSinceUnixEpoch::from_secs(0);
        if self
            .tracker_core_container
            .core_config
            .tracker_policy
            .persistent_torrent_completed_stat
        {
            self.load_persisted_metrics(now).await;
        }
        self.run_jobs();
    }

    async fn load_persisted_metrics(&self, now: DurationSinceUnixEpoch) {
        load_persisted_metrics(
            &self.tracker_core_container.stats_repository,
            &self
                .tracker_core_container
                .persistence
                .as_ref()
                .expect("tracker core test environment requires persistence")
                .db_downloads_metric_repository,
            now,
        )
        .await
        .unwrap();
    }

    fn run_jobs(&mut self) {
        let swarm_statistics_listener =
            torrust_tracker_swarm_coordination_registry::statistics::event::listener::run_event_listener(
                self.swarm_coordination_registry_container.event_bus.receiver(),
                self.listeners.token(),
                &self.swarm_coordination_registry_container.stats_repository,
                DEFAULT_DRAIN_TIMEOUT,
            );
        self.listeners.add("swarm statistics", swarm_statistics_listener);

        let in_memory_statistics_listener = torrust_tracker_core::statistics::event::listener::run_in_memory_event_listener(
            self.swarm_coordination_registry_container.event_bus.receiver(),
            self.listeners.token(),
            &self.tracker_core_container.stats_repository,
            DEFAULT_DRAIN_TIMEOUT,
        );
        self.listeners.add("in-memory statistics", in_memory_statistics_listener);

        if self
            .tracker_core_container
            .core_config
            .tracker_policy
            .persistent_torrent_completed_stat
        {
            let persistent_statistics_listener =
                torrust_tracker_core::statistics::event::listener::run_persistent_completed_statistics_event_listener(
                    self.swarm_coordination_registry_container.event_bus.receiver(),
                    self.listeners.token(),
                    &self
                        .tracker_core_container
                        .persistence
                        .as_ref()
                        .expect("tracker core test environment requires persistence")
                        .db_downloads_metric_repository,
                    &self.tracker_core_container.stats_repository,
                    DEFAULT_DRAIN_TIMEOUT,
                );
            self.listeners
                .add("persistent completed statistics", persistent_statistics_listener);
        }

        // No wait is needed for the listeners to be ready. Each one took its receiver from the
        // event bus above, before its task was spawned, and a broadcast receiver buffers every
        // event sent after it was created (up to the 65,536-event channel capacity). An event
        // published after this function returns reaches the listeners even if their tasks have
        // not been polled yet.
    }

    /// Cancels the event listeners and waits for all of them to finish.
    ///
    /// Dropping the environment without calling this still cancels them, but cannot
    /// wait for them.
    ///
    /// # Errors
    ///
    /// Returns every listener that panicked or did not finish within the stop timeout.
    pub async fn stop(&mut self) -> Result<(), String> {
        self.listeners.stop().await
    }

    pub async fn announce_peer_started(&self, mut peer: Peer, remote_client_ip: &IpAddr, info_hash: &InfoHash) -> AnnounceData {
        peer.event = AnnounceEvent::Started;

        let announce_data = self
            .tracker_core_container
            .announce_handler
            .handle_announcement(info_hash, &mut peer, remote_client_ip, None, &PeersWanted::AsManyAsPossible)
            .await
            .unwrap();

        // Give time to the event listeners to process the event
        yield_now().await;

        announce_data
    }

    pub async fn announce_peer_completed(&self, mut peer: Peer, remote_client_ip: &IpAddr, info_hash: &InfoHash) -> AnnounceData {
        peer.event = AnnounceEvent::Completed;

        let announce_data = self
            .tracker_core_container
            .announce_handler
            .handle_announcement(info_hash, &mut peer, remote_client_ip, None, &PeersWanted::AsManyAsPossible)
            .await
            .unwrap();

        // Give time to the event listeners to process the event
        yield_now().await;

        announce_data
    }

    pub async fn scrape(&self, info_hash: &InfoHash) -> ScrapeData {
        self.tracker_core_container
            .scrape_handler
            .handle_scrape(&vec![*info_hash])
            .await
            .unwrap()
    }

    pub async fn increase_number_of_downloads(&self, peer: Peer, remote_client_ip: &IpAddr, info_hash: &InfoHash) {
        let _announce_data = self.announce_peer_started(peer, remote_client_ip, info_hash).await;
        let announce_data = self.announce_peer_completed(peer, remote_client_ip, info_hash).await;

        assert_eq!(announce_data.stats.downloads(), 1);
    }

    pub async fn get_swarm_metadata(&self, info_hash: &InfoHash) -> Option<SwarmMetadata> {
        self.swarm_coordination_registry_container
            .swarms
            .get_swarm_metadata(info_hash)
            .await
    }

    /// Waits until the global download count reaches `expected` both in the database and in the
    /// in-memory `tracker_core_persisted_torrents_downloads_total` counter, with a 5-second
    /// timeout.
    ///
    /// The event listener awaits the database write first and increments the in-memory counter
    /// only after it, so waiting for the database alone leaves a short window where the counter
    /// still reads the old value. Waiting for both avoids a race with assertions on the counter
    /// and with the creation of a new `TestEnv` that reads from that same database.
    pub async fn wait_for_global_downloads_persisted(&self, expected: u64) {
        let torrent_metrics_store = &self
            .tracker_core_container
            .persistence
            .as_ref()
            .expect("tracker core test environment requires persistence")
            .database_stores
            .torrent_metrics_store;
        let stats_repository = &self.tracker_core_container.stats_repository;

        let persisted = wait_until(WAIT_TIMEOUT, Duration::from_millis(50), || async {
            let downloads_in_database = torrent_metrics_store
                .load_global_downloads()
                .await
                .expect("loading the global downloads from the database should not fail");
            let persisted_in_database = downloads_in_database.is_some_and(|downloads| u64::from(downloads) >= expected);

            let persisted_in_memory = stats_repository.get_torrents_downloads_persisted_total().await >= expected;

            persisted_in_database && persisted_in_memory
        })
        .await;

        assert!(
            persisted,
            "Timed out waiting for global downloads to be persisted to the database and the in-memory counter"
        );
    }

    /// Waits until the in-memory `tracker_core_in_session_torrents_downloads_total` counter
    /// reaches `expected`, with a 5-second timeout.
    ///
    /// Unlike [`Self::wait_for_global_downloads_persisted`] it needs no persistence: it serves
    /// environments without a database, where only the in-memory statistics listener counts
    /// completed downloads.
    pub async fn wait_for_in_session_downloads(&self, expected: u64) {
        let stats_repository = &self.tracker_core_container.stats_repository;

        let reached = wait_until(WAIT_TIMEOUT, Duration::from_millis(50), || async {
            stats_repository.get_torrents_downloads_in_session_total().await >= expected
        })
        .await;

        assert!(
            reached,
            "Timed out waiting for the in-session downloads counter to reach the expected value"
        );
    }

    /// Writes the global downloads count straight into the database, without
    /// touching the in-memory `tracker_core_persisted_torrents_downloads_total`
    /// counter.
    pub async fn persist_global_downloads(&self, downloads: u32) {
        self.tracker_core_container
            .persistence
            .as_ref()
            .expect("tracker core test environment requires persistence")
            .database_stores
            .torrent_metrics_store
            .save_global_downloads(downloads)
            .await
            .unwrap();
    }

    /// Increments the in-memory `tracker_core_persisted_torrents_downloads_total`
    /// counter by one, as the event listener does after a successful database write.
    pub async fn increment_persisted_downloads_counter(&self) {
        self.tracker_core_container
            .stats_repository
            .increment_counter(
                &MetricName::new(TRACKER_CORE_PERSISTED_TORRENTS_DOWNLOADS_TOTAL),
                &LabelSet::default(),
                DurationSinceUnixEpoch::from_secs(0),
            )
            .await
            .unwrap();
    }

    /// Writes a torrent's downloads count straight into the database, as a
    /// previous tracker run would have left it.
    pub async fn persist_torrent_downloads(&self, info_hash: &InfoHash, downloads: u32) {
        self.tracker_core_container
            .persistence
            .as_ref()
            .expect("tracker core test environment requires persistence")
            .database_stores
            .torrent_metrics_store
            .save_torrent_downloads(info_hash, downloads)
            .await
            .unwrap();
    }

    pub async fn remove_swarm(&self, info_hash: &InfoHash) {
        self.swarm_coordination_registry_container
            .swarms
            .remove(info_hash)
            .await
            .unwrap();
    }

    pub async fn get_counter_value(&self, metric_name: &str) -> u64 {
        self.tracker_core_container
            .stats_repository
            .read_metrics(|metrics| {
                metrics
                    .metric_collection()
                    .get_counter_value(&MetricName::new(metric_name), &LabelSet::default())
                    .unwrap()
                    .value()
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::time::timeout;

    use super::{TestEnv, wait_until};
    use crate::common::fixtures::{EphemeralConfiguration, ephemeral_configuration};

    /// How long a test that expects the wait to still be pending lets it run. The wait always
    /// spends this time, so it stays short.
    const STILL_PENDING_AFTER: Duration = Duration::from_millis(500);

    /// How long the test that expects the wait to finish lets it run. The wait returns on its
    /// first poll, so this only matters on a loaded host; it stays below the helper's own
    /// 5-second bound so this test's message is the one reported.
    const FINISHES_WITHIN: Duration = Duration::from_secs(4);

    /// Builds an environment with persistence enabled and no listener running, so only the
    /// test changes the database value and the in-memory persisted downloads counter.
    async fn test_env_without_listeners() -> (TestEnv, EphemeralConfiguration) {
        let ephemeral = ephemeral_configuration();
        let mut core_config = ephemeral.config.clone();
        core_config.tracker_policy.persistent_torrent_completed_stat = true;
        (TestEnv::new(core_config).await, ephemeral)
    }

    #[tokio::test]
    async fn it_should_keep_waiting_for_the_persisted_global_downloads_when_only_the_database_has_reached_the_expected_value() {
        // Arrange
        let (test_env, _ephemeral) = test_env_without_listeners().await;
        test_env.persist_global_downloads(1).await;
        // The in-memory persisted downloads counter stays at its initial 0: no listener runs.

        // Act
        let wait = timeout(STILL_PENDING_AFTER, test_env.wait_for_global_downloads_persisted(1)).await;

        // Assert
        assert!(
            wait.is_err(),
            "the wait for 1 persisted global download should still be pending after {STILL_PENDING_AFTER:?} \
             while the database holds 1 and the in-memory persisted downloads counter is still 0"
        );
    }

    #[tokio::test]
    async fn it_should_keep_waiting_for_the_persisted_global_downloads_when_only_the_in_memory_counter_has_reached_the_expected_value()
     {
        // Arrange
        let (test_env, _ephemeral) = test_env_without_listeners().await;
        test_env.increment_persisted_downloads_counter().await;
        // The database holds no global downloads value: nothing has been written to it.

        // Act
        let wait = timeout(STILL_PENDING_AFTER, test_env.wait_for_global_downloads_persisted(1)).await;

        // Assert
        assert!(
            wait.is_err(),
            "the wait for 1 persisted global download should still be pending after {STILL_PENDING_AFTER:?} \
             while the in-memory persisted downloads counter holds 1 and the database holds no value"
        );
    }

    #[tokio::test]
    async fn it_should_finish_waiting_for_the_persisted_global_downloads_when_the_database_and_the_in_memory_counter_have_reached_the_expected_value()
     {
        // Arrange
        let (test_env, _ephemeral) = test_env_without_listeners().await;
        test_env.persist_global_downloads(1).await;
        test_env.increment_persisted_downloads_counter().await;

        // Act
        let wait = timeout(FINISHES_WITHIN, test_env.wait_for_global_downloads_persisted(1)).await;

        // Assert
        assert!(
            wait.is_ok(),
            "the wait for 1 persisted global download should finish within {FINISHES_WITHIN:?} \
             when both the database and the in-memory persisted downloads counter hold 1"
        );
    }

    #[tokio::test]
    async fn it_should_report_a_condition_that_holds_on_the_first_poll() {
        // Arrange and Act
        let held = wait_until(FINISHES_WITHIN, Duration::from_millis(10), || async { true }).await;

        // Assert
        assert!(held, "a condition that holds at once should be reported as held");
    }

    #[tokio::test]
    async fn it_should_not_report_a_condition_that_never_holds() {
        // Arrange and Act
        // The outer timeout turns a poller that lost its deadline into a failed test instead of a hang.
        let wait = timeout(
            FINISHES_WITHIN,
            wait_until(Duration::from_millis(100), Duration::from_millis(10), || async { false }),
        )
        .await;

        // Assert
        let held = wait.expect("the wait should give up at its own deadline, not run on");
        assert!(!held, "a condition that never holds should not be reported as held");
    }

    #[tokio::test]
    async fn it_should_not_report_a_condition_that_holds_only_after_the_deadline() {
        // Arrange
        // The condition blocks the thread past the deadline and then holds, so the wrapped
        // future completes on a poll that starts before the deadline and ends after it.
        let timeout = Duration::from_millis(50);

        // Act
        let held = wait_until(timeout, Duration::from_millis(10), || async {
            std::thread::sleep(timeout * 2);
            true
        })
        .await;

        // Assert
        assert!(
            !held,
            "a condition that holds only after the {timeout:?} deadline should not be reported as held"
        );
    }
}

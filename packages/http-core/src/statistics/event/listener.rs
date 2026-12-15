// adr: docs/adrs/20261215153316_accept_losing_statistics_events_under_high_load.md
// A lagged listener logs a warning, skips the lost events and continues.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use torrust_clock::clock::Time;
/// The drain timeout the application gives every listener (see [`torrust_tracker_events::drain`]),
/// re-exported so the HTTP server's tests need no direct dependency on `torrust-tracker-events`.
pub use torrust_tracker_events::drain::DEFAULT_DRAIN_TIMEOUT;
use torrust_tracker_events::drain::drain;
use torrust_tracker_events::log_drain_report;
use torrust_tracker_events::receiver::RecvError;
use torrust_tracker_events::shutdown::Completion;
use torrust_tracker_primitives::ConfigurationInstanceId;

use super::handler::handle_event;
use crate::event::receiver::Receiver;
use crate::statistics::repository::Repository;
use crate::{CurrentClock, HTTP_TRACKER_LOG_TARGET};

#[must_use]
pub fn run_event_listener(
    receiver: Receiver,
    cancellation_token: CancellationToken,
    repository: &Arc<Repository>,
    metrics_policy: BTreeMap<ConfigurationInstanceId, bool>,
    drain_timeout: Duration,
) -> JoinHandle<()> {
    let stats_repository = repository.clone();
    tokio::spawn(async move {
        let _ = run_event_listener_unspawned(receiver, cancellation_token, stats_repository, metrics_policy, drain_timeout).await;

        tracing::info!(target: HTTP_TRACKER_LOG_TARGET, "HTTP tracker core event listener finished");
    })
}

/// Runs the listener without spawning so a caller can retain task ownership.
///
/// After cancellation the listener keeps handling the events already queued for it until its
/// queue is empty or `drain_timeout` expires (see [`drain`]), logs what it did, and returns
/// [`Completion::Cancelled`].
pub async fn run_event_listener_unspawned(
    receiver: Receiver,
    cancellation_token: CancellationToken,
    stats_repository: Arc<Repository>,
    metrics_policy: BTreeMap<ConfigurationInstanceId, bool>,
    drain_timeout: Duration,
) -> Completion {
    let (enabled_instances, disabled_instances) = count_instances_by_statistics_policy(&metrics_policy);
    tracing::info!(target: HTTP_TRACKER_LOG_TARGET, enabled_instances, disabled_instances, "Starting HTTP tracker core event listener");
    dispatch_events(receiver, cancellation_token, stats_repository, metrics_policy, drain_timeout).await
}

/// Counts the instances with usage statistics enabled and disabled, in that order.
fn count_instances_by_statistics_policy(metrics_policy: &BTreeMap<ConfigurationInstanceId, bool>) -> (usize, usize) {
    let enabled_instances = metrics_policy.values().filter(|enabled| **enabled).count();
    (enabled_instances, metrics_policy.len() - enabled_instances)
}

async fn dispatch_events(
    mut receiver: Receiver,
    cancellation_token: CancellationToken,
    stats_repository: Arc<Repository>,
    metrics_policy: BTreeMap<ConfigurationInstanceId, bool>,
    drain_timeout: Duration,
) -> Completion {
    // issue: #2039
    // Metrics policy is enforced here, at the aggregate-repository consumer,
    // rather than when the objective fact is produced.
    loop {
        tokio::select! {
            biased;

            () = cancellation_token.cancelled() => {
                tracing::info!(target: HTTP_TRACKER_LOG_TARGET, "Received cancellation request, draining HTTP tracker core event listener.");

                drain_events(&mut receiver, drain_timeout, &stats_repository, &metrics_policy).await;

                return Completion::Cancelled;
            }

            result = receiver.recv() => {
                if should_stop_after_receiving_event(result, &stats_repository, &metrics_policy).await {
                    return Completion::Completed;
                }
            }
        }
    }
}

/// Handles the events still queued for the listener after its cancellation, within the timeout,
/// and logs what the drain did. The metrics policy applies to a drained event as to any other.
async fn drain_events(
    receiver: &mut Receiver,
    drain_timeout: Duration,
    stats_repository: &Arc<Repository>,
    metrics_policy: &BTreeMap<ConfigurationInstanceId, bool>,
) {
    let report = drain(&mut **receiver, drain_timeout, |event| {
        handle_received_event(event, stats_repository, metrics_policy)
    })
    .await;

    log_drain_report!(HTTP_TRACKER_LOG_TARGET, "http_tracker_core_statistics", report);
}

async fn should_stop_after_receiving_event(
    result: Result<crate::event::Event, RecvError>,
    stats_repository: &Arc<Repository>,
    metrics_policy: &BTreeMap<ConfigurationInstanceId, bool>,
) -> bool {
    match result {
        Ok(event) => {
            handle_received_event(event, stats_repository, metrics_policy).await;
            false
        }
        Err(RecvError::Closed) => {
            tracing::info!(target: HTTP_TRACKER_LOG_TARGET, "Http tracker core statistics receiver closed.");
            true
        }
        Err(RecvError::Lagged(n)) => {
            tracing::warn!(target: HTTP_TRACKER_LOG_TARGET, "Http tracker core statistics receiver lagged by {} events.", n);
            false
        }
    }
}

async fn handle_received_event(
    event: crate::event::Event,
    stats_repository: &Arc<Repository>,
    metrics_policy: &BTreeMap<ConfigurationInstanceId, bool>,
) {
    let configuration_instance_id = event_connection_id(&event);

    match metrics_policy.get(&configuration_instance_id).copied() {
        Some(true) => handle_event(event, stats_repository, CurrentClock::now()).await,
        Some(false) => tracing::trace!(
            target: HTTP_TRACKER_LOG_TARGET,
            service_role = %configuration_instance_id.service_role(),
            instance_index = configuration_instance_id.instance_index(),
            "Ignoring HTTP tracker event: usage statistics are disabled for this instance"
        ),
        None => tracing::error!(
            target: HTTP_TRACKER_LOG_TARGET,
            service_role = %configuration_instance_id.service_role(),
            instance_index = configuration_instance_id.instance_index(),
            "Received an HTTP tracker event from an instance that has no statistics policy entry"
        ),
    }
}

const fn event_connection_id(event: &crate::event::Event) -> ConfigurationInstanceId {
    match event {
        crate::event::Event::TcpAnnounce { connection, .. } | crate::event::Event::TcpScrape { connection, .. } => {
            connection.configuration_instance_id()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, VecDeque};
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::sync::Arc;
    use std::time::Duration;

    use futures::future::BoxFuture;
    use rstest::rstest;
    use tokio_util::sync::CancellationToken;
    use torrust_clock::DurationSinceUnixEpoch;
    use torrust_clock::clock::stopped::Stopped as _;
    use torrust_metrics::metric_name;
    use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
    use torrust_tracker_events::drain::DEFAULT_DRAIN_TIMEOUT;
    use torrust_tracker_events::receiver::{RecvError, TryRecvError};
    use torrust_tracker_events::shutdown::Completion;
    use torrust_tracker_http_protocol::v1::services::peer_ip_resolver::{RemoteClientAddr, ResolvedIp};
    use torrust_tracker_primitives::{ConfigurationInstanceId, ServiceRole};
    use torrust_tracker_test_helpers::logging::capture_logs_in_scope;

    use super::{dispatch_events, run_event_listener, run_event_listener_unspawned};
    use crate::CurrentClock;
    use crate::event::receiver::Receiver;
    use crate::event::{ConnectionContext, Event};
    use crate::statistics::metrics::Metrics;
    use crate::statistics::repository::Repository;
    use crate::statistics::{HTTP_TRACKER_CORE_REQUESTS_RECEIVED_TOTAL, describe_metrics};
    use crate::tests::{sample_info_hash, sample_peer_using_ipv4};

    struct ScriptedReceiver {
        results: VecDeque<Result<Event, RecvError>>,
    }

    impl ScriptedReceiver {
        fn new(results: impl IntoIterator<Item = Result<Event, RecvError>>) -> Self {
            Self {
                results: results.into_iter().collect(),
            }
        }
    }

    impl torrust_tracker_events::receiver::Receiver for ScriptedReceiver {
        type Event = Event;

        fn recv(&mut self) -> BoxFuture<'_, Result<Self::Event, RecvError>> {
            // Lazy, like a real receiver: `select!` creates this future even when another branch wins,
            // and an eager pop would consume an event the drain must still see.
            Box::pin(async move { self.results.pop_front().unwrap_or(Err(RecvError::Closed)) })
        }

        fn try_recv(&mut self) -> Result<Self::Event, TryRecvError> {
            match self.results.pop_front() {
                Some(Ok(event)) => Ok(event),
                Some(Err(RecvError::Closed)) => Err(TryRecvError::Closed),
                Some(Err(RecvError::Lagged(skipped))) => Err(TryRecvError::Lagged(skipped)),
                None => Err(TryRecvError::Empty),
            }
        }

        fn len(&self) -> usize {
            self.results.iter().filter(|result| result.is_ok()).count()
        }
    }

    fn connection(configuration_instance_id: ConfigurationInstanceId) -> ConnectionContext {
        ConnectionContext::new(
            configuration_instance_id,
            RemoteClientAddr::new(ResolvedIp::FromSocketAddr(IpAddr::V4(Ipv4Addr::LOCALHOST)), Some(8080)),
            ServiceBinding::new(Protocol::HTTP, SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 7070)).unwrap(),
        )
    }

    fn scrape_event(configuration_instance_id: ConfigurationInstanceId) -> Event {
        Event::TcpScrape {
            connection: connection(configuration_instance_id),
            truncated: false,
        }
    }

    fn announce_event(configuration_instance_id: ConfigurationInstanceId) -> Event {
        Event::TcpAnnounce {
            connection: connection(configuration_instance_id),
            info_hash: sample_info_hash(),
            announcement: sample_peer_using_ipv4(),
        }
    }

    /// The instance whose metrics are enabled in the policy of the tests below.
    fn enabled_id() -> ConfigurationInstanceId {
        ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0)
    }

    /// The instance whose metrics are disabled in the policy of the tests below.
    fn disabled_id() -> ConfigurationInstanceId {
        ConfigurationInstanceId::new(ServiceRole::HttpTracker, 1)
    }

    fn live_token() -> CancellationToken {
        CancellationToken::new()
    }

    fn cancelled_token() -> CancellationToken {
        let cancellation_token = CancellationToken::new();
        cancellation_token.cancel();
        cancellation_token
    }

    /// The four public counters: IPv4 announces, IPv4 scrapes, IPv6 announces, IPv6 scrapes.
    async fn counters(repository: &Repository) -> (u64, u64, u64, u64) {
        repository
            .read_metrics(|metrics| {
                (
                    metrics.tcp4_announces_handled(),
                    metrics.tcp4_scrapes_handled(),
                    metrics.tcp6_announces_handled(),
                    metrics.tcp6_scrapes_handled(),
                )
            })
            .await
    }

    #[tokio::test]
    async fn it_should_stop_when_the_receiver_is_closed() {
        // Arrange
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Err(RecvError::Closed)]));
        let repository = Arc::new(Repository::new());

        // Act
        dispatch_events(
            receiver,
            CancellationToken::new(),
            repository.clone(),
            BTreeMap::new(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        assert_eq!(repository.read_metrics(Metrics::tcp4_scrapes_handled).await, 0);
    }

    #[tokio::test]
    async fn it_should_continue_after_lag_and_process_an_enabled_event() {
        // Arrange
        let enabled_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([
            Err(RecvError::Lagged(2)),
            Ok(scrape_event(enabled_id)),
            Err(RecvError::Closed),
        ]));
        let repository = Arc::new(Repository::new());

        // Act
        dispatch_events(
            receiver,
            CancellationToken::new(),
            repository.clone(),
            [(enabled_id, true)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        assert_eq!(repository.read_metrics(Metrics::tcp4_scrapes_handled).await, 1);
    }

    #[tokio::test]
    async fn it_should_handle_a_queued_event_then_return_cancelled_when_cancellation_is_already_pending() {
        // Arrange
        // A scrape event from a metrics-enabled instance is queued for the listener, and its token is
        // cancelled before the listener takes the event.
        let enabled_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Ok(scrape_event(enabled_id))]));
        let cancellation_token = CancellationToken::new();
        cancellation_token.cancel();
        let repository = Arc::new(Repository::new());

        // Act
        let completion = dispatch_events(
            receiver,
            cancellation_token,
            repository.clone(),
            [(enabled_id, true)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        // The queued scrape is counted, and the listener reports that it stopped because of the
        // cancellation.
        assert_eq!(
            repository.read_metrics(Metrics::tcp4_scrapes_handled).await,
            1,
            "`tcp4_scrapes_handled` counted after the queued event was drained"
        );
        assert_eq!(completion, Completion::Cancelled, "a drained listener must return Cancelled");
    }

    #[tokio::test]
    async fn it_should_leave_the_queued_event_unprocessed_and_return_cancelled_when_the_drain_timeout_has_expired() {
        // Arrange
        // The same queued scrape and cancelled token, with a drain timeout of zero, so it has expired
        // before the first event could be admitted.
        let enabled_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Ok(scrape_event(enabled_id))]));
        let cancellation_token = CancellationToken::new();
        cancellation_token.cancel();
        let repository = Arc::new(Repository::new());

        // Act
        let completion = dispatch_events(
            receiver,
            cancellation_token,
            repository.clone(),
            [(enabled_id, true)].into(),
            Duration::ZERO,
        )
        .await;

        // Assert
        // Nothing was counted, because the timeout stops admission, and the listener still returns
        // Cancelled so the supervisor sees a cooperative stop.
        assert_eq!(
            repository.read_metrics(Metrics::tcp4_scrapes_handled).await,
            0,
            "`tcp4_scrapes_handled` stays at zero after a drain whose timeout had already expired"
        );
        assert_eq!(
            completion,
            Completion::Cancelled,
            "an expired drain must still return Cancelled"
        );
    }

    #[tokio::test]
    async fn it_should_apply_the_metrics_policy_to_a_drained_event() {
        // Arrange
        // A scrape event from a metrics-disabled instance is queued, and the token is cancelled
        // before the listener takes it.
        let disabled_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 1);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Ok(scrape_event(disabled_id))]));
        let cancellation_token = CancellationToken::new();
        cancellation_token.cancel();
        let repository = Arc::new(Repository::new());

        // Act
        dispatch_events(
            receiver,
            cancellation_token,
            repository.clone(),
            [(disabled_id, false)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        // The drain reads the event but, like a live event, it is not counted: the policy decides, not
        // the drain.
        assert_eq!(
            repository.read_metrics(Metrics::tcp4_scrapes_handled).await,
            0,
            "`tcp4_scrapes_handled` stays at zero after draining an event from a metrics-disabled instance"
        );
    }

    #[tokio::test]
    async fn it_should_ignore_disabled_and_unknown_events_before_processing_an_enabled_event() {
        // Arrange
        let enabled_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0);
        let disabled_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 1);
        let unknown_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 2);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([
            Ok(scrape_event(disabled_id)),
            Ok(scrape_event(unknown_id)),
            Ok(scrape_event(enabled_id)),
            Err(RecvError::Closed),
        ]));
        let repository = Arc::new(Repository::new());

        // Act
        dispatch_events(
            receiver,
            CancellationToken::new(),
            repository.clone(),
            [(enabled_id, true), (disabled_id, false)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        assert_eq!(repository.read_metrics(Metrics::tcp4_scrapes_handled).await, 1);
    }

    #[rstest]
    #[case::announce_from_an_enabled_instance(announce_event(enabled_id()), (1, 0, 0, 0))]
    #[case::announce_from_a_disabled_instance(announce_event(disabled_id()), (0, 0, 0, 0))]
    #[case::scrape_from_an_enabled_instance(scrape_event(enabled_id()), (0, 1, 0, 0))]
    #[case::scrape_from_a_disabled_instance(scrape_event(disabled_id()), (0, 0, 0, 0))]
    #[tokio::test]
    async fn it_should_apply_the_metrics_policy_of_the_instance_of_each_event_kind(
        #[case] event: Event,
        #[case] expected_counters: (u64, u64, u64, u64),
    ) {
        // Arrange
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Ok(event), Err(RecvError::Closed)]));
        let repository = Arc::new(Repository::new());

        // Act
        dispatch_events(
            receiver,
            CancellationToken::new(),
            repository.clone(),
            [(enabled_id(), true), (disabled_id(), false)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        assert_eq!(counters(&repository).await, expected_counters);
    }

    #[tokio::test]
    async fn it_should_handle_every_queued_event_after_cancellation_under_the_metrics_policy() {
        // Arrange: the token is cancelled before the listener takes any of the three queued events.
        let receiver: Receiver = Box::new(ScriptedReceiver::new([
            Ok(scrape_event(enabled_id())),
            Ok(scrape_event(disabled_id())),
            Ok(scrape_event(enabled_id())),
        ]));
        let cancellation_token = CancellationToken::new();
        cancellation_token.cancel();
        let repository = Arc::new(Repository::new());

        // Act
        let completion = dispatch_events(
            receiver,
            cancellation_token,
            repository.clone(),
            [(enabled_id(), true), (disabled_id(), false)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        assert_eq!(counters(&repository).await, (0, 2, 0, 0));
        assert_eq!(completion, Completion::Cancelled);
    }

    #[rstest]
    #[case::the_receiver_closes(live_token(), Completion::Completed)]
    #[case::the_token_is_cancelled(cancelled_token(), Completion::Cancelled)]
    #[tokio::test]
    async fn it_should_return_the_completion_that_says_why_the_unspawned_listener_stopped(
        #[case] cancellation_token: CancellationToken,
        #[case] expected_completion: Completion,
    ) {
        // Arrange
        let receiver: Receiver = Box::new(ScriptedReceiver::new([
            Ok(scrape_event(enabled_id())),
            Err(RecvError::Closed),
        ]));
        let repository = Arc::new(Repository::new());

        // Act
        let completion = run_event_listener_unspawned(
            receiver,
            cancellation_token,
            repository.clone(),
            [(enabled_id(), true)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert: the queued event is counted either way.
        assert_eq!(completion, expected_completion);
        assert_eq!(counters(&repository).await, (0, 1, 0, 0));
    }

    #[tokio::test]
    async fn it_should_run_the_spawned_listener_until_its_receiver_closes() {
        // Arrange
        let receiver: Receiver = Box::new(ScriptedReceiver::new([
            Ok(scrape_event(enabled_id())),
            Err(RecvError::Closed),
        ]));
        let repository = Arc::new(Repository::new());

        // Act
        let listener = run_event_listener(
            receiver,
            CancellationToken::new(),
            &repository,
            [(enabled_id(), true)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        );
        listener.await.expect("the listener task should finish without panicking");

        // Assert
        assert_eq!(counters(&repository).await, (0, 1, 0, 0));
    }

    #[rstest]
    #[case::drained_within_the_timeout(DEFAULT_DRAIN_TIMEOUT, (0, 1, 0, 0))]
    #[case::the_drain_timeout_has_already_expired(Duration::ZERO, (0, 0, 0, 0))]
    #[tokio::test]
    async fn it_should_give_the_spawned_listener_the_cancellation_token_and_the_drain_timeout(
        #[case] drain_timeout: Duration,
        #[case] expected_counters: (u64, u64, u64, u64),
    ) {
        // Arrange: one event is queued and the token is cancelled before the task starts.
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Ok(scrape_event(enabled_id()))]));
        let repository = Arc::new(Repository::new());

        // Act
        let listener = run_event_listener(
            receiver,
            cancelled_token(),
            &repository,
            [(enabled_id(), true)].into(),
            drain_timeout,
        );
        listener.await.expect("the listener task should finish without panicking");

        // Assert: the cancelled token sends the event through the drain, which the timeout can cut short.
        assert_eq!(counters(&repository).await, expected_counters);
    }

    #[tokio::test]
    async fn it_should_record_an_event_at_the_time_of_the_clock() {
        // Arrange: the whole metrics value that one scrape at 7 seconds must leave, built from literals.
        let at_seven_seconds = DurationSinceUnixEpoch::from_secs(7);
        CurrentClock::local_set(&at_seven_seconds);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([
            Ok(scrape_event(enabled_id())),
            Err(RecvError::Closed),
        ]));
        let repository = Arc::new(Repository::new());
        let mut expected = describe_metrics();
        expected
            .metric_collection
            .set_counter(
                &metric_name!(HTTP_TRACKER_CORE_REQUESTS_RECEIVED_TOTAL),
                &[
                    ("server_binding_protocol", "http"),
                    ("server_binding_ip", "127.0.0.1"),
                    ("server_binding_address_ip_type", "plain"),
                    ("server_binding_address_ip_family", "inet"),
                    ("server_binding_port", "7070"),
                    ("client_address_ip_family", "inet"),
                    ("client_address_ip_type", "plain"),
                    ("request_kind", "scrape"),
                ]
                .into(),
                1,
                at_seven_seconds,
            )
            .unwrap();

        // Act
        dispatch_events(
            receiver,
            CancellationToken::new(),
            repository.clone(),
            [(enabled_id(), true)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        assert_eq!(repository.read_metrics(Clone::clone).await, expected);
    }

    fn has_a_record_at_level(records: &[String], level: &str) -> bool {
        records.iter().any(|record| record.contains(level))
    }

    #[tokio::test]
    async fn it_should_not_log_a_warning_or_an_error_for_an_event_of_a_metrics_enabled_instance() {
        // Arrange
        let enabled_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Ok(scrape_event(enabled_id)), Err(RecvError::Closed)]));
        let logs = capture_logs_in_scope();

        // Act
        dispatch_events(
            receiver,
            CancellationToken::new(),
            Arc::new(Repository::new()),
            [(enabled_id, true)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        let records = logs.lines();
        assert!(!has_a_record_at_level(&records, " WARN "), "unexpected WARN in {records:?}");
        assert!(!has_a_record_at_level(&records, " ERROR "), "unexpected ERROR in {records:?}");
    }

    #[tokio::test]
    async fn it_should_not_log_a_warning_or_an_error_for_an_event_of_a_metrics_disabled_instance() {
        // Arrange
        let disabled_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 1);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Ok(scrape_event(disabled_id)), Err(RecvError::Closed)]));
        let logs = capture_logs_in_scope();

        // Act
        dispatch_events(
            receiver,
            CancellationToken::new(),
            Arc::new(Repository::new()),
            [(disabled_id, false)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        let records = logs.lines();
        let records_of_the_instance: Vec<_> = records.iter().filter(|record| record.contains("instance_index=1")).collect();
        assert!(
            !records_of_the_instance.is_empty() && records_of_the_instance.iter().all(|record| record.contains(" TRACE ")),
            "the event of the disabled instance is logged at TRACE only, in {records:?}"
        );
        assert!(!has_a_record_at_level(&records, " WARN "), "unexpected WARN in {records:?}");
        assert!(!has_a_record_at_level(&records, " ERROR "), "unexpected ERROR in {records:?}");
    }

    #[tokio::test]
    async fn it_should_log_one_error_with_the_service_role_and_the_instance_index_for_an_event_of_an_unknown_instance() {
        // Arrange
        let known_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0);
        let unknown_id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, 2);
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Ok(scrape_event(unknown_id)), Err(RecvError::Closed)]));
        let logs = capture_logs_in_scope();

        // Act
        dispatch_events(
            receiver,
            CancellationToken::new(),
            Arc::new(Repository::new()),
            [(known_id, true)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        let records = logs.lines();
        let errors: Vec<_> = records.iter().filter(|record| record.contains(" ERROR ")).collect();
        assert_eq!(errors.len(), 1, "expected exactly one ERROR in {records:?}");
        assert!(
            errors[0].contains("service_role=http_tracker instance_index=2"),
            "the ERROR names the instance with fields: {}",
            errors[0]
        );
        assert!(!has_a_record_at_level(&records, " WARN "), "unexpected WARN in {records:?}");
    }

    #[tokio::test]
    async fn it_should_report_how_many_instances_have_statistics_enabled_and_disabled_when_starting() {
        // Arrange
        let policy = [
            (ConfigurationInstanceId::new(ServiceRole::HttpTracker, 0), true),
            (ConfigurationInstanceId::new(ServiceRole::HttpTracker, 1), false),
            (ConfigurationInstanceId::new(ServiceRole::HttpTracker, 2), false),
        ];
        let receiver: Receiver = Box::new(ScriptedReceiver::new([Err(RecvError::Closed)]));
        let logs = capture_logs_in_scope();

        // Act
        run_event_listener_unspawned(
            receiver,
            CancellationToken::new(),
            Arc::new(Repository::new()),
            policy.into(),
            DEFAULT_DRAIN_TIMEOUT,
        )
        .await;

        // Assert
        let records = logs.lines();
        assert!(
            records.iter().any(|record| record.contains(" INFO ")
                && record.contains("Starting")
                && record.contains("enabled_instances=1 disabled_instances=2")),
            "the start line carries the counts in {records:?}"
        );
    }
}

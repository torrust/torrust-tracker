//! Handlers for the UDP server.
pub mod announce;
pub mod connect;
pub mod error;
pub mod scrape;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use announce::handle_announce;
use connect::handle_connect;
use error::handle_error;
use scrape::handle_scrape;
use torrust_net_primitives::service_binding::ServiceBinding;
use torrust_tracker_udp_core::container::UdpTrackerCoreContainer;
use torrust_tracker_udp_core::event::ConnectionContext;
use torrust_tracker_udp_core::{ConnectionIdValidationPolicy, UDP_TRACKER_LOG_TARGET};
use torrust_tracker_udp_protocol::{MAX_SCRAPE_INFO_HASHES, Request, Response, TransactionId};
use tracing::{Level, instrument};
use uuid::Uuid;
use zerocopy::byteorder::network_endian::I32;

use super::RawRequest;
use crate::container::UdpTrackerServerContainer;
use crate::error::Error;
use crate::event::{Event, UdpRequestKind};

/// Type alias for the common handler error returned by UDP request handlers.
pub(crate) type HandlerError = Box<(Error, TransactionId, UdpRequestKind)>;

/// BEP 15 encodes peer and download counters as signed 32-bit fields, so a `u32` above `i32::MAX` would overflow
/// into a negative number on the wire; clamp to `i32::MAX` instead.
///
/// The announce interval needs no clamping: it is bounded by `i32::MAX` in the configuration.
pub(crate) fn saturating_wire_i32(value: u32) -> I32 {
    I32::new(i32::try_from(value).unwrap_or(i32::MAX))
}

/// Connection ID enforcement policy for announce and scrape.
#[derive(Debug, Clone, PartialEq)]
pub struct CookieValidationContext {
    pub connection_id_validation: ConnectionIdValidationPolicy,
}

/// It handles the incoming UDP packets.
///
/// It's responsible for:
///
/// - Parsing the incoming packet.
/// - Delegating the request to the correct handler depending on the request type.
///
/// Drops the packet on a local connection ID service failure. Protocol errors retain their transaction ID.
#[instrument(fields(request_id), skip(udp_request, udp_tracker_core_container, udp_tracker_server_container), ret(level = Level::TRACE))]
pub(crate) async fn handle_packet(
    udp_request: RawRequest,
    udp_tracker_core_container: Arc<UdpTrackerCoreContainer>,
    udp_tracker_server_container: Arc<UdpTrackerServerContainer>,
    server_service_binding: ServiceBinding,
    connection_id_validation: ConnectionIdValidationPolicy,
) -> Option<(Response, Option<UdpRequestKind>)> {
    let request_id = Uuid::new_v4();

    tracing::Span::current().record("request_id", request_id.to_string());
    tracing::debug!("Handling Packets: {udp_request:?}");

    let start_time = Instant::now();

    let (response, opt_req_kind) = match Request::parse_bytes(&udp_request.payload, MAX_SCRAPE_INFO_HASHES).map_err(Error::from) {
        Ok(request) => match handle_request(
            request,
            udp_request.from,
            server_service_binding.clone(),
            udp_tracker_core_container.clone(),
            udp_tracker_server_container.clone(),
            connection_id_validation,
        )
        .await
        {
            Ok((response, req_kid)) => return Some((response, Some(req_kid))),
            Err(boxed_err) => {
                let (response, req_kind) = handle_request_error(
                    *boxed_err,
                    udp_request.from,
                    server_service_binding,
                    request_id,
                    &udp_tracker_core_container,
                    &udp_tracker_server_container,
                )
                .await?;

                (response, Some(req_kind))
            }
        },
        Err(e) => {
            // The request payload could not be parsed, so we handle it as an error.

            let opt_transaction_id = match e.clone() {
                Error::InvalidRequest { request_parse_error } => request_parse_error.opt_transaction_id,
                _ => None,
            };

            let response = handle_error(
                None,
                udp_request.from,
                server_service_binding,
                udp_tracker_core_container.configuration_instance_id,
                udp_tracker_core_container
                    .udp_tracker_config
                    .public_url
                    .as_ref()
                    .map(ToString::to_string),
                request_id,
                &udp_tracker_server_container.stats_event_sender,
                &e,
                opt_transaction_id,
            )
            .await;

            (response, None)
        }
    };

    let latency = start_time.elapsed();
    tracing::trace!(?latency, "responded");

    Some((response, opt_req_kind))
}

async fn handle_request_error(
    failure: (Error, TransactionId, UdpRequestKind),
    client_socket_addr: SocketAddr,
    server_service_binding: ServiceBinding,
    request_id: Uuid,
    udp_tracker_core_container: &UdpTrackerCoreContainer,
    udp_tracker_server_container: &UdpTrackerServerContainer,
) -> Option<(Response, UdpRequestKind)> {
    let (error, transaction_id, req_kind) = failure;
    // Only clock exhaustion can reach this branch with the tracker's explicit-tick MAC.
    // Other constructions can also report admission or key rotation failures.
    if let Error::ConnectionIdUnavailable { source } = &error {
        tracing::debug!(
            target: UDP_TRACKER_LOG_TARGET,
            %request_id,
            %client_socket_addr,
            error = %source,
            "Discarding UDP request after a local connection ID service failure"
        );
        if let Some(sender) = udp_tracker_server_container.stats_event_sender.as_deref() {
            sender
                .send(Event::UdpRequestDiscarded {
                    context: ConnectionContext::new(
                        udp_tracker_core_container.configuration_instance_id,
                        client_socket_addr,
                        server_service_binding,
                    ),
                })
                .await;
        }
        return None;
    }
    let response = handle_error(
        Some(req_kind.clone()),
        client_socket_addr,
        server_service_binding,
        udp_tracker_core_container.configuration_instance_id,
        udp_tracker_core_container
            .udp_tracker_config
            .public_url
            .as_ref()
            .map(ToString::to_string),
        request_id,
        &udp_tracker_server_container.stats_event_sender,
        &error,
        Some(transaction_id),
    )
    .await;
    Some((response, req_kind))
}

/// It dispatches the request to the correct handler.
///
/// # Errors
///
/// If a error happens in the `handle_request` function, it will just return the  `ServerError`.
#[instrument(skip(
    request,
    client_socket_addr,
    server_service_binding,
    udp_tracker_core_container,
    udp_tracker_server_container
))]
pub async fn handle_request(
    request: Request,
    client_socket_addr: SocketAddr,
    server_service_binding: ServiceBinding,
    udp_tracker_core_container: Arc<UdpTrackerCoreContainer>,
    udp_tracker_server_container: Arc<UdpTrackerServerContainer>,
    connection_id_validation: ConnectionIdValidationPolicy,
) -> Result<(Response, UdpRequestKind), HandlerError> {
    tracing::trace!("handle request");

    match request {
        Request::Connect(connect_request) => Ok((
            handle_connect(
                client_socket_addr,
                server_service_binding,
                &connect_request,
                &udp_tracker_core_container.connect_service,
                &udp_tracker_server_container.stats_event_sender,
            )
            .await?,
            UdpRequestKind::Connect,
        )),
        Request::Announce(announce_request) => {
            match handle_announce(
                &udp_tracker_core_container.announce_service,
                client_socket_addr,
                server_service_binding,
                &announce_request,
                &udp_tracker_core_container.tracker_core_container.core_config,
                &udp_tracker_server_container.stats_event_sender,
                CookieValidationContext {
                    connection_id_validation,
                },
            )
            .await
            {
                Ok(response) => Ok((response, UdpRequestKind::Announce { announce_request })),
                Err(err) => Err(err),
            }
        }
        Request::Scrape(scrape_request) => {
            match handle_scrape(
                &udp_tracker_core_container.scrape_service,
                client_socket_addr,
                server_service_binding,
                &scrape_request,
                &udp_tracker_server_container.stats_event_sender,
                CookieValidationContext {
                    connection_id_validation,
                },
            )
            .await
            {
                Ok(response) => Ok((response, UdpRequestKind::Scrape)),
                Err(err) => Err(err),
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {

    use std::future::ready;
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
    use std::sync::{Arc, LazyLock};
    use std::time::Duration;

    use futures::future::BoxFuture;
    use mockall::mock;
    use tokio::sync::mpsc;
    use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
    use torrust_tracker_configuration::v3_0_0::Configuration;
    use torrust_tracker_configuration::v3_0_0::core::Core;
    use torrust_tracker_core::announce_handler::AnnounceHandler;
    use torrust_tracker_core::databases::TorrentMetricsStore;
    use torrust_tracker_core::databases::setup::initialize_database_from_configuration;
    use torrust_tracker_core::scrape_handler::ScrapeHandler;
    use torrust_tracker_core::statistics::persisted::downloads::DatabaseDownloadsMetricRepository;
    use torrust_tracker_core::torrent::repository::in_memory::InMemoryTorrentRepository;
    use torrust_tracker_core::whitelist;
    use torrust_tracker_core::whitelist::authorization::WhitelistAuthorization;
    use torrust_tracker_core::whitelist::repository::in_memory::InMemoryWhitelist;
    use torrust_tracker_events::bus::SenderStatus;
    use torrust_tracker_events::sender::SendError;
    use torrust_tracker_primitives::{ConfigurationInstanceId, ServiceRole};
    use torrust_tracker_test_helpers::configuration;
    use torrust_tracker_udp_core::event::bus::EventBus;
    use torrust_tracker_udp_core::event::sender::Broadcaster;
    use torrust_tracker_udp_core::services::announce::AnnounceService;
    use torrust_tracker_udp_core::services::scrape::ScrapeService;
    use torrust_tracker_udp_core::{ConnectionIdValidationPolicy, connection_cookie, event as core_event};
    use torrust_tracker_udp_protocol::{
        ConnectRequest, ConnectionId, ErrorResponse, InfoHash, Request, Response, ScrapeRequest, TransactionId,
    };
    use uuid::Uuid;
    use zerocopy::byteorder::network_endian::{I32, I64};

    use crate::error::Error;
    use crate::event::UdpRequestKind;
    use crate::handlers::announce::tests::announce_request::AnnounceRequestBuilder;
    use crate::handlers::{handle_packet, handle_request, handle_request_error};
    use crate::testing::environment::EnvContainer;
    use crate::{RawRequest, event as server_event};

    pub struct CoreTrackerServices {
        pub core_config: Arc<Core>,
        pub announce_handler: Arc<AnnounceHandler>,
        pub in_memory_torrent_repository: Arc<InMemoryTorrentRepository>,
        pub in_memory_whitelist: Arc<InMemoryWhitelist>,
        pub whitelist_authorization: Arc<whitelist::authorization::WhitelistAuthorization>,
        /// Present only when the test configuration sets a database.
        pub torrent_metrics_store: Option<Arc<dyn TorrentMetricsStore>>,
    }

    pub struct CoreUdpTrackerServices {
        pub announce_service: Arc<AnnounceService>,
        pub scrape_service: Arc<ScrapeService>,
    }

    pub struct ServerUdpTrackerServices {
        pub udp_server_stats_event_sender: crate::event::sender::Sender,
    }

    fn default_testing_tracker_configuration() -> Configuration {
        configuration::ephemeral()
    }

    pub async fn initialize_core_tracker_services_for_default_tracker_configuration()
    -> (CoreTrackerServices, CoreUdpTrackerServices, ServerUdpTrackerServices) {
        initialize_core_tracker_services(&default_testing_tracker_configuration()).await
    }

    pub async fn initialize_core_tracker_services_for_public_tracker()
    -> (CoreTrackerServices, CoreUdpTrackerServices, ServerUdpTrackerServices) {
        initialize_core_tracker_services(&configuration::ephemeral_public()).await
    }

    pub async fn initialize_core_tracker_services_for_listed_tracker()
    -> (CoreTrackerServices, CoreUdpTrackerServices, ServerUdpTrackerServices) {
        initialize_core_tracker_services(&configuration::ephemeral_listed()).await
    }

    pub async fn initialize_core_tracker_services_with_config(
        config: &Configuration,
    ) -> (CoreTrackerServices, CoreUdpTrackerServices, ServerUdpTrackerServices) {
        initialize_core_tracker_services(config).await
    }

    async fn initialize_core_tracker_services(
        config: &Configuration,
    ) -> (CoreTrackerServices, CoreUdpTrackerServices, ServerUdpTrackerServices) {
        let configuration_instance_id = ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0);
        let core_config = Arc::new(config.core.clone());
        // Persistence is initialized only when the configuration sets a database.
        let database = match config.core.database.as_ref() {
            Some(database) => Some(
                initialize_database_from_configuration(database)
                    .await
                    .expect("the test database should be initialized"),
            ),
            None => None,
        };
        let in_memory_whitelist = Arc::new(InMemoryWhitelist::default());
        let whitelist_authorization = Arc::new(WhitelistAuthorization::new(&config.core, &in_memory_whitelist));
        let in_memory_torrent_repository = Arc::new(InMemoryTorrentRepository::default());
        let (announce_handler, scrape_handler) = if config.core.tracker_policy.persistent_torrent_completed_stat {
            let database = database
                .as_ref()
                .expect("persistent completed statistics need a database in the test configuration");
            let db_downloads_metric_repository =
                Arc::new(DatabaseDownloadsMetricRepository::new(&database.torrent_metrics_store));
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

        let udp_core_broadcaster = Broadcaster::default();
        let core_event_bus = Arc::new(EventBus::new(SenderStatus::Disabled, udp_core_broadcaster));
        let udp_core_stats_event_sender = core_event_bus.sender();

        let udp_server_broadcaster = crate::event::sender::Broadcaster::default();
        let server_event_bus = Arc::new(crate::event::bus::EventBus::new(
            SenderStatus::Disabled,
            udp_server_broadcaster,
        ));

        let udp_server_stats_event_sender = server_event_bus.sender();

        let announce_service = Arc::new(AnnounceService::new(
            announce_handler.clone(),
            whitelist_authorization.clone(),
            test_listener(),
            udp_core_stats_event_sender.clone(),
            configuration_instance_id,
            config.udp_trackers.as_ref().expect("UDP tracker configuration")[0]
                .network
                .external_ip
                .map(Into::into),
        ));

        let scrape_service = Arc::new(ScrapeService::new(
            scrape_handler,
            test_listener(),
            udp_core_stats_event_sender.clone(),
            configuration_instance_id,
        ));

        (
            CoreTrackerServices {
                core_config,
                announce_handler,
                in_memory_torrent_repository,
                in_memory_whitelist,
                whitelist_authorization,
                torrent_metrics_store: database.map(|database| database.torrent_metrics_store),
            },
            CoreUdpTrackerServices {
                announce_service,
                scrape_service,
            },
            ServerUdpTrackerServices {
                udp_server_stats_event_sender,
            },
        )
    }

    pub fn sample_ipv4_remote_addr() -> SocketAddr {
        sample_ipv4_socket_address()
    }

    pub fn sample_ipv6_remote_addr() -> SocketAddr {
        sample_ipv6_socket_address()
    }

    pub fn sample_ipv4_socket_address() -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080)
    }

    fn sample_ipv6_socket_address() -> SocketAddr {
        SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 8080)
    }

    /// Random service shared only by the handler test fixtures.
    pub fn test_listener() -> connection_cookie::Listener {
        static LISTENER: LazyLock<connection_cookie::Listener> =
            LazyLock::new(|| connection_cookie::standalone(Duration::from_secs(120)));

        LISTENER.clone()
    }

    /// # Panics
    ///
    /// Panics if the fixture cannot issue an ID.
    pub fn connection_id_issued_to(client: &SocketAddr) -> ConnectionId {
        connection_cookie::issue(&test_listener(), *client).expect("issue test ID")
    }

    pub fn sample_strict_cookie_validation() -> super::CookieValidationContext {
        super::CookieValidationContext {
            connection_id_validation: ConnectionIdValidationPolicy::Strict,
        }
    }

    pub struct TrackerConfigurationBuilder {
        configuration: Configuration,
    }

    impl TrackerConfigurationBuilder {
        pub fn default() -> Self {
            let default_configuration = default_testing_tracker_configuration();
            Self {
                configuration: default_configuration,
            }
        }

        pub fn with_external_ip(mut self, external_ip: &str) -> Self {
            self.configuration.udp_trackers.as_mut().expect("UDP tracker configuration")[0]
                .network
                .external_ip = Some(external_ip.parse().expect("valid external IP address"));
            self
        }

        pub fn into(self) -> Configuration {
            self.configuration
        }
    }

    mock! {
        pub(crate) UdpCoreStatsEventSender {}
        impl torrust_tracker_events::sender::Sender for UdpCoreStatsEventSender {
            type Event = core_event::Event;

            fn send(&self, event: core_event::Event) -> BoxFuture<'static,Option<Result<usize,SendError<core_event::Event> > > > ;
        }
    }

    mock! {
        pub(crate) UdpServerStatsEventSender {}
        impl torrust_tracker_events::sender::Sender for UdpServerStatsEventSender {
            type Event = server_event::Event;

            fn send(&self, event: server_event::Event) -> BoxFuture<'static,Option<Result<usize,SendError<server_event::Event> > > > ;
        }
    }

    async fn initialize_udp_handler_environment() -> EnvContainer {
        let configuration = configuration::ephemeral();
        environment_with_lifetime(configuration, Duration::from_secs(120)).await
    }

    async fn environment_with_lifetime(mut configuration: Configuration, lifetime: Duration) -> EnvContainer {
        configuration.udp_trackers.as_mut().expect("UDP tracker configuration")[0].cookie_lifetime =
            lifetime.try_into().expect("valid UDP lifetime");
        let core_config = Arc::new(configuration.core.clone());
        let udp_tracker_config = Arc::new(configuration.udp_trackers.as_ref().expect("UDP tracker configuration")[0].clone());
        EnvContainer::initialize(&core_config, &udp_tracker_config, &configuration.udp_tracker_server).await
    }

    fn scrape_request_without_info_hashes(transaction_id: TransactionId) -> RawRequest {
        let request = Request::Scrape(ScrapeRequest {
            connection_id: ConnectionId(I64::new(7)),
            transaction_id,
            info_hashes: Vec::new(),
        });
        let mut payload = Vec::new();
        request.write_bytes(&mut payload).expect("scrape request should serialize");

        RawRequest {
            payload,
            from: sample_ipv4_remote_addr(),
        }
    }

    #[tokio::test]
    async fn it_should_dispatch_a_connect_request() {
        // Arrange
        let environment = initialize_udp_handler_environment().await;
        let transaction_id = TransactionId(I32::new(42));
        let request = Request::Connect(ConnectRequest { transaction_id });

        // Act
        let actual = handle_request(
            request,
            sample_ipv4_remote_addr(),
            ServiceBinding::new(Protocol::UDP, sample_ipv4_socket_address()).expect("UDP service binding should be valid"),
            environment.udp_tracker_core_container,
            environment.udp_tracker_server_container,
            ConnectionIdValidationPolicy::Strict,
        )
        .await;

        // Assert
        assert!(matches!(
            actual,
            Ok((
                Response::Connect(connect_response),
                UdpRequestKind::Connect,
            )) if connect_response.transaction_id == transaction_id
        ));
    }

    #[tokio::test]
    async fn it_should_preserve_the_transaction_id_for_a_sendable_parse_error_without_a_request_kind() {
        // Arrange
        let environment = initialize_udp_handler_environment().await;
        let transaction_id = TransactionId(I32::new(42));
        let raw_request = scrape_request_without_info_hashes(transaction_id);

        // Act
        let (response, request_kind) = handle_packet(
            raw_request,
            environment.udp_tracker_core_container,
            environment.udp_tracker_server_container,
            ServiceBinding::new(Protocol::UDP, sample_ipv4_socket_address()).expect("UDP service binding should be valid"),
            ConnectionIdValidationPolicy::Strict,
        )
        .await
        .expect("response from the ID service");

        // Assert
        assert!(matches!(
            response,
            Response::Error(ErrorResponse {
                transaction_id: actual_transaction_id,
                ..
            }) if actual_transaction_id == transaction_id
        ));
        assert_eq!(request_kind, None);
    }

    /// The socket receive buffer also drops hashes past the 74th (on Windows, the
    /// whole datagram), so only a payload handed to `handle_packet` directly
    /// proves that the server passes the parser cap. See
    /// `docs/adrs/20261005124222_cap_scrape_info_hashes_per_protocol.md`.
    #[tokio::test]
    async fn it_should_scrape_only_the_first_74_info_hashes_of_a_payload_with_75() {
        // Arrange
        let environment = initialize_udp_handler_environment().await;
        let request = Request::Scrape(ScrapeRequest {
            connection_id: ConnectionId(I64::new(7)),
            transaction_id: TransactionId(I32::new(42)),
            info_hashes: (0..75u8).map(|index| InfoHash([index; 20])).collect(),
        });
        let mut payload = Vec::new();
        request.write_bytes(&mut payload).expect("scrape request should serialize");

        // Act
        let (response, _request_kind) = handle_packet(
            RawRequest {
                payload,
                from: sample_ipv4_remote_addr(),
            },
            environment.udp_tracker_core_container,
            environment.udp_tracker_server_container,
            ServiceBinding::new(Protocol::UDP, sample_ipv4_socket_address()).expect("UDP service binding should be valid"),
            // Disabled validation still observes a refusal without blocking the scrape.
            ConnectionIdValidationPolicy::Disabled,
        )
        .await
        .expect("response from the ID service");

        // Assert
        match response {
            Response::Scrape(scrape_response) => assert_eq!(scrape_response.torrent_stats.len(), 74),
            other => panic!("expected a scrape response, got {other:?}"),
        }
    }

    mod wire_i32_conversion {
        use crate::handlers::saturating_wire_i32;

        #[test]
        fn it_should_keep_a_value_that_fits_in_the_signed_wire_field() {
            assert_eq!(saturating_wire_i32(120).get(), 120);
        }

        #[test]
        fn it_should_keep_the_largest_value_that_fits_in_the_signed_wire_field() {
            let largest = u32::try_from(i32::MAX).unwrap();

            assert_eq!(saturating_wire_i32(largest).get(), i32::MAX);
        }

        #[test]
        fn it_should_clamp_instead_of_wrapping_a_value_beyond_the_signed_wire_field() {
            let first_out_of_range = u32::try_from(i32::MAX).unwrap() + 1;

            assert_eq!(saturating_wire_i32(first_out_of_range).get(), i32::MAX);
            assert_eq!(saturating_wire_i32(u32::MAX).get(), i32::MAX);
        }
    }

    #[tokio::test]
    async fn it_should_record_one_discard_without_reply_on_clock_exhaustion() {
        let mut environment = initialize_udp_handler_environment().await;
        let (sent, mut events) = mpsc::unbounded_channel();
        let mut observer = MockUdpServerStatsEventSender::new();
        observer.expect_send().times(1).returning(move |event| {
            sent.send(event).expect("receiver still present");
            Box::pin(ready(Some(Ok(1))))
        });
        Arc::get_mut(&mut environment.udp_tracker_server_container)
            .expect("test owns the server container")
            .stats_event_sender = Some(Arc::new(observer));
        let error = Error::ConnectionIdUnavailable {
            source: connection_cookie::ServiceError::Clock.into(),
        };
        let binding = ServiceBinding::new(Protocol::UDP, sample_ipv4_socket_address()).expect("valid binding");

        let response = handle_request_error(
            (error, TransactionId(I32::new(42)), UdpRequestKind::Connect),
            sample_ipv4_remote_addr(),
            binding,
            Uuid::nil(),
            &environment.udp_tracker_core_container,
            &environment.udp_tracker_server_container,
        )
        .await;

        assert!(response.is_none());
        assert!(matches!(
            events.try_recv(),
            Ok(server_event::Event::UdpRequestDiscarded { .. })
        ));
        assert!(events.try_recv().is_err());
    }

    #[derive(Clone, Copy)]
    enum PacketAction {
        Connect,
        Announce,
        Scrape,
    }

    #[tokio::test]
    async fn it_should_answer_a_sustained_connect_burst() {
        assert_sustained_replies(PacketAction::Connect, ConnectionIdValidationPolicy::Strict).await;
    }

    #[tokio::test]
    async fn it_should_sustain_scrape_under_both_validation_policies() {
        assert_sustained_replies(PacketAction::Scrape, ConnectionIdValidationPolicy::Strict).await;
        assert_sustained_replies(PacketAction::Scrape, ConnectionIdValidationPolicy::Disabled).await;
    }

    #[tokio::test]
    async fn it_should_sustain_announce_under_both_validation_policies() {
        assert_sustained_replies(PacketAction::Announce, ConnectionIdValidationPolicy::Strict).await;
        assert_sustained_replies(PacketAction::Announce, ConnectionIdValidationPolicy::Disabled).await;
    }

    async fn assert_sustained_replies(action: PacketAction, policy: ConnectionIdValidationPolicy) {
        let mut configuration = configuration::ephemeral();
        configuration.udp_tracker_server.connection_id_quantum_in_ms = 2_000_u64.try_into().expect("two seconds");
        let mut environment = environment_with_lifetime(configuration, Duration::from_secs(131_070)).await;
        let (sent, mut events) = mpsc::unbounded_channel();
        let mut observer = MockUdpServerStatsEventSender::new();
        observer.expect_send().returning(move |event| {
            sent.send(event).expect("receiver still present");
            Box::pin(ready(Some(Ok(1))))
        });
        Arc::get_mut(&mut environment.udp_tracker_server_container)
            .expect("test owns the server container")
            .stats_event_sender = Some(Arc::new(observer));
        let binding = ServiceBinding::new(Protocol::UDP, sample_ipv4_socket_address()).expect("valid binding");
        let transaction_id = TransactionId(I32::new(42));
        let connection_id = environment
            .udp_tracker_core_container
            .connect_service
            .handle_connect(sample_ipv4_remote_addr(), binding.clone())
            .await
            .expect("issue a valid ID");
        let request = match action {
            PacketAction::Connect => Request::Connect(ConnectRequest { transaction_id }),
            PacketAction::Announce => {
                Request::Announce(AnnounceRequestBuilder::default().with_connection_id(connection_id).into())
            }
            PacketAction::Scrape => Request::Scrape(ScrapeRequest {
                connection_id,
                transaction_id,
                info_hashes: vec![InfoHash([0; 20])],
            }),
        };
        let mut payload = Vec::new();
        request.write_bytes(&mut payload).expect("serialize request");

        // Check 2,048 replies without a request limit using a 16-bit tick field.
        for _ in 0..2_048 {
            let response = handle_packet(
                RawRequest {
                    payload: payload.clone(),
                    from: sample_ipv4_remote_addr(),
                },
                environment.udp_tracker_core_container.clone(),
                environment.udp_tracker_server_container.clone(),
                binding.clone(),
                policy,
            )
            .await;

            let event = events.try_recv().expect("one admission event per packet");
            let (packet, _) = response.expect("TMAC has no listener-dependent rate limit");
            assert!(matches!(event, server_event::Event::UdpRequestAccepted { .. }));
            assert!(matches!(
                (action, packet),
                (PacketAction::Connect, Response::Connect(_))
                    | (PacketAction::Announce, Response::AnnounceIpv4(_))
                    | (PacketAction::Scrape, Response::Scrape(_))
            ));
        }
        assert!(events.try_recv().is_err(), "one acceptance event per packet");
    }
}

use std::sync::Arc;

use tokio::sync::RwLock;
use torrust_tracker_configuration::v3_0_0::core::Core;
use torrust_tracker_configuration::v3_0_0::udp_tracker::UdpTracker;
use torrust_tracker_core::container::TrackerCoreContainer;
use torrust_tracker_events::bus::SenderStatus;
use torrust_tracker_primitives::ConfigurationInstanceId;
use torrust_tracker_swarm_coordination_registry::container::SwarmCoordinationRegistryContainer;

use crate::connection_cookie::{Listener, standalone};
use crate::event::bus::EventBus;
use crate::event::sender::Broadcaster;
use crate::services::announce::AnnounceService;
use crate::services::banning::BanService;
use crate::services::connect::ConnectService;
use crate::services::scrape::ScrapeService;
use crate::statistics::repository::Repository;
use crate::{event, services, statistics};

pub struct UdpTrackerCoreContainer {
    pub udp_tracker_config: Arc<UdpTracker>,
    pub configuration_instance_id: ConfigurationInstanceId,

    pub tracker_core_container: Arc<TrackerCoreContainer>,

    // `UdpTrackerCoreServices`
    pub event_bus: Arc<event::bus::EventBus>,
    pub stats_event_sender: crate::event::sender::Sender,
    pub stats_repository: Arc<statistics::repository::Repository>,
    pub ban_service: Arc<RwLock<BanService>>,
    pub connect_service: Arc<ConnectService>,
    pub announce_service: Arc<AnnounceService>,
    pub scrape_service: Arc<ScrapeService>,
}

impl UdpTrackerCoreContainer {
    /// # Panics
    ///
    /// Panics if the persistence-required tracker-core container cannot be
    /// composed from the configured database or ID service startup fails.
    #[must_use]
    pub async fn initialize(
        core_config: &Arc<Core>,
        udp_tracker_config: &Arc<UdpTracker>,
        max_connection_id_errors_per_ip: u32,
        configuration_instance_id: ConfigurationInstanceId,
    ) -> Arc<Self> {
        let swarm_coordination_registry_container = Arc::new(SwarmCoordinationRegistryContainer::initialize(
            core_config.tracker_usage_statistics.into(),
        ));

        let tracker_core_container = Arc::new(
            TrackerCoreContainer::initialize_from(
                core_config,
                &swarm_coordination_registry_container,
                core_config.database.as_ref(),
            )
            .await
            .expect("UDP tracker core initialization requires persistence"),
        );

        Self::initialize_from_tracker_core(
            &tracker_core_container,
            udp_tracker_config,
            max_connection_id_errors_per_ip,
            configuration_instance_id,
        )
    }

    /// # Panics
    ///
    /// Panics if standalone connection IDs cannot start with this lifetime.
    #[must_use]
    pub fn initialize_from_tracker_core(
        tracker_core_container: &Arc<TrackerCoreContainer>,
        udp_tracker_config: &Arc<UdpTracker>,
        max_connection_id_errors_per_ip: u32,
        configuration_instance_id: ConfigurationInstanceId,
    ) -> Arc<Self> {
        let udp_tracker_core_services =
            UdpTrackerCoreServices::initialize_from(tracker_core_container, max_connection_id_errors_per_ip);

        Self::initialize_from_services(
            tracker_core_container,
            &udp_tracker_core_services,
            standalone(udp_tracker_config.cookie_lifetime.into()),
            udp_tracker_config,
            configuration_instance_id,
        )
    }

    #[must_use]
    pub fn initialize_from_services(
        tracker_core_container: &Arc<TrackerCoreContainer>,
        udp_tracker_core_services: &Arc<UdpTrackerCoreServices>,
        connection_ids: Listener,
        udp_tracker_config: &Arc<UdpTracker>,
        configuration_instance_id: ConfigurationInstanceId,
    ) -> Arc<Self> {
        Arc::new(Self {
            udp_tracker_config: udp_tracker_config.clone(),
            configuration_instance_id,

            tracker_core_container: tracker_core_container.clone(),

            // `UdpTrackerCoreServices`
            event_bus: udp_tracker_core_services.event_bus.clone(),
            stats_event_sender: udp_tracker_core_services.stats_event_sender.clone(),
            stats_repository: udp_tracker_core_services.stats_repository.clone(),
            ban_service: udp_tracker_core_services.ban_service.clone(),
            connect_service: Arc::new(
                ConnectService::new(
                    connection_ids.clone(),
                    udp_tracker_core_services.stats_event_sender.clone(),
                    configuration_instance_id,
                )
                .with_public_url(udp_tracker_config.public_url.as_ref().map(ToString::to_string)),
            ),
            announce_service: Arc::new(
                AnnounceService::new(
                    tracker_core_container.announce_handler.clone(),
                    tracker_core_container.whitelist_authorization.clone(),
                    connection_ids.clone(),
                    udp_tracker_core_services.stats_event_sender.clone(),
                    configuration_instance_id,
                    udp_tracker_config.network.external_ip.map(Into::into),
                )
                .with_public_url(udp_tracker_config.public_url.as_ref().map(ToString::to_string)),
            ),
            scrape_service: Arc::new(
                ScrapeService::new(
                    tracker_core_container.scrape_handler.clone(),
                    connection_ids,
                    udp_tracker_core_services.stats_event_sender.clone(),
                    configuration_instance_id,
                )
                .with_public_url(udp_tracker_config.public_url.as_ref().map(ToString::to_string)),
            ),
        })
    }
}

/// The UDP tracker core services shared by every UDP tracker instance built
/// from them.
///
/// Each listener receives a handle to the process-wide connection ID service.
/// Shared statistics and the ban service are public:
///
/// ```rust
/// use torrust_tracker_udp_core::container::UdpTrackerCoreServices;
///
/// fn event_bus_of(services: &UdpTrackerCoreServices) {
///     let _event_bus = services.event_bus.clone();
/// }
/// ```
pub struct UdpTrackerCoreServices {
    pub event_bus: Arc<event::bus::EventBus>,
    pub stats_event_sender: crate::event::sender::Sender,
    pub stats_repository: Arc<statistics::repository::Repository>,
    pub ban_service: Arc<RwLock<services::banning::BanService>>,
}

impl UdpTrackerCoreServices {
    #[must_use]
    pub fn initialize_from(
        _tracker_core_container: &Arc<TrackerCoreContainer>,
        max_connection_id_errors_per_ip: u32,
    ) -> Arc<Self> {
        let udp_core_broadcaster = Broadcaster::default();
        let udp_core_stats_repository = Arc::new(Repository::new());
        // issue: #2039
        // issue-spec: docs/issues/drafts/optimize-event-publication-without-consumers/ISSUE.md
        // Events are objective facts. Per-listener metrics policy is applied by
        // the shared statistics listener, so it must not suppress publication.
        // A future consumer-demand optimization needs an inventory and benchmark
        // evidence before this can become conditional.
        let event_bus = Arc::new(EventBus::new(SenderStatus::Enabled, udp_core_broadcaster));

        let udp_core_stats_event_sender = event_bus.sender();
        let ban_service = Arc::new(RwLock::new(BanService::new(max_connection_id_errors_per_ip)));
        Arc::new(Self {
            event_bus,
            stats_event_sender: udp_core_stats_event_sender,
            stats_repository: udp_core_stats_repository,
            ban_service,
        })
    }
}

#[cfg(test)]
mod tests {
    //! All actions share process state while each listener selects its own acceptance window.

    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::num::NonZeroU16;
    use std::sync::Arc;

    use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
    use torrust_tracker_configuration::v3_0_0::core::Core;
    use torrust_tracker_configuration::v3_0_0::public_url::UdpUrl;
    use torrust_tracker_configuration::v3_0_0::udp_tracker::UdpTracker;
    use torrust_tracker_primitives::{ConfigurationInstanceId, PeerId, ServiceRole};
    use torrust_tracker_udp_protocol::{
        AnnounceActionPlaceholder, AnnounceEvent, AnnounceRequest, ConnectionId, InfoHash, NumberOfBytes, NumberOfPeers, PeerKey,
        Port, ScrapeRequest, TransactionId,
    };

    use super::{UdpTrackerCoreContainer, UdpTrackerCoreServices};

    const MAX_CONNECTION_ID_ERRORS_PER_IP: u32 = 10;
    const INSTANCE_ID: ConfigurationInstanceId = ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0);

    async fn standalone_udp_tracker_core_container() -> Arc<UdpTrackerCoreContainer> {
        udp_tracker_core_container_with(UdpTracker::default(), MAX_CONNECTION_ID_ERRORS_PER_IP, INSTANCE_ID).await
    }

    async fn udp_tracker_core_container_with(
        udp_tracker_config: UdpTracker,
        max_connection_id_errors_per_ip: u32,
        configuration_instance_id: ConfigurationInstanceId,
    ) -> Arc<UdpTrackerCoreContainer> {
        UdpTrackerCoreContainer::initialize(
            &Arc::new(Core::default()),
            &Arc::new(udp_tracker_config),
            max_connection_id_errors_per_ip,
            configuration_instance_id,
        )
        .await
    }

    fn client_socket_addr() -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, 7)), 6881)
    }

    fn loopback_client_socket_addr() -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 40_000)
    }

    fn server_service_binding() -> ServiceBinding {
        ServiceBinding::new(
            Protocol::UDP,
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969),
        )
        .expect("a UDP service binding on a non-zero port")
    }

    fn announce_request_with(connection_id: ConnectionId) -> AnnounceRequest {
        AnnounceRequest {
            connection_id,
            action_placeholder: AnnounceActionPlaceholder::default(),
            transaction_id: TransactionId::new(0),
            info_hash: InfoHash([0; 20]),
            peer_id: PeerId([0; 20]),
            bytes_downloaded: NumberOfBytes::new(0),
            bytes_uploaded: NumberOfBytes::new(0),
            bytes_left: NumberOfBytes::new(0),
            event: AnnounceEvent::Started.into(),
            ip_address: Ipv4Addr::UNSPECIFIED.into(),
            key: PeerKey::new(0),
            peers_wanted: NumberOfPeers::new(1),
            port: Port::new(NonZeroU16::new(6881).expect("a non-zero port")),
        }
    }

    fn scrape_request_with(connection_id: ConnectionId) -> ScrapeRequest {
        ScrapeRequest {
            connection_id,
            transaction_id: TransactionId::new(0),
            info_hashes: vec![],
        }
    }

    #[tokio::test]
    async fn it_should_accept_in_announce_a_connection_id_issued_by_the_connect_service_of_the_same_container() {
        // Arrange
        let container = standalone_udp_tracker_core_container().await;
        let connection_id = container
            .connect_service
            .handle_connect(client_socket_addr(), server_service_binding())
            .await
            .expect("issue connection ID");

        // Act
        let result = container
            .announce_service
            .authenticate(client_socket_addr(), &announce_request_with(connection_id));

        // Assert
        assert!(
            result.is_ok(),
            "the announce service rejected a connection ID issued by the same container's connect service"
        );
    }

    #[tokio::test]
    async fn it_should_accept_in_scrape_a_connection_id_issued_by_the_connect_service_of_the_same_container() {
        // Arrange
        let container = standalone_udp_tracker_core_container().await;
        let connection_id = container
            .connect_service
            .handle_connect(client_socket_addr(), server_service_binding())
            .await
            .expect("issue connection ID");

        // Act
        let result = container
            .scrape_service
            .authenticate(client_socket_addr(), &scrape_request_with(connection_id));

        // Assert
        assert!(
            result.is_ok(),
            "the scrape service rejected a connection ID issued by the same container's connect service"
        );
    }

    #[tokio::test]
    async fn it_should_give_every_service_the_configured_public_url() {
        // Arrange
        let udp_tracker_config = UdpTracker {
            public_url: Some(UdpUrl::parse("udp://tracker.example.test:6969").unwrap()),
            ..UdpTracker::default()
        };

        // Act
        let container = udp_tracker_core_container_with(udp_tracker_config, MAX_CONNECTION_ID_ERRORS_PER_IP, INSTANCE_ID).await;

        // Assert
        assert_eq!(
            [
                container.connect_service.public_url(),
                container.announce_service.public_url(),
                container.scrape_service.public_url(),
            ],
            [Some("udp://tracker.example.test:6969"); 3]
        );
    }

    #[tokio::test]
    async fn it_should_give_the_container_and_every_service_its_configuration_instance_id() {
        // Arrange
        let instance_id = ConfigurationInstanceId::new(ServiceRole::UdpTracker, 7);

        // Act
        let container =
            udp_tracker_core_container_with(UdpTracker::default(), MAX_CONNECTION_ID_ERRORS_PER_IP, instance_id).await;

        // Assert
        assert_eq!(
            [
                container.configuration_instance_id,
                container.connect_service.configuration_instance_id(),
                container.announce_service.configuration_instance_id(),
                container.scrape_service.configuration_instance_id(),
            ],
            [instance_id; 4]
        );
    }

    #[tokio::test]
    async fn it_should_ban_an_ip_only_after_more_than_the_configured_connection_id_errors() {
        // Arrange
        let container = udp_tracker_core_container_with(UdpTracker::default(), 3, INSTANCE_ID).await;
        let ip = client_socket_addr().ip();
        let mut ban_service = container.ban_service.write().await;
        for _ in 0..3 {
            ban_service.increase_counter(&ip);
        }

        // Act
        let banned_at_the_limit = ban_service.is_banned(&ip);
        ban_service.increase_counter(&ip);
        let banned_over_the_limit = ban_service.is_banned(&ip);
        drop(ban_service);

        // Assert
        assert_eq!((banned_at_the_limit, banned_over_the_limit), (false, true));
    }

    #[tokio::test]
    async fn it_should_announce_a_loopback_client_with_the_configured_external_ip() {
        // Arrange
        let external_ip = IpAddr::V4(Ipv4Addr::new(198, 51, 100, 1));
        let mut udp_tracker_config = UdpTracker::default();
        udp_tracker_config.network.external_ip = Some(external_ip.try_into().unwrap());
        let container = udp_tracker_core_container_with(udp_tracker_config, MAX_CONNECTION_ID_ERRORS_PER_IP, INSTANCE_ID).await;
        let connection_id = container
            .connect_service
            .handle_connect(loopback_client_socket_addr(), server_service_binding())
            .await
            .expect("issue connection ID");
        let request = announce_request_with(connection_id);

        // Act
        container
            .announce_service
            .handle_announce(loopback_client_socket_addr(), server_service_binding(), &request, true)
            .await
            .unwrap();

        // Assert
        let announced_peer_addresses: Vec<SocketAddr> = container
            .tracker_core_container
            .in_memory_torrent_repository
            .get_torrent_peers(&torrust_info_hash::InfoHash::from(request.info_hash.0), 10)
            .await
            .iter()
            .map(|peer| peer.peer_addr)
            .collect();
        assert_eq!(
            announced_peer_addresses,
            vec![SocketAddr::new(external_ip, request.port.0.get())]
        );
    }

    #[tokio::test]
    async fn it_should_accept_in_one_container_a_connection_id_issued_by_another_container_built_from_the_same_services() {
        // Arrange
        let tracker_core_container = standalone_udp_tracker_core_container().await.tracker_core_container.clone();
        let services = UdpTrackerCoreServices::initialize_from(&tracker_core_container, MAX_CONNECTION_ID_ERRORS_PER_IP);
        let udp_tracker_config = Arc::new(UdpTracker::default());
        let second_config = Arc::new(UdpTracker {
            cookie_lifetime: std::time::Duration::from_secs(30).try_into().expect("valid shorter lifetime"),
            ..UdpTracker::default()
        });
        let ceiling = udp_tracker_config.cookie_lifetime.into();
        let policy = crate::connection_cookie::Config::new(crate::connection_cookie::QUANTUM, ceiling).expect("valid policy");
        let ids = crate::connection_cookie::ConnectionIds::new(policy).expect("start ID service");
        let first = UdpTrackerCoreContainer::initialize_from_services(
            &tracker_core_container,
            &services,
            ids.listener(ceiling).expect("default window"),
            &udp_tracker_config,
            ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
        );
        let second = UdpTrackerCoreContainer::initialize_from_services(
            &tracker_core_container,
            &services,
            ids.listener(second_config.cookie_lifetime.into()).expect("shorter window"),
            &second_config,
            ConfigurationInstanceId::new(ServiceRole::UdpTracker, 1),
        );
        let connection_id = first
            .connect_service
            .handle_connect(client_socket_addr(), server_service_binding())
            .await
            .expect("issue connection ID");

        // Act
        let result = second
            .announce_service
            .authenticate(client_socket_addr(), &announce_request_with(connection_id));

        // Assert
        assert!(
            result.is_ok(),
            "a container rejected a connection ID issued by another container built from the same services"
        );
    }

    #[test]
    fn it_should_start_at_the_configuration_ceiling_and_reject_one_more_second() {
        use std::time::Duration;

        use torrust_tracker_configuration::v3_0_0::udp_tracker::CookieLifetime;

        use crate::connection_cookie::{Config, ConnectionIds, QUANTUM};

        let ceiling = Duration::from(CookieLifetime::MAX);
        let config = Config::new(QUANTUM, ceiling).expect("supported maximum");

        let service = ConnectionIds::new(config).expect("start ID service");

        assert_eq!(config.operations_per_second(), 100);
        assert!(service.listener(ceiling).is_ok());
        let next = ceiling + Duration::from_secs(1);
        assert!(CookieLifetime::new(next).is_err());
        assert!(
            Config::new(QUANTUM, next)
                .expect("representable window")
                .operations_per_second()
                < 100
        );
    }
}

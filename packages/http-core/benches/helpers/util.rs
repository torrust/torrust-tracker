use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use futures::future::BoxFuture;
use mockall::mock;
use tokio_util::sync::CancellationToken;
use torrust_clock::DurationSinceUnixEpoch;
use torrust_info_hash::InfoHash;
use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
use torrust_tracker_configuration::v3_0_0::Configuration;
use torrust_tracker_configuration::v3_0_0::core::Core;
use torrust_tracker_core::announce_handler::AnnounceHandler;
use torrust_tracker_core::authentication::key::repository::in_memory::InMemoryKeyRepository;
use torrust_tracker_core::authentication::service::AuthenticationService;
use torrust_tracker_core::databases::setup::initialize_database_from_configuration;
use torrust_tracker_core::statistics::persisted::downloads::DatabaseDownloadsMetricRepository;
use torrust_tracker_core::torrent::repository::in_memory::InMemoryTorrentRepository;
use torrust_tracker_core::whitelist::authorization::WhitelistAuthorization;
use torrust_tracker_core::whitelist::repository::in_memory::InMemoryWhitelist;
use torrust_tracker_events::drain::DEFAULT_DRAIN_TIMEOUT;
use torrust_tracker_events::sender::SendError;
use torrust_tracker_http_core::event::Event;
use torrust_tracker_http_core::event::bus::EventBus;
use torrust_tracker_http_core::event::sender::Broadcaster;
use torrust_tracker_http_core::services::announce::AnnounceService;
use torrust_tracker_http_core::statistics::event::listener::run_event_listener;
use torrust_tracker_http_core::statistics::repository::Repository;
use torrust_tracker_http_protocol::v1::requests::announce::{
    Announce, Event as ProtocolAnnounceEvent, NumberOfBytes as ProtocolNumberOfBytes, PeerIp,
};
use torrust_tracker_http_protocol::v1::services::peer_ip_resolver::ClientIpSources;
use torrust_tracker_primitives::peer::Peer;
use torrust_tracker_primitives::{AnnounceEvent, ConfigurationInstanceId, NumberOfBytes, PeerId, ServiceRole, peer};
use torrust_tracker_test_helpers::configuration;

pub struct CoreTrackerServices {
    pub core_config: Arc<Core>,
    pub announce_handler: Arc<AnnounceHandler>,
    pub authentication_service: Arc<AuthenticationService>,
    pub whitelist_authorization: Arc<WhitelistAuthorization>,
}

pub struct CoreHttpTrackerServices {
    pub http_stats_event_sender: torrust_tracker_http_core::event::sender::Sender,
    pub configuration_instance_id: ConfigurationInstanceId,
}

pub async fn initialize_core_tracker_services() -> (CoreTrackerServices, CoreHttpTrackerServices) {
    initialize_core_tracker_services_with_config(&configuration::ephemeral_public()).await
}

pub async fn initialize_core_tracker_services_with_config(
    config: &Configuration,
) -> (CoreTrackerServices, CoreHttpTrackerServices) {
    initialize_core_tracker_services_with_torrent_repository(config, Arc::new(InMemoryTorrentRepository::default())).await
}

/// Builds the services around a caller-provided torrent repository, so a
/// benchmark can choose how the swarm registry behind it is wired.
pub async fn initialize_core_tracker_services_with_torrent_repository(
    config: &Configuration,
    in_memory_torrent_repository: Arc<InMemoryTorrentRepository>,
) -> (CoreTrackerServices, CoreHttpTrackerServices) {
    let cancellation_token = CancellationToken::new();
    let configuration_instance_id = first_http_tracker_configuration_instance_id(config);

    let core_config = Arc::new(config.core.clone());
    // Persistence is initialized only when the configuration sets a database.
    let database = match config.core.database.as_ref() {
        Some(database) => Some(
            initialize_database_from_configuration(database)
                .await
                .expect("the benchmark database should be initialized"),
        ),
        None => None,
    };
    let in_memory_whitelist = Arc::new(InMemoryWhitelist::default());
    let whitelist_authorization = Arc::new(WhitelistAuthorization::new(&config.core, &in_memory_whitelist));
    let in_memory_key_repository = Arc::new(InMemoryKeyRepository::default());
    let authentication_service = Arc::new(AuthenticationService::new(&core_config, &in_memory_key_repository));

    let announce_handler = if config.core.tracker_policy.persistent_torrent_completed_stat {
        let database = database
            .as_ref()
            .expect("persistent completed statistics need a database in the benchmark configuration");
        let db_downloads_metric_repository = Arc::new(DatabaseDownloadsMetricRepository::new(&database.torrent_metrics_store));
        Arc::new(AnnounceHandler::new_with_persistent_completed_statistics(
            &config.core,
            &whitelist_authorization,
            &in_memory_torrent_repository,
            &db_downloads_metric_repository,
        ))
    } else {
        Arc::new(AnnounceHandler::new_public(
            &config.core,
            &whitelist_authorization,
            &in_memory_torrent_repository,
        ))
    };

    // HTTP core stats
    let http_core_broadcaster = Broadcaster::default();
    let http_stats_repository = Arc::new(Repository::new());
    let http_stats_event_bus = Arc::new(EventBus::new(
        config.core.tracker_usage_statistics.into(),
        http_core_broadcaster,
    ));

    let http_stats_event_sender = http_stats_event_bus.sender();

    if config.core.tracker_usage_statistics {
        let _unused = run_event_listener(
            http_stats_event_bus.receiver(),
            cancellation_token,
            &http_stats_repository,
            [(configuration_instance_id, true)].into(),
            DEFAULT_DRAIN_TIMEOUT,
        );
    }

    (
        CoreTrackerServices {
            core_config,
            announce_handler,
            authentication_service,
            whitelist_authorization,
        },
        CoreHttpTrackerServices {
            http_stats_event_sender,
            configuration_instance_id,
        },
    )
}

pub fn announce_service(
    core_tracker_services: CoreTrackerServices,
    core_http_tracker_services: CoreHttpTrackerServices,
) -> AnnounceService {
    AnnounceService::new(
        core_tracker_services.core_config,
        core_tracker_services.announce_handler,
        core_tracker_services.authentication_service,
        core_tracker_services.whitelist_authorization,
        core_http_tracker_services.http_stats_event_sender,
        core_http_tracker_services.configuration_instance_id,
    )
}

/// # Panics
///
/// Panics if the fixed server address is not a valid HTTP service binding.
pub fn sample_server_service_binding() -> ServiceBinding {
    ServiceBinding::new(Protocol::HTTP, SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 7070)).unwrap()
}

fn first_http_tracker_configuration_instance_id(config: &Configuration) -> ConfigurationInstanceId {
    config
        .http_trackers
        .as_deref()
        .expect("the benchmark configuration should contain an HTTP tracker")
        .iter()
        .enumerate()
        .next()
        .map(|(index, _)| ConfigurationInstanceId::new(ServiceRole::HttpTracker, index))
        .expect("the benchmark configuration should contain an HTTP tracker")
}

pub const fn sample_peer() -> peer::Peer {
    peer::Peer {
        peer_id: PeerId(*b"-qB00000000000000000"),
        peer_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, 1)), 8080),
        updated: DurationSinceUnixEpoch::new(1_669_397_478_934, 0),
        uploaded: NumberOfBytes::new(0),
        downloaded: NumberOfBytes::new(0),
        left: NumberOfBytes::new(0),
        event: AnnounceEvent::Started,
    }
}

pub fn sample_announce_request_for_peer(peer: Peer) -> (Announce, ClientIpSources) {
    let announce_request = Announce {
        info_hash: sample_info_hash(),
        peer_id: peer.peer_id,
        port: peer.peer_addr.port(),
        ip: PeerIp::Absent,
        uploaded: Some(ProtocolNumberOfBytes::new(peer.uploaded.get())),
        downloaded: Some(ProtocolNumberOfBytes::new(peer.downloaded.get())),
        left: Some(ProtocolNumberOfBytes::new(peer.left.get())),
        event: Some(match peer.event {
            AnnounceEvent::Started => ProtocolAnnounceEvent::Started,
            AnnounceEvent::Stopped => ProtocolAnnounceEvent::Stopped,
            AnnounceEvent::Completed => ProtocolAnnounceEvent::Completed,
            AnnounceEvent::None => ProtocolAnnounceEvent::Empty,
        }),
        compact: None,
        numwant: None,
    };

    let client_ip_sources = ClientIpSources {
        right_most_x_forwarded_for: None,
        connection_info_socket_address: Some(SocketAddr::new(peer.peer_addr.ip(), 8080)),
    };

    (announce_request, client_ip_sources)
}
#[must_use]
pub fn sample_info_hash() -> InfoHash {
    "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0" // DevSkim: ignore DS173237
        .parse::<InfoHash>()
        .expect("String should be a valid info hash")
}

mock! {
    HttpStatsEventSender {}
    impl torrust_tracker_events::sender::Sender for HttpStatsEventSender {
        type Event = Event;

        fn send(&self, event: Event) -> BoxFuture<'static,Option<Result<usize,SendError<Event> > > > ;
    }
}

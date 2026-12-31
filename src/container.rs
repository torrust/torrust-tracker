use std::sync::Arc;

use torrust_server_lib::registar::Registar;
use torrust_tracker_configuration::v3_0_0::Configuration;
use torrust_tracker_configuration::v3_0_0::udp_tracker::CookieLifetime;
use torrust_tracker_configuration::v3_0_0::application::Application;
use torrust_tracker_configuration::v3_0_0::tracker_api::HttpApi;
use torrust_tracker_core::container::TrackerCoreContainer;
use torrust_tracker_http_core::container::{HttpTrackerCoreContainer, HttpTrackerCoreServices};
use torrust_tracker_primitives::{ConfigurationInstanceId, Readiness};
use torrust_tracker_rest_api_runtime_adapter::v1::container::TrackerHttpApiCoreContainer;
use torrust_tracker_swarm_coordination_registry::container::SwarmCoordinationRegistryContainer;
use torrust_tracker_udp_core::connection_cookie::{BURST, Config as IdConfig, ConfigError, ConnectionIds, QUANTUM, ServiceError};
use torrust_tracker_udp_core::container::{UdpTrackerCoreContainer, UdpTrackerCoreServices};
use torrust_tracker_udp_core::{self};
use torrust_tracker_udp_server::container::UdpTrackerServerContainer;
use tracing::instrument;

#[derive(thiserror::Error, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error("cannot configure UDP connection IDs, check the listener lifetimes: {source}")]
    ConnectionIdPolicy {
        source: ConfigError,
    },

    #[error("cannot start UDP connection IDs, check system resources: {source}")]
    ConnectionIds {
        source: ServiceError,
    },

    #[error("Could not compose the tracker application. Review the configured persistence settings: {source}")]
    TrackerCoreComposition { source: torrust_tracker_core::container::Error },

    #[error("No HTTP tracker container at configuration index {index}")]
    MissingHttpTrackerCoreContainer { index: usize },

    #[error("No UDP tracker container at configuration index {index}")]
    MissingUdpTrackerCoreContainer { index: usize },
}

pub struct AppContainer {
    // Configuration
    pub http_api_config: Arc<Option<HttpApi>>,
    pub application_config: Arc<Application>,

    // Readiness: marked not ready when shutdown begins, read by the health check API
    pub readiness: Readiness,

    // Registar: a registration lives until the process exits; stopped services are not deregistered
    // (ADR: docs/adrs/20261116172628_keep_registar_registrations_for_the_process_lifetime.md)
    pub registar: Arc<Registar<torrust_tracker_primitives::RuntimeServiceMetadata>>,

    // Swarm Coordination Registry Container
    pub swarm_coordination_registry_container: Arc<SwarmCoordinationRegistryContainer>,

    // Core
    pub tracker_core_container: Arc<TrackerCoreContainer>,

    // HTTP
    pub http_tracker_core_services: Arc<HttpTrackerCoreServices>,
    pub http_tracker_instance_containers: Vec<(ConfigurationInstanceId, Arc<HttpTrackerCoreContainer>)>,

    // UDP
    pub udp_tracker_core_services: Arc<UdpTrackerCoreServices>,
    pub udp_tracker_server_container: Arc<UdpTrackerServerContainer>,
    pub udp_tracker_instance_containers: Vec<(ConfigurationInstanceId, Arc<UdpTrackerCoreContainer>)>,
}

impl AppContainer {
    /// Builds the dependency-injection container for a validated configuration.
    ///
    /// # Errors
    ///
    /// Returns an error when configured tracker-core persistence cannot be composed.
    #[instrument(skip(configuration))]
    pub async fn initialize(configuration: &Configuration) -> Result<Self, Error> {
        // Configuration

        let core_config = Arc::new(configuration.core.clone());

        let http_api_config = Arc::new(configuration.http_api.clone());

        let application_config = Arc::new(configuration.application.clone());

        // Registar

        let registar = Arc::new(Registar::default());

        // Swarm Coordination Registry Container

        let swarm_coordination_registry_container = Arc::new(SwarmCoordinationRegistryContainer::initialize(
            core_config.tracker_usage_statistics.into(),
        ));

        // Core

        let tracker_core_container = Arc::new(
            TrackerCoreContainer::initialize_from(
                &core_config,
                &swarm_coordination_registry_container,
                core_config.database.as_ref(),
            )
            .await
            .map_err(|source| Error::TrackerCoreComposition { source })?,
        );

        // HTTP

        let http_tracker_core_services = HttpTrackerCoreServices::initialize_from(&tracker_core_container);

        let http_tracker_instance_containers = Self::initialize_http_tracker_instance_containers(
            configuration,
            &tracker_core_container,
            &http_tracker_core_services,
        );

        // UDP

        let max_connection_id_errors = configuration.udp_tracker_server.max_connection_id_errors_per_ip;

        let udp_tracker_core_services =
            UdpTrackerCoreServices::initialize_from(&tracker_core_container, max_connection_id_errors);

        let udp_tracker_server_container = UdpTrackerServerContainer::initialize(&core_config);

        let udp_tracker_instance_containers =
            Self::initialize_udp_tracker_instance_containers(configuration, &tracker_core_container, &udp_tracker_core_services)?;

        Ok(Self {
            // Configuration
            http_api_config,
            application_config,

            // Readiness
            readiness: Readiness::default(),

            // Registar
            registar,

            // Swarm Coordination Registry Container
            swarm_coordination_registry_container,

            // Core
            tracker_core_container,

            // HTTP
            http_tracker_core_services,
            http_tracker_instance_containers,

            // UDP
            udp_tracker_core_services,
            udp_tracker_server_container,
            udp_tracker_instance_containers,
        })
    }

    #[must_use]
    pub fn udp_tracker_server_container(&self) -> Arc<UdpTrackerServerContainer> {
        self.udp_tracker_server_container.clone()
    }

    /// # Errors
    ///
    /// Return an error if there is no HTTP tracker container at the given
    /// configuration index.
    pub fn http_tracker_container(
        &self,
        index: usize,
    ) -> Result<(ConfigurationInstanceId, Arc<HttpTrackerCoreContainer>), Error> {
        self.http_tracker_instance_containers.get(index).map_or_else(
            || Err(Error::MissingHttpTrackerCoreContainer { index }),
            |(id, container)| Ok((*id, container.clone())),
        )
    }

    /// # Errors
    ///
    /// Return an error if there is no UDP tracker container at the given
    /// configuration index.
    pub fn udp_tracker_container(&self, index: usize) -> Result<(ConfigurationInstanceId, Arc<UdpTrackerCoreContainer>), Error> {
        self.udp_tracker_instance_containers.get(index).map_or_else(
            || Err(Error::MissingUdpTrackerCoreContainer { index }),
            |(id, container)| Ok((*id, container.clone())),
        )
    }

    #[must_use]
    pub fn tracker_http_api_container(&self, http_api_config: &Arc<HttpApi>) -> Arc<TrackerHttpApiCoreContainer> {
        TrackerHttpApiCoreContainer {
            http_api_config: http_api_config.clone(),

            swarm_coordination_registry_container: self.swarm_coordination_registry_container.clone(),

            tracker_core_container: self.tracker_core_container.clone(),

            http_stats_repository: self.http_tracker_core_services.stats_repository.clone(),

            ban_service: self.udp_tracker_core_services.ban_service.clone(),
            udp_core_stats_repository: self.udp_tracker_core_services.stats_repository.clone(),
            udp_server_stats_repository: self.udp_tracker_server_container.stats_repository.clone(),
        }
        .into()
    }

    #[must_use]
    fn initialize_http_tracker_instance_containers(
        configuration: &Configuration,
        tracker_core_container: &Arc<TrackerCoreContainer>,
        http_tracker_core_services: &Arc<HttpTrackerCoreServices>,
    ) -> Vec<(ConfigurationInstanceId, Arc<HttpTrackerCoreContainer>)> {
        use torrust_tracker_primitives::ServiceRole;

        let mut containers = Vec::new();

        if let Some(http_trackers) = &configuration.http_trackers {
            for (index, http_tracker_config) in http_trackers.iter().enumerate() {
                let id = ConfigurationInstanceId::new(ServiceRole::HttpTracker, index);
                let container = HttpTrackerCoreContainer::initialize_from_services(
                    tracker_core_container,
                    http_tracker_core_services,
                    &Arc::new(http_tracker_config.clone()),
                    id,
                );
                containers.push((id, container));
            }
        }

        containers
    }

    fn initialize_udp_tracker_instance_containers(
        configuration: &Configuration,
        tracker_core_container: &Arc<TrackerCoreContainer>,
        udp_tracker_core_services: &Arc<UdpTrackerCoreServices>,
    ) -> Result<Vec<(ConfigurationInstanceId, Arc<UdpTrackerCoreContainer>)>, Error> {
        use torrust_tracker_primitives::ServiceRole;

        let mut containers = Vec::new();

        if let Some(udp_trackers) = &configuration.udp_trackers {
            let Some(ceiling) = udp_trackers.iter().map(|tracker| tracker.cookie_lifetime).max() else {
                return Ok(containers);
            };
            let policy = IdConfig::new(QUANTUM, ceiling.into())
                .map_err(|source| Error::ConnectionIdPolicy { source })?;
            let default = CookieLifetime::default();
            let baseline = IdConfig::new(QUANTUM, default.into()).map_err(|source| Error::ConnectionIdPolicy { source })?;
            let operations_per_second = policy.operations_per_second();
            let cookie_lifetime_in_secs = policy.maximum_window();
            if operations_per_second < baseline.operations_per_second() {
                tracing::warn!(
                    cookie_lifetime_in_secs,
                    %operations_per_second,
                    burst = BURST,
                    "Longest UDP lifetime reduces capacity across all listeners. Shorten it to raise the shared limit"
                );
            } else {
                tracing::info!(cookie_lifetime_in_secs, %operations_per_second, burst = BURST, "Starting UDP connection IDs");
            }
            let ids = ConnectionIds::new(policy).map_err(|source| Error::ConnectionIds { source })?;
            for (index, udp_tracker_config) in udp_trackers.iter().enumerate() {
                let id = ConfigurationInstanceId::new(ServiceRole::UdpTracker, index);
                let container = UdpTrackerCoreContainer::initialize_from_services(
                    tracker_core_container,
                    udp_tracker_core_services,
                    ids.listener(udp_tracker_config.cookie_lifetime.into())
                        .map_err(|source| Error::ConnectionIdPolicy { source })?,
                    &Arc::new(udp_tracker_config.clone()),
                    id,
                );
                containers.push((id, container));
            }
        }

        Ok(containers)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use torrust_tracker_configuration::v3_0_0::Configuration;
    use torrust_tracker_configuration::v3_0_0::shutdown::ShutdownBudgetInSecs;

    use super::{AppContainer, Error};

    #[tokio::test]
    async fn it_should_not_initialize_persistence_when_v3_omits_the_database() {
        // Arrange
        let configuration = Configuration::default();
        assert!(configuration.core.database.is_none());

        // Act
        let container = AppContainer::initialize(&configuration)
            .await
            .expect("composition should succeed");

        // Assert
        assert!(container.tracker_core_container.persistence.is_none());
    }

    #[tokio::test]
    async fn it_should_keep_the_configured_shutdown_budgets_of_the_configuration_it_was_initialized_from() {
        // Arrange
        let mut configuration = Configuration::default();
        configuration.application.shutdown.deadline_in_secs = ShutdownBudgetInSecs::new(40).expect("40 s is within the range");

        // Act
        let container = AppContainer::initialize(&configuration)
            .await
            .expect("composition should succeed");

        // Assert
        assert_eq!(
            container.application_config.shutdown.deadline(),
            Duration::from_secs(40),
            "the deadline configured for the shutdown, not the default of 25 s"
        );
    }

    #[tokio::test]
    async fn it_should_return_a_contextual_composition_error_when_persistent_statistics_lack_persistence() {
        // Arrange
        let mut configuration = Configuration::default();
        configuration.core.tracker_policy.persistent_torrent_completed_stat = true;

        // Act
        let result = AppContainer::initialize(&configuration).await;

        // Assert
        assert!(matches!(result, Err(Error::TrackerCoreComposition { .. })));
    }
}

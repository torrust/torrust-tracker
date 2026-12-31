//! The `connect` service.
//!
//! The service is responsible for handling the `connect` requests.
use std::net::SocketAddr;

use torrust_net_primitives::service_binding::ServiceBinding;
use torrust_tracker_primitives::ConfigurationInstanceId;
use torrust_tracker_udp_protocol::ConnectionId;

use crate::connection_cookie::{self, ConnectionCookieError, Listener};
use crate::event::{ConnectionContext, Event};

/// The `ConnectService` is responsible for handling the `connect` requests.
///
/// It is responsible for generating the connection cookie and sending the
/// appropriate statistics events.
pub struct ConnectService {
    connection_ids: Listener,
    pub opt_udp_core_stats_event_sender: crate::event::sender::Sender,
    configuration_instance_id: ConfigurationInstanceId,
    public_url: Option<String>,
}

impl ConnectService {
    #[must_use]
    pub const fn configuration_instance_id(&self) -> ConfigurationInstanceId {
        self.configuration_instance_id
    }

    /// Uses the listener shared with the other UDP actions.
    #[must_use]
    pub fn new(
        connection_ids: Listener,
        opt_udp_core_stats_event_sender: crate::event::sender::Sender,
        configuration_instance_id: ConfigurationInstanceId,
    ) -> Self {
        Self {
            connection_ids,
            opt_udp_core_stats_event_sender,
            configuration_instance_id,
            public_url: None,
        }
    }

    #[must_use]
    pub fn with_public_url(mut self, public_url: Option<String>) -> Self {
        self.public_url = public_url;
        self
    }

    #[must_use]
    pub fn public_url(&self) -> Option<&str> {
        self.public_url.as_deref()
    }

    /// Handles a `connect` request.
    ///
    /// # Errors
    ///
    /// Returns an operational error if issuance fails.
    pub async fn handle_connect(
        &self,
        client_socket_addr: SocketAddr,
        server_service_binding: ServiceBinding,
    ) -> Result<ConnectionId, ConnectionCookieError> {
        let connection_id = connection_cookie::issue(&self.connection_ids, client_socket_addr)?;

        if let Some(udp_stats_event_sender) = self.opt_udp_core_stats_event_sender.as_deref() {
            udp_stats_event_sender
                .send(Event::UdpConnect {
                    connection: ConnectionContext::new(
                        self.configuration_instance_id,
                        client_socket_addr,
                        server_service_binding,
                    )
                    .with_public_url(self.public_url.clone()),
                })
                .await;
        }

        Ok(connection_id)
    }
}

#[cfg(test)]
mod tests {
    use std::future;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::sync::Arc;
    use std::time::Duration;

    use mockall::predicate::eq;
    use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
    use torrust_tracker_primitives::{ConfigurationInstanceId, ServiceRole};

    use super::ConnectService;
    use crate::connection_cookie;
    use crate::event::{ConnectionContext, Event};
    use crate::services::tests::MockUdpCoreStatsEventSender;

    const INSTANCE_ID: ConfigurationInstanceId = ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0);
    const PUBLIC_URL: &str = "udp://tracker.example.test:6969/announce";

    fn sample_ipv4_remote_addr() -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080)
    }

    fn test_listener() -> super::Listener {
        connection_cookie::standalone(Duration::from_secs(120))
    }

    fn server_service_binding() -> ServiceBinding {
        ServiceBinding::new(
            Protocol::UDP,
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969),
        )
        .unwrap()
    }

    #[tokio::test]
    async fn it_should_issue_a_connection_id_that_validates_for_the_client_at_its_endpoint() {
        // Arrange
        let connection_ids = test_listener();
        let connect_service = ConnectService::new(connection_ids.clone(), None, INSTANCE_ID);

        // Act
        let connection_id = connect_service
            .handle_connect(sample_ipv4_remote_addr(), server_service_binding())
            .await
            .expect("issue ID");

        let mut changed_port = sample_ipv4_remote_addr();
        changed_port.set_port(changed_port.port() + 1);
        assert!(connection_cookie::verify(&connection_ids, sample_ipv4_remote_addr(), connection_id).is_ok());
        assert!(matches!(
            connection_cookie::verify(&connection_ids, changed_port, connection_id),
            Err(connection_cookie::ConnectionCookieError::Invalid)
        ));
    }

    #[tokio::test]
    async fn it_should_publish_a_connect_event_with_the_connection_context() {
        // Arrange
        let expected_event = Event::UdpConnect {
            connection: ConnectionContext::new(INSTANCE_ID, sample_ipv4_remote_addr(), server_service_binding())
                .with_public_url(Some(PUBLIC_URL.to_string())),
        };
        let mut event_sender = MockUdpCoreStatsEventSender::new();
        event_sender
            .expect_send()
            .with(eq(expected_event))
            .times(1)
            .returning(|_| Box::pin(future::ready(Some(Ok(1)))));
        let connect_service = ConnectService::new(test_listener(), Some(Arc::new(event_sender)), INSTANCE_ID)
            .with_public_url(Some(PUBLIC_URL.to_string()));

        // Act
        connect_service
            .handle_connect(sample_ipv4_remote_addr(), server_service_binding())
            .await
            .expect("issue ID");

        // Assert: the mock verifies the single expected event when it is dropped.
    }
}

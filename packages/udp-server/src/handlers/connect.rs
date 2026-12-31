//! UDP tracker connect handler.
use std::net::SocketAddr;
use std::sync::Arc;

use torrust_net_primitives::service_binding::ServiceBinding;
use torrust_tracker_udp_core::event::ConnectionContext;
use torrust_tracker_udp_core::services::connect::ConnectService;
use torrust_tracker_udp_protocol::{ConnectRequest, ConnectResponse, ConnectionId, Response};
use tracing::{Level, instrument};

use super::HandlerError;
use crate::error::Error;
use crate::event::{Event, UdpRequestKind};

/// It handles the `Connect` request.
///
/// # Errors
///
/// Signals a local drop when issuance cannot proceed.
#[instrument(fields(transaction_id), skip(connect_service, opt_udp_server_stats_event_sender), ret(level = Level::TRACE))]
pub async fn handle_connect(
    client_socket_addr: SocketAddr,
    server_service_binding: ServiceBinding,
    request: &ConnectRequest,
    connect_service: &Arc<ConnectService>,
    opt_udp_server_stats_event_sender: &crate::event::sender::Sender,
) -> Result<Response, HandlerError> {
    tracing::Span::current().record("transaction_id", request.transaction_id.0.to_string());
    tracing::trace!("handle connect");

    let connection_id = connect_service
        .handle_connect(client_socket_addr, server_service_binding.clone())
        .await
        .map_err(|source| {
            Box::new((
                Error::ConnectionIdUnavailable { source },
                request.transaction_id,
                UdpRequestKind::Connect,
            ))
        })?;

    if let Some(udp_server_stats_event_sender) = opt_udp_server_stats_event_sender.as_deref() {
        udp_server_stats_event_sender
            .send(Event::UdpRequestAccepted {
                context: ConnectionContext::new(
                    connect_service.configuration_instance_id(),
                    client_socket_addr,
                    server_service_binding,
                )
                .with_public_url(connect_service.public_url().map(str::to_string)),
                kind: UdpRequestKind::Connect,
            })
            .await;
    }

    Ok(build_response(*request, connection_id))
}

fn build_response(request: ConnectRequest, connection_id: ConnectionId) -> Response {
    let response = ConnectResponse {
        transaction_id: request.transaction_id,
        connection_id,
    };

    Response::from(response)
}

#[cfg(test)]
mod tests {

    mod connect_request {

        use std::future;
        use std::net::{IpAddr, Ipv4Addr, SocketAddr};
        use std::sync::Arc;

        use mockall::predicate::eq;
        use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
        use torrust_tracker_events::bus::SenderStatus;
        use torrust_tracker_primitives::{ConfigurationInstanceId, ServiceRole};
        use torrust_tracker_udp_core::connection_cookie;
        use torrust_tracker_udp_core::event as core_event;
        use torrust_tracker_udp_core::event::ConnectionContext;
        use torrust_tracker_udp_core::event::bus::EventBus;
        use torrust_tracker_udp_core::event::sender::Broadcaster;
        use torrust_tracker_udp_core::services::connect::ConnectService;
        use torrust_tracker_udp_protocol::{ConnectRequest, Response, TransactionId};

        use crate::event::{Event, UdpRequestKind};
        use crate::handlers::handle_connect;
        use crate::handlers::tests::{
            MockUdpCoreStatsEventSender, MockUdpServerStatsEventSender, sample_ipv4_remote_addr, sample_ipv4_socket_address,
            sample_ipv6_remote_addr, test_listener,
        };

        const UDP_TRACKER_TEST_CONFIGURATION_INSTANCE_ID: ConfigurationInstanceId =
            ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0);

        fn sample_connect_request() -> ConnectRequest {
            ConnectRequest {
                transaction_id: TransactionId(0i32.into()),
            }
        }

        #[tokio::test]
        async fn a_connect_response_should_contain_the_same_transaction_id_as_the_connect_request() {
            // Arrange
            let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
            let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

            let udp_core_broadcaster = Broadcaster::default();
            let core_event_bus = Arc::new(EventBus::new(SenderStatus::Disabled, udp_core_broadcaster.clone()));
            let udp_core_stats_event_sender = core_event_bus.sender();

            let udp_server_broadcaster = crate::event::sender::Broadcaster::default();
            let server_event_bus = Arc::new(crate::event::bus::EventBus::new(
                SenderStatus::Disabled,
                udp_server_broadcaster.clone(),
            ));

            let udp_server_stats_event_sender = server_event_bus.sender();

            let request = ConnectRequest {
                transaction_id: TransactionId(0i32.into()),
            };

            let connect_service = Arc::new(ConnectService::new(
                test_listener(),
                udp_core_stats_event_sender,
                UDP_TRACKER_TEST_CONFIGURATION_INSTANCE_ID,
            ));

            // Act
            let client_socket_addr = sample_ipv4_remote_addr();
            let response = handle_connect(
                client_socket_addr,
                server_service_binding,
                &request,
                &connect_service,
                &udp_server_stats_event_sender,
            )
            .await
            .expect("issue connection ID");

            // Assert
            assert!(matches!(
                response,
                Response::Connect(packet)
                    if packet.transaction_id == request.transaction_id
                        && connection_cookie::verify(
                            &test_listener(),
                            client_socket_addr,
                            packet.connection_id,
                        ).is_ok()
            ));
        }

        #[tokio::test]
        async fn a_connect_response_should_contain_a_new_connection_id_ipv6() {
            // Arrange
            let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
            let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

            let udp_core_broadcaster = Broadcaster::default();
            let core_event_bus = Arc::new(EventBus::new(SenderStatus::Disabled, udp_core_broadcaster.clone()));

            let udp_core_stats_event_sender = core_event_bus.sender();

            let udp_server_broadcaster = crate::event::sender::Broadcaster::default();
            let server_event_bus = Arc::new(crate::event::bus::EventBus::new(
                SenderStatus::Disabled,
                udp_server_broadcaster.clone(),
            ));

            let udp_server_stats_event_sender = server_event_bus.sender();

            let request = ConnectRequest {
                transaction_id: TransactionId(0i32.into()),
            };

            let connect_service = Arc::new(ConnectService::new(
                test_listener(),
                udp_core_stats_event_sender,
                UDP_TRACKER_TEST_CONFIGURATION_INSTANCE_ID,
            ));

            // Act
            let client_socket_addr = sample_ipv6_remote_addr();
            let response = handle_connect(
                client_socket_addr,
                server_service_binding,
                &request,
                &connect_service,
                &udp_server_stats_event_sender,
            )
            .await
            .expect("issue connection ID");

            // Assert
            assert!(matches!(
                response,
                Response::Connect(packet)
                    if packet.transaction_id == request.transaction_id
                        && connection_cookie::verify(
                            &test_listener(),
                            client_socket_addr,
                            packet.connection_id,
                        ).is_ok()
            ));
        }

        #[tokio::test]
        async fn it_should_send_the_udp4_connect_event_when_a_client_tries_to_connect_using_an_ipv4_socket_address() {
            // Arrange
            let client_socket_addr = sample_ipv4_socket_address();
            let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
            let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

            let mut udp_core_stats_event_sender_mock = MockUdpCoreStatsEventSender::new();
            udp_core_stats_event_sender_mock
                .expect_send()
                .with(eq(core_event::Event::UdpConnect {
                    connection: core_event::ConnectionContext::new(
                        ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
                        client_socket_addr,
                        server_service_binding.clone(),
                    ),
                }))
                .times(1)
                .returning(|_| Box::pin(future::ready(Some(Ok(1)))));
            let udp_core_stats_event_sender: torrust_tracker_udp_core::event::sender::Sender =
                Some(Arc::new(udp_core_stats_event_sender_mock));

            let mut udp_server_stats_event_sender_mock = MockUdpServerStatsEventSender::new();
            udp_server_stats_event_sender_mock
                .expect_send()
                .with(eq(Event::UdpRequestAccepted {
                    context: ConnectionContext::new(
                        ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
                        client_socket_addr,
                        server_service_binding.clone(),
                    ),
                    kind: UdpRequestKind::Connect,
                }))
                .times(1)
                .returning(|_| Box::pin(future::ready(Some(Ok(1)))));
            let udp_server_stats_event_sender: crate::event::sender::Sender = Some(Arc::new(udp_server_stats_event_sender_mock));

            let connect_service = Arc::new(ConnectService::new(
                test_listener(),
                udp_core_stats_event_sender,
                UDP_TRACKER_TEST_CONFIGURATION_INSTANCE_ID,
            ));

            // Act
            handle_connect(
                client_socket_addr,
                server_service_binding,
                &sample_connect_request(),
                &connect_service,
                &udp_server_stats_event_sender,
            )
            .await
            .expect("issue connection ID");

            // Assert
        }

        #[tokio::test]
        async fn it_should_send_the_udp6_connect_event_when_a_client_tries_to_connect_using_an_ipv6_socket_address() {
            // Arrange
            let client_socket_addr = sample_ipv6_remote_addr();
            let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
            let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

            let mut udp_core_stats_event_sender_mock = MockUdpCoreStatsEventSender::new();
            udp_core_stats_event_sender_mock
                .expect_send()
                .with(eq(core_event::Event::UdpConnect {
                    connection: core_event::ConnectionContext::new(
                        ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
                        client_socket_addr,
                        server_service_binding.clone(),
                    ),
                }))
                .times(1)
                .returning(|_| Box::pin(future::ready(Some(Ok(1)))));
            let udp_core_stats_event_sender: torrust_tracker_udp_core::event::sender::Sender =
                Some(Arc::new(udp_core_stats_event_sender_mock));

            let mut udp_server_stats_event_sender_mock = MockUdpServerStatsEventSender::new();
            udp_server_stats_event_sender_mock
                .expect_send()
                .with(eq(Event::UdpRequestAccepted {
                    context: ConnectionContext::new(
                        ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
                        client_socket_addr,
                        server_service_binding.clone(),
                    ),
                    kind: UdpRequestKind::Connect,
                }))
                .times(1)
                .returning(|_| Box::pin(future::ready(Some(Ok(1)))));
            let udp_server_stats_event_sender: crate::event::sender::Sender = Some(Arc::new(udp_server_stats_event_sender_mock));

            let connect_service = Arc::new(ConnectService::new(
                test_listener(),
                udp_core_stats_event_sender,
                UDP_TRACKER_TEST_CONFIGURATION_INSTANCE_ID,
            ));

            // Act
            handle_connect(
                client_socket_addr,
                server_service_binding,
                &sample_connect_request(),
                &connect_service,
                &udp_server_stats_event_sender,
            )
            .await
            .expect("issue connection ID");

            // Assert
        }
    }
}

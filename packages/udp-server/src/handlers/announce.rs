//! UDP tracker announce handler.
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use torrust_info_hash::InfoHash;
use torrust_net_primitives::service_binding::ServiceBinding;
use torrust_tracker_configuration::v3_0_0::core::Core;
use torrust_tracker_primitives::{AnnounceData, AnnounceIntervalInSecs};
use torrust_tracker_udp_core::event::ConnectionContext;
use torrust_tracker_udp_core::services::announce::AnnounceService;
use torrust_tracker_udp_core::{ConnectionIdValidationPolicy, UDP_TRACKER_LOG_TARGET};
use torrust_tracker_udp_protocol::{
    AnnounceInterval, AnnounceRequest, AnnounceResponse, AnnounceResponseFixedData, Ipv4AddrBytes, Ipv6AddrBytes, NumberOfPeers,
    Port, Response, ResponsePeer,
};
use tracing::{Level, instrument};
use zerocopy::byteorder::network_endian::I32;

use crate::event::{ErrorKind, Event, UdpRequestKind};
use crate::handlers::{CookieValidationContext, HandlerError, saturating_wire_i32};

/// It handles the `Announce` request.
///
/// # Errors
///
/// If a error happens in the `handle_announce` function, it will just return the  `ServerError`.
#[instrument(fields(transaction_id, connection_id, info_hash), skip(announce_service, opt_udp_server_stats_event_sender), ret(level = Level::TRACE))]
pub async fn handle_announce(
    announce_service: &Arc<AnnounceService>,
    client_socket_addr: SocketAddr,
    server_service_binding: ServiceBinding,
    request: &AnnounceRequest,
    core_config: &Arc<Core>,
    opt_udp_server_stats_event_sender: &crate::event::sender::Sender,
    cookie_validation: CookieValidationContext,
) -> Result<Response, HandlerError> {
    tracing::Span::current()
        .record("transaction_id", request.transaction_id.0.to_string())
        .record("connection_id", request.connection_id.0.to_string())
        .record("info_hash", InfoHash::from_bytes(&request.info_hash.0).to_hex_string());

    tracing::trace!("handle announce");

    if let Some(udp_server_stats_event_sender) = opt_udp_server_stats_event_sender.as_deref() {
        udp_server_stats_event_sender
            .send(Event::UdpRequestAccepted {
                context: ConnectionContext::new(
                    announce_service.configuration_instance_id(),
                    client_socket_addr,
                    server_service_binding.clone(),
                )
                .with_public_url(announce_service.public_url().map(str::to_string)),
                kind: UdpRequestKind::Announce {
                    announce_request: *request,
                },
            })
            .await;
    }

    let announce_data = {
        // When validation is disabled, still perform the cookie check so the
        // banning listener can count invalid IDs for observability. Emit the
        // same UdpError event (objective fact: a cookie error occurred), but
        // do not return an error — the request is allowed to proceed.
        // Ban enforcement is skipped in the main loop when validation is
        // disabled (see launcher.rs), so the client is never actually blocked.
        let validate_cookie = match cookie_validation.connection_id_validation {
            ConnectionIdValidationPolicy::Strict => true,
            ConnectionIdValidationPolicy::Disabled => {
                if let Err(cookie_error) = announce_service.authenticate(client_socket_addr, request) {
                    if matches!(
                        cookie_error,
                        torrust_tracker_udp_core::connection_cookie::ConnectionCookieError::Unavailable
                    ) {
                        return Err(Box::new((
                            crate::error::Error::ConnectionIdUnavailable,
                            request.transaction_id,
                            UdpRequestKind::Announce {
                                announce_request: *request,
                            },
                        )));
                    }
                    tracing::debug!(
                        target: UDP_TRACKER_LOG_TARGET,
                        %client_socket_addr,
                        error = %cookie_error,
                        "connection ID validation disabled: invalid connection ID observed (request allowed, ban not enforced)"
                    );
                    if let Some(sender) = opt_udp_server_stats_event_sender.as_deref() {
                        sender
                            .send(Event::UdpError {
                                context: ConnectionContext::new(
                                    announce_service.configuration_instance_id(),
                                    client_socket_addr,
                                    server_service_binding.clone(),
                                )
                                .with_public_url(announce_service.public_url().map(str::to_string)),
                                kind: Some(UdpRequestKind::Announce {
                                    announce_request: *request,
                                }),
                                error: ErrorKind::ConnectionCookie(cookie_error.to_string()),
                            })
                            .await;
                    }
                }
                false
            }
        };

        announce_service
            .handle_announce(client_socket_addr, server_service_binding, request, validate_cookie)
            .await
            .map_err(|e| {
                Box::new((
                    e.into(),
                    request.transaction_id,
                    UdpRequestKind::Announce {
                        announce_request: *request,
                    },
                ))
            })?
    };

    Ok(build_response(client_socket_addr, request, core_config, &announce_data))
}

fn build_response(
    remote_addr: SocketAddr,
    request: &AnnounceRequest,
    core_config: &Arc<Core>,
    announce_data: &AnnounceData,
) -> Response {
    if remote_addr.is_ipv4() {
        let announce_response = AnnounceResponse {
            fixed: AnnounceResponseFixedData {
                transaction_id: request.transaction_id,
                announce_interval: announce_interval_on_the_wire(core_config.announce_policy.interval),
                leechers: NumberOfPeers(saturating_wire_i32(announce_data.stats.incomplete)),
                seeders: NumberOfPeers(saturating_wire_i32(announce_data.stats.complete)),
            },
            peers: announce_data
                .peers
                .iter()
                .filter_map(|peer| {
                    if let IpAddr::V4(ip) = peer.peer_addr.ip() {
                        Some(ResponsePeer::<Ipv4AddrBytes> {
                            ip_address: ip.into(),
                            port: Port(peer.peer_addr.port().into()),
                        })
                    } else {
                        None
                    }
                })
                .collect(),
        };

        Response::from(announce_response)
    } else {
        let announce_response = AnnounceResponse {
            fixed: AnnounceResponseFixedData {
                transaction_id: request.transaction_id,
                announce_interval: announce_interval_on_the_wire(core_config.announce_policy.interval),
                leechers: NumberOfPeers(saturating_wire_i32(announce_data.stats.incomplete)),
                seeders: NumberOfPeers(saturating_wire_i32(announce_data.stats.complete)),
            },
            peers: announce_data
                .peers
                .iter()
                .filter_map(|peer| {
                    if let IpAddr::V6(ip) = peer.peer_addr.ip() {
                        Some(ResponsePeer::<Ipv6AddrBytes> {
                            ip_address: ip.into(),
                            port: Port(peer.peer_addr.port().into()),
                        })
                    } else {
                        None
                    }
                })
                .collect(),
        };

        Response::from(announce_response)
    }
}

/// Converts the configured announce interval to the signed 32-bit BEP 15 field without clamping.
///
/// [`AnnounceIntervalInSecs`] is bounded by `i32::MAX` when the configuration is loaded, so the
/// conversion cannot overflow. See the
/// [ADR](https://github.com/torrust/torrust-tracker/blob/develop/docs/adrs/20261007082938_bound_protocol_agnostic_values_by_the_tightest_delivery_protocol.md).
const fn announce_interval_on_the_wire(interval: AnnounceIntervalInSecs) -> AnnounceInterval {
    AnnounceInterval(I32::new(interval.get_i32()))
}

#[cfg(test)]
pub(crate) mod tests {

    pub mod announce_request {

        use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
        use std::num::NonZeroU16;
        use std::sync::Arc;

        use torrust_peer_id::PeerId;
        use torrust_tracker_configuration::v3_0_0::core::Core;
        use torrust_tracker_primitives::peer::fixture::PeerBuilder;
        use torrust_tracker_primitives::swarm_metadata::SwarmMetadata;
        use torrust_tracker_primitives::{AnnounceData, AnnounceIntervalInSecs, AnnouncePolicy};
        use torrust_tracker_udp_protocol::{
            AnnounceActionPlaceholder, AnnounceEvent, AnnounceInterval, AnnounceRequest, AnnounceResponse,
            AnnounceResponseFixedData, ConnectionId, Ipv4AddrBytes, Ipv6AddrBytes, NumberOfBytes, NumberOfPeers, PeerKey, Port,
            Response, ResponsePeer, TransactionId,
        };
        use zerocopy::byteorder::network_endian::I32;

        use crate::handlers::announce::build_response;
        use crate::handlers::tests::{connection_id_issued_to, sample_ipv4_remote_addr};

        pub struct AnnounceRequestBuilder {
            request: AnnounceRequest,
        }

        impl AnnounceRequestBuilder {
            pub fn default() -> Self {
                let client_ip = Ipv4Addr::new(126, 0, 0, 1);
                let client_port = 8080;
                let info_hash_aquatic = torrust_tracker_udp_protocol::InfoHash([0u8; 20]);

                let default_request = AnnounceRequest {
                    connection_id: connection_id_issued_to(&sample_ipv4_remote_addr()),
                    action_placeholder: AnnounceActionPlaceholder::default(),
                    transaction_id: TransactionId(0i32.into()),
                    info_hash: info_hash_aquatic,
                    peer_id: PeerId([255u8; 20]),
                    bytes_downloaded: NumberOfBytes(0i64.into()),
                    bytes_uploaded: NumberOfBytes(0i64.into()),
                    bytes_left: NumberOfBytes(0i64.into()),
                    event: AnnounceEvent::Started.into(),
                    ip_address: client_ip.into(),
                    key: PeerKey::new(0i32),
                    peers_wanted: NumberOfPeers::new(1i32),
                    port: Port::new(NonZeroU16::new(client_port).expect("a non-zero client port")),
                };
                Self {
                    request: default_request,
                }
            }

            pub fn with_connection_id(mut self, connection_id: ConnectionId) -> Self {
                self.request.connection_id = connection_id;
                self
            }

            pub fn with_info_hash(mut self, info_hash: torrust_tracker_udp_protocol::InfoHash) -> Self {
                self.request.info_hash = info_hash;
                self
            }

            pub fn with_peer_id(mut self, peer_id: PeerId) -> Self {
                self.request.peer_id = peer_id;
                self
            }

            pub fn with_ip_address(mut self, ip_address: Ipv4Addr) -> Self {
                self.request.ip_address = ip_address.into();
                self
            }

            pub fn with_port(mut self, port: u16) -> Self {
                self.request.port = Port(port.into());
                self
            }

            pub fn with_bytes_left(mut self, bytes_left: i64) -> Self {
                self.request.bytes_left = NumberOfBytes(bytes_left.into());
                self
            }

            pub fn into(self) -> AnnounceRequest {
                self.request
            }
        }

        #[tokio::test]
        async fn it_should_encode_only_peer_addresses_matching_the_request_family() {
            // Arrange
            let (core_tracker_services, _core_udp_tracker_services, _server_udp_tracker_services) =
                crate::handlers::tests::initialize_core_tracker_services_for_default_tracker_configuration().await;
            let request = AnnounceRequestBuilder::default().into();
            let ipv4_peer_address = Ipv4Addr::new(198, 51, 100, 10);
            let ipv4_peer = SocketAddr::new(IpAddr::V4(ipv4_peer_address), 6881);
            let ipv6_peer_address = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 10);
            let ipv6_peer = SocketAddr::new(IpAddr::V6(ipv6_peer_address), 6882);
            let announce_data = AnnounceData {
                peers: vec![
                    Arc::new(PeerBuilder::default().with_peer_address(ipv4_peer).into()),
                    Arc::new(PeerBuilder::default().with_peer_address(ipv6_peer).into()),
                ],
                stats: SwarmMetadata {
                    complete: 2,
                    downloaded: 0,
                    incomplete: 3,
                },
                policy: AnnouncePolicy::default(),
            };

            // Act
            let ipv4_response = build_response(
                SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 8080),
                &request,
                &core_tracker_services.core_config,
                &announce_data,
            );
            let ipv6_response = build_response(
                SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 8080),
                &request,
                &core_tracker_services.core_config,
                &announce_data,
            );

            // Assert
            let fixed = AnnounceResponseFixedData {
                transaction_id: request.transaction_id,
                announce_interval: AnnounceInterval(I32::new(120)),
                leechers: NumberOfPeers(I32::new(3)),
                seeders: NumberOfPeers(I32::new(2)),
            };
            assert_eq!(
                ipv4_response,
                Response::from(AnnounceResponse {
                    fixed,
                    peers: vec![ResponsePeer::<Ipv4AddrBytes> {
                        ip_address: ipv4_peer_address.into(),
                        port: Port(ipv4_peer.port().into()),
                    }],
                })
            );
            assert_eq!(
                ipv6_response,
                Response::from(AnnounceResponse {
                    fixed,
                    peers: vec![ResponsePeer::<Ipv6AddrBytes> {
                        ip_address: ipv6_peer_address.into(),
                        port: Port(ipv6_peer.port().into()),
                    }],
                })
            );
        }

        #[test]
        fn it_should_convey_the_largest_interval_and_clamp_out_of_range_peer_counts_for_both_address_families() {
            // Arrange
            let request = AnnounceRequestBuilder::default().into();
            let first_out_of_range = u32::try_from(i32::MAX).unwrap() + 1;
            let core_config = Arc::new(Core {
                announce_policy: AnnouncePolicy {
                    interval: AnnounceIntervalInSecs::new(AnnounceIntervalInSecs::MAX).unwrap(),
                    ..AnnouncePolicy::default()
                },
                ..Core::default()
            });
            let announce_data = AnnounceData {
                peers: vec![],
                stats: SwarmMetadata {
                    complete: u32::MAX,
                    downloaded: 0,
                    incomplete: first_out_of_range,
                },
                policy: AnnouncePolicy::default(),
            };

            // Act
            let ipv4_response = build_response(
                SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 8080),
                &request,
                &core_config,
                &announce_data,
            );
            let ipv6_response = build_response(
                SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 8080),
                &request,
                &core_config,
                &announce_data,
            );

            // Assert
            let fixed = AnnounceResponseFixedData {
                transaction_id: request.transaction_id,
                announce_interval: AnnounceInterval(I32::new(i32::MAX)),
                leechers: NumberOfPeers(I32::new(i32::MAX)),
                seeders: NumberOfPeers(I32::new(i32::MAX)),
            };
            assert_eq!(
                ipv4_response,
                Response::from(AnnounceResponse::<Ipv4AddrBytes> { fixed, peers: vec![] })
            );
            assert_eq!(
                ipv6_response,
                Response::from(AnnounceResponse::<Ipv6AddrBytes> { fixed, peers: vec![] })
            );
        }

        mod using_ipv4 {

            use std::future;
            use std::net::{IpAddr, Ipv4Addr, SocketAddr};
            use std::sync::Arc;

            use mockall::predicate::eq;
            use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
            use torrust_peer_id::PeerId;
            use torrust_tracker_core::torrent::repository::in_memory::InMemoryTorrentRepository;
            use torrust_tracker_events::bus::SenderStatus;
            use torrust_tracker_primitives::peer::fixture::PeerBuilder;
            use torrust_tracker_primitives::{ConfigurationInstanceId, ServiceRole};
            use torrust_tracker_udp_core::event::ConnectionContext;
            use torrust_tracker_udp_core::peer_builder::{ByteCountField, FromRequestError};
            use torrust_tracker_udp_core::services::announce::UdpAnnounceError;
            use torrust_tracker_udp_protocol::{
                AnnounceInterval, AnnounceResponse, AnnounceResponseFixedData, ConnectionId, InfoHash as AquaticInfoHash,
                Ipv4AddrBytes, Ipv6AddrBytes, NumberOfPeers, Response, ResponsePeer,
            };
            use zerocopy::byteorder::network_endian::I64;

            use crate::error::Error;
            use crate::event::{Event, UdpRequestKind};
            use crate::handlers::announce::tests::announce_request::AnnounceRequestBuilder;
            use crate::handlers::handle_announce;
            use crate::handlers::tests::{
                CoreTrackerServices, CoreUdpTrackerServices, MockUdpServerStatsEventSender, connection_id_issued_to,
                initialize_core_tracker_services_for_default_tracker_configuration,
                initialize_core_tracker_services_for_public_tracker, sample_ipv4_socket_address, sample_strict_cookie_validation,
            };

            #[tokio::test]
            async fn an_announced_peer_should_be_added_to_the_tracker() {
                let (core_tracker_services, core_udp_tracker_services, server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;

                let client_ip = Ipv4Addr::new(126, 0, 0, 1);
                let client_port = 8080;
                let info_hash = AquaticInfoHash([0u8; 20]);
                let peer_id = PeerId([255u8; 20]);

                let client_socket_addr = SocketAddr::new(IpAddr::V4(client_ip), client_port);
                let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .with_info_hash(info_hash)
                    .with_peer_id(peer_id)
                    .with_ip_address(client_ip)
                    .with_port(client_port)
                    .into();

                handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &server_udp_tracker_services.udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap();

                let peers = core_tracker_services
                    .in_memory_torrent_repository
                    .get_torrent_peers(&info_hash.0.into(), usize::MAX)
                    .await;

                let expected_peer = PeerBuilder::default()
                    .with_peer_id(&torrust_tracker_primitives::PeerId(peer_id.0))
                    .with_peer_address(SocketAddr::new(IpAddr::V4(client_ip), client_port))
                    .updated_on(peers[0].updated)
                    .into();

                assert_eq!(peers[0], Arc::new(expected_peer));
            }

            #[tokio::test]
            async fn the_announced_peer_should_not_be_included_in_the_response() {
                let (core_tracker_services, core_udp_tracker_services, server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;

                let client_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, 1)), 8080);
                let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .into();

                let response = handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &server_udp_tracker_services.udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap();

                let empty_peer_vector: Vec<ResponsePeer<Ipv4AddrBytes>> = vec![];
                assert_eq!(
                    response,
                    Response::from(AnnounceResponse {
                        fixed: AnnounceResponseFixedData {
                            transaction_id: request.transaction_id,
                            announce_interval: AnnounceInterval(120i32.into()),
                            leechers: NumberOfPeers(0i32.into()),
                            seeders: NumberOfPeers(1i32.into()),
                        },
                        peers: empty_peer_vector
                    })
                );
            }

            #[tokio::test]
            async fn the_tracker_should_always_use_the_remote_client_ip_but_not_the_port_in_the_udp_request_header_instead_of_the_peer_address_in_the_announce_request()
             {
                // From the BEP 15 (https://www.bittorrent.org/beps/bep_0015.html):
                // "Do note that most trackers will only honor the IP address field under limited circumstances."

                let (core_tracker_services, core_udp_tracker_services, server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;

                let info_hash = AquaticInfoHash([0u8; 20]);
                let peer_id = PeerId([255u8; 20]);
                let client_port = 8080;

                let remote_client_ip = Ipv4Addr::new(126, 0, 0, 1);
                let remote_client_port = 8081;
                let peer_address = Ipv4Addr::new(126, 0, 0, 2);

                let client_socket_addr = SocketAddr::new(IpAddr::V4(remote_client_ip), remote_client_port);
                let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .with_info_hash(info_hash)
                    .with_peer_id(peer_id)
                    .with_ip_address(peer_address)
                    .with_port(client_port)
                    .into();

                handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &server_udp_tracker_services.udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap();

                let peers = core_tracker_services
                    .in_memory_torrent_repository
                    .get_torrent_peers(&info_hash.0.into(), usize::MAX)
                    .await;

                assert_eq!(peers[0].peer_addr, SocketAddr::new(IpAddr::V4(remote_client_ip), client_port));
            }

            #[tokio::test]
            async fn it_should_reject_an_announce_with_a_negative_number_of_bytes_left() {
                // Arrange
                let (core_tracker_services, core_udp_tracker_services, server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;
                let client_socket_addr = sample_ipv4_socket_address();
                let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();
                let info_hash = AquaticInfoHash([0u8; 20]);
                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .with_info_hash(info_hash)
                    .with_bytes_left(-5)
                    .into();

                // Act
                let actual = handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &server_udp_tracker_services.udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await;

                // Assert: the announce is refused (the HTTP tracker refuses the same value) and no peer is stored.
                assert!(matches!(
                    actual,
                    Err(boxed_error) if matches!(
                        *boxed_error,
                        (
                            Error::AnnounceFailed {
                                source: UdpAnnounceError::InvalidAnnounceRequest {
                                    source: FromRequestError::NegativeNumberOfBytes {
                                        field: ByteCountField::Left,
                                        value: -5,
                                    },
                                },
                            },
                            transaction_id,
                            UdpRequestKind::Announce { announce_request },
                        ) if transaction_id == request.transaction_id && announce_request == request
                    )
                ));
                let peers = core_tracker_services
                    .in_memory_torrent_repository
                    .get_torrent_peers(&info_hash.0.into(), usize::MAX)
                    .await;
                assert!(peers.is_empty(), "a rejected announce must not register a peer");
            }

            #[tokio::test]
            async fn it_should_preserve_an_announce_service_failure_for_packet_error_routing() {
                // Arrange
                let (core_tracker_services, core_udp_tracker_services, server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;
                let client_socket_addr = sample_ipv4_socket_address();
                let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();
                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(ConnectionId(I64::new(0)))
                    .into();

                // Act
                let actual = handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &server_udp_tracker_services.udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await;

                // Assert
                assert!(matches!(
                    actual,
                    Err(boxed_error) if matches!(
                        *boxed_error,
                        (
                            Error::AnnounceFailed {
                                source: UdpAnnounceError::ConnectionCookieError { .. },
                            },
                            transaction_id,
                            UdpRequestKind::Announce { announce_request },
                        ) if transaction_id == request.transaction_id && announce_request == request
                    )
                ));
            }

            async fn add_a_torrent_peer_using_ipv6(in_memory_torrent_repository: &Arc<InMemoryTorrentRepository>) {
                let info_hash = AquaticInfoHash([0u8; 20]);

                let client_ip_v4 = Ipv4Addr::new(126, 0, 0, 1);
                let client_ip_v6 = client_ip_v4.to_ipv6_compatible();
                let client_port = 8080;
                let peer_id = PeerId([255u8; 20]);

                let peer_using_ipv6 = PeerBuilder::default()
                    .with_peer_id(&torrust_tracker_primitives::PeerId(peer_id.0))
                    .with_peer_address(SocketAddr::new(IpAddr::V6(client_ip_v6), client_port))
                    .into();

                in_memory_torrent_repository
                    .handle_announcement(&info_hash.0.into(), &peer_using_ipv6, None)
                    .await;
            }

            async fn announce_a_new_peer_using_ipv4(
                core_tracker_services: Arc<CoreTrackerServices>,
                core_udp_tracker_services: Arc<CoreUdpTrackerServices>,
            ) -> Response {
                let udp_server_broadcaster = crate::event::sender::Broadcaster::default();
                let event_bus = Arc::new(crate::event::bus::EventBus::new(
                    SenderStatus::Disabled,
                    udp_server_broadcaster.clone(),
                ));

                let udp_server_stats_event_sender = event_bus.sender();

                let client_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, 1)), 8080);
                let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .into();

                handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap()
            }

            #[tokio::test]
            async fn when_the_announce_request_comes_from_a_client_using_ipv4_the_response_should_not_include_peers_using_ipv6() {
                let (core_tracker_services, core_udp_tracker_services, _server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;

                add_a_torrent_peer_using_ipv6(&core_tracker_services.in_memory_torrent_repository).await;

                let response =
                    announce_a_new_peer_using_ipv4(Arc::new(core_tracker_services), Arc::new(core_udp_tracker_services)).await;

                // The response should not contain the peer using IPV6
                let peers: Option<Vec<ResponsePeer<Ipv6AddrBytes>>> = match response {
                    Response::AnnounceIpv6(announce_response) => Some(announce_response.peers),
                    _ => None,
                };
                let no_ipv6_peers = peers.is_none();
                assert!(no_ipv6_peers);
            }

            #[tokio::test]
            async fn should_send_the_udp4_announce_event() {
                let client_socket_addr = sample_ipv4_socket_address();
                let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();
                let announce_request = AnnounceRequestBuilder::default().into();

                let mut udp_server_stats_event_sender_mock = MockUdpServerStatsEventSender::new();
                udp_server_stats_event_sender_mock
                    .expect_send()
                    .with(eq(Event::UdpRequestAccepted {
                        context: ConnectionContext::new(
                            ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
                            client_socket_addr,
                            server_service_binding.clone(),
                        ),
                        kind: UdpRequestKind::Announce { announce_request },
                    }))
                    .times(1)
                    .returning(|_| Box::pin(future::ready(Some(Ok(1)))));
                let udp_server_stats_event_sender: crate::event::sender::Sender =
                    Some(Arc::new(udp_server_stats_event_sender_mock));

                let (core_tracker_services, core_udp_tracker_services, _server_udp_tracker_services) =
                    initialize_core_tracker_services_for_default_tracker_configuration().await;

                handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &announce_request,
                    &core_tracker_services.core_config,
                    &udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap();
            }

            mod from_a_loopback_ip {
                use std::net::{IpAddr, Ipv4Addr, SocketAddr};
                use std::sync::Arc;

                use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
                use torrust_peer_id::PeerId;
                use torrust_tracker_primitives::peer::fixture::PeerBuilder;
                use torrust_tracker_udp_protocol::InfoHash as AquaticInfoHash;

                use crate::handlers::announce::tests::announce_request::AnnounceRequestBuilder;
                use crate::handlers::handle_announce;
                use crate::handlers::tests::{
                    TrackerConfigurationBuilder, connection_id_issued_to, initialize_core_tracker_services_with_config,
                    sample_strict_cookie_validation, test_listener,
                };

                #[tokio::test]
                async fn each_listener_should_use_its_own_configured_external_ip() {
                    let mut configuration = TrackerConfigurationBuilder::default()
                        .with_external_ip("203.0.113.196")
                        .into();
                    let mut second_udp_tracker =
                        configuration.udp_trackers.as_ref().expect("UDP tracker configuration")[0].clone();
                    second_udp_tracker.network.external_ip = Some("203.0.113.197".parse().expect("valid external IP address"));
                    configuration
                        .udp_trackers
                        .as_mut()
                        .expect("UDP tracker configuration")
                        .push(second_udp_tracker);
                    let config = Arc::new(configuration);

                    let client_ip = Ipv4Addr::LOCALHOST;
                    let client_port = 8080;
                    let info_hash = AquaticInfoHash([0u8; 20]);
                    let peer_id = PeerId([255u8; 20]);

                    let client_socket_addr = SocketAddr::new(IpAddr::V4(client_ip), client_port);
                    let server_socket_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 196)), 6969);
                    let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                    let request = AnnounceRequestBuilder::default()
                        .with_connection_id(connection_id_issued_to(&client_socket_addr))
                        .with_info_hash(info_hash)
                        .with_peer_id(peer_id)
                        .with_ip_address(client_ip)
                        .with_port(client_port)
                        .into();

                    let (core_tracker_services, core_udp_tracker_services, _server_udp_tracker_services) =
                        initialize_core_tracker_services_with_config(&config).await;

                    handle_announce(
                        &core_udp_tracker_services.announce_service,
                        client_socket_addr,
                        server_service_binding.clone(),
                        &request,
                        &core_tracker_services.core_config,
                        &None,
                        sample_strict_cookie_validation(),
                    )
                    .await
                    .unwrap();

                    let peers = core_tracker_services
                        .in_memory_torrent_repository
                        .get_torrent_peers(&info_hash.0.into(), usize::MAX)
                        .await;

                    let external_ip_in_tracker_configuration: IpAddr =
                        config.udp_trackers.as_ref().expect("UDP tracker configuration")[0]
                            .network
                            .external_ip
                            .expect("external IP configuration")
                            .into();

                    let expected_peer = PeerBuilder::default()
                        .with_peer_id(&torrust_tracker_primitives::PeerId(peer_id.0))
                        .with_peer_address(SocketAddr::new(external_ip_in_tracker_configuration, client_port))
                        .updated_on(peers[0].updated)
                        .into();

                    assert_eq!(peers[0], Arc::new(expected_peer));

                    let second_info_hash = AquaticInfoHash([1u8; 20]);
                    let second_request = AnnounceRequestBuilder::default()
                        .with_connection_id(connection_id_issued_to(&client_socket_addr))
                        .with_info_hash(second_info_hash)
                        .with_peer_id(peer_id)
                        .with_ip_address(client_ip)
                        .with_port(client_port)
                        .into();
                    let second_listener_announce_service =
                        Arc::new(torrust_tracker_udp_core::services::announce::AnnounceService::new(
                            core_tracker_services.announce_handler.clone(),
                            core_tracker_services.whitelist_authorization.clone(),
                            test_listener(),
                            None,
                            torrust_tracker_primitives::ConfigurationInstanceId::new(
                                torrust_tracker_primitives::ServiceRole::UdpTracker,
                                1,
                            ),
                            config.udp_trackers.as_ref().expect("UDP tracker configuration")[1]
                                .network
                                .external_ip
                                .map(Into::into),
                        ));

                    handle_announce(
                        &second_listener_announce_service,
                        client_socket_addr,
                        server_service_binding,
                        &second_request,
                        &core_tracker_services.core_config,
                        &None,
                        sample_strict_cookie_validation(),
                    )
                    .await
                    .unwrap();

                    let second_listener_peers = core_tracker_services
                        .in_memory_torrent_repository
                        .get_torrent_peers(&second_info_hash.0.into(), usize::MAX)
                        .await;
                    let second_listener_external_ip: IpAddr = config.udp_trackers.as_ref().expect("UDP tracker configuration")[1]
                        .network
                        .external_ip
                        .expect("external IP configuration")
                        .into();

                    assert_eq!(second_listener_peers[0].peer_addr.ip(), second_listener_external_ip);
                }
            }
        }

        mod using_ipv6 {

            use std::future;
            use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
            use std::sync::Arc;

            use mockall::predicate::eq;
            use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
            use torrust_peer_id::PeerId;
            use torrust_tracker_configuration::v3_0_0::core::Core;
            use torrust_tracker_core::announce_handler::AnnounceHandler;
            use torrust_tracker_core::torrent::repository::in_memory::InMemoryTorrentRepository;
            use torrust_tracker_core::whitelist;
            use torrust_tracker_events::bus::SenderStatus;
            use torrust_tracker_primitives::peer::fixture::PeerBuilder;
            use torrust_tracker_primitives::{ConfigurationInstanceId, ServiceRole};
            use torrust_tracker_udp_core::event::ConnectionContext;
            use torrust_tracker_udp_core::event::bus::EventBus;
            use torrust_tracker_udp_core::event::sender::Broadcaster;
            use torrust_tracker_udp_core::services::announce::AnnounceService;
            use torrust_tracker_udp_protocol::{
                AnnounceInterval, AnnounceResponse, AnnounceResponseFixedData, InfoHash as AquaticInfoHash, Ipv4AddrBytes,
                Ipv6AddrBytes, NumberOfPeers, Response, ResponsePeer,
            };

            use crate::event::{Event, UdpRequestKind};
            use crate::handlers::announce::tests::announce_request::AnnounceRequestBuilder;
            use crate::handlers::handle_announce;
            use crate::handlers::tests::{
                MockUdpServerStatsEventSender, connection_id_issued_to,
                initialize_core_tracker_services_for_default_tracker_configuration,
                initialize_core_tracker_services_for_public_tracker, sample_ipv6_remote_addr, sample_strict_cookie_validation,
                test_listener,
            };

            #[tokio::test]
            async fn an_announced_peer_should_be_added_to_the_tracker() {
                let (core_tracker_services, core_udp_tracker_services, server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;

                let client_ip_v4 = Ipv4Addr::new(126, 0, 0, 1);
                let client_ip_v6 = client_ip_v4.to_ipv6_compatible();
                let client_port = 8080;
                let info_hash = AquaticInfoHash([0u8; 20]);
                let peer_id = PeerId([255u8; 20]);

                let client_socket_addr = SocketAddr::new(IpAddr::V6(client_ip_v6), client_port);
                let server_socket_addr = SocketAddr::new(IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .with_info_hash(info_hash)
                    .with_peer_id(peer_id)
                    .with_ip_address(client_ip_v4)
                    .with_port(client_port)
                    .into();

                handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &server_udp_tracker_services.udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap();

                let peers = core_tracker_services
                    .in_memory_torrent_repository
                    .get_torrent_peers(&info_hash.0.into(), usize::MAX)
                    .await;

                let expected_peer = PeerBuilder::default()
                    .with_peer_id(&torrust_tracker_primitives::PeerId(peer_id.0))
                    .with_peer_address(SocketAddr::new(IpAddr::V6(client_ip_v6), client_port))
                    .updated_on(peers[0].updated)
                    .into();

                assert_eq!(peers[0], Arc::new(expected_peer));
            }

            #[tokio::test]
            async fn the_announced_peer_should_not_be_included_in_the_response() {
                let (core_tracker_services, core_udp_tracker_services, server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;

                let client_ip_v4 = Ipv4Addr::new(126, 0, 0, 1);
                let client_ip_v6 = client_ip_v4.to_ipv6_compatible();

                let client_socket_addr = SocketAddr::new(IpAddr::V6(client_ip_v6), 8080);
                let server_socket_addr = SocketAddr::new(IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .into();

                let response = handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &server_udp_tracker_services.udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap();

                let empty_peer_vector: Vec<ResponsePeer<Ipv6AddrBytes>> = vec![];
                assert_eq!(
                    response,
                    Response::from(AnnounceResponse {
                        fixed: AnnounceResponseFixedData {
                            transaction_id: request.transaction_id,
                            announce_interval: AnnounceInterval(120i32.into()),
                            leechers: NumberOfPeers(0i32.into()),
                            seeders: NumberOfPeers(1i32.into()),
                        },
                        peers: empty_peer_vector
                    })
                );
            }

            #[tokio::test]
            async fn the_tracker_should_always_use_the_remote_client_ip_but_not_the_port_in_the_udp_request_header_instead_of_the_peer_address_in_the_announce_request()
             {
                // From the BEP 15 (https://www.bittorrent.org/beps/bep_0015.html):
                // "Do note that most trackers will only honor the IP address field under limited circumstances."

                let (core_tracker_services, core_udp_tracker_services, server_udp_tracker_service) =
                    initialize_core_tracker_services_for_public_tracker().await;

                let info_hash = AquaticInfoHash([0u8; 20]);
                let peer_id = PeerId([255u8; 20]);
                let client_port = 8080;

                let remote_client_ip = "::100".parse().unwrap(); // IPV4 ::0.0.1.0 -> IPV6 = ::100 = ::ffff:0:100 = 0:0:0:0:0:ffff:0:0100
                let remote_client_port = 8081;
                let peer_address = "126.0.0.1".parse().unwrap();

                let client_socket_addr = SocketAddr::new(IpAddr::V6(remote_client_ip), remote_client_port);
                let server_socket_addr = SocketAddr::new(IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .with_info_hash(info_hash)
                    .with_peer_id(peer_id)
                    .with_ip_address(peer_address)
                    .with_port(client_port)
                    .into();

                handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_tracker_services.core_config,
                    &server_udp_tracker_service.udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap();

                let peers = core_tracker_services
                    .in_memory_torrent_repository
                    .get_torrent_peers(&info_hash.0.into(), usize::MAX)
                    .await;

                // When using IPv6 the tracker converts the remote client ip into a IPv4 address
                assert_eq!(peers[0].peer_addr, SocketAddr::new(IpAddr::V6(remote_client_ip), client_port));
            }

            async fn add_a_torrent_peer_using_ipv4(in_memory_torrent_repository: &Arc<InMemoryTorrentRepository>) {
                let info_hash = AquaticInfoHash([0u8; 20]);

                let client_ip_v4 = Ipv4Addr::new(126, 0, 0, 1);
                let client_port = 8080;
                let peer_id = PeerId([255u8; 20]);

                let peer_using_ipv4 = PeerBuilder::default()
                    .with_peer_id(&torrust_tracker_primitives::PeerId(peer_id.0))
                    .with_peer_address(SocketAddr::new(IpAddr::V4(client_ip_v4), client_port))
                    .into();

                in_memory_torrent_repository
                    .handle_announcement(&info_hash.0.into(), &peer_using_ipv4, None)
                    .await;
            }

            async fn announce_a_new_peer_using_ipv6(
                core_config: Arc<Core>,
                announce_handler: Arc<AnnounceHandler>,
                whitelist_authorization: Arc<whitelist::authorization::WhitelistAuthorization>,
            ) -> Response {
                let udp_core_broadcaster = Broadcaster::default();
                let core_event_bus = Arc::new(EventBus::new(SenderStatus::Disabled, udp_core_broadcaster.clone()));
                let udp_core_stats_event_sender = core_event_bus.sender();

                let udp_server_broadcaster = crate::event::sender::Broadcaster::default();
                let server_event_bus = Arc::new(crate::event::bus::EventBus::new(
                    SenderStatus::Disabled,
                    udp_server_broadcaster.clone(),
                ));

                let udp_server_stats_event_sender = server_event_bus.sender();

                let client_ip_v4 = Ipv4Addr::new(126, 0, 0, 1);
                let client_ip_v6 = client_ip_v4.to_ipv6_compatible();
                let client_port = 8080;

                let client_socket_addr = SocketAddr::new(IpAddr::V6(client_ip_v6), client_port);
                let server_socket_addr = SocketAddr::new(IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .into();

                let udp_tracker_test_configuration_instance_id = ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0);
                let announce_service = Arc::new(AnnounceService::new(
                    announce_handler.clone(),
                    whitelist_authorization.clone(),
                    test_listener(),
                    udp_core_stats_event_sender.clone(),
                    udp_tracker_test_configuration_instance_id,
                    None,
                ));

                handle_announce(
                    &announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &request,
                    &core_config,
                    &udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap()
            }

            #[tokio::test]
            async fn when_the_announce_request_comes_from_a_client_using_ipv6_the_response_should_not_include_peers_using_ipv4() {
                let (core_tracker_services, _core_udp_tracker_services, _server_udp_tracker_services) =
                    initialize_core_tracker_services_for_public_tracker().await;

                add_a_torrent_peer_using_ipv4(&core_tracker_services.in_memory_torrent_repository).await;

                let response = announce_a_new_peer_using_ipv6(
                    core_tracker_services.core_config.clone(),
                    core_tracker_services.announce_handler.clone(),
                    core_tracker_services.whitelist_authorization,
                )
                .await;

                // The response should not contain the peer using IPV4
                let peers: Option<Vec<ResponsePeer<Ipv4AddrBytes>>> = match response {
                    Response::AnnounceIpv4(announce_response) => Some(announce_response.peers),
                    _ => None,
                };
                let no_ipv4_peers = peers.is_none();
                assert!(no_ipv4_peers);
            }

            #[tokio::test]
            async fn should_send_the_udp6_announce_event() {
                let client_socket_addr = sample_ipv6_remote_addr();
                let server_socket_addr = SocketAddr::new(IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 203, 0, 113, 196)), 6969);
                let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();

                let announce_request = AnnounceRequestBuilder::default()
                    .with_connection_id(connection_id_issued_to(&client_socket_addr))
                    .into();

                let mut udp_server_stats_event_sender_mock = MockUdpServerStatsEventSender::new();
                udp_server_stats_event_sender_mock
                    .expect_send()
                    .with(eq(Event::UdpRequestAccepted {
                        context: ConnectionContext::new(
                            ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
                            client_socket_addr,
                            server_service_binding.clone(),
                        ),
                        kind: UdpRequestKind::Announce { announce_request },
                    }))
                    .times(1)
                    .returning(|_| Box::pin(future::ready(Some(Ok(1)))));
                let udp_server_stats_event_sender: crate::event::sender::Sender =
                    Some(Arc::new(udp_server_stats_event_sender_mock));

                let (core_tracker_services, core_udp_tracker_services, _server_udp_tracker_services) =
                    initialize_core_tracker_services_for_default_tracker_configuration().await;

                handle_announce(
                    &core_udp_tracker_services.announce_service,
                    client_socket_addr,
                    server_service_binding,
                    &announce_request,
                    &core_tracker_services.core_config,
                    &udp_server_stats_event_sender,
                    sample_strict_cookie_validation(),
                )
                .await
                .unwrap();
            }

            mod from_a_loopback_ip {
                use std::future;
                use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
                use std::sync::Arc;

                use mockall::predicate::{self, eq};
                use torrust_net_primitives::service_binding::{Protocol, ServiceBinding};
                use torrust_peer_id::PeerId;
                use torrust_tracker_core::announce_handler::AnnounceHandler;
                use torrust_tracker_core::torrent::repository::in_memory::InMemoryTorrentRepository;
                use torrust_tracker_core::whitelist::authorization::WhitelistAuthorization;
                use torrust_tracker_core::whitelist::repository::in_memory::InMemoryWhitelist;
                use torrust_tracker_primitives::{ConfigurationInstanceId, ServiceRole};
                use torrust_tracker_udp_core::event::ConnectionContext;
                use torrust_tracker_udp_core::services::announce::AnnounceService;
                use torrust_tracker_udp_core::{self, event as core_event};
                use torrust_tracker_udp_protocol::InfoHash as AquaticInfoHash;

                use crate::event::{Event, UdpRequestKind};
                use crate::handlers::announce::tests::announce_request::AnnounceRequestBuilder;
                use crate::handlers::handle_announce;
                use crate::handlers::tests::{
                    MockUdpCoreStatsEventSender, MockUdpServerStatsEventSender, TrackerConfigurationBuilder,
                    connection_id_issued_to, sample_strict_cookie_validation, test_listener,
                };
                use crate::tests::{announce_events_match, sample_peer};

                #[tokio::test]
                async fn the_peer_ip_should_be_changed_to_the_external_ip_in_the_tracker_configuration() {
                    let config = Arc::new(TrackerConfigurationBuilder::default().with_external_ip("::126.0.0.1").into());
                    let loopback_ipv4 = Ipv4Addr::LOCALHOST;
                    let loopback_ipv6 = Ipv6Addr::LOCALHOST;
                    let client_ip_v4 = loopback_ipv4;
                    let client_ip_v6 = loopback_ipv6;
                    let client_port = 8080;
                    let info_hash = AquaticInfoHash([0u8; 20]);
                    let peer_id = PeerId([255u8; 20]);
                    let mut announcement = sample_peer();
                    announcement.peer_id = torrust_tracker_primitives::PeerId(peer_id.0);
                    announcement.peer_addr = SocketAddr::new(IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0x7e00, 1)), client_port);
                    let client_socket_addr = SocketAddr::new(IpAddr::V6(client_ip_v6), client_port);
                    let mut server_socket_addr = config.udp_trackers.clone().unwrap()[0].bind_address;
                    if server_socket_addr.port() == 0 {
                        // Port 0 cannot be use in service binding
                        server_socket_addr.set_port(6969);
                    }
                    let server_service_binding = ServiceBinding::new(Protocol::UDP, server_socket_addr).unwrap();
                    let server_service_binding_clone = server_service_binding.clone();
                    let in_memory_whitelist = Arc::new(InMemoryWhitelist::default());
                    let whitelist_authorization = Arc::new(WhitelistAuthorization::new(&config.core, &in_memory_whitelist));
                    let in_memory_torrent_repository = Arc::new(InMemoryTorrentRepository::default());
                    let request = AnnounceRequestBuilder::default()
                        .with_connection_id(connection_id_issued_to(&client_socket_addr))
                        .with_info_hash(info_hash)
                        .with_peer_id(peer_id)
                        .with_ip_address(client_ip_v4)
                        .with_port(client_port)
                        .into();
                    let mut udp_core_stats_event_sender_mock = MockUdpCoreStatsEventSender::new();
                    udp_core_stats_event_sender_mock
                        .expect_send()
                        .with(predicate::function(move |event| {
                            let expected_event = core_event::Event::UdpAnnounce {
                                connection: core_event::ConnectionContext::new(
                                    ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0),
                                    client_socket_addr,
                                    server_service_binding.clone(),
                                ),
                                info_hash: torrust_info_hash::InfoHash::from(info_hash.0),
                                announcement,
                            };

                            announce_events_match(event, &expected_event)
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
                                server_service_binding_clone.clone(),
                            ),
                            kind: UdpRequestKind::Announce {
                                announce_request: request,
                            },
                        }))
                        .times(1)
                        .returning(|_| Box::pin(future::ready(Some(Ok(1)))));
                    let udp_server_stats_event_sender: crate::event::sender::Sender =
                        Some(Arc::new(udp_server_stats_event_sender_mock));
                    let announce_handler = Arc::new(AnnounceHandler::new_public(
                        &config.core,
                        &whitelist_authorization,
                        &in_memory_torrent_repository,
                    ));
                    let core_config = Arc::new(config.core.clone());
                    let udp_tracker_test_configuration_instance_id = ConfigurationInstanceId::new(ServiceRole::UdpTracker, 0);
                    let announce_service = Arc::new(AnnounceService::new(
                        announce_handler.clone(),
                        whitelist_authorization.clone(),
                        test_listener(),
                        udp_core_stats_event_sender.clone(),
                        udp_tracker_test_configuration_instance_id,
                        config.udp_trackers.as_ref().expect("UDP tracker configuration")[0]
                            .network
                            .external_ip
                            .map(Into::into),
                    ));
                    handle_announce(
                        &announce_service,
                        client_socket_addr,
                        server_service_binding_clone,
                        &request,
                        &core_config,
                        &udp_server_stats_event_sender,
                        sample_strict_cookie_validation(),
                    )
                    .await
                    .unwrap();
                    let peers = in_memory_torrent_repository
                        .get_torrent_peers(&info_hash.0.into(), usize::MAX)
                        .await;

                    assert_external_ipv6_peer_address(peers[0].peer_addr.ip());
                }

                fn assert_external_ipv6_peer_address(peer_ip: IpAddr) {
                    assert!(peer_ip.is_ipv6());
                    assert_eq!(Ok(peer_ip), "::126.0.0.1".parse());
                }
            }
        }
    }
}

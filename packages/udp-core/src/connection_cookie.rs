//! Opaque connection IDs bind the canonical client endpoint to a monotonic tick.
//! Section 8.4 TMAC puts the low tick bits above a truncated HMAC-SHA-256 tag.
//! Every tracker listener shares the startup layout, one key and one configured clock.
//! See the construction in `docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md`.

use std::net::SocketAddr;
use std::time::Duration;

use thiserror::Error;
use torrust_tracker_configuration::v3_0_0::udp_tracker::CookieLifetime;
use torrust_tracker_configuration::v3_0_0::udp_tracker_server::UdpTrackerServer;
use torrust_tracker_udp_connection_id::{Config, ConnectionIds as SharedIds, Construction};
pub use torrust_tracker_udp_connection_id::{ConfigError, Error as ServiceError, Listener};
use torrust_tracker_udp_protocol::ConnectionId;

use crate::ConnectionIdValidationPolicy;

/// The variants select different recovery actions. Invalid IDs count against
/// the client. A local failure drops the packet without charging the client.
#[derive(Debug, Clone, Error)]
pub enum ConnectionCookieError {
    /// The client needs to connect again.
    #[error("invalid or expired connection ID")]
    Invalid,
    /// The service could not complete the operation.
    #[error("drop the packet because the connection ID service failed: {source}")]
    Unavailable {
        #[from]
        source: ServiceError,
    },
}

/// Outcome of checking a client ID before dispatching an action.
/// These three outcomes require distinct handling at the protocol boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    /// The ID is valid.
    Valid,
    /// Refuse the request and ask the client to reconnect.
    Refuse,
    /// Record the invalid ID and continue with the action.
    Observe,
}

impl ConnectionIdValidationPolicy {
    /// Apply enforcement to one completed authentication check.
    ///
    /// # Errors
    ///
    /// A local service failure prevents admission under either policy.
    pub fn classify(self, validation: Result<(), ConnectionCookieError>) -> Result<Admission, ConnectionCookieError> {
        match (self, validation) {
            (_, Ok(())) => Ok(Admission::Valid),
            (Self::Strict, Err(ConnectionCookieError::Invalid)) => Ok(Admission::Refuse),
            (Self::Disabled, Err(ConnectionCookieError::Invalid)) => Ok(Admission::Observe),
            (_, Err(error)) => Err(error),
        }
    }
}

/// Process owner for the tracker's explicit-tick HMAC construction.
/// Listener handles retain the same key and layout across lifetime changes.
#[derive(Clone, Debug)]
pub struct ConnectionIds(SharedIds);

impl ConnectionIds {
    /// Fix the tick width from the longest configured lifetime and report
    /// the resulting tag strength at startup.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid clock, a tag below the configured minimum or a key generation failure.
    pub fn new(ceiling: CookieLifetime, server: &UdpTrackerServer) -> Result<Self, ServiceError> {
        let lifetime = Duration::from(ceiling);
        let quantum = server.connection_id_quantum_in_ms;
        let minimum = u32::from(server.connection_id_minimum_tag_bits);
        let policy = Config::new(quantum.duration(), lifetime)?.with_minimum_tag_bits(minimum);
        let service = SharedIds::with_construction(policy, Construction::Tmac)?;
        let tick_bits = policy.tick_bits();
        tracing::info!(
            cookie_lifetime_in_secs = lifetime.as_secs_f64(),
            connection_id_quantum_in_ms = quantum.get(),
            connection_id_minimum_tag_bits = minimum,
            tick_bits,
            tag_bits = u64::BITS - tick_bits,
            "Started UDP connection IDs with explicit ticks and HMAC-SHA-256"
        );
        Ok(Self(service))
    }

    /// Bind one socket or change its window without repacking outstanding IDs.
    ///
    /// # Errors
    ///
    /// Restart with a larger ceiling if the new window needs more tick bits.
    pub fn listener(&self, lifetime: CookieLifetime) -> Result<Listener, ConfigError> {
        self.0.listener(lifetime.into())
    }
}

/// Build a standalone service with the default clock for tests and benchmarks.
///
/// # Panics
///
/// Panics if standalone settings are invalid or the service cannot start.
#[must_use]
pub fn standalone(lifetime: Duration) -> Listener {
    let ceiling = CookieLifetime::new(lifetime).expect("valid standalone UDP lifetime");
    ConnectionIds::new(ceiling, &UdpTrackerServer::default())
        .expect("start UDP connection IDs")
        .listener(ceiling)
        .expect("listener within its configured ceiling")
}

/// Issue an opaque network integer.
///
/// # Errors
///
/// Returns a local service error if the clock cannot supply a tick.
pub fn issue(listener: &Listener, address: SocketAddr) -> Result<ConnectionId, ConnectionCookieError> {
    listener
        .issue(address)
        .map(|id| ConnectionId::new(id.cast_signed()))
        .map_err(ConnectionCookieError::from)
}

/// Check endpoint and lifetime.
///
/// # Errors
///
/// Distinguishes refusal from service failure.
pub fn verify(listener: &Listener, address: SocketAddr, id: ConnectionId) -> Result<(), ConnectionCookieError> {
    match listener.verify(address, id.0.get().cast_unsigned()) {
        Ok(true) => Ok(()),
        Ok(false) => Err(ConnectionCookieError::Invalid),
        Err(source) => Err(source.into()),
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, SocketAddr};
    use std::time::Duration;

    use super::{ConfigError, ConnectionCookieError, ConnectionIds, CookieLifetime, UdpTrackerServer, issue, verify};

    #[test]
    fn it_should_share_the_startup_layout_and_bind_the_observed_endpoint() {
        let lifetime = CookieLifetime::default();
        let service = ConnectionIds::new(lifetime, &UdpTrackerServer::default()).expect("tracker service");
        let short = service.listener(lifetime).expect("default window");
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, 6881));
        let other_port = SocketAddr::from((Ipv4Addr::LOCALHOST, 6882));
        let other_host = SocketAddr::from((Ipv4Addr::new(192, 0, 2, 1), 6881));

        let id = issue(&short, address).expect("issue");
        let raw = id.0.get().cast_unsigned();
        let edge = CookieLifetime::new(Duration::from_secs(127)).expect("seven bits");
        let longer = service.listener(edge).expect("still seven bits");
        let next = CookieLifetime::new(Duration::new(127, 1)).expect("valid after restart");

        assert_eq!(raw >> 57, 0, "seven explicit tick bits at startup");
        assert!(verify(&longer, address, id).is_ok());
        for wrong_endpoint in [other_host, other_port] {
            assert!(matches!(
                verify(&longer, wrong_endpoint, id),
                Err(ConnectionCookieError::Invalid)
            ));
        }
        assert_eq!(service.listener(next).unwrap_err(), ConfigError::AboveCeiling);
    }

    #[test]
    fn it_should_start_at_the_tag_floor_and_reject_one_more_nanosecond() {
        let mut server = UdpTrackerServer {
            connection_id_quantum_in_ms: 2_000_u64.try_into().expect("two seconds"),
            ..UdpTrackerServer::default()
        };
        let maximum = Duration::from_secs(131_070);
        let lifetime = CookieLifetime::new(maximum).expect("maximum listener");
        let longer = CookieLifetime::new(maximum + Duration::from_nanos(1)).expect("positive lifetime");

        let service = ConnectionIds::new(lifetime, &server).expect("sixteen tick bits");

        assert!(service.listener(lifetime).is_ok());
        assert_eq!(service.listener(longer).unwrap_err(), ConfigError::AboveCeiling);
        assert!(ConnectionIds::new(longer, &server).is_err());

        server.connection_id_minimum_tag_bits = 47_u32.try_into().expect("lower minimum");
        assert!(ConnectionIds::new(longer, &server).is_ok());
        assert_eq!(service.listener(longer).unwrap_err(), ConfigError::AboveCeiling);
    }
}

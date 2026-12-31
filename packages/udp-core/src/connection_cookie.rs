//! Opaque connection IDs bind the canonical client endpoint to a monotonic tick.
//! The shared service handles expiry, admission and rotation internally.
//! See the construction in `docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md`.

use std::net::SocketAddr;
use std::time::Duration;

use thiserror::Error;
pub use torrust_tracker_udp_connection_id::{BURST, Config, ConfigError, ConnectionIds, Error as ServiceError, Listener};
use torrust_tracker_udp_protocol::ConnectionId;

/// Fixed tracker tick duration shared by every UDP listener.
pub const QUANTUM: Duration = Duration::from_secs(1);

/// The variants select different recovery actions. Invalid IDs count against
/// the client. A local failure drops the packet without charging the client.
#[derive(Debug, Clone, Error)]
pub enum ConnectionCookieError {
    /// The client needs to connect again.
    #[error("invalid or expired connection ID")]
    Invalid,
    /// The service could not admit or complete the operation.
    #[error("drop the packet because the connection ID service refused it: {source}")]
    Unavailable {
        #[from]
        source: ServiceError,
    },
}

/// Build a standalone service for a single listener.
///
/// # Panics
///
/// Panics if standalone settings are invalid or the service cannot start.
#[must_use]
pub fn standalone(lifetime: Duration) -> Listener {
    let config = Config::new(QUANTUM, lifetime).expect("valid standalone UDP lifetime");
    ConnectionIds::new(config)
        .expect("start UDP connection IDs")
        .listener(lifetime)
        .expect("listener within its configured ceiling")
}

/// Issue an opaque network integer.
///
/// # Errors
///
/// Returns an operational error if admission or key selection fails.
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

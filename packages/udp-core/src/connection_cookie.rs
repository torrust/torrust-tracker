//! Opaque connection IDs bind the canonical client endpoint to a monotonic tick.
//! The shared service handles expiry, admission and rotation internally.
//! See the construction in `docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md`.

use std::net::SocketAddr;
use std::time::Duration;

use thiserror::Error;
use torrust_tracker_configuration::v3_0_0::udp_tracker::CookieLifetime;
pub use torrust_tracker_udp_connection_id::{BURST, Config, ConfigError, ConnectionIds, Error as ServiceError, Listener};
use torrust_tracker_udp_protocol::ConnectionId;

use crate::ConnectionIdValidationPolicy;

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

/// Build the shared connection ID policy and log its capacity at startup.
///
/// # Errors
///
/// Returns a policy error if either the listener ceiling or the tracker
/// default cannot be represented by the fixed clock.
pub fn connection_id_policy(ceiling: CookieLifetime) -> Result<Config, ConfigError> {
    let lifetime = Duration::from(ceiling);
    let policy = Config::new(QUANTUM, lifetime)?;
    let operations_per_second = policy.operations_per_second();
    let cookie_lifetime_in_secs = lifetime.as_secs_f64();
    if reduces_capacity(&policy)? {
        tracing::warn!(
            cookie_lifetime_in_secs,
            %operations_per_second,
            burst = BURST,
            "Longest UDP lifetime reduces capacity across all listeners. Shorten it to raise the shared limit"
        );
    } else {
        tracing::info!(cookie_lifetime_in_secs, %operations_per_second, burst = BURST, "Starting UDP connection IDs");
    }
    Ok(policy)
}

fn reduces_capacity(policy: &Config) -> Result<bool, ConfigError> {
    let baseline = Config::new(QUANTUM, CookieLifetime::default().into())?;
    Ok(policy.operations_per_second() < baseline.operations_per_second())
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Config, CookieLifetime, QUANTUM, reduces_capacity};

    #[test]
    fn it_should_warn_only_when_the_shared_rate_falls_below_the_default() {
        let default = Duration::from(CookieLifetime::default());
        let next = default + Duration::from_nanos(1);

        for (lifetime, reduced) in [(QUANTUM, false), (default, false), (next, true)] {
            let policy = Config::new(QUANTUM, lifetime).expect("valid tracker policy");

            let warning = reduces_capacity(&policy).expect("valid default");

            assert_eq!(warning, reduced, "{lifetime:?}");
        }
    }
}

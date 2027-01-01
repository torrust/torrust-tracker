//! UDP action services use the listener handle injected by the composition root.
//!
//! All listeners in the process share one configured clock resolution (default one second),
//! one HMAC key and a fixed explicit tick width.
//! See `docs/adrs/20261231131529_define_the_udp_connection_id_by_lifetime_and_clock_quantum.md`.

pub mod connection_cookie;
pub mod container;
pub mod event;
pub mod peer_builder;
pub mod services;
pub mod statistics;

use torrust_clock::clock;

/// This code needs to be copied into each crate.
/// Working version, for production.
#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) type CurrentClock = clock::Working;

/// Stopped version, for testing.
#[cfg(test)]
#[allow(dead_code)]
pub(crate) type CurrentClock = clock::Stopped;

pub const UDP_TRACKER_LOG_TARGET: &str = "UDP TRACKER";

/// Controls whether the UDP tracker validates the connection ID supplied by
/// clients in announce and scrape requests.
///
/// This mirrors [`torrust_tracker_configuration::v3_0_0::udp_tracker_server::ConnectionIdValidationPolicy`]
/// but lives in `udp-core` so that the service layer does not need to depend on
/// the configuration crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectionIdValidationPolicy {
    /// Enforce endpoint and lifetime validation. This is the secure default.
    #[default]
    Strict,
    /// Observe invalid IDs and allow the action.
    ///
    /// Local service failures still drop the packet.
    /// Cookie-error metrics are still emitted and the ban counter still counts
    /// invalid IDs for observability, but IP-ban enforcement is skipped.
    Disabled,
}

#[cfg(test)]
pub(crate) mod tests {
    use torrust_info_hash::InfoHash;

    /// # Panics
    ///
    /// Will panic if the string representation of the info hash is not a valid info hash.
    #[must_use]
    pub fn sample_info_hash() -> InfoHash {
        "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0" // DevSkim: ignore DS173237
            .parse::<InfoHash>()
            .expect("String should be a valid info hash")
    }
}

// adr: docs/adrs/20260723184019_separate_configuration_value_invariants_from_consistency_validation.md
// issue: #1453
//! UDP tracker server-wide configuration for schema v3.
use std::time::Duration;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use thiserror::Error;
use torrust_tracker_udp_connection_id::{Config, Construction};

use crate::v3_0_0::types::AtLeastU64;
use crate::v3_0_0::udp_tracker::CookieLifetime;
use crate::validator::SemanticValidationError;

/// Resolution of the shared UDP connection ID clock in whole milliseconds.
/// Restart to change it. Milliseconds allow expiry control below one second without
/// the extra public tick bits that finer resolutions would cost.
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone, Copy)]
#[serde(try_from = "u64", into = "u64")]
pub struct ConnectionIdQuantumInMs(AtLeastU64<1>);

impl Default for ConnectionIdQuantumInMs {
    fn default() -> Self {
        Self::try_from(1_000).expect("one second is a positive number of milliseconds")
    }
}

impl TryFrom<u64> for ConnectionIdQuantumInMs {
    type Error = &'static str;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        AtLeastU64::new(value)
            .map(Self)
            .map_err(|_| "set udp_tracker_server.connection_id_quantum_in_ms to at least 1")
    }
}

impl From<ConnectionIdQuantumInMs> for u64 {
    fn from(value: ConnectionIdQuantumInMs) -> Self {
        value.get()
    }
}

impl ConnectionIdQuantumInMs {
    /// Shared clock resolution in milliseconds.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0.get()
    }

    /// Convert the configured tick to the clock's duration type.
    #[must_use]
    pub const fn duration(self) -> Duration {
        Duration::from_millis(self.get())
    }
}

/// Minimum authentication width for explicit-tick UDP connection IDs.
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone, Copy)]
#[serde(try_from = "u32", into = "u32")]
pub struct ConnectionIdMinimumTagBits(u32);

impl Default for ConnectionIdMinimumTagBits {
    fn default() -> Self {
        Self(Config::DEFAULT_MINIMUM_TAG_BITS)
    }
}

impl TryFrom<u32> for ConnectionIdMinimumTagBits {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if !(1..u64::BITS).contains(&value) {
            return Err("set udp_tracker_server.connection_id_minimum_tag_bits between 1 and 63");
        }
        Ok(Self(value))
    }
}

impl From<ConnectionIdMinimumTagBits> for u32 {
    fn from(value: ConnectionIdMinimumTagBits) -> Self {
        value.0
    }
}

/// Controls whether the UDP tracker validates the connection ID supplied by
/// clients in announce and scrape requests.
///
/// Strict validation is the secure default and matches current behaviour.
/// Disabled validation can be used for isolated compatibility listeners when
/// serving non-compliant clients that reuse expired or arbitrary connection IDs
/// is more important than anti-spoofing and replay protection.
///
/// # Security
///
/// Disabled enforcement admits requests with arbitrary IDs. Operators **must** isolate
/// disabled-validation listeners through external network controls and are
/// encouraged to use `Strict` wherever possible. Cookie-error metrics continue
/// to be emitted in disabled mode so operators can quantify non-compliant
/// clients.
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ConnectionIdValidationPolicy {
    /// Refuse invalid IDs, including those outside the listener window or
    /// bound to another endpoint. This is the secure default.
    #[default]
    Strict,
    /// Allow invalid IDs on announce and scrape. Rate limits remain in force.
    /// The connect action continues to issue valid connection IDs.
    /// Cookie-error metrics are still emitted and the ban counter still
    /// counts invalid IDs for observability, but IP-ban enforcement is
    /// skipped.
    Disabled,
}

/// Configuration shared by every UDP tracker listener.
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct UdpTrackerServer {
    /// Seconds between resets of the temporary IP-ban filters.
    #[serde(default = "default_ip_bans_reset_interval_in_secs")]
    pub ip_bans_reset_interval_in_secs: IpBansResetIntervalInSecs,

    /// Maximum invalid connection IDs accepted from one IP before the shared
    /// ban service bans it when connection ID validation is `strict`. Defaults
    /// to `10`.
    ///
    /// This is a global setting because every UDP listener uses the same ban
    /// service. Configuring it per listener would make the effective security
    /// policy depend on listener declaration order.
    #[serde(default = "default_max_connection_id_errors_per_ip")]
    pub max_connection_id_errors_per_ip: u32,

    /// Connection ID validation policy for all UDP tracker listeners.
    ///
    /// This is a global setting because the ban service is shared across all
    /// UDP instances. A per-instance policy would allow one listener's traffic
    /// to pollute the shared ban counter that another listener enforces against.
    ///
    /// The default strict policy enforces endpoint and lifetime checks.
    /// `disabled` observes failures and lets clients that reuse
    /// expired or arbitrary connection IDs can still connect. Cookie-error
    /// metrics are still emitted and the ban counter still counts invalid
    /// IDs for observability, but IP-ban enforcement is skipped.
    ///
    /// **Security**: only use `disabled` on deployments where all listeners are
    /// isolated through external network controls. Always prefer `strict` in
    /// public deployments.
    ///
    /// See ADR-20260727180000 for the rationale behind shared services.
    #[serde(default)]
    pub connection_id_validation: ConnectionIdValidationPolicy,

    /// Minimum tag width across all listeners. Defaults to 48 bits.
    /// The longest lifetime and clock quantum determine the actual width.
    #[serde(default)]
    pub connection_id_minimum_tag_bits: ConnectionIdMinimumTagBits,

    /// Shared clock quantum in positive whole milliseconds (default 1000).
    /// Every UDP listener uses one process key and the same tick width.
    #[serde(default)]
    pub connection_id_quantum_in_ms: ConnectionIdQuantumInMs,
}

impl Default for UdpTrackerServer {
    fn default() -> Self {
        Self {
            connection_id_minimum_tag_bits: ConnectionIdMinimumTagBits::default(),
            connection_id_quantum_in_ms: ConnectionIdQuantumInMs::default(),
            ip_bans_reset_interval_in_secs: default_ip_bans_reset_interval_in_secs(),
            max_connection_id_errors_per_ip: default_max_connection_id_errors_per_ip(),
            connection_id_validation: ConnectionIdValidationPolicy::default(),
        }
    }
}

impl UdpTrackerServer {
    /// Check the shortest listener before sizing the shared layout from the longest.
    ///
    /// # Errors
    ///
    /// Reports an uncovered quantum, arithmetic overflow or an insufficient tag.
    pub(super) fn validate_lifetimes(
        &self,
        lifetimes: impl Iterator<Item = CookieLifetime>,
    ) -> Result<(), SemanticValidationError> {
        let quantum = self.connection_id_quantum_in_ms.duration();
        let mut longest = Duration::ZERO;
        for lifetime in lifetimes {
            let duration = Duration::from(lifetime);
            if duration < quantum {
                return Err(SemanticValidationError::LifetimeBelowQuantum {
                    lifetime: duration,
                    quantum,
                });
            }
            longest = longest.max(duration);
        }
        if !longest.is_zero() {
            Config::new(quantum, longest)?
                .with_minimum_tag_bits(self.connection_id_minimum_tag_bits.into())
                .validate(Construction::Tmac)?;
        }
        Ok(())
    }

    /// The minimum supported IP-ban reset interval, in seconds.
    pub const MINIMUM_IP_BANS_RESET_INTERVAL_IN_SECS: u64 = 60 * 60;

    /// The default IP-ban reset interval, in seconds.
    pub const DEFAULT_IP_BANS_RESET_INTERVAL_IN_SECS: u64 = 24 * 60 * 60;
}

/// A validated IP-ban reset interval in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct IpBansResetIntervalInSecs(AtLeastU64<{ UdpTrackerServer::MINIMUM_IP_BANS_RESET_INTERVAL_IN_SECS }>);

/// Error returned when an IP-ban reset interval is shorter than the supported minimum.
#[derive(Debug, Error, PartialEq, Eq)]
#[error(
    "The IP bans reset interval must be at least {minimum} seconds.",
    minimum = UdpTrackerServer::MINIMUM_IP_BANS_RESET_INTERVAL_IN_SECS
)]
pub struct IpBansResetIntervalTooShortError;

impl IpBansResetIntervalInSecs {
    /// Creates an interval after enforcing the domain minimum.
    ///
    /// # Errors
    ///
    /// Returns [`IpBansResetIntervalTooShortError`] when `value` is too short.
    pub fn new(value: u64) -> Result<Self, IpBansResetIntervalTooShortError> {
        AtLeastU64::new(value).map(Self).map_err(|_| IpBansResetIntervalTooShortError)
    }

    /// Returns the validated interval in seconds.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

impl TryFrom<u64> for IpBansResetIntervalInSecs {
    type Error = IpBansResetIntervalTooShortError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<IpBansResetIntervalInSecs> for u64 {
    fn from(value: IpBansResetIntervalInSecs) -> Self {
        value.get()
    }
}

impl Serialize for IpBansResetIntervalInSecs {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.get().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IpBansResetIntervalInSecs {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = u64::deserialize(deserializer)?;
        Self::new(value).map_err(de::Error::custom)
    }
}

fn default_ip_bans_reset_interval_in_secs() -> IpBansResetIntervalInSecs {
    IpBansResetIntervalInSecs::new(UdpTrackerServer::DEFAULT_IP_BANS_RESET_INTERVAL_IN_SECS)
        .expect("the default IP-ban reset interval must satisfy its minimum")
}

const fn default_max_connection_id_errors_per_ip() -> u32 {
    10
}

#[cfg(test)]
mod tests {
    use crate::v3_0_0::udp_tracker_server::{ConnectionIdValidationPolicy, IpBansResetIntervalInSecs, UdpTrackerServer};

    #[test]
    fn it_should_require_a_representable_positive_tag_minimum() {
        let omitted: UdpTrackerServer = toml::from_str("").expect("default policy");

        assert_eq!(u32::from(omitted.connection_id_minimum_tag_bits), 48);
        for bits in [0, 1, 47, 48, 63, 64] {
            let input = format!("connection_id_minimum_tag_bits = {bits}");

            let decoded = toml::from_str::<UdpTrackerServer>(&input);

            assert_eq!(decoded.is_ok(), (1..=63).contains(&bits));
        }
    }

    #[test]
    fn it_should_default_the_clock_to_one_second_and_enforce_its_minimum() {
        let omitted: UdpTrackerServer = toml::from_str("").expect("missing quantum");
        assert_eq!(omitted.connection_id_quantum_in_ms.get(), 1_000);

        for value in ["-1", "0", "0.5"] {
            let input = format!("connection_id_quantum_in_ms = {value}");

            assert!(toml::from_str::<UdpTrackerServer>(&input).is_err());
        }

        let minimum: UdpTrackerServer = toml::from_str("connection_id_quantum_in_ms = 1").expect("minimum");
        assert_eq!(minimum.connection_id_quantum_in_ms.get(), 1);
    }

    #[test]
    fn it_should_default_to_a_24_hour_reset_interval() {
        assert_eq!(
            UdpTrackerServer::default().ip_bans_reset_interval_in_secs.get(),
            UdpTrackerServer::DEFAULT_IP_BANS_RESET_INTERVAL_IN_SECS
        );
    }

    #[test]
    fn it_should_default_max_connection_id_errors_per_ip_to_ten() {
        assert_eq!(UdpTrackerServer::default().max_connection_id_errors_per_ip, 10);
    }

    #[test]
    fn it_should_use_the_default_max_connection_id_errors_per_ip_when_omitted() {
        let config: UdpTrackerServer = toml::from_str("").expect("empty config should deserialize");

        assert_eq!(config.max_connection_id_errors_per_ip, 10);
    }

    #[test]
    fn it_should_deserialize_and_serialize_max_connection_id_errors_per_ip() {
        let original: UdpTrackerServer =
            toml::from_str("max_connection_id_errors_per_ip = 2").expect("the global error limit should deserialize");

        let serialized = toml::to_string(&original).expect("the global error limit should serialize");
        let deserialized: UdpTrackerServer = toml::from_str(&serialized).expect("the global error limit should round trip");

        assert_eq!(deserialized.max_connection_id_errors_per_ip, 2);
    }

    #[test]
    fn it_should_accept_the_minimum_reset_interval() {
        assert_eq!(
            IpBansResetIntervalInSecs::new(UdpTrackerServer::MINIMUM_IP_BANS_RESET_INTERVAL_IN_SECS)
                .map(IpBansResetIntervalInSecs::get),
            Ok(UdpTrackerServer::MINIMUM_IP_BANS_RESET_INTERVAL_IN_SECS)
        );
    }

    #[test]
    fn it_should_reject_a_reset_interval_below_the_minimum() {
        let error = IpBansResetIntervalInSecs::new(UdpTrackerServer::MINIMUM_IP_BANS_RESET_INTERVAL_IN_SECS - 1)
            .expect_err("an interval below the minimum should be rejected");

        assert_eq!(
            error.to_string(),
            format!(
                "The IP bans reset interval must be at least {} seconds.",
                UdpTrackerServer::MINIMUM_IP_BANS_RESET_INTERVAL_IN_SECS
            )
        );
    }

    #[test]
    fn it_should_default_connection_id_validation_to_strict() {
        let config = UdpTrackerServer::default();
        assert_eq!(config.connection_id_validation, ConnectionIdValidationPolicy::Strict);
    }

    #[test]
    fn it_should_use_strict_when_connection_id_validation_field_is_omitted() {
        let config: UdpTrackerServer = toml::from_str("").expect("empty config should deserialize");
        assert_eq!(config.connection_id_validation, ConnectionIdValidationPolicy::Strict);
    }

    #[test]
    fn it_should_deserialize_strict_connection_id_validation() {
        let toml = r#"connection_id_validation = "strict""#;
        let config: UdpTrackerServer = toml::from_str(toml).expect("strict should deserialize");
        assert_eq!(config.connection_id_validation, ConnectionIdValidationPolicy::Strict);
    }

    #[test]
    fn it_should_deserialize_disabled_connection_id_validation() {
        let toml = r#"connection_id_validation = "disabled""#;
        let config: UdpTrackerServer = toml::from_str(toml).expect("disabled should deserialize");
        assert_eq!(config.connection_id_validation, ConnectionIdValidationPolicy::Disabled);
    }

    #[test]
    fn it_should_round_trip_strict_connection_id_validation() {
        let original = UdpTrackerServer::default();
        let serialized = toml::to_string(&original).expect("should serialize");
        let deserialized: UdpTrackerServer = toml::from_str(&serialized).expect("should deserialize");
        assert_eq!(deserialized.connection_id_validation, ConnectionIdValidationPolicy::Strict);
    }

    #[test]
    fn it_should_round_trip_disabled_connection_id_validation() {
        let original = UdpTrackerServer {
            connection_id_validation: ConnectionIdValidationPolicy::Disabled,
            ..UdpTrackerServer::default()
        };
        let serialized = toml::to_string(&original).expect("should serialize");
        let deserialized: UdpTrackerServer = toml::from_str(&serialized).expect("should deserialize");
        assert_eq!(deserialized.connection_id_validation, ConnectionIdValidationPolicy::Disabled);
    }
}

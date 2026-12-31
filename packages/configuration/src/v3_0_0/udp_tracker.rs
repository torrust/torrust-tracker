//! UDP tracker instance configuration for schema v3.
//!
//! **Field type convention**: use typed newtypes for fields with domain constraints —
//! not `String` or other unvalidated primitives. See [`crate::v3_0_0::public_url`].
use std::fmt::{self, Display, Formatter};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::v3_0_0::network::Network;
use crate::v3_0_0::public_url::UdpUrl;

/// Minimum connection ID lifetime for one UDP socket.
///
/// With the fixed one-second quantum, reserve the burst and 100 requests per
/// second for retirement. The final tick is part of the grace interval.
#[derive(Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Debug, Clone, Copy)]
#[serde(try_from = "Duration", into = "Duration")]
pub struct CookieLifetime(Duration);

impl Display for CookieLifetime {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}s", self.0.as_secs_f64())
    }
}

impl CookieLifetime {
    /// Largest supported lifetime with the shared tracker rate floor.
    pub const MAX: Self = Self(Duration::from_secs(335_533));

    /// Wrap a lifetime that fits the one-second clock and the retirement budget.
    ///
    /// # Errors
    ///
    /// Returns a correction for lifetimes outside the supported interval.
    pub fn new(inner: Duration) -> Result<Self, String> {
        Self::try_from(inner).map_err(str::to_owned)
    }
}

impl TryFrom<Duration> for CookieLifetime {
    type Error = &'static str;

    fn try_from(value: Duration) -> Result<Self, Self::Error> {
        if !(Duration::from_secs(1)..=Self::MAX.0).contains(&value) {
            return Err(
                "set cookie_lifetime between 1 and 335533 seconds to sustain at least 100 shared UDP operations per second",
            );
        }
        Ok(Self(value))
    }
}

impl From<CookieLifetime> for Duration {
    fn from(value: CookieLifetime) -> Self {
        value.0
    }
}

impl Default for CookieLifetime {
    fn default() -> Self {
        Self(Duration::from_secs(120))
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct UdpTracker {
    /// The address the tracker will bind to.
    /// The format is `ip:port`, for example `0.0.0.0:6969`. If you want to
    /// listen to all interfaces, use `0.0.0.0`. If you want the operating
    /// system to choose a random port, use port `0`.
    #[serde(default = "UdpTracker::default_bind_address")]
    pub bind_address: SocketAddr,

    /// Guaranteed minimum lifetime for endpoint-bound UDP IDs. With a one-second
    /// quantum, expiry occurs at the start of the tick after the rounded-up window.
    /// Defaults to 120 seconds. All listeners share the longest retirement interval.
    /// The longest lifetime sets the process-wide rate. Divide 33,553,407 by
    /// the ceiling in whole seconds plus one, rounding the result down.
    /// The default allows 277,300 operations/s and one hour allows 9,317.
    #[serde(default = "UdpTracker::default_cookie_lifetime")]
    pub cookie_lifetime: CookieLifetime,

    /// Whether the tracker should collect statistics about tracker usage.
    #[serde(default = "UdpTracker::default_tracker_usage_statistics")]
    pub tracker_usage_statistics: bool,

    /// The public-facing URL of this UDP tracker instance, e.g.
    /// `"udp://tracker.example.com:6969"`. Used for metrics labels, logging,
    /// and API discovery. Must use the `udp://` scheme. Optional; defaults to `None`.
    #[serde(default)]
    pub public_url: Option<UdpUrl>,

    /// Per-instance network topology and socket behavior.
    #[serde(default = "UdpTracker::default_network")]
    pub network: Network,
}
impl Default for UdpTracker {
    fn default() -> Self {
        Self {
            bind_address: Self::default_bind_address(),
            cookie_lifetime: Self::default_cookie_lifetime(),
            tracker_usage_statistics: Self::default_tracker_usage_statistics(),
            public_url: Self::default_public_url(),
            network: Self::default_network(),
        }
    }
}

impl UdpTracker {
    fn default_cookie_lifetime() -> CookieLifetime {
        CookieLifetime::default()
    }

    const fn default_bind_address() -> SocketAddr {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 6969)
    }

    const fn default_tracker_usage_statistics() -> bool {
        false
    }

    const fn default_public_url() -> Option<UdpUrl> {
        None
    }

    fn default_network() -> Network {
        Network::default()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::v3_0_0::public_url::UdpUrl;
    use crate::v3_0_0::udp_tracker::UdpTracker;

    #[test]
    fn it_should_default_public_url_to_none() {
        // Act
        let configuration = UdpTracker::default();

        // Assert
        assert!(configuration.public_url.is_none());
    }

    #[test]
    fn it_should_accept_public_url_when_scheme_is_udp() {
        // Arrange
        let toml = r#"public_url = "udp://tracker.example.com:6969""#;

        // Act
        let configuration: UdpTracker = toml::from_str(toml).expect("udp:// public_url should deserialize");

        // Assert
        assert_eq!(
            configuration.public_url.as_ref().map(UdpUrl::as_str),
            Some("udp://tracker.example.com:6969")
        );
    }

    #[test]
    fn it_should_reject_public_url_when_scheme_is_https() {
        // Arrange
        let toml = r#"public_url = "https://tracker.example.com/announce""#;

        // Act
        let result = toml::from_str::<UdpTracker>(toml);

        // Assert
        assert!(
            result.is_err(),
            "https:// scheme should be rejected for UDP tracker public_url"
        );
    }

    #[test]
    fn it_should_reject_public_url_when_url_is_malformed() {
        // Arrange
        let toml = r#"public_url = "not-a-url""#;

        // Act
        let result = toml::from_str::<UdpTracker>(toml);

        // Assert
        assert!(result.is_err(), "malformed URL should be rejected for UDP tracker public_url");
    }

    #[test]
    fn it_should_enforce_the_connection_id_lifetime_at_both_limits() {
        for (seconds, nanos, valid) in [
            (0, 999_999_999, false),
            (1, 0, true),
            (120, 1, true),
            (335_533, 0, true),
            (335_533, 1, false),
        ] {
            let input = format!("cookie_lifetime = {{ secs = {seconds}, nanos = {nanos} }}");

            let result = toml::from_str::<UdpTracker>(&input);

            assert_eq!(result.is_ok(), valid, "{input}");
        }
    }

    #[test]
    fn it_should_preserve_fractional_seconds_in_a_configuration_round_trip() {
        let input = "cookie_lifetime = { secs = 2, nanos = 1 }";
        let tracker = toml::from_str::<UdpTracker>(input).expect("valid fractional lifetime");

        let output = toml::to_string(&tracker).expect("serialize UDP configuration");
        let decoded = toml::from_str::<UdpTracker>(&output).expect("read UDP configuration");

        assert_eq!(Duration::from(decoded.cookie_lifetime), Duration::new(2, 1));
        assert_eq!(decoded.cookie_lifetime.to_string(), "2.000000001s");
    }
}

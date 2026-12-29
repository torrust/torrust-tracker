//! Core tracker configuration for schema v3.
//!
//! **Field type convention**: use typed newtypes for fields with domain constraints —
//! not `String` or other unvalidated primitives. See [`crate::v3_0_0::public_url`].
use serde::{Deserialize, Serialize};
use torrust_tracker_primitives::announce::AnnouncePolicy;
use torrust_tracker_primitives::{PrivateMode, TrackerPolicy};

use crate::v3_0_0::database::Database;
use crate::validator::{SemanticValidationError, Validator};

#[allow(
    clippy::struct_excessive_bools,
    reason = "independent public feature switches map directly to the v3 serialized schema"
)]
#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Core {
    /// Announce policy configuration.
    #[serde(default = "Core::default_announce_policy")]
    pub announce_policy: AnnouncePolicy,

    /// Optional database configuration.
    ///
    /// When omitted, persistence is unavailable by configuration. Runtime
    /// capability validation is performed by application bootstrap.
    #[serde(default)]
    pub database: Option<Database>,

    /// Interval in seconds that the cleanup job will run to remove inactive
    /// peers from the torrent peer list.
    #[serde(default = "Core::default_inactive_peer_cleanup_interval")]
    pub inactive_peer_cleanup_interval: u64,

    /// When `true` only approved torrents can be announced in the tracker.
    #[serde(default = "Core::default_listed")]
    pub listed: bool,

    /// When `true` clients require a key to connect and use the tracker.
    ///
    /// UDP trackers do not check keys, so a configuration that is private and has UDP trackers is
    /// rejected.
    #[serde(default = "Core::default_private")]
    pub private: bool,

    /// Configuration specific when the tracker is running in private mode.
    #[serde(default = "Core::default_private_mode")]
    pub private_mode: Option<PrivateMode>,

    /// Tracker policy configuration.
    #[serde(default = "Core::default_tracker_policy")]
    pub tracker_policy: TrackerPolicy,

    /// Whether the tracker should collect statistics about tracker usage.
    /// If enabled, the tracker will collect statistics like the number of
    /// connections handled, the number of announce requests handled, etc.
    /// Refer to the [`Tracker`](https://docs.rs/torrust-tracker) for more
    /// information about the collected metrics.
    #[serde(default = "Core::default_tracker_usage_statistics")]
    pub tracker_usage_statistics: bool,
}

impl Default for Core {
    fn default() -> Self {
        Self {
            announce_policy: Self::default_announce_policy(),
            database: None,
            inactive_peer_cleanup_interval: Self::default_inactive_peer_cleanup_interval(),
            listed: Self::default_listed(),
            private: Self::default_private(),
            private_mode: Self::default_private_mode(),
            tracker_policy: Self::default_tracker_policy(),
            tracker_usage_statistics: Self::default_tracker_usage_statistics(),
        }
    }
}

impl Core {
    fn default_announce_policy() -> AnnouncePolicy {
        AnnouncePolicy::default()
    }

    const fn default_inactive_peer_cleanup_interval() -> u64 {
        600
    }

    const fn default_listed() -> bool {
        false
    }

    const fn default_private() -> bool {
        false
    }

    fn default_private_mode() -> Option<PrivateMode> {
        if Self::default_private() {
            Some(PrivateMode::default())
        } else {
            None
        }
    }

    fn default_tracker_policy() -> TrackerPolicy {
        TrackerPolicy::default()
    }

    const fn default_tracker_usage_statistics() -> bool {
        true
    }
}

impl Validator for Core {
    fn validate(&self) -> Result<(), SemanticValidationError> {
        if self.private_mode.is_some() && !self.private {
            return Err(SemanticValidationError::UselessPrivateModeSection);
        }

        Ok(())
    }
}

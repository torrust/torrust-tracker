//! Clock and lifetime parameters shared by UDP listeners.
//!
//! All listeners in one process share a monotonic clock. The configured
//! maximum reserves tick bits for TMAC and limits listener lifetimes for
//! the other constructions.

use std::time::Duration;

use thiserror::Error;

/// Process-wide parameters for connection IDs.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    maximum_lifetime: Duration,
    quantum: Duration,
    maximum_window: u64,
    minimum_tag_bits: u32,
    grace: Duration,
}

/// A duration cannot be represented by the connection ID policy.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigError {
    /// A listener exceeds the configured lifetime or reserved tick width.
    #[error("restart with a higher connection ID lifetime ceiling to cover this listener")]
    AboveCeiling,
    /// The quantum is zero or longer than the lifetime.
    #[error("use a positive connection ID quantum no longer than the listener lifetime")]
    InvalidQuantum,
    /// The window or its expiry tick exceeds the clock range.
    #[error("reduce the connection ID lifetime or increase the quantum to fit the clock range")]
    WindowOverflow,
    /// The ID layout leaves fewer authentication bits than requested.
    ///
    /// The tracker forwards this message during configuration validation and
    /// service creation. Use its option names so both paths give the same remedy.
    #[error(
        "cookie_lifetime requires {tick_bits} tick bits, leaving {tag_bits} tag bits below the required minimum of {minimum} bits. Shorten the longest cookie_lifetime or increase connection_id_quantum_in_ms."
    )]
    TagTooShort { tick_bits: u32, tag_bits: u32, minimum: u32 },
    /// The LRW grace period leaves too little refill credit.
    #[error("reduce the longest listener lifetime to allow at least one operation per second during key retirement")]
    InsufficientBudget,
}

impl Config {
    /// Whole LRW operations admitted per second across all listeners, excluding the initial burst.
    #[must_use]
    pub fn operations_per_second(&self) -> u128 {
        u128::from(ACTIVE_LIMIT - BURST - 1) * NANOS_PER_SECOND / self.grace.as_nanos()
    }

    /// Reserve enough time for the longest listener, including its final partial tick.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid quantum or an unrepresentable window.
    /// Construction-specific limits are checked when the service starts.
    pub fn new(quantum: Duration, maximum_lifetime: Duration) -> Result<Self, ConfigError> {
        let maximum_window = window(maximum_lifetime, quantum)?;
        let ticks = maximum_window.checked_add(1).ok_or(ConfigError::WindowOverflow)?;
        let nanos = quantum
            .as_nanos()
            .checked_mul(u128::from(ticks))
            .ok_or(ConfigError::WindowOverflow)?;
        let seconds = u64::try_from(nanos / NANOS_PER_SECOND).map_err(|_| ConfigError::WindowOverflow)?;
        let fraction = u32::try_from(nanos % NANOS_PER_SECOND).map_err(|_| ConfigError::WindowOverflow)?;
        let grace = Duration::new(seconds, fraction);
        Ok(Self {
            maximum_lifetime,
            quantum,
            maximum_window,
            minimum_tag_bits: Self::DEFAULT_MINIMUM_TAG_BITS,
            grace,
        })
    }

    pub(super) fn tick(&self, now: Duration) -> Result<u64, crate::Error> {
        u64::try_from(now.as_nanos() / self.quantum.as_nanos()).map_err(|_| crate::Error::Clock)
    }

    pub(super) fn listener_window(&self, lifetime: Duration, explicit: bool) -> Result<u64, ConfigError> {
        let age = window(lifetime, self.quantum)?;
        if explicit {
            if age.bit_width() > self.tick_bits() {
                return Err(ConfigError::AboveCeiling);
            }
        } else if lifetime > self.maximum_lifetime {
            return Err(ConfigError::AboveCeiling);
        }
        Ok(age)
    }

    /// This build's minimum tag length in bits for the tracker.
    ///
    /// Edit this constant and rebuild to change it. TMAC reserves the tick width needed
    /// by the longest window and refuses startup if fewer tag bits remain.
    /// TMAC provides at most 63 tag bits and BMAC provides 64, so a higher
    /// minimum rules out every layout for that construction.
    pub const DEFAULT_MINIMUM_TAG_BITS: u32 = 48;

    /// Require at least this many authentication bits at service creation.
    ///
    /// The tracker uses the build default. Other callers can override it per service.
    /// TMAC provides at most 63 tag bits and BMAC provides 64, so a higher
    /// minimum rules out every layout for that construction.
    /// LRW has no tag and ignores this setting.
    #[must_use]
    pub const fn with_minimum_tag_bits(mut self, minimum: u32) -> Self {
        self.minimum_tag_bits = minimum;
        self
    }

    /// Check the startup layout without allocating keys or starting workers.
    ///
    /// # Errors
    ///
    /// Rejects unrepresentable layouts, insufficient tags and invalid LRW budgets.
    pub fn validate(&self, construction: crate::Construction) -> Result<(), ConfigError> {
        if construction == crate::Construction::Lrw {
            return if self.operations_per_second() == 0 {
                Err(ConfigError::InsufficientBudget)
            } else {
                Ok(())
            };
        }
        let tick_bits = if construction == crate::Construction::Tmac {
            self.tick_bits()
        } else {
            0
        };
        // Packing shifts by the tick width and by its complement.
        if tick_bits >= u64::BITS {
            return Err(ConfigError::WindowOverflow);
        }
        let tag_bits = u64::BITS - tick_bits;
        if tag_bits < self.minimum_tag_bits {
            return Err(ConfigError::TagTooShort {
                tick_bits,
                tag_bits,
                minimum: self.minimum_tag_bits,
            });
        }
        Ok(())
    }

    /// Bits reserved for the explicit tick if TMAC is selected.
    ///
    /// Section 8.4 defines b = ceil(log2(W + 1)), the bit width of the largest window W.
    /// TMAC validation keeps b between 1 and 63 so both wire fields have at least one bit.
    #[must_use]
    pub const fn tick_bits(&self) -> u32 {
        self.maximum_window.bit_width()
    }

    /// The common clock resolution, fixed for the life of this service.
    #[must_use]
    pub const fn quantum(&self) -> Duration {
        self.quantum
    }

    /// LRW retirement interval for the startup window, including the final tick.
    #[must_use]
    pub const fn grace(&self) -> Duration {
        self.grace
    }

    /// Largest configured tick age at startup, before using spare TMAC field values.
    #[must_use]
    pub const fn maximum_window(&self) -> u64 {
        self.maximum_window
    }
}

pub const NANOS_PER_SECOND: u128 = 1_000_000_000;
pub const ACTIVE_LIMIT: u64 = 1 << 25;
pub const BURST: u64 = 1024;

fn window(lifetime: Duration, quantum: Duration) -> Result<u64, ConfigError> {
    if quantum.is_zero() || lifetime < quantum {
        return Err(ConfigError::InvalidQuantum);
    }
    u64::try_from(lifetime.as_nanos().div_ceil(quantum.as_nanos())).map_err(|_| ConfigError::WindowOverflow)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Config, ConfigError};

    #[test]
    fn it_should_round_up_a_fractional_lifetime_without_losing_nanoseconds() {
        let quantum = Duration::from_secs(1);
        let lifetime = Duration::new(120, 1);

        let config = Config::new(quantum, lifetime).expect("valid fractional lifetime");

        assert_eq!(config.quantum(), quantum);
        assert_eq!(config.maximum_window(), 121);
        assert_eq!(config.grace(), Duration::from_secs(122));
    }

    #[test]
    fn it_should_reject_invalid_or_unrepresentable_windows() {
        let second = Duration::from_secs(1);

        assert_eq!(Config::new(Duration::ZERO, second).unwrap_err(), ConfigError::InvalidQuantum);
        assert_eq!(Config::new(second, Duration::ZERO).unwrap_err(), ConfigError::InvalidQuantum);
        assert_eq!(
            Config::new(Duration::from_nanos(1), Duration::MAX).unwrap_err(),
            ConfigError::WindowOverflow
        );
    }
}

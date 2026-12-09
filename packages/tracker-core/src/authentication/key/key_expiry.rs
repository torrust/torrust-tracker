//! The expiry time of an authentication key.
//!
//! A [`KeyExpiry`] can only hold a time that has a calendar date, that is, a
//! time that is not after [`MAX_KEY_EXPIRY`]. A type that holds one can format
//! its expiry without a failure path: the invariant is in the type, not in
//! every caller.
use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use torrust_clock::DurationSinceUnixEpoch;
use torrust_clock::conv::convert_from_timestamp_to_datetime_utc;

use super::MAX_KEY_EXPIRY;

/// The time at which an authentication key stops being valid, in whole seconds
/// since the Unix epoch.
///
/// It is never after [`MAX_KEY_EXPIRY`], the last second that has a calendar
/// date, so [`KeyExpiry::date_time`] cannot fail. The stores keep no fraction
/// of a second, so the constructor drops it: what is in memory is what is
/// stored.
///
/// Serde reads and writes a plain [`Duration`] (`{"secs":..,"nanos":..}`), the
/// shape the expiry always had, and a value after the maximum fails to
/// deserialize.
///
/// # Example
///
/// ```rust
/// use std::time::Duration;
/// use torrust_tracker_core::authentication::key::{KeyExpiry, MAX_KEY_EXPIRY};
///
/// let expiry = KeyExpiry::new(Duration::new(100, 500)).unwrap();
///
/// assert_eq!(expiry.as_duration(), Duration::from_secs(100));
/// assert_eq!(expiry.date_time().to_string(), "1970-01-01 00:01:40 UTC");
/// assert!(KeyExpiry::new(MAX_KEY_EXPIRY + Duration::from_secs(1)).is_err());
/// ```
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(try_from = "Duration", into = "Duration")]
pub struct KeyExpiry(DurationSinceUnixEpoch);

/// Returned when an expiry is after [`MAX_KEY_EXPIRY`].
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
#[error(
    "the expiry of {seconds} seconds since the Unix epoch is after the maximum key expiry of {max_seconds} seconds",
    max_seconds = MAX_KEY_EXPIRY.as_secs()
)]
pub struct ExpiryTooLate {
    /// The rejected expiry, in whole seconds since the Unix epoch.
    pub seconds: u64,
}

impl KeyExpiry {
    /// Builds an expiry from a time since the Unix epoch, dropping the
    /// fraction of a second.
    ///
    /// # Errors
    ///
    /// Returns [`ExpiryTooLate`] if the time is after [`MAX_KEY_EXPIRY`].
    pub const fn new(since_unix_epoch: DurationSinceUnixEpoch) -> Result<Self, ExpiryTooLate> {
        let seconds = since_unix_epoch.as_secs();

        if seconds > MAX_KEY_EXPIRY.as_secs() {
            return Err(ExpiryTooLate { seconds });
        }

        Ok(Self(Duration::from_secs(seconds)))
    }

    /// The expiry as a time since the Unix epoch, always a whole number of
    /// seconds.
    #[must_use]
    pub const fn as_duration(&self) -> DurationSinceUnixEpoch {
        self.0
    }

    /// The expiry in whole seconds since the Unix epoch.
    #[must_use]
    pub const fn as_secs(&self) -> u64 {
        self.0.as_secs()
    }

    /// The expiry as a UTC date and time. It never fails: the constructor
    /// accepts only times that have a calendar date.
    #[must_use]
    pub fn date_time(&self) -> chrono::DateTime<chrono::Utc> {
        convert_from_timestamp_to_datetime_utc(self.0)
    }
}

impl TryFrom<Duration> for KeyExpiry {
    type Error = ExpiryTooLate;

    fn try_from(since_unix_epoch: Duration) -> Result<Self, Self::Error> {
        Self::new(since_unix_epoch)
    }
}

impl From<KeyExpiry> for Duration {
    fn from(expiry: KeyExpiry) -> Self {
        expiry.as_duration()
    }
}

impl fmt::Display for KeyExpiry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.date_time())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rstest::rstest;

    use super::{ExpiryTooLate, KeyExpiry};
    use crate::authentication::key::MAX_KEY_EXPIRY;

    const ONE_SECOND: Duration = Duration::from_secs(1);

    #[rstest]
    #[case::the_epoch(Duration::ZERO)]
    #[case::an_ordinary_time(Duration::from_secs(1_700_000_000))]
    #[case::the_maximum(MAX_KEY_EXPIRY)]
    fn it_should_accept_an_expiry_that_is_not_after_the_maximum(#[case] since_unix_epoch: Duration) {
        let expiry = KeyExpiry::new(since_unix_epoch).unwrap();

        assert_eq!(expiry.as_duration(), since_unix_epoch);
    }

    #[rstest]
    #[case::one_second_after_the_maximum(MAX_KEY_EXPIRY + ONE_SECOND)]
    #[case::the_largest_duration(Duration::MAX)]
    fn it_should_reject_an_expiry_after_the_maximum(#[case] since_unix_epoch: Duration) {
        let error = KeyExpiry::new(since_unix_epoch).unwrap_err();

        assert_eq!(
            error,
            ExpiryTooLate {
                seconds: since_unix_epoch.as_secs()
            }
        );
    }

    #[test]
    fn it_should_name_the_maximum_when_it_rejects_an_expiry() {
        let error = KeyExpiry::new(MAX_KEY_EXPIRY + ONE_SECOND).unwrap_err();

        assert_eq!(
            error.to_string(),
            "the expiry of 8210266876800 seconds since the Unix epoch is after the maximum key expiry of 8210266876799 seconds"
        );
    }

    #[test]
    fn it_should_ignore_the_fraction_of_a_second_which_no_store_keeps() {
        let expiry = KeyExpiry::new(Duration::new(100, 999_999_999)).unwrap();

        assert_eq!(expiry.as_duration(), Duration::from_secs(100));
    }

    #[test]
    fn it_should_accept_a_fraction_of_a_second_after_the_last_second_of_the_maximum() {
        // The maximum is a whole second: only whole seconds count.
        let expiry = KeyExpiry::new(MAX_KEY_EXPIRY + Duration::from_nanos(999_999_999)).unwrap();

        assert_eq!(expiry.as_duration(), MAX_KEY_EXPIRY);
    }

    #[test]
    fn it_should_have_a_date_time_at_the_maximum_without_panicking() {
        let expiry = KeyExpiry::new(MAX_KEY_EXPIRY).unwrap();

        assert_eq!(expiry.date_time().to_string(), "+262142-12-31 23:59:59 UTC");
        assert_eq!(expiry.to_string(), "+262142-12-31 23:59:59 UTC");
    }

    #[test]
    fn it_should_be_serialized_as_the_duration_it_always_was() {
        let expiry = KeyExpiry::new(Duration::from_secs(100)).unwrap();

        let json = serde_json::to_string(&expiry).unwrap();

        assert_eq!(json, r#"{"secs":100,"nanos":0}"#);
    }

    #[test]
    fn it_should_round_trip_through_serde() {
        let expiry = KeyExpiry::new(MAX_KEY_EXPIRY).unwrap();

        let json = serde_json::to_string(&expiry).unwrap();

        assert_eq!(serde_json::from_str::<KeyExpiry>(&json).unwrap(), expiry);
    }

    #[test]
    fn it_should_fail_to_deserialize_an_expiry_after_the_maximum() {
        let json = r#"{"secs":8210266876800,"nanos":0}"#;

        let result = serde_json::from_str::<KeyExpiry>(json);

        assert!(result.is_err(), "got {result:?}");
    }
}

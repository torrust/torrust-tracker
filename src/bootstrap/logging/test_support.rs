//! Lets the tests that install a `tracing` subscriber run one at a time.
//!
//! Every `tracing` macro first compares its level with a process-global maximum level. Each
//! subscriber that is installed, and each level that is reloaded, rebuilds that maximum without
//! making the whole update atomic, so a test that does it in parallel with another one can leave
//! its own stale maximum behind and drop a record that the other one should write (issue #3303).
//! It happens between two tests that reload their level, and also between a test that reloads its
//! level and one whose subscriber has no level. Every test of this binary that installs a
//! subscriber therefore goes through [`with_exclusive_subscriber`].

use std::sync::{Mutex, PoisonError};

use tracing::Subscriber;

/// Held while a test installs a subscriber and emits records through it.
static SUBSCRIBER_LOCK: Mutex<()> = Mutex::new(());

/// Runs `scenario` with `subscriber` installed for this thread, one test at a time.
pub fn with_exclusive_subscriber<S, R>(subscriber: S, scenario: impl FnOnce() -> R) -> R
where
    S: Subscriber + Send + Sync + 'static,
{
    // A test that panics while it holds the lock leaves nothing behind that another one needs.
    let _held = SUBSCRIBER_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    tracing::subscriber::with_default(subscriber, scenario)
}

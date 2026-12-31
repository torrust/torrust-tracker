//! Standalone domain library for stateless UDP connection IDs.
//!
//! Create one [`ConnectionIds`] per process and give each UDP listener a
//! [`Listener`]. Pass the source endpoint observed by the socket to both
//! operations. Encode the returned integer in network byte order.
//!
//! ```
//! use std::net::SocketAddr;
//! use std::time::Duration;
//!
//! use torrust_tracker_udp_connection_id::{Config, ConnectionIds};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let lifetime = Duration::from_secs(120);
//! let service = ConnectionIds::new(Config::new(Duration::from_secs(1), lifetime)?)?;
//! let listener = service.listener(lifetime)?;
//! let client: SocketAddr = "192.0.2.1:6881".parse()?;
//! let id = listener.issue(client)?;
//! assert!(listener.verify(client, id)?);
//! # Ok(())
//! # }
//! ```
//!
//! The last handle releases the keys and joins the LRW worker when present.
//! The service and listeners expose no key material.
//!
//! ```compile_fail
//! use torrust_tracker_udp_connection_id::ConnectionIds;
//!
//! fn read_key(service: &ConnectionIds) {
//!     let _ = &service.inner;
//! }
//! ```

mod config;
mod lrw;
mod mac;
mod rotation;

use std::fmt;
use std::net::SocketAddr;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use thiserror::Error;

pub use self::config::{BURST, Config, ConfigError};
use self::lrw::Key;
use self::mac::Authenticator;
use self::rotation::{Reservation, Rotation};

/// Wire construction shared by every listener in a service.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Construction {
    /// Tick permutation with bounded key epochs.
    Lrw,
    /// Full eight-byte tag. Verification costs up to one MAC per accepted tick.
    Bmac,
    /// Low tick bits and a prefix tag, checking one candidate.
    Tmac,
}

/// A service failure. Invalid or expired IDs are ordinary verification results.
#[derive(Debug, Clone, Error)]
#[non_exhaustive]
pub enum Error {
    /// The shared token bucket is empty.
    #[error("connection ID operation rate exceeded, drop the packet and retry later")]
    RateLimited,
    /// The monotonic clock cannot supply another valid tick.
    #[error("connection ID clock outside its tick range, restart the service")]
    Clock,
    /// The system could not supply random key bytes.
    #[error("cannot generate connection ID keys, check system randomness: {0}")]
    Entropy(#[from] getrandom::Error),
    /// A primitive refused its key material.
    #[error("cannot initialize connection ID keys, check the installed cipher and MAC versions")]
    KeySetup,
    /// The maintenance thread could not start.
    #[error("cannot start connection ID maintenance, check the process thread limit")]
    Worker(#[source] Arc<std::io::Error>),
    /// Rotation is due while the worker is retrying a failed refill.
    #[error("connection ID rotation waiting for a key, check system randomness")]
    AwaitingKey,
    /// The packet cannot reserve a usable epoch.
    #[error("connection ID rotation unavailable, check system randomness and restart the service")]
    Unavailable,
}

/// Process owner. Each listener keeps the service alive independently.
#[derive(Clone)]
pub struct ConnectionIds {
    inner: Arc<Service>,
}

/// A per-listener view of the shared clock and keys.
#[derive(Clone)]
pub struct Listener {
    service: ConnectionIds,
    window: u64,
}

impl fmt::Debug for ConnectionIds {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ConnectionIds([REDACTED])")
    }
}

impl fmt::Debug for Listener {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Listener([REDACTED])")
    }
}

impl ConnectionIds {
    /// Start the default LRW service with an expanded standby schedule.
    ///
    /// # Errors
    ///
    /// Returns an error if entropy, key setup or thread creation fails.
    pub fn new(config: Config) -> Result<Self, Error> {
        Self::with_construction(config, Construction::Lrw)
    }

    /// Select a construction for all listeners. The ceiling fixes the explicit tick width.
    /// MAC services keep one process key until the last handle drops.
    /// Bound traffic upstream, especially when scanning large bucket windows.
    ///
    /// # Errors
    ///
    /// Returns an error if key generation or rotation startup fails.
    pub fn with_construction(config: Config, construction: Construction) -> Result<Self, Error> {
        let start = Instant::now();
        let backend = match construction {
            Construction::Lrw => Backend::Lrw(Rotating::new(config, start)?),
            Construction::Bmac => Backend::Mac(Box::new(Authenticator::random(None)?)),
            Construction::Tmac => Backend::Mac(Box::new(Authenticator::random(Some(config.maximum_window()))?)),
        };
        Ok(Self {
            inner: Arc::new(Service { config, start, backend }),
        })
    }

    /// Bind a listener or replace its lifetime while retaining the clock and keys.
    ///
    /// # Errors
    ///
    /// The lifetime must lie between the quantum and the configured maximum.
    pub fn listener(&self, lifetime: Duration) -> Result<Listener, ConfigError> {
        Ok(Listener {
            service: self.clone(),
            window: self.inner.config.listener_window(lifetime)?,
        })
    }
}

impl Listener {
    /// Issue an opaque 64-bit ID bound to this endpoint.
    ///
    /// # Errors
    ///
    /// Reports clock exhaustion and, for LRW, admission or rotation failures.
    pub fn issue(&self, address: SocketAddr) -> Result<u64, Error> {
        let service = &self.service.inner;
        match &service.backend {
            Backend::Lrw(keys) => Ok(keys.reserve(service.start, false)?.issue(address)),
            Backend::Mac(mac) => Ok(mac.issue(address, service.config.tick(service.start.elapsed())?)),
        }
    }

    /// Check the endpoint and the listener's inclusive tick window.
    ///
    /// # Errors
    ///
    /// Operational failures, including overload, are distinct from `Ok(false)`.
    pub fn verify(&self, address: SocketAddr, id: u64) -> Result<bool, Error> {
        let service = &self.service.inner;
        match &service.backend {
            Backend::Lrw(keys) => Ok(keys.reserve(service.start, true)?.verify(address, id, self.window)),
            Backend::Mac(mac) => Ok(mac.verify(address, id, service.config.tick(service.start.elapsed())?, self.window)),
        }
    }
}

struct Service {
    config: Config,
    start: Instant,
    backend: Backend,
}

enum Backend {
    Lrw(Rotating),
    Mac(Box<Authenticator>),
}

struct Rotating {
    shared: Arc<Mutex<State>>,
    worker: Option<JoinHandle<()>>,
}

struct State {
    rotation: Rotation,
    stopped: bool,
}

impl Rotating {
    fn new(config: Config, start: Instant) -> Result<Self, Error> {
        Self::with_worker(config, move || start.elapsed(), Key::random, thread::park_timeout)
    }

    fn with_worker(
        config: Config,
        elapsed: impl Fn() -> Duration + Send + 'static,
        mut generate: impl FnMut() -> Result<Key, Error> + Send + 'static,
        park: impl FnMut(Duration) + Send + 'static,
    ) -> Result<Self, Error> {
        let rotation = Rotation::new(config, Arc::new(generate()?), Arc::new(generate()?));
        let shared = Arc::new(Mutex::new(State {
            rotation,
            stopped: false,
        }));
        let state = Arc::clone(&shared);
        let worker = thread::Builder::new()
            .name("udp-id-rotation".into())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| maintain(&state, elapsed, generate, park)));
                if let Err(error) = result.unwrap_or(Err(Error::Unavailable)) {
                    state.lock().unwrap_or_else(PoisonError::into_inner).stopped = true;
                    tracing::error!(%error, "UDP connection ID maintenance stopped. Restart the tracker");
                }
            })
            .map_err(|source| Error::Worker(Arc::new(source)))?;
        Ok(Self {
            shared,
            worker: Some(worker),
        })
    }

    fn reserve(&self, start: Instant, verify: bool) -> Result<Reservation, Error> {
        let worker = self.worker.as_ref().ok_or(Error::Unavailable)?;
        let mut state = self.shared.lock().map_err(|_| {
            worker.thread().unpark();
            Error::Unavailable
        })?;
        if state.stopped || worker.is_finished() {
            return Err(Error::Unavailable);
        }
        let had_spare = !state.rotation.needs_key();
        let reservation = state.rotation.reserve(start.elapsed(), verify);
        let wake = had_spare && state.rotation.needs_attention();
        drop(state);
        if wake {
            worker.thread().unpark();
        }
        reservation
    }
}

impl Drop for Rotating {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            self.shared.lock().unwrap_or_else(PoisonError::into_inner).stopped = true;
            worker.thread().unpark();
            // A poisoned state already refuses requests. Drop cannot return a failure.
            drop(worker.join());
        }
    }
}

// The worker owns only the state, so it cannot keep its own join handle alive.
// Unpark tokens survive a notification between unlocking and parking.
fn maintain(
    shared: &Mutex<State>,
    elapsed: impl Fn() -> Duration,
    mut generate: impl FnMut() -> Result<Key, Error>,
    mut park: impl FnMut(Duration),
) -> Result<(), Error> {
    let mut blocked = false;
    let mut retry_at: Option<Duration> = None;
    let mut backoff = Duration::from_secs(1);
    loop {
        let mut state = shared.lock().map_err(|_| Error::Unavailable)?;
        if state.stopped {
            return Ok(());
        }
        let now = elapsed();
        let wait = state.rotation.maintain(now);
        let needs_key = state.rotation.needs_key();
        drop(state);

        // A missing standby may block rotation. Keep the existing budgets
        // and retry even when the rotation deadline has already passed.
        let deadline = match wait {
            Ok(delay) => delay,
            Err(Error::AwaitingKey) => {
                if !blocked {
                    tracing::error!("UDP ID rotation blocked. Dropping all UDP requests. Check system randomness");
                    blocked = true;
                }
                Duration::MAX
            }
            Err(error) => return Err(error),
        };
        if !needs_key {
            park(deadline);
            continue;
        }
        if let Some(retry) = retry_at
            && now < retry
        {
            park(deadline.min(retry.saturating_sub(now)));
            continue;
        }

        match generate() {
            Ok(key) => {
                shared
                    .lock()
                    .map_err(|_| Error::Unavailable)?
                    .rotation
                    .replenish(Arc::new(key));
                // Rotation can already be overdue on the first attempt,
                // for example when maintenance resumes after a long pause.
                if blocked {
                    tracing::info!("UDP connection ID rotation can resume");
                } else if retry_at.is_some() {
                    tracing::info!("UDP connection ID standby key restored");
                }
                blocked = false;
                retry_at = None;
                backoff = Duration::from_secs(1);
            }
            Err(error) => {
                if retry_at.is_none() {
                    tracing::warn!(%error, "UDP connection ID standby key unavailable. Retrying in the background");
                }
                retry_at = Some(elapsed().saturating_add(backoff));
                backoff = (backoff * 2).min(Duration::from_secs(60));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, SocketAddr};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    use super::{Config, ConfigError, ConnectionIds};

    #[test]
    fn it_should_share_the_service_across_listeners_and_join_on_last_drop() {
        let lifetime = Duration::from_secs(120);
        let config = Config::new(lifetime, lifetime).expect("valid policy");
        let service = ConnectionIds::new(config).expect("service should start");
        let super::Backend::Lrw(keys) = &service.inner.backend else {
            panic!("default should use rotation");
        };
        let owner = Arc::downgrade(&keys.shared);
        let first = service.listener(lifetime).expect("valid listener");
        let second = service.listener(lifetime).expect("valid listener");
        let endpoint = SocketAddr::from((Ipv4Addr::LOCALHOST, 6881));

        let id = first.issue(endpoint).expect("issue within budget");
        drop(first);
        drop(service);
        let verified = thread::spawn(move || second.verify(endpoint, id))
            .join()
            .expect("verification thread");

        assert!(verified.expect("verify within budget"));
        assert!(owner.upgrade().is_none());
    }

    #[test]
    fn it_should_keep_service_diagnostics_redacted_and_enforce_the_ceiling() {
        let lifetime = Duration::from_secs(120);
        let config = Config::new(Duration::from_secs(1), lifetime).expect("valid policy");
        let service = ConnectionIds::new(config).expect("service should start");

        let error = service.listener(lifetime + Duration::from_nanos(1)).unwrap_err();

        assert_eq!(error, ConfigError::AboveCeiling);
        assert_eq!(format!("{service:?}"), "ConnectionIds([REDACTED])");
        let listener = service.listener(lifetime).expect("valid listener");
        assert_eq!(format!("{listener:?}"), "Listener([REDACTED])");
    }
}

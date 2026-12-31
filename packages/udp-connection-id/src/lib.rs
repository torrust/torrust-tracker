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
//! The last handle joins the maintenance thread and releases the keys.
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
mod rotation;

use std::fmt;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use thiserror::Error;

pub use self::config::{Config, ConfigError};
use self::lrw::Key;
use self::rotation::{Reservation, Rotation};

/// A service failure. Invalid or expired IDs are ordinary verification results.
#[derive(Debug, Error)]
pub enum Error {
    #[error("connection ID operation rate exceeded, drop the packet and retry later")]
    RateLimited,
    #[error("connection ID clock outside its tick range, restart the service")]
    Clock,
    #[error("cannot generate connection ID keys, check system randomness")]
    Entropy,
    #[error("cannot initialize connection ID keys, check the installed cipher and MAC versions")]
    KeySetup,
    #[error("cannot start connection ID maintenance, check the process thread limit")]
    Worker(#[source] std::io::Error),
    #[error("connection ID rotation unavailable, check system randomness and restart the service")]
    Unavailable,
}

/// Process owner. Each listener keeps the service alive independently.
#[derive(Clone)]
pub struct ConnectionIds {
    inner: Arc<Service>,
}

/// A per-listener view of the shared clock, admission budget and keys.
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
    /// Expand the initial and standby key pairs before accepting packets.
    ///
    /// # Errors
    ///
    /// Returns an error if entropy, key setup or thread creation fails.
    pub fn new(config: Config) -> Result<Self, Error> {
        let start = Instant::now();
        let rotation = Rotation::new(config, Arc::new(Key::random()?), Arc::new(Key::random()?));
        let shared = Arc::new(Mutex::new(State {
            rotation,
            stopped: false,
        }));
        let state = Arc::clone(&shared);
        let worker = thread::Builder::new()
            .name("udp-id-rotation".into())
            .spawn(move || maintain(&state, start))
            .map_err(Error::Worker)?;
        Ok(Self {
            inner: Arc::new(Service {
                config,
                start,
                shared,
                worker: Some(worker),
            }),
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
    /// Rejects requests above the shared rate limit or outside a usable epoch.
    pub fn issue(&self, address: SocketAddr) -> Result<u64, Error> {
        Ok(self.service.inner.reserve(false)?.issue(address))
    }

    /// Check the endpoint and the listener's inclusive tick window.
    ///
    /// # Errors
    ///
    /// Operational failures, including overload, are distinct from `Ok(false)`.
    pub fn verify(&self, address: SocketAddr, id: u64) -> Result<bool, Error> {
        Ok(self.service.inner.reserve(true)?.verify(address, id, self.window))
    }
}

struct Service {
    config: Config,
    start: Instant,
    shared: Arc<Mutex<State>>,
    worker: Option<JoinHandle<()>>,
}

struct State {
    rotation: Rotation,
    stopped: bool,
}

impl Service {
    fn reserve(&self, verify: bool) -> Result<Reservation, Error> {
        let mut state = self.shared.lock().map_err(|_| Error::Unavailable)?;
        let worker = self.worker.as_ref().ok_or(Error::Unavailable)?;
        if state.stopped || worker.is_finished() {
            return Err(Error::Unavailable);
        }
        let reservation = state.rotation.reserve(self.start.elapsed(), verify);
        let wake = state.rotation.needs_attention();
        drop(state);
        if wake {
            worker.thread().unpark();
        }
        reservation
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            self.shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner).stopped = true;
            worker.thread().unpark();
            // A poisoned state already refuses requests. Drop cannot return a failure.
            drop(worker.join());
        }
    }
}

// The worker owns only the state, so it cannot keep its own join handle alive.
// Unpark tokens survive a notification between unlocking and parking.
fn maintain(shared: &Mutex<State>, start: Instant) {
    loop {
        let Ok(mut state) = shared.lock() else {
            return;
        };
        if state.stopped {
            return;
        }
        let wait = state.rotation.maintain(start.elapsed());
        if state.rotation.needs_key() {
            drop(state);
            let fresh = Key::random().map(Arc::new);
            let Ok(mut state) = shared.lock() else {
                return;
            };
            let Ok(key) = fresh else {
                state.stopped = true;
                return;
            };
            state.rotation.replenish(key);
        } else if let Ok(delay) = wait {
            drop(state);
            thread::park_timeout(delay);
        } else {
            state.stopped = true;
            return;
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
        let owner = Arc::downgrade(&service.inner.shared);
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

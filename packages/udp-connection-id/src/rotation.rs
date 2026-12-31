//! Admission and epoch changes are serialized. A packet takes an immutable
//! snapshot and releases the state lock before computing the address tweak.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use crate::config::{ACTIVE_LIMIT, BURST, NANOS_PER_SECOND};
use crate::lrw::Key;
use crate::{Config, Error};

struct Bucket {
    // One whole token costs one billion units, retaining fractional credit.
    credit: u128,
    updated: Duration,
    rate: u128,
}

impl Bucket {
    fn new(grace: Duration) -> Self {
        // Strictly less than half the per-key budget in any grace interval,
        // even with a full initial burst and verification on both keys.
        let rate = u128::from(ACTIVE_LIMIT - BURST - 1) * NANOS_PER_SECOND / grace.as_nanos();
        Self {
            credit: u128::from(BURST) * NANOS_PER_SECOND,
            updated: Duration::ZERO,
            rate,
        }
    }

    fn admit(&mut self, now: Duration) -> Result<(), Error> {
        let elapsed = now.checked_sub(self.updated).ok_or(Error::Clock)?;
        self.updated = now;
        let refill = elapsed.as_nanos().saturating_mul(self.rate);
        self.credit = self.credit.saturating_add(refill).min(u128::from(BURST) * NANOS_PER_SECOND);
        self.credit = self.credit.checked_sub(NANOS_PER_SECOND).ok_or(Error::RateLimited)?;
        Ok(())
    }
}

struct Epoch {
    key: Arc<Key>,
    operations: u64,
    started: Duration,
    first_tick: u64,
}

impl Epoch {
    fn new(key: Arc<Key>, started: Duration, first_tick: u64) -> Self {
        Self {
            key,
            operations: 0,
            started,
            first_tick,
        }
    }
}

pub(super) struct Rotation {
    config: Config,
    bucket: Bucket,
    current: Epoch,
    retiring: Option<Epoch>,
    spare: Option<Arc<Key>>,
    epoch: Duration,
}

impl Rotation {
    pub(super) fn new(config: Config, current: Arc<Key>, spare: Arc<Key>) -> Self {
        Self {
            config,
            bucket: Bucket::new(config.grace()),
            current: Epoch::new(current, Duration::ZERO, 0),
            retiring: None,
            spare: Some(spare),
            epoch: Duration::from_secs(3_600).max(config.grace()),
        }
    }

    pub(super) const fn needs_attention(&self) -> bool {
        self.needs_key() || self.current.operations >= ACTIVE_LIMIT
    }

    pub(super) const fn needs_key(&self) -> bool {
        self.spare.is_none()
    }

    pub(super) fn replenish(&mut self, key: Arc<Key>) {
        self.spare = Some(key);
    }

    fn tick(&self, now: Duration) -> Result<u64, Error> {
        u64::try_from(now.as_nanos() / self.config.quantum().as_nanos()).map_err(|_| Error::Clock)
    }

    /// Keep the boundary tick under both keys. Compare ages to avoid adding
    /// a window to a tick near the end of the clock's range.
    fn advance(&mut self, now: Duration) -> Result<u64, Error> {
        let tick = self.tick(now)?;
        let age = tick.checked_sub(self.current.first_tick).ok_or(Error::Clock)?;
        if age > self.config.maximum_window() {
            self.retiring = None;
        }
        let elapsed = now.checked_sub(self.current.started).ok_or(Error::Clock)?;
        if self.current.operations >= ACTIVE_LIMIT || elapsed >= self.epoch {
            if self.retiring.is_some() {
                return Err(Error::Unavailable);
            }
            let key = self.spare.take().ok_or(Error::Unavailable)?;
            let next = Epoch::new(key, now, tick);
            self.retiring = Some(std::mem::replace(&mut self.current, next));
        }
        Ok(tick)
    }

    /// Next wake-up, even if the sockets are idle. A missing spare is
    /// replenished immediately by the worker outside the state lock.
    pub(super) fn maintain(&mut self, now: Duration) -> Result<Duration, Error> {
        self.advance(now)?;
        let elapsed = now.checked_sub(self.current.started).ok_or(Error::Clock)?;
        let rotation = self.epoch.saturating_sub(elapsed);
        if self.retiring.is_none() {
            return Ok(rotation);
        }
        let phase = self.current.started.as_nanos() % self.config.quantum().as_nanos();
        let phase = Duration::from_nanos(u64::try_from(phase).map_err(|_| Error::Clock)?);
        Ok(rotation.min(self.config.grace().saturating_sub(phase).saturating_sub(elapsed)))
    }

    pub(super) fn reserve(&mut self, now: Duration, verify: bool) -> Result<Reservation, Error> {
        self.bucket.admit(now)?;
        let tick = self.advance(now)?;
        let previous = if let Some(old) = self.retiring.as_mut().filter(|_| verify) {
            if old.operations >= 2 * ACTIVE_LIMIT {
                return Err(Error::Unavailable);
            }
            old.operations += 1;
            Some(Arc::clone(&old.key))
        } else {
            None
        };
        self.current.operations += 1;
        Ok(Reservation {
            tick,
            boundary: self.current.first_tick,
            current: Arc::clone(&self.current.key),
            previous,
        })
    }
}

pub(super) struct Reservation {
    tick: u64,
    boundary: u64,
    current: Arc<Key>,
    previous: Option<Arc<Key>>,
}

impl Reservation {
    pub(super) fn issue(self, address: SocketAddr) -> u64 {
        self.current.issue(address, self.tick)
    }

    pub(super) fn verify(&self, address: SocketAddr, id: u64, window: u64) -> bool {
        let valid = |issued| self.tick.checked_sub(issued).is_some_and(|age| age <= window);
        let current = self.current.recover(address, id);
        let accepted = current >= self.boundary && valid(current);
        let grace = self.previous.as_ref().is_some_and(|key| {
            let previous = key.recover(address, id);
            previous <= self.boundary && valid(previous)
        });
        accepted | grace
    }
}

#[cfg(test)]
mod tests;

//! The elapsed durations here are the same inputs that production samples
//! inside the admission lock. No test waits for a tick or an epoch.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use super::{Bucket, Rotation};
use crate::config::{ACTIVE_LIMIT, BURST};
use crate::lrw::Key;
use crate::{Config, Error, Rotating};

fn endpoint() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, 6881))
}

fn policy() -> Config {
    Config::new(Duration::from_secs(1), Duration::from_secs(3)).expect("three-tick policy")
}

fn rotation(config: Config) -> Rotation {
    Rotation::new(config, Arc::new(Key::fixture(0)), Arc::new(Key::fixture(2)))
}

#[test]
fn it_should_accept_exactly_the_half_open_interval_of_theorem_one() {
    let quantum = Duration::from_nanos(10);
    let lifetime = Duration::from_nanos(21);
    let config = Config::new(quantum, lifetime).expect("fractional window");

    for issued in 0..50 {
        let mut issuer = rotation(config);
        let id = issuer
            .reserve(Duration::from_nanos(issued), false)
            .expect("issue")
            .issue(endpoint());
        let start = issued / 10 * 10;
        let expiry = start + 40;

        let mut keys = rotation(config);
        for now in 0..=expiry + 10 {
            let time = Duration::from_nanos(now);
            let accepted = keys.reserve(time, true).expect("verify").verify(endpoint(), id, 3);

            assert_eq!(accepted, (start..expiry).contains(&now), "issued {issued}, checked {now}");
        }
        assert!((31..=40).contains(&(expiry - issued)));
    }
}

#[test]
fn it_should_partition_the_window_as_in_proposition_two_for_each_listener() {
    let mut keys = rotation(policy());
    let boundary = 3_600;
    let old = Arc::clone(&keys.current.key);
    let new = Arc::clone(keys.spare.as_ref().expect("standby"));
    let before = keys
        .reserve(Duration::from_secs(boundary - 1), false)
        .expect("before rotation");
    let id = before.issue(endpoint());

    for now in boundary..=boundary + 4 {
        let check = keys.reserve(Duration::from_secs(now), true).expect("during rotation");

        assert_eq!(check.verify(endpoint(), id, 3), now <= boundary + 2);
        assert_eq!(check.verify(endpoint(), id, 1), now == boundary);
        for window in 1..=3 {
            let mut count = 0;
            for tick in boundary - 4..=boundary + 5 {
                let current = check.verify(endpoint(), new.issue(endpoint(), tick), window);
                let previous = check.verify(endpoint(), old.issue(endpoint(), tick), window);
                assert_eq!(current, (now - window..=now).contains(&tick) && tick >= boundary);
                assert_eq!(previous, (now - window..=now).contains(&tick) && tick <= boundary);
                count += u64::from(current) + u64::from(previous);
            }
            assert_eq!(count, window + 1 + u64::from(now <= boundary + window));
        }
    }
    assert!(keys.retiring.is_none());
}

#[test]
fn it_should_preserve_a_packet_reserved_before_rotation_in_the_same_tick() {
    let mut keys = rotation(policy());
    let at = Duration::new(4, 500_000_000);
    keys.current.operations = ACTIVE_LIMIT - 1;

    let delayed = keys.reserve(at, false).expect("final issue");
    let check = keys.reserve(at, true).expect("verification triggers rotation");
    let id = delayed.issue(endpoint());

    assert!(check.verify(endpoint(), id, 3));
    assert_eq!(keys.current.operations, 1);
    assert_eq!(keys.retiring.as_ref().expect("old epoch").operations, ACTIVE_LIMIT + 1);
    assert!(keys.needs_key());
    assert_eq!(keys.maintain(at).expect("grace deadline"), Duration::from_millis(3_500));
}

#[test]
fn it_should_keep_the_retiring_schedule_until_the_first_legal_replacement_tick() {
    let mut keys = rotation(policy());
    let old = Arc::downgrade(&keys.current.key);
    keys.current.operations = ACTIVE_LIMIT;

    keys.maintain(Duration::from_secs(4)).expect("first rotation");
    keys.replenish(Arc::new(Key::fixture(4)));
    keys.current.operations = ACTIVE_LIMIT;
    let early = keys.maintain(Duration::from_secs(7));

    assert!(matches!(early, Err(Error::Unavailable)));
    assert!(old.upgrade().is_some());
    keys.maintain(Duration::from_secs(8)).expect("first safe second rotation");
    assert!(old.upgrade().is_none());
    assert_eq!(keys.current.first_tick, 8);
}

#[test]
fn it_should_refuse_to_use_a_key_past_either_budget() {
    let mut keys = rotation(policy());
    keys.current.operations = ACTIVE_LIMIT;
    keys.maintain(Duration::from_secs(4)).expect("rotate");
    keys.retiring.as_mut().expect("retiring key").operations = 2 * ACTIVE_LIMIT;

    let exhausted = keys.reserve(Duration::from_secs(4), true);
    assert!(matches!(exhausted, Err(Error::Unavailable)));
    assert_eq!(keys.current.operations, 0);

    keys.current.operations = ACTIVE_LIMIT;
    let missing = keys.reserve(Duration::from_secs(8), false);
    assert!(matches!(missing, Err(Error::AwaitingKey)));
    assert_eq!(keys.current.operations, ACTIVE_LIMIT);
}

#[test]
fn it_should_rate_limit_before_key_use_and_keep_fractional_credit() {
    let config = Config::new(Duration::from_secs(1), Duration::from_secs(120)).expect("default policy");
    let mut keys = rotation(config);
    for operation in 0..BURST {
        keys.reserve(Duration::ZERO, operation % 2 == 0).expect("initial burst");
    }

    let denied = keys.reserve(Duration::from_nanos(3606), true);

    assert!(matches!(denied, Err(Error::RateLimited)));
    assert_eq!(keys.current.operations, BURST);
    assert!(keys.reserve(Duration::from_nanos(3607), true).is_ok());
    assert_eq!(keys.current.operations, BURST + 1);
}

#[test]
fn it_should_leave_enough_budget_for_a_full_grace_period_even_at_the_rate_limit() {
    for lifetime in [1, 120, 3600, ACTIVE_LIMIT - BURST - 2] {
        let config = Config::new(Duration::from_secs(1), Duration::from_secs(lifetime)).expect("supported lifetime");

        let bucket = Bucket::new(config);
        let reservations = u128::from(BURST) + bucket.rate * u128::from(config.grace().as_secs());

        assert!(bucket.rate >= 1);
        assert!(reservations < u128::from(ACTIVE_LIMIT));
        assert!(rotation(config).epoch >= config.grace());
    }
}

#[test]
fn it_should_reject_tick_overflow_and_accept_the_last_representable_tick() {
    let config = Config::new(Duration::from_nanos(1), Duration::from_nanos(1)).expect("valid policy");
    let mut keys = rotation(config);
    let last = Duration::from_nanos(u64::MAX);

    let issued = keys.reserve(last, false).expect("last tick");
    let id = issued.issue(endpoint());

    assert!(keys.reserve(last, true).expect("last tick").verify(endpoint(), id, 1));
    assert!(matches!(
        keys.reserve(last + Duration::from_nanos(1), true),
        Err(Error::Clock)
    ));
}

#[test]
fn it_should_rotate_on_failed_verification_traffic_and_charge_both_epochs() {
    let mut keys = rotation(policy());
    let now = Duration::from_secs(8);
    keys.current.operations = ACTIVE_LIMIT - 1;
    let future = keys.current.key.issue(endpoint(), 9);

    let last = keys.reserve(now, true).expect("last check");
    assert!(!last.verify(endpoint(), future, 3));
    let rotated = keys.reserve(now, true).expect("first check after rotation");

    assert!(!rotated.verify(endpoint(), future, 3));
    assert_eq!(keys.current.operations, 1);
    assert_eq!(keys.retiring.as_ref().expect("retiring").operations, ACTIVE_LIMIT + 1);
}

#[test]
fn it_should_keep_serving_while_a_standby_is_being_prepared() {
    let mut keys = rotation(policy());
    let now = Duration::from_secs(3_600);
    keys.maintain(now).expect("idle rotation");
    assert!(keys.needs_key());

    let id = keys.reserve(now, false).expect("new epoch").issue(endpoint());
    let accepted = keys
        .reserve(now, true)
        .expect("both keys available")
        .verify(endpoint(), id, 3);

    assert!(accepted);
    assert_eq!(keys.current.operations, 2);
    assert_eq!(keys.retiring.as_ref().expect("retiring").operations, 1);
    keys.replenish(Arc::new(Key::fixture(4)));
    let next = keys.maintain(now + Duration::from_secs(4)).expect("idle expiry");
    assert_eq!(next, Duration::from_secs(3_596));
    assert!(keys.retiring.is_none());
}

#[test]
fn it_should_serialize_parallel_admission_at_the_rotation_threshold() {
    let mut keys = rotation(policy());
    keys.current.operations = ACTIVE_LIMIT - 4;
    let shared = Mutex::new(keys);
    let at = Duration::from_secs(10);

    let ids = thread::scope(|scope| {
        let jobs: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    let packet = shared.lock().expect("admission lock").reserve(at, false).expect("admission");
                    packet.issue(endpoint())
                })
            })
            .collect();
        jobs.into_iter()
            .map(|job| job.join().expect("issue thread"))
            .collect::<Vec<_>>()
    });

    let mut keys = shared.into_inner().expect("admission lock");
    assert_eq!(keys.current.operations, 4);
    assert_eq!(keys.retiring.as_ref().expect("retiring").operations, ACTIVE_LIMIT);
    for id in ids {
        assert!(keys.reserve(at, true).expect("verify").verify(endpoint(), id, 3));
    }
}

#[test]
fn it_should_wake_on_a_packet_and_retry_refills_without_using_an_exhausted_epoch() {
    let clock = Arc::new(AtomicU64::new(0));
    let worker_clock = Arc::clone(&clock);
    let (scheduled, waits) = mpsc::channel();
    let failure = || Err(Error::Entropy(getrandom::Error::UNSUPPORTED));
    let mut attempts = [Ok(0), Ok(2), failure(), failure(), failure(), Ok(4), Ok(6)].into_iter();
    let service = Rotating::with_worker(
        policy(),
        move || Duration::from_secs(worker_clock.load(Ordering::SeqCst)),
        move || attempts.next().expect("bounded retries").map(Key::fixture),
        move |duration| {
            scheduled.send(duration).expect("observer present");
            thread::park();
        },
    )
    .expect("start worker");
    let next_wait = || waits.recv_timeout(Duration::from_secs(5)).expect("worker should park");
    let start = Instant::now();
    assert_eq!(next_wait(), Duration::from_secs(3_600));
    service.shared.lock().expect("rotation").rotation.current.operations = ACTIVE_LIMIT - 1;

    service.reserve(start, true).expect("last operation wakes worker");
    let retry = next_wait();

    assert_eq!(retry, Duration::from_secs(1));
    assert!(service.shared.lock().expect("rotation").rotation.needs_key());
    assert!(service.reserve(start, false).is_ok());
    let worker = service.worker.as_ref().expect("running worker");
    worker.thread().unpark();
    assert_eq!(next_wait(), retry, "an early wake must respect the backoff");

    // Two more failed attempts. The grace deadline precedes retry at 7 s.
    for (now, delay) in [(1, 2), (3, 1)] {
        clock.store(now, Ordering::SeqCst);
        worker.thread().unpark();
        assert_eq!(next_wait(), Duration::from_secs(delay));
    }
    service.shared.lock().expect("rotation").rotation.current.operations = ACTIVE_LIMIT;
    clock.store(4, Ordering::SeqCst);
    worker.thread().unpark();
    assert_eq!(next_wait(), Duration::from_secs(3));
    let blocked = service
        .shared
        .lock()
        .expect("rotation")
        .rotation
        .reserve(Duration::from_secs(4), true);
    assert!(matches!(blocked, Err(Error::AwaitingKey)));

    clock.store(7, Ordering::SeqCst);
    worker.thread().unpark();
    assert_eq!(next_wait(), Duration::from_secs(4));
    let mut state = service.shared.lock().expect("rotation");
    assert!(!state.rotation.needs_key());
    let resumed = state.rotation.reserve(Duration::from_secs(7), true);
    drop(state);
    assert!(resumed.is_ok());
}

#[test]
fn it_should_stop_the_worker_and_refuse_reservations_after_lock_poisoning() {
    let start = Instant::now();
    let mut service = Rotating::new(policy(), start).expect("start worker");
    let shared = Arc::clone(&service.shared);

    let poison = thread::spawn(move || {
        let _guard = shared.lock().expect("initially healthy");
        panic!("simulate a panic inside the state lock");
    });
    assert!(poison.join().is_err());
    assert!(matches!(service.reserve(start, true), Err(Error::Unavailable)));
    let worker = service.worker.take().expect("worker");
    worker.join().expect("supervisor handles poisoned state");

    assert!(matches!(service.reserve(start, true), Err(Error::Unavailable)));
    assert!(service.shared.lock().unwrap_or_else(PoisonError::into_inner).stopped);
}

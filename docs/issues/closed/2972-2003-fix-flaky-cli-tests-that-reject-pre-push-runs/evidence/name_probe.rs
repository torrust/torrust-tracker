//! One round: seven threads each read the clock once, as the seven tests that call
//! `FixtureRepository::new` do. Counts the rounds in which two threads got the same nanosecond.
use std::collections::HashSet;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() {
    let (mut rounds, mut equal) = (0_u32, 0_u32);
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(40) {
        let threads: Vec<_> = (0..7)
            .map(|_| thread::spawn(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()))
            .collect();
        let names: HashSet<u128> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        rounds += 1;
        equal += u32::from(names.len() < 7);
    }
    println!("rounds={rounds} rounds_with_equal_names={equal}");
}

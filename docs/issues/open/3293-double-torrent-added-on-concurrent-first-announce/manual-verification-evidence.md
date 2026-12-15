---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3293-double-torrent-added-on-concurrent-first-announce/ISSUE.md
last-updated-utc: "2026-12-15 07:51"
---

# Manual Verification Evidence

## Purpose

Record the reproduction of the bug made while the specification was drafted, and later the
recheck after the fix. Everything here was run; nothing is estimated.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-15, about 07:49 to 07:50
- Artifact under test: `torrust-tracker-swarm-coordination-registry`, `torrust/develop` at
  `9461d90fe`, the package's unit-test binary
- Operating system / environment: Linux 7.0.0-48-generic, 32 logical CPUs
- Toolchain: stable Rust toolchain, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`;
  `tokio` 1.54.1, `crossbeam-skiplist` 0.1.3 (from `Cargo.lock`)
- Prerequisites and setup performed: the temporary test file below was added as
  `packages/swarm-coordination-registry/src/swarm/double_added_repro.rs` and declared in
  `packages/swarm-coordination-registry/src/swarm/mod.rs` with
  `#[cfg(test)] mod double_added_repro;`. Both changes were reverted after the runs; they are not
  part of any commit.

## Symptom and Hypothesis

- Symptom (read from the code while writing the specification of
  [registry-peerless-removal-loses-announced-peer](../3290-registry-peerless-removal-loses-announced-peer/ISSUE.md)):
  `swarm_coordination_registry_torrents_total` can be one too high per collision.
- Hypothesis: in `Registry::handle_announcement` two first announces for the same new torrent can
  both see no swarm; `get_or_insert` keeps one swarm, but both announces send `Event::TorrentAdded`.
- Outcome: **Reproduced**. The wrong outcome (more `TorrentAdded` events than swarms, and the gauge
  above the number of swarms) was observed with real threads (V1). A *held* interleaving was not
  possible (see V2). It was not attempted on a running tracker: the window between two in-process
  operations cannot be held from outside the process.

## Temporary Test Code

Verbatim, as it was run:

```rust
//! Temporary reproduction (not committed): two first announces both send TorrentAdded.
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

use futures::future::{self, BoxFuture};
use torrust_info_hash::InfoHash;
use torrust_metrics::label::LabelSet;
use torrust_metrics::metric_name;
use torrust_tracker_events::sender::{SendError, Sender};
use torrust_tracker_primitives::peer::fixture::PeerBuilder;

use crate::CurrentClock;
use crate::event::Event;
use crate::statistics::event::handler::handle_event;
use crate::statistics::repository::Repository;
use crate::swarm::registry::Registry;

#[derive(Default)]
struct RecordingSender {
    events: Mutex<Vec<Event>>,
}

impl Sender for RecordingSender {
    type Event = Event;

    fn send(&self, event: Event) -> BoxFuture<'static, Option<Result<usize, SendError<Event>>>> {
        self.events.lock().unwrap().push(event);
        Box::pin(future::ready(Some(Ok(1))))
    }
}

async fn torrents_gauge(events: &[Event]) -> f64 {
    use torrust_clock::clock::Time;
    let repo = Arc::new(Repository::new());
    for event in events {
        handle_event(event.clone(), &repo, CurrentClock::now()).await;
    }
    repo.read_metrics(|m| {
        m.metric_collection()
            .get_gauge_value(&metric_name!("swarm_coordination_registry_torrents_total"), &LabelSet::default())
    })
    .await
    .unwrap()
    .value()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn stress_double_first_announce() {
    const TORRENTS: u32 = 5000;
    const ANNOUNCERS: usize = 4;
    const ROUNDS: u32 = 4;

    let mut double = 0u32;
    let mut gauge_over = 0.0;

    for _ in 0..ROUNDS {
        let sender = Arc::new(RecordingSender::default());
        let registry = Arc::new(Registry::new(Some(sender.clone())));
        let hashes: Vec<InfoHash> = (0..TORRENTS)
            .map(|i| {
                let mut b = [0u8; 20];
                b[..4].copy_from_slice(&i.to_be_bytes());
                InfoHash::from(b)
            })
            .collect();
        let barrier = Arc::new(tokio::sync::Barrier::new(ANNOUNCERS));
        let mut tasks = Vec::new();
        for a in 0..ANNOUNCERS {
            let registry = registry.clone();
            let hashes = hashes.clone();
            let barrier = barrier.clone();
            tasks.push(tokio::spawn(async move {
                let peer = PeerBuilder::leecher()
                    .with_peer_addr(&SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, u8::try_from(a + 1).unwrap())), 8080))
                    .build();
                barrier.wait().await;
                for h in &hashes {
                    registry.handle_announcement(h, &peer, None).await;
                }
            }));
        }
        for t in tasks {
            t.await.unwrap();
        }
        let events = sender.events.lock().unwrap().clone();
        let added = events.iter().filter(|e| matches!(e, Event::TorrentAdded { .. })).count();
        let swarms = registry.len();
        double += u32::try_from(added - swarms).unwrap();
        gauge_over += torrents_gauge(&events).await - swarms as f64;
    }
    println!("torrents: {}, extra TorrentAdded: {double}, torrents_total above real swarms: {gauge_over}", TORRENTS * ROUNDS);
}
```

## Verification Processes

### V1 - Real threads: more `TorrentAdded` events than swarms

- Goal: observe the wrong outcome without help.
- Initial state: `torrust/develop` at `9461d90fe` plus the temporary test.
- Status: `DONE`

#### Steps Performed

1. `cargo test -p torrust-tracker-swarm-coordination-registry stress_double -- --nocapture`
   (stable Rust toolchain), four runs one after the other.

Each run makes 5 000 new torrents four times (20 000 torrents). Four tasks on an 8-thread runtime
wait on a barrier and then announce a different peer to every torrent, in the same order, so the
first announces for one torrent collide. The test counts `TorrentAdded` events against the swarms
the registry holds, and replays the events into the statistics repository to read
`swarm_coordination_registry_torrents_total`.

#### Observed Result

```text
torrents: 20000, extra TorrentAdded: 2, torrents_total above real swarms: 2
torrents: 20000, extra TorrentAdded: 0, torrents_total above real swarms: 0
torrents: 20000, extra TorrentAdded: 2, torrents_total above real swarms: 2
torrents: 20000, extra TorrentAdded: 1, torrents_total above real swarms: 1
```

#### Conclusion

Reproduced. Three of four runs had at least one torrent with two `TorrentAdded` events and one
swarm, and every extra event is one unit of gauge error. The load is built to make announces
collide; the numbers show that the ordering happens with real threads, not how often it happens in
production.

### V2 - Held interleaving is not possible at the registry boundary

- Goal: find a deterministic order of two announces on a current-thread runtime.
- Status: `DONE` (not possible)

The window is between `self.swarms.get(info_hash)` and `self.swarms.get_or_insert(...)`. Both are
synchronous and no `.await` lies between them, so on a current-thread runtime the second announce
cannot run inside the window; the first sends its event after `get_or_insert` and the second
then finds the swarm. The `TorrentAdded` is sent after the insert, so a custom `Sender` cannot
hold the window either. A maintained deterministic test needs a seam in the code (see the
regression test strategy of the specification).

### V3 - Final like-for-like recheck after the fix

- Status: `TODO` (scenario M2)

### V4 - Normal first announce on a running tracker after the fix

- Status: `TODO` (scenario M3)

## Failures and Follow-up

- None. The test compiled and ran at the first attempt; one of four runs saw no collision, which is
  expected for a short window.

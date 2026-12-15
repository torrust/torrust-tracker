---
doc-type: manual-verification-evidence
issue-spec: docs/issues/open/3290-registry-peerless-removal-loses-announced-peer/ISSUE.md
last-updated-utc: "2026-12-15 07:53"
---

# Manual Verification Evidence

## Purpose

Record the reproduction of the bug made while the specification was drafted, and later the
recheck after the fix. Everything here was run; nothing is estimated.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-14, about 16:28 to 16:30
- Artifact under test: `torrust-tracker-swarm-coordination-registry`, `develop` at `290f4d594`,
  the package's unit-test binary
- Operating system / environment: Linux 7.0.0-48-generic, 32 logical CPUs
- Toolchain: stable Rust toolchain, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`;
  `tokio` 1.54.1, `crossbeam-skiplist` 0.1.3 (from `Cargo.lock`)
- Prerequisites and setup performed: the temporary test file below was added as
  `packages/swarm-coordination-registry/src/swarm/race_repro.rs` and declared in
  `packages/swarm-coordination-registry/src/swarm/mod.rs` with `#[cfg(test)] mod race_repro;`.
  Both changes were reverted after the runs; they are not part of any commit.

## Symptom and Hypothesis

- Symptom (suspected in the review of PR #3267): after a peerless swarm is removed while a peer
  announces to it, the peer is gone and `swarm_coordination_registry_peer_connections_total` is
  one too high.
- Hypothesis: `Registry::remove_peerless_torrents` checks the swarm under its lock but removes it
  from the map after releasing the lock, and `Registry::handle_announcement` adds a peer to a swarm
  entry it took from the map earlier without checking that the entry is still in the map.
- Outcome: **Reproduced**. The wrong outcome itself was observed at the registry boundary (V1) and
  with real threads (V2). It was not attempted on a running tracker: the window between two
  in-process operations cannot be held from outside the process.

## Temporary Test Code

Verbatim, as it was run:

```rust
//! Temporary reproduction (not committed): peerless-swarm removal races with an announce.
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

use futures::future::{self, BoxFuture};
use torrust_info_hash::InfoHash;
use torrust_metrics::label::LabelValue;
use torrust_metrics::{label_name, metric_name};
use torrust_tracker_events::sender::{SendError, Sender};
use torrust_tracker_primitives::TrackerPolicy;
use torrust_tracker_primitives::peer::fixture::PeerBuilder;

use crate::CurrentClock;
use crate::event::Event;
use crate::statistics::event::handler::handle_event;
use crate::statistics::repository::Repository;
use crate::swarm::registry::Registry;
use crate::tests::sample_info_hash;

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

fn policy() -> TrackerPolicy {
    TrackerPolicy {
        remove_peerless_torrents: true,
        ..Default::default()
    }
}

async fn leecher_gauge(events: &[Event]) -> f64 {
    use torrust_clock::clock::Time;

    let repo = Arc::new(Repository::new());
    for event in events {
        handle_event(event.clone(), &repo, CurrentClock::now()).await;
    }
    let label_set = (label_name!("peer_role"), LabelValue::new("leecher")).into();
    repo.read_metrics(|m| {
        m.metric_collection()
            .get_gauge_value(&metric_name!("swarm_coordination_registry_peer_connections_total"), &label_set)
    })
    .await
    .unwrap()
    .value()
}

/// Controlled interleaving on a single-threaded runtime. The test holds the
/// swarm lock, queues the cleanup and then the announce on it (the tokio
/// mutex is FIFO), and releases it.
#[tokio::test]
async fn announce_racing_with_peerless_removal_loses_the_peer() {
    let info_hash = sample_info_hash();
    let sender = Arc::new(RecordingSender::default());
    let registry = Arc::new(Registry::new(Some(sender.clone())));

    // A swarm that exists but is empty: one peer announces and then expires.
    let old_peer = PeerBuilder::leecher().build();
    registry.handle_announcement(&info_hash, &old_peer, None).await;
    registry
        .remove_inactive_peers(old_peer.updated + std::time::Duration::from_secs(1))
        .await;

    let handle = registry.get(&info_hash).unwrap();
    let guard = handle.lock().await;

    let cleanup = tokio::spawn({
        let registry = registry.clone();
        async move { registry.remove_peerless_torrents(&policy()).await }
    });
    for _ in 0..10 {
        tokio::task::yield_now().await; // cleanup now waits for the swarm lock
    }

    let new_peer = PeerBuilder::leecher()
        .with_peer_addr(&SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, 2)), 8080))
        .build();
    let announce = tokio::spawn({
        let registry = registry.clone();
        async move { registry.handle_announcement(&info_hash, &new_peer, None).await }
    });
    for _ in 0..10 {
        tokio::task::yield_now().await; // announce holds the map entry and waits for the lock
    }

    drop(guard);

    assert_eq!(cleanup.await.unwrap(), 1);
    announce.await.unwrap();

    let events = sender.events.lock().unwrap().clone();
    println!("events:");
    for event in &events {
        println!("  {}", format!("{event:?}").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect::<String>());
    }
    println!("registry.get(info_hash).is_some(): {}", registry.get(&info_hash).is_some());
    println!("registry.get_swarm_peers(): {}", registry.get_swarm_peers(&info_hash, 74).await.len());
    println!("peers in the orphaned swarm: {}", handle.lock().await.len());
    println!("peer_connections_total{{peer_role=leecher}}: {}", leecher_gauge(&events).await);

    // What a correct registry would guarantee: the announced peer is in the registry.
    assert_eq!(registry.get_swarm_peers(&info_hash, 74).await.len(), 1, "the announced peer was lost");
}

/// No controlled interleaving: real threads, many empty swarms, cleanup and
/// announces at the same time. Counts how often the peer is lost.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn stress_announces_racing_with_peerless_removal() {
    const SWARMS: u32 = 2000;
    const ROUNDS: u32 = 20;

    let mut lost = 0u32;
    let mut gauge_drift = 0.0;

    for _ in 0..ROUNDS {
        let sender = Arc::new(RecordingSender::default());
        let registry = Arc::new(Registry::new(Some(sender.clone())));
        let old_peer = PeerBuilder::leecher().build();

        let info_hashes: Vec<InfoHash> = (0..SWARMS)
            .map(|i| {
                let mut bytes = [0u8; 20];
                bytes[..4].copy_from_slice(&i.to_be_bytes());
                InfoHash::from(bytes)
            })
            .collect();

        for info_hash in &info_hashes {
            registry.handle_announcement(info_hash, &old_peer, None).await;
        }
        registry
            .remove_inactive_peers(old_peer.updated + std::time::Duration::from_secs(1))
            .await;

        let new_peer = PeerBuilder::leecher()
            .with_peer_addr(&SocketAddr::new(IpAddr::V4(Ipv4Addr::new(126, 0, 0, 2)), 8080))
            .build();

        let cleanup = tokio::spawn({
            let registry = registry.clone();
            async move { registry.remove_peerless_torrents(&policy()).await }
        });
        let mut announces = Vec::new();
        for chunk in info_hashes.chunks(250) {
            let registry = registry.clone();
            let chunk = chunk.to_vec();
            announces.push(tokio::spawn(async move {
                for info_hash in &chunk {
                    registry.handle_announcement(info_hash, &new_peer, None).await;
                }
            }));
        }
        cleanup.await.unwrap();
        for a in announces {
            a.await.unwrap();
        }

        // Every swarm got one announce, so every swarm must hold one peer.
        let mut peers_in_registry = 0u32;
        for info_hash in &info_hashes {
            peers_in_registry += u32::try_from(registry.get_swarm_peers(info_hash, 74).await.len()).unwrap();
        }
        lost += SWARMS - peers_in_registry;

        let events = sender.events.lock().unwrap().clone();
        gauge_drift += leecher_gauge(&events).await - f64::from(peers_in_registry);
    }

    println!("announces: {}, peers lost: {lost}, gauge above real peers: {gauge_drift}", SWARMS * ROUNDS);
}
```

## Verification Processes

### V1 - Held interleaving loses the peer and leaves the gauge too high

- Goal: observe the wrong outcome with a controlled order of the two operations.
- Initial state: `develop` at `290f4d594` plus the temporary test.
- Status: `DONE`

#### Steps Performed

1. `cargo test -p torrust-tracker-swarm-coordination-registry race_repro -- --nocapture --test-threads=1`
   (stable Rust toolchain).

#### Observed Result

The event lines are cut at 60 characters by the test's own print.

```text
running 2 tests
test swarm::race_repro::announce_racing_with_peerless_removal_loses_the_peer ... events:
  TorrentAdded { info_hash: InfoHash([59, 36, 85, 4, 207, 95,
  PeerAdded { info_hash: InfoHash([59, 36, 85, 4, 207, 95, 17,
  PeerRemoved { info_hash: InfoHash([59, 36, 85, 4, 207, 95, 1
  TorrentRemoved { info_hash: InfoHash([59, 36, 85, 4, 207, 95
  PeerAdded { info_hash: InfoHash([59, 36, 85, 4, 207, 95, 17,
registry.get(info_hash).is_some(): false
registry.get_swarm_peers(): 0
peers in the orphaned swarm: 1
peer_connections_total{peer_role=leecher}: 1

thread 'swarm::race_repro::announce_racing_with_peerless_removal_loses_the_peer' (742968) panicked at packages/swarm-coordination-registry/src/swarm/race_repro.rs:112:5:
assertion `left == right` failed: the announced peer was lost
  left: 0
 right: 1
```

#### Conclusion

Reproduced. The first three events are the setup (a peer announces and expires). Then the cleanup
removes the swarm (`TorrentRemoved`) and the announce adds its peer to the swarm that is no longer
in the map (`PeerAdded`). No `PeerRemoved` follows. The registry has no swarm and no peer for the
torrent, the peer sits in a swarm nobody can reach, and the gauge built from the events says one
leecher.

### V2 - Stress test with real threads, no held interleaving

- Goal: see whether the ordering happens without help.
- Initial state: as V1.
- Status: `DONE`

#### Steps Performed

1. The run of V1 also ran the stress test (first line below).
2. `cargo test -p torrust-tracker-swarm-coordination-registry stress_announces -- --nocapture`,
   three times, one after the other (stable Rust toolchain).

#### Observed Result

```text
announces: 40000, peers lost: 7, gauge above real peers: 7
announces: 40000, peers lost: 18, gauge above real peers: 18
announces: 40000, peers lost: 13, gauge above real peers: 13
announces: 40000, peers lost: 10, gauge above real peers: 10
```

#### Conclusion

Reproduced. Each round makes 2 000 empty swarms and runs the cleanup while eight tasks announce one
peer to each swarm. Every lost peer is also one unit of gauge error. The load is built to make the
two operations collide; the numbers show that the ordering happens with real threads, not how
often it happens in production.

### V3 - Fix options tried as prototypes

- Goal: find out which fix options make V1 and V2 pass, to recommend one in the specification.
- Initial state: as V1, with a temporary change to `registry.rs` for each option. The changes were
  reverted; `git status --short` printed nothing after the revert.
- Status: `DONE`

#### Steps Performed

1. Option A only (the cleanup keeps the swarm lock until the entry is removed), then
   `cargo test -p torrust-tracker-swarm-coordination-registry race_repro -- --nocapture --test-threads=1`.
2. Option B (A, and the announce re-checks `Entry::is_removed` after it locked the swarm and starts
   again), then the same command three times, then
   `cargo test -p torrust-tracker-swarm-coordination-registry`.

The prototype of option B, verbatim (the indentation of the loop body was not fixed):

```diff
@@ -51,6 +51,7 @@ impl Registry {
         peer: &peer::Peer,
         opt_persistent_torrent: Option<NumberOfDownloads>,
     ) {
+        loop {
         let swarm_handle = match self.swarms.get(info_hash) {
             None => {
                 let number_of_downloads = opt_persistent_torrent.unwrap_or_default();
@@ -74,7 +75,15 @@ impl Registry {
             Some(existing_swarm_handle) => existing_swarm_handle,
         };
 
-        swarm_handle.value().lock().await.handle_announcement(peer).await;
+        let mut swarm = swarm_handle.value().lock().await;
+
+        if swarm_handle.is_removed() {
+            continue;
+        }
+
+        swarm.handle_announcement(peer).await;
+        break;
+        }
     }
 
     /// Inserts a new swarm. Only used for testing purposes.
@@ -285,7 +294,9 @@ impl Registry {
         let mut peerless_torrents_removed = 0;
 
         for swarm_handle in &self.swarms {
-            if swarm_handle.value().lock().await.meets_retaining_policy(policy) {
+            let swarm = swarm_handle.value().lock().await;
+
+            if swarm.meets_retaining_policy(policy) {
                 continue;
             }
 
@@ -293,6 +304,8 @@ impl Registry {
 
             swarm_handle.remove();
 
+            drop(swarm);
+
             peerless_torrents_removed += 1;
 
             if let Some(event_sender) = self.event_sender.as_deref() {
```

#### Observed Result

Option A only:

```text
registry.get_swarm_peers(): 0
peer_connections_total{peer_role=leecher}: 1
assertion `left == right` failed: the announced peer was lost
test swarm::race_repro::stress_announces_racing_with_peerless_removal ... announces: 40000, peers lost: 6, gauge above real peers: 6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 111 filtered out; finished in 0.15s
```

Option B (the three runs printed the same; one is shown), then the whole package:

```text
  TorrentAdded { info_hash: InfoHash([59, 36, 85, 4, 207, 95,
  PeerAdded { info_hash: InfoHash([59, 36, 85, 4, 207, 95, 17,
  PeerRemoved { info_hash: InfoHash([59, 36, 85, 4, 207, 95, 1
  TorrentRemoved { info_hash: InfoHash([59, 36, 85, 4, 207, 95
  TorrentAdded { info_hash: InfoHash([59, 36, 85, 4, 207, 95,
  PeerAdded { info_hash: InfoHash([59, 36, 85, 4, 207, 95, 17,
registry.get_swarm_peers(): 1
peer_connections_total{peer_role=leecher}: 1
test swarm::race_repro::stress_announces_racing_with_peerless_removal ... announces: 40000, peers lost: 0, gauge above real peers: 0
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 111 filtered out; finished in 0.15s

test result: ok. 113 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.02s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

#### Conclusion

Removing under the lock alone does not fix it: the announce that already holds the entry still
adds its peer after the removal. With the re-check the announce creates a new swarm
(`TorrentAdded`), the peer is in the registry and the gauge is right; the stress test loses no
peer. This is a prototype, not the fix: it has no maintained test and was not reviewed.

### V4 - Final like-for-like recheck after the fix

- Status: `TODO` (task T5, scenario M2)

### V5 - Cleanup on a running tracker after the fix

- Status: `TODO` (scenario M3)

## Failures and Follow-up

- The first compile of the temporary test failed because the metric-name constant is private to
  the `statistics` module; the test uses the literal name instead. No other failure.

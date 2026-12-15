---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - "issue #1449"
    - "issue #1571"
    - docs/adrs/20261021184946_order_shutdown_by_event_flow_and_drain_event_listeners.md
    - packages/events/src/broadcaster.rs
    - packages/http-core/src/statistics/event/listener.rs
    - packages/swarm-coordination-registry/src/statistics/event/listener.rs
    - packages/tracker-core/src/statistics/event/listener.rs
    - packages/udp-core/src/statistics/event/listener.rs
    - packages/udp-server/src/statistics/event/listener.rs
---

<!-- skill-link: create-adr -->

# Accept Losing Statistics Events Under High Load

## Scope

Repository-level decision, so it belongs in `docs/adrs/`. The statistics listeners of five packages
(`http-core`, `udp-core`, `udp-server`, `swarm-coordination-registry` and `tracker-core`) share the
event channel of `packages/events` and the same reaction to lost events.

## Description

The tracker builds most of its metrics from domain events. Services publish events on a Tokio
broadcast channel, and statistics listeners read them and update the metrics. The channel holds a
fixed number of events (`CHANNEL_CAPACITY`, 65,536). When a listener falls further behind than that,
Tokio overwrites the oldest events and the listener's next read returns `RecvError::Lagged(n)`: `n`
events are lost for that listener, and nothing can replay them.

Until April 2025 that error stopped the listener, so on the demo tracker the statistics stopped
working after a while (issue [#1449](https://github.com/torrust/torrust-tracker/issues/1449)). Commit
`6fdbc47d2` (2025-04-14) made the listeners log a warning and continue, and called this "a temporary
solution", because the issue then asked for exact metrics.

On 2025-05-05 josecelano and da2ce7 decided in a meeting to keep that behavior. The decision was
recorded only in a
[comment on issue #1449](https://github.com/torrust/torrust-tracker/issues/1449#issuecomment-2851485982),
which speaks of requests missing from counters. It does not mention gauges, where the effect is
different: a counter that missed events is too low by that number, while a gauge that is
incremented and decremented by events can be too high or too low, and later events do not correct it.

The question came back in December 2026, in the review of the draft specification for BEP 21 partial
seeds (pull request [#3267](https://github.com/torrust/torrust-tracker/pull/3267)), which proposes
another gauge built from events. On 2026-12-15, in the working session on that specification,
josecelano confirmed that the decision covers gauges too and asked for this ADR. Later the same day,
in the session that wrote this ADR, he confirmed that it also covers the persisted download totals.

## Agreement

**Losing some statistics events when the tracker is under high load is acceptable.**

1. A statistics listener that receives `RecvError::Lagged(n)` logs a warning with the number of lost
   events and continues with the oldest event still in the channel. It does not stop, and nothing
   replays or compensates for the lost events. This is the intended behavior, no longer a temporary
   solution.
2. This applies to every metric built from events, counters and gauges. A gauge such as
   `swarm_coordination_registry_peer_connections_total` can stay wrong until the tracker restarts.
   No reconciliation with the real state is required.
3. It also applies to the persisted download totals. With `persistent_torrent_completed_stat`
   enabled, a listener in `tracker-core` writes completed downloads to the database, and it handles
   lag in the same way. Here a lost event has a longer effect: the stored total stays too low after a
   restart too, and the stored total of a torrent is where the `downloaded` value sent to clients
   starts from. These totals are still statistics, so the loss is accepted.

The reasons:

- Metrics are statistical. Operators use them to check that the tracker runs fine, to tune its
  configuration and to size servers. They are not used for anything that must be exact.
- A tracker that loses events is overloaded, and it then has bigger problems, such as request
  timeouts.
- Even private indexes, which need more from the metrics, would accept some requests missing from the
  counters while the tracker is overloaded.
- Under high load many things can go wrong, and making the metrics exact in that state would be
  hard. It is not worth the effort for metrics that are not critical, and nobody asks for it. It is
  better to keep the tracker out of that state, with a larger server or a larger channel, than to
  compensate for lost events.

### Reopening Trigger

Evidence that some of these metrics are critical and must be exact, for example a user who needs
exact download totals. The discussion is then reopened and this ADR is amended or superseded.

### Not Covered

- **Listeners that are not statistics.** The UDP banning listener
  (`packages/udp-server/src/banning/event/listener.rs`) also continues after a lag, but there a lost
  event is a connection ID error that does not count towards a ban.
- **Events that are never sent or sent twice.** Those are bugs in the producers, at any load, for
  example issues
  [#3290](https://github.com/torrust/torrust-tracker/issues/3290) and
  [#3293](https://github.com/torrust/torrust-tracker/issues/3293).
- **Events left in the queue at shutdown.** See the
  [shutdown order ADR](20261021184946_order_shutdown_by_event_flow_and_drain_event_listeners.md).

### Alternatives Considered

- **An unbounded crossbeam channel.** Not adopted. The 2025 decision keeps it as the option to take
  if a performance problem appears.
- **An `mpsc` channel only for the metrics, next to the broadcast channel.** Proposed in issue #1449
  for exact metrics. Its stated costs were slower request processing, because a request could wait
  for the metrics, and a second channel to maintain. The broadcast channel stays because it lets
  third-party users of the crates register their own listeners.
- **A larger channel.** Used as mitigation, not as a guarantee: the capacity went from 1,024 to
  32,768 (commit `ed8acac48`, issue #1449) and then to 65,536 (issue
  [#1571](https://github.com/torrust/torrust-tracker/issues/1571)). A larger channel absorbs longer
  peaks, but a listener that stays slower than its producers still lags.
- **Reconcile the gauges with the real state, for example periodically.** Not required, for the
  reasons above.

## Consequences

- Positive: a request never waits for a slow statistics listener, and the number of events a channel
  holds is bounded.
- Positive: the statistics keep working after a lag.
- Positive: a new metric can be built from events without protection against lost events.
- Negative: after a lag, the metrics of that listener are imprecise until the restart. A gauge can
  show peers that left, or a negative value.
- Negative: with persisted download totals, a lost event is never recovered: the total in the
  database and the `downloaded` value clients see stay too low.
- Negative: the only sign of the loss is the warning in the log (`... lagged by N events`). No metric
  counts lost events. An operator who sees the warning often should read it as a sign of overload: on
  the demo tracker it still appeared at peaks with 65,536 events, and stopped when the server was made
  larger ([issue #1571](https://github.com/torrust/torrust-tracker/issues/1571#issuecomment-2984519629)).
- Each listener lags on its own, so after a lag two listeners of the same events can disagree. The
  2025 comment expected one listener per channel, and extra ones only from third-party users of the
  crates. Today the swarm channel has up to three and the UDP server channel up to two.
- Code that needs exact values must not read them from these metrics.

## Affected Code

- [`packages/events/src/broadcaster.rs`](../../packages/events/src/broadcaster.rs): `CHANNEL_CAPACITY`.
- The statistics listeners, where `RecvError::Lagged` is handled:
  - [`packages/http-core/src/statistics/event/listener.rs`](../../packages/http-core/src/statistics/event/listener.rs)
  - [`packages/swarm-coordination-registry/src/statistics/event/listener.rs`](../../packages/swarm-coordination-registry/src/statistics/event/listener.rs)
  - [`packages/tracker-core/src/statistics/event/listener.rs`](../../packages/tracker-core/src/statistics/event/listener.rs)
  - [`packages/udp-core/src/statistics/event/listener.rs`](../../packages/udp-core/src/statistics/event/listener.rs)
  - [`packages/udp-server/src/statistics/event/listener.rs`](../../packages/udp-server/src/statistics/event/listener.rs)

## Date

2026-12-15

The decision dates from 2025-05-05 and was extended to gauges and to the persisted download totals
on 2026-12-15.

## References

- Issue [#1449](https://github.com/torrust/torrust-tracker/issues/1449), "Overhaul stats: Handle
  lagging in event listeners channels", and the
  [comment with the decision](https://github.com/torrust/torrust-tracker/issues/1449#issuecomment-2851485982)
- Commit `6fdbc47d2`, "fix: [#1449] don't stop stats listeners when lagged"
- Issue [#1571](https://github.com/torrust/torrust-tracker/issues/1571), the increase to 65,536
- Pull request [#3267](https://github.com/torrust/torrust-tracker/pull/3267), the draft
  specification for BEP 21 partial seeds
- [Shutdown order ADR](20261021184946_order_shutdown_by_event_flow_and_drain_event_listeners.md)
- [Tokio broadcast channel: lagging](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html#lagging)

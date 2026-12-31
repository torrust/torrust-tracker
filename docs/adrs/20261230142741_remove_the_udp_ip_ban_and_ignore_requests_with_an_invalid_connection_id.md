---
semantic-links:
  skill-links:
    - create-adr
  related-artifacts:
    - "issue #3295"
    - "issue #2411"
    - "issue #1096"
    - packages/udp-core/docs/adrs/20260829204258_use_exact_ip_counters_for_udp_banning.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - docs/adrs/20260727180000_shared_services_across_tracker_instances.md
    - docs/adrs/20261021184946_order_shutdown_by_event_flow_and_drain_event_listeners.md
    - docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md
---

<!-- skill-link: create-adr -->

# Remove the UDP IP Ban and Ignore Requests with an Invalid Connection ID

## Scope

Repository-level decision, so it belongs in `docs/adrs/`. It removes a service of `udp-core`, a
listener and a check of `udp-server`, two keys of `configuration` and a job of the application, and
it changes what a UDP client receives.

Issue [#3295](https://github.com/torrust/torrust-tracker/issues/3295) implements this decision.
Until its implementation is merged, the code still has the ban and still sends the error reply.

## Description

### What the ban did

The UDP tracker counted, for each source IP, the announce and scrape requests with an invalid
connection ID. With the default configuration (`connection_id_validation = "strict"`,
`max_connection_id_errors_per_ip = 10`) an IP was banned once its counter passed 10. A listener
updated the counter after the error event of each request, with no order against the next request,
so the ban could start later than the 11th request. The receive loop then dropped every datagram
from a banned IP before parsing, `connect` included, on every UDP listener. A ban
ended only when a job cleared all counters (`ip_bans_reset_interval_in_secs`, default 86400, minimum 3600).

It was added for issue [#1096](https://github.com/torrust/torrust-tracker/issues/1096) (December
2024): clients on the demo tracker did not send the connection ID they had received, made many
requests, and each request wrote an `ERROR` log record, which hurt performance.

### Why it is a problem

The connection ID is the only proof that the source address of a UDP datagram is real (BEP 15). A
request with an invalid ID is therefore the request whose source address is not proven, and the ban
counted exactly those requests against that address.

- **A third party can be locked out.** A sender that can forge source addresses bans any address
  with 11 small datagrams. Reproduced on a local tracker built from `634d859f6`, with a loopback
  alias standing for the forged source: the victim's `connect` was answered; 11 scrapes with an
  invalid ID, the victim's IP and another port each got an error reply; the 12th and 13th were
  dropped; the victim's next `connect` got no reply. The victim never sent an invalid ID. First
  observed by `da2ce7` in a
  [comment on PR #3236](https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7631029067).
- **It does not stop that sender**, who writes a different source address on each datagram.
- **Its state is unbounded.** The counter map kept one entry per source IP until the reset, so the
  same sender could grow it without limit.
- **Clients behind one public address share one counter**, so one broken client bans all of them.
- **The error reply reflects traffic.** A 36-byte scrape with an invalid ID got a 68-byte error
  reply, sent to an address that nothing had proven. The ban was the only thing that stopped those
  replies. In the reproduction it stopped them after the 11th, but the code guaranteed no exact
  number: the request path published the error event and then sent the reply, and a listener
  updated the counter on its own, before or after that reply and with no order against the next
  request.

The condition for the lockout is a network that lets forged source addresses out. The tracker cannot
know whether the networks of its senders filter them.

These are cases A8, A12 and A13 of the abuse inventory of EPIC
[#2411](https://github.com/torrust/torrust-tracker/issues/2411).

### What other trackers do

None of the five implementations that were read (opentracker, aquatic, chihaya, bittorrent-tracker,
ExTracker) bans or rate-limits a source IP for invalid connection IDs. BEP 15 says the tracker
"ignores the request if it doesn't match". aquatic and bittorrent-tracker send no reply;
opentracker, chihaya and ExTracker reply with an error. The commits read and the limits of that
review are in `research-other-trackers.md`, in the folder of the specification of issue #3295.

## Agreement

The original purpose stands: a broken client must not hurt the tracker. It is reached by making a
request with an invalid connection ID cheap to refuse, not by punishing its source address.

### 1. The ban is removed completely

The ban service, its counters, its event listener, its cleanup job, its two settings and the
`UdpRequestBanned` event are removed, with the code that updates the two ban metrics. The tracker
keeps no state per source address for invalid connection IDs.

### 2. A request with an invalid connection ID gets no reply

Under `connection_id_validation = "strict"`, an announce or scrape that the parser accepts and that
has an invalid connection ID is ignored without a reply, as BEP 15 says. This path then sends nothing
to an unproven address, and it is the cheapest one.

Two limits:

- **Only requests that the parser accepts.** The connection ID is checked after parsing. A datagram
  that the parser refuses keeps its error reply; whether it should is case A10 of EPIC #2411 and is
  decided there.
- **Only under `strict`.** `disabled` keeps its meaning: the tracker accepts any connection ID, so it
  processes and answers the request, and still counts the error.

### 3. The request is logged at `debug`

The log line of such a request moves from `WARN` to `debug`, as
[Choose the log level of a request by who has to act](20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md)
decides in its rule 3. The error counters still count these requests, with the limits that "The
statistics" below names.

### 4. The two configuration keys are removed

`max_connection_id_errors_per_ip` and `ip_bans_reset_interval_in_secs` leave the v3 schema. A
configuration file that still has one of them is rejected with an error that names it. This is a
breaking change, accepted for 4.0.0. The frozen v2 schema keeps its key.

### 5. The statistics

- **The four ban statistics of API v1 stay, always `0`.** They are the `/stats` fields
  `udp_requests_banned` and `udp_banned_ips_total` and the `/metrics` families
  `udp_tracker_server_requests_banned_total` and `udp_tracker_server_ips_banned_total`. Both
  endpoints are part of API v1, so removing a field would break it. They keep their names and types
  in JSON and in Prometheus text; their help text says that the UDP IP ban was removed, that the
  value is therefore always `0`, and that the field is removed in API v2.
- **Each `/metrics` family has one sample, without labels.** The banned-requests counter had one
  series for each listener and client address family that had a dropped datagram, with the labels
  of the connection; the banned-IPs gauge never had labels. A series existed only after its first
  dropped datagram, so a tracker that had banned nothing reported none. Now nothing is dropped, and
  each family reports a single `0` without labels, set at start-up. A query that selects the counter
  by a label returns no series, as it did before on a tracker without bans; the sum over the family
  is `0`. For a client that selects the counter by a label this is a breaking change of API v1, the
  only one that this decision leaves, accepted for 4.0.0. Zero samples for every earlier label combination are not kept: the client-side labels
  cannot be listed in advance, and the family goes away in API v2.
- **The error counters do not change.** `udp_tracker_server_errors_total` still counts an invalid
  connection ID in an announce and in a scrape, by request kind.
  `udp_tracker_server_connection_id_errors_total` still counts it in an announce only, because its
  labels are the client software, read from the peer ID, which a scrape does not have.
- **What the error counters do not show.** `udp_tracker_server_errors_total` has no label for the
  reason, so it does not separate an invalid connection ID from another error of the same request
  kind. For an announce the second counter gives the number. For a scrape no counter does: only the
  `debug` log line names the reason. A listener with `tracker_usage_statistics = false` counts
  nothing. A counter by reason belongs to the work on refusal counters.
- **The response counters no longer count these requests.** No reply is sent, so no
  `UdpResponseSent` event is published: `udp_tracker_server_responses_sent_total` (label
  `result="error"`) and the `/stats` fields `udp4_responses` and `udp6_responses` no longer include
  them. The values are right, because they count replies that were sent. The
  difference is the part of `udp_tracker_server_errors_total` that these requests add, which that
  counter does not separate from other errors (see the point above). This is not a forecast of
  the totals: the ban also dropped every datagram of a banned IP, valid requests included, and
  those are answered again, so on a tracker that banned many IPs the response counters can rise.

### 6. Limits on traffic volume are not decided here

The tracker has no rate limit after this change, as before it. The rate-limiting design of EPIC #2411
owns that question. Until it exists, an operator on a network without source-address filtering
limits traffic at the firewall, and the operator documentation says so.

### Ownership of what is removed

- **The ban service** was created once by the UDP core services of the application and shared by
  every UDP listener, the banning listener, the cleanup job and the REST API container. Nothing else
  held it.
- **The banning listener** was an application job, part of the ordered shutdown of
  [Order shutdown by event flow and drain event listeners](20261021184946_order_shutdown_by_event_flow_and_drain_event_listeners.md).
  It only consumed events of the UDP server event bus; no component waited for it apart from the
  shutdown order itself, which keeps its rule for the listeners that are left.
- **The cleanup job** was an application job that only reset the service. Nothing waited for it.
- **The request path** no longer takes the lock of the ban service for each datagram. On an invalid
  connection ID it publishes the error event and returns without sending.

No asynchronous resource is added.

### Two reasons that relied on the ban

- **`connection_id_validation` stays a global setting in this change.**
  [Shared services across tracker instances](20260727180000_shared_services_across_tracker_instances.md)
  and the documentation of the field give the shared ban service as the reason: a policy per
  listener would let one listener's traffic fill the counter that another one enforces. That reason
  no longer exists, and nothing else forces the setting to be global. A follow-up issue moves it to
  each UDP listener before 4.0.0, because that is a breaking configuration change, and records the
  rule behind it in its own ADR.
- **The UDP server event bus stays always on.** It was always on for two consumers: the statistics
  listener, which filters on its own side, and the banning listener. The first reason stands.
  Whether a bus without consumers can be turned off is a separate question, with its own draft issue.

### Alternatives Considered

For the ban, the observation on PR #3236 names three directions. None is taken:

- **Count towards a ban only what a proven address did.** This stops the lockout, but the ban then
  misses its target: the clients of issue #1096 did not send the ID they had received, so their
  requests never prove their address.
- **Bound or decay the counter, or expire each ban after minutes.** The lockout still works: the
  sender only has to repeat 11 small datagrams.
- **Document the property next to the setting, so that an operator can decide.** The ban stays on by
  default and the lockout stays possible. The operator cannot judge the risk well either, because the
  forged datagrams come from other networks, whose filtering the operator does not control.

For the reply:

- **Keep the error reply** (opentracker, chihaya, ExTracker). It helps a client with an expired ID
  recover sooner, but it sends 68 bytes for 36 to an unproven address, and without the ban nothing
  would bound it.

For the configuration keys:

- **Accept and ignore them for one release.** Rejected: a setting that is read and does nothing
  hides from the operator that the protection is gone.

For the statistics:

- **Remove the four ban statistics now.** Rejected: it breaks API v1.
- **Count a response although none is sent**, so that the response counters do not change.
  Rejected: an event is an objective fact
  ([Events are objective facts](20260727000000_events_are_objective_facts.md)), and no reply was sent.
- **Add a counter of ignored requests.** Not now: it would repeat part of the error counter, and
  the work on refusal counters and case A10 will know all the cases that get no reply.

### Consequences

Positive:

- An address cannot be locked out by traffic it did not send.
- A request with an invalid connection ID sends nothing to an unproven address.
- The tracker keeps no state for such requests, and the request path loses a lock.
- Less code: a service, a listener, a job, an event and two settings.

Negative:

- **Broken clients are no longer cut off.** Each of their requests is still received, parsed and
  checked: one decryption and three server events (received, accepted, error). The share of UDP
  traffic that the ban dropped on the demo tracker was not measured. If more requests reach the
  parser, an operator sizes the server for it; the answer of the tracker to volume is the
  rate-limiting design, not a penalty per address.
- **A client with an expired connection ID gets silence instead of an error.** A client that relied
  on the error to connect again waits for its timeout first. BEP 15 tells clients to stop using an
  ID one minute after receiving it and to retransmit when no reply comes, so a conforming client is
  not affected while the tracker keeps running.
- **A tracker restart affects conforming clients once.** The key that encrypts the connection IDs is
  random for each process, so every ID issued before the restart is invalid. Those clients wait for
  their timeout before they connect again.
- **Operators lose two settings**, and a configuration file that has them stops the tracker at
  start-up.
- **Dashboards change.** The four ban statistics drop to `0`, so an alert on them never fires
  again, a query that selects the banned-requests counter by a label returns no series, and the
  response counters change: they lose the error replies to an invalid connection ID and gain the
  replies to the valid requests that the ban dropped.

## Superseded Decisions

- [Use Exact IP Counters for UDP Banning](../../packages/udp-core/docs/adrs/20260829204258_use_exact_ip_counters_for_udp_banning.md)
  is superseded: the counters it describes are removed.
- [Tell clients what they can act on and keep failure detail on the server](20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md)
  is partly superseded: its section 6 and the `Connection cookie` and `Banned IP` rows of its table
  of replies. After this decision no case sends "Invalid or expired connection id: send a new
  connect request": `strict` sends nothing, and `disabled` continues with the request. The rest of
  that ADR stands.

The accepted ADRs that only mention the ban as a fact of the code are amended in place when the
implementation removes it.

## Affected Code

At the time of the decision:

- `packages/udp-core/src/services/banning.rs` and `packages/udp-core/src/container.rs`: the ban service.
- `packages/udp-server/src/banning/`: the banning listener.
- `packages/udp-server/src/server/launcher.rs`: the ban check of the receive loop.
- `packages/udp-server/src/handlers/` and `packages/udp-server/src/server/processor.rs`: the reply
  to an invalid connection ID.
- `packages/udp-server/src/statistics/`: the ban metrics and the `UdpRequestBanned` handler.
- `packages/configuration/src/v3_0_0/udp_tracker_server.rs`: the two keys.
- `src/bootstrap/jobs/udp_tracker_server.rs` and `src/app.rs`: the cleanup job and the listener job.

## Date

2026-12-30

## References

- [Issue #3295](https://github.com/torrust/torrust-tracker/issues/3295). Its specification, under
  `docs/issues/`, holds the measurements and the dates of the maintainer's decisions.
- [EPIC #2411](https://github.com/torrust/torrust-tracker/issues/2411), spam and abuse resistance,
  cases A8, A10, A12 and A13.
- [Issue #1096](https://github.com/torrust/torrust-tracker/issues/1096), the original ban.
- [Comment on PR #3236](https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7631029067),
  the observation of the lockout.
- [BEP 15](https://www.bittorrent.org/beps/bep_0015.html), UDP tracker protocol.

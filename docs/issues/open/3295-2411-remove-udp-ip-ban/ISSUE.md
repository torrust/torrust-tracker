---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2411
github-issue: 3295
spec-path: docs/issues/open/3295-2411-remove-udp-ip-ban/ISSUE.md
branch: "3295-remove-udp-ip-ban-adr"
related-pr: 3444
last-updated-utc: "2026-12-30 15:25"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/open/3295-2411-remove-udp-ip-ban/research-other-trackers.md
    - docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md
    - docs/issues/open/144-api-v2-correct-response-codes/EPIC.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md
    - packages/udp-core/docs/adrs/20260829204258_use_exact_ip_counters_for_udp_banning.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - docs/adrs/20260727180000_shared_services_across_tracker_instances.md
    - docs/adrs/20261230142741_remove_the_udp_ip_ban_and_ignore_requests_with_an_invalid_connection_id.md
---

<!-- skill-link: create-issue -->

# Issue #3295 - Remove the UDP IP ban and ignore requests with an invalid connection ID

**Parent EPIC:** #2411 - Spam and Abuse Resistance ([EPIC.md](../2411-spam-and-abuse-resistance/EPIC.md)).

## Goal

Remove the UDP IP-ban feature, because it can be turned against clients that did nothing, and reach
its original purpose (broken clients must not hurt the tracker) by making a request with an invalid
connection ID cheap to refuse. Record the reasons in an ADR.

## Background

### What the ban does

The UDP tracker counts requests with an invalid connection ID per source IP. With the default
configuration (`connection_id_validation = "strict"`, `max_connection_id_errors_per_ip = 10`) the
11th such request bans the IP, or a later one, because a listener updates the counter after the error
event of each request: `packages/udp-server/src/server/launcher.rs` then drops every
datagram from it before parsing, `connect` included, on every UDP listener. A ban ends only when the
`udp_ban_cleanup` job clears all counters (`ip_bans_reset_interval_in_secs`, default 86400,
minimum 3600).

### Why it was added

Issue #1096 (December 2024): clients on the demo tracker did not send the connection ID they had
received, made many requests, and each one wrote an `ERROR` log record, which hurt performance.

### What is wrong with it

Observation by `da2ce7` on PR #3236
(<https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7631029067>), verified against
`torrust/develop` at `634d859f6`:

- The connection ID is the only proof that a UDP source address is real. A request with an invalid
  ID is therefore the request whose source address is not proven, and the ban counts exactly those
  requests against that address (`handle_event` in
  `packages/udp-server/src/banning/event/handler.rs`).
- A sender that can forge source addresses can ban any address with 11 small datagrams. Local
  reproduction on a tracker built from `634d859f6`, with a loopback alias standing for the forged
  source: a victim IP got a normal `connect` reply; 11 bad-ID scrapes with that source IP and
  another port each got an error reply; the 12th and 13th were dropped; the victim's next `connect`
  got no reply; another IP was unaffected. The victim never sent a bad ID.

The analysis for this issue adds:

- The ban does not stop such a sender, who writes a different source address on each datagram.
- The counter map keeps one entry per source IP until the reset, so the same sender can grow it
  without bound (case A8 in EPIC #2411).
- Clients behind one public address share one counter, so one broken client bans all of them.

The observation names three possible directions. This issue takes none of them, and T1 records why:

- Count towards a ban only what a proven address did. This stops the lockout, but the ban then misses
  its target: the clients of issue #1096 did not send the ID they had received, so their requests
  never prove their address.
- Bound or decay the counter, so that a ban from unproven traffic is short. The lockout still works:
  the sender only has to repeat 11 small datagrams (the alternative of D1).
- Document the property next to the setting, so that an operator can decide. The ban stays on by
  default and the lockout stays possible. The operator cannot judge the risk well either, because the
  forged datagrams come from other networks, whose filtering the operator does not control.

The condition for the attack is a network that lets forged source addresses out. The tracker cannot
know whether its network filters them.

### What other trackers do

See [research-other-trackers.md](research-other-trackers.md). None of the five implementations read
bans or rate-limits a source IP for invalid IDs. BEP 15 says the tracker "ignores the request if it
doesn't match"; aquatic does that, while opentracker, chihaya and ExTracker reply with an error.
None was found to write a log line above debug level for each invalid ID, with two limits:
bittorrent-tracker emits a `warning` event, which the program that embeds it may log, and the logging
of ExTracker was checked by search only.

### What an invalid connection ID costs today

Measured on the same local tracker: a 36-byte scrape or a 98-byte announce with an invalid ID gets a
68-byte error reply ("Invalid or expired connection id: send a new connect request"), one `WARN` log
line, and four server events, which the statistics listener handles: `UdpRequestReceived`,
`UdpRequestAccepted` (sent before the ID is checked), `UdpError` and `UdpResponseSent`. Without a reply
(D2) the first three are left. The ban is what stops those replies, after the 11th in this measurement (the code guarantees no exact number, as case A13 of the EPIC says); without it and
with the reply kept, a forged scrape sends the victim almost twice the bytes the sender spent.

## Proposed Design

The maintainer approved this design on 2026-12-15, in the Claude Code session of this issue; the ADR
(T1) records it. D2, D3 and D5 were decided one by one. The progress log says when and where each
decision was given.

| ID  | Decision                                  | Recommendation                                                                                                                                             | Alternatives                                                                                                              |
| --- | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| D1  | The ban                                   | Remove it completely: service, counters, listener, cleanup job, settings and events, and the code that updates its metrics (the metrics stay at `0`, D5).                                                              | Keep it with a per-ban expiry of minutes: the lockout still works and must only be repeated.                              |
| D2  | Answer to an invalid connection ID | Decided by the maintainer: ignore the request without a reply, as BEP 15 says. This path then sends nothing to an unproven address, and it is the cheapest one. It applies only under `strict` validation, and only to an announce or scrape that the parser accepts: two limits added during the review of PR #3297, which the maintainer confirmed on 2026-12-17. | Keep the error reply (opentracker, chihaya): helps a client with an expired ID recover sooner, but reflects 68 bytes for 36. |
| D3  | Per-request log line | Decided by the maintainer in #1166 (its line U1) on 2026-12-14: log at `debug`, not `WARN`. The existing error counters stay as they are, so the operator still sees the volume (see "What the error counters count" below). | A periodic summary line; not needed while the counters exist. |
| D4  | Removed configuration keys                | Remove `max_connection_id_errors_per_ip` and `ip_bans_reset_interval_in_secs`. A file that still has them is rejected (breaking, accepted for 4.0.0).      | Accept and ignore them for a release.                                                                                     |
| D5  | REST API v1 statistics fields             | Decided by the maintainer: keep them, always `0`, so API v1 has no breaking change. The review of PR #3444 found one change that a client of API v1 can still see, the labels of one `/metrics` family: see "Decisions of 2026-12-30". Their descriptions say why they are `0` and that they are removed in API v2. | Remove them now: rejected, breaking for API v1.                                                                            |
| D6  | Limits on traffic volume                  | Not here: the shared rate-limiting design of EPIC #2411 owns them. Operator docs point to firewall limits for a network without source filtering.         | None.                                                                                                                     |

D5 covers the `/stats` fields `udp_requests_banned` and `udp_banned_ips_total` and the `/metrics`
families `udp_tracker_server_requests_banned_total` and `udp_tracker_server_ips_banned_total`,
because both endpoints are part of API v1 (ADR
`docs/adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md`).
They stay in every format (JSON and Prometheus text) with their names and types, and report `0`.
Their help text, the API documentation and the release notes say that the UDP IP ban was removed,
that the value is therefore always `0`, and that the field is removed in the next major API version.
The removal is added to the "v1 deprecations carried to v2" list of EPIC #144 (API v2).

D2 applies only to a request that the parser accepts, because the connection ID is checked after
parsing. A request that the parser refuses keeps today's answer; this issue does not change the parser.

D2 applies only under `connection_id_validation = "strict"`. `"disabled"` keeps its meaning: the
tracker accepts any ID, so it processes and answers the request, and it still counts the
error in the same counters as `strict`. Only its documentation and its log message change, since they
no longer need to say that bans are not enforced.

What the error counters count, today and after this issue: `udp_tracker_server_errors_total` counts an
invalid connection ID in an announce and in a scrape, with the label `request_kind`.
`udp_tracker_server_connection_id_errors_total` counts it only in an announce, because its labels are
the client software, read from the peer ID, and a scrape has no peer ID. This issue does not change
either counter. So a scrape with an invalid ID is visible as a scrape error, but only its `debug` log
line gives the reason.

Consequence of D2 for clients: a client that sends an expired ID gets no reply and retries after its
timeout. BEP 15 tells clients to stop using an ID one minute after receiving it and to treat the
absence of a reply as a reason to retransmit, so a conforming client is not affected while the tracker
keeps running.

A tracker restart is the exception. The key that encrypts the IDs is random for each process
(`CookieCipher::random()` in `packages/udp-core/src/container.rs`), so every ID issued before the
restart is invalid, even within the minute in which BEP 15 lets a client use it. Today the error tells
that client to connect again; under D2 it waits for its timeout first. It happens once for each
restart, and only to clients that hold an ID at that moment.

D2 also replaces a decision of an accepted ADR. Section 6 of
`docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
says that every connection cookie error answers "Invalid or expired connection id: send a new connect
request", and its table of replies repeats it. After D2 no case sends that text: `strict` sends nothing,
and `disabled` continues with the request. T1 gives that ADR the status `Partly superseded by`, which names that part.

### Overlap with other open issues

- [#1166](../../closed/1166-review-tracing-levels/ISSUE.md) (log levels) decided the level of the connection-ID
  line (D3) and plans it for the UDP follow-up of its own EPIC. Whichever work lands first makes the
  change; the other only checks it. Its inventory also lists the `DEBUG` line for a packet dropped by
  the ban (U6), which disappears here, and it counts the ban counters among the metrics that cover a
  connection-ID error, which no longer holds once they stay at `0`.
- [#3205](../3205-announce-event-paused-bep-21/ISSUE.md) (UDP announce events) specifies that a
  packet with event 5 and an invalid connection ID is answered with the connection-ID text (its AC4)
  and counts for the ban. Today the parser refuses event 5 before the connection ID is checked and
  sends the event error; #3205 moves the event check after the connection-ID check. D2 silences only
  the connection-ID error, so the result depends on both: that packet gets no reply once both have
  landed, under `strict` validation. This issue does not move the event check. If it lands first, the
  packet keeps the event error until #3205 lands, and T9 changes the #3205 specification: AC4,
  the "Order of the checks" design item and every other statement in it about this packet then say "no
  reply" under `strict`, and that the ban service no longer exists. The connection-ID error itself,
  its counters and the `udp-core` test for it stay. A dated answer or log entry there gets a new dated
  correction and is not rewritten. If #3205 lands first, T4 keeps its `udp-core` test, which expects
  the connection-ID error, and checks that no reply is sent under `strict` in a contract test of
  `udp-server`, the only level that sees the reply. In both cases the event error stays for an event-5 announce with a valid
  connection ID, and under `disabled` for one with any connection ID.

### Decisions of 2026-12-30

The maintainer gave these answers on 2026-12-30, in the Claude Code session that implements this
issue, after the specification was compared with `develop` at `0da9fb502`. The design above still
matched the code, and #3205 had not landed.

| ID  | Question | Decision |
| --- | -------- | -------- |
| D7  | Where the release notes of AC7 are recorded, because the repository has no release-notes file and writes them when a release is tagged | A section of `packages/configuration/docs/migrate-v2-to-v3.md` records the three changes an operator sees: the two removed keys, the four ban statistics at `0`, and no reply to an invalid connection ID under `strict`. The release notes are written from that section. A release-notes file, a changelog and a release roadmap are the work of a separate EPIC, not of this issue. |
| D8  | The response counters | Accept the change and document it. Under `strict` no reply is sent, so no `UdpResponseSent` event is published and `udp_tracker_server_responses_sent_total` (label `result="error"`) no longer counts these requests; the `/stats` fields `udp4_responses` and `udp6_responses` no longer include them either. The values are right: they count replies that were sent. The totals can still rise, because the valid requests of an IP that the ban dropped are answered again. The difference is inside `udp_tracker_server_errors_total`, which counts these requests by request kind but has no label for the reason: for an announce `udp_tracker_server_connection_id_errors_total` gives the number, for a scrape no counter separates an invalid connection ID from another scrape error, and a listener with `tracker_usage_statistics = false` counts nothing. The ADR and the migration guide say so. Rejected: counting a reply that is not sent, and a new counter for ignored requests, which belongs to the work on refusal counters. |
| D9  | Whether `connection_id_validation` stays global | It stays global in this issue. The shared ban service was the only reason, so the ADR says that the reason is gone, and a follow-up issue moves the setting to each UDP listener before 4.0.0, because that is a breaking configuration change. The same follow-up records, in its own ADR, the rule the maintainer gave: prefer configuration per instance over global configuration, unless the value must be the same for all instances. This issue only removes the mentions of the ban from the documentation of the setting. |
| D10 | When the ADR is reviewed | The ADR gets its own pull request, before the implementation, so that other contributors can review the decision. It holds these answers, the ADR (T1) and the two status lines that T1 names (`Superseded by` and `Partly superseded by`). The amendments in place of the other ADRs stay in T9, because they correct statements about the code, which are true until the implementation removes the ban. The implementation branch is cut from `develop` after that pull request is merged. This replaces "one pull request" in the strategy below. |
| D11 | The share of the demo's UDP traffic that the ban drops | Not measured, and the maintainer does not consider it important: the demo is down, and if more requests reach the parser after the removal, an operator resizes the server. The ADR records that it was not measured. |

Two points from the same comparison need no decision:

- EPIC #2411 gained cases A12 (a forged source address gets a third party banned) and A13 (the error
  reply to an unproven address) in PR #3377, both removed by this issue. T9 and AC9 now name them next
  to A8.
- The risk "a metric that is registered but never updated may not appear in `/metrics`" is confirmed for
  the Prometheus text format: `torrust-metrics` 0.2.0 leaves out a metric that has no sample
  (`metric_collection/prometheus.rs`). T8 therefore sets both ban metric families to `0` at start-up.

One point came from the review of PR #3444 (`coderabbitai[bot]`, 2026-12-30) and is decided here as part
of D5, for the maintainer to confirm in that pull request: the labels of
`udp_tracker_server_requests_banned_total`. Today its samples carry the labels of the connection (the
listener's binding and the client address family and type, `From<ConnectionContext> for LabelSet` in
`packages/udp-core/src/event.rs`), and a series exists only after its first dropped datagram.
`udp_tracker_server_ips_banned_total` has no labels. After this issue each family has one sample without
labels, value `0`. A query that selects the counter by a label then returns no series instead of `0`, as it
already does on a tracker that has banned nothing. This is a breaking change of API v1 for a client that
selects that counter by a label, and the only one that D5 leaves; it is proposed as accepted for 4.0.0,
with the two removed settings. The alternative, a zero sample for each earlier label
combination, is not taken: the client-side labels cannot be listed in advance, and the family is removed in
API v2. The ADR, the help text and the migration guide say so.

## Scope

### In Scope

- The ADR recording D1 to D6 and superseding
  `packages/udp-core/docs/adrs/20260829204258_use_exact_ip_counters_for_udp_banning.md`.
- Removing the ban: `packages/udp-core/src/services/banning.rs` and its benchmark and benchmarking
  doc; `packages/udp-server/src/banning/`; the ban check in the launcher; the `UdpRequestBanned`
  event and its statistics handler; the code that updates the two ban metrics (the metrics stay, at
  `0`, see D5); the `udp_ban_cleanup` job in `src/bootstrap/jobs/udp_tracker_server.rs`; the container wiring; the
  integration tests in `tests/banning/`.
- Removing the two configuration keys from the v3 schema, the default configuration files in
  `share/default/config/`, the configuration embedded in the `manual-torrent-cleanup-e2e` skill (the
  tracker would refuse to start with it), and the settings that the migration guide tells the reader to
  add. The guide names them as removed. The frozen v2 schema (`packages/configuration/src/v2_0_0/`)
  keeps its `max_connection_id_errors_per_ip`.
- The behaviour for an invalid connection ID chosen in D2 and the log level chosen in D3.
- Documentation that describes the ban as current behaviour:
  - `docs/architecture/`: `application-jobs.md`, `events.md`, `glossary.md` and
    `tracker-instance-architecture.md`;
  - `docs/features/shutdown-process/task-inventory.md` and `shutdown-architecture-examples.md` in the same
    folder (`questions.md` there is a resolved record and stays as history);
  - `docs/containers.md`, `docs/logging.md` and `docs/benchmarking.md`;
  - the READMEs of `udp-core` and `udp-server`, and `AGENTS.md` in `packages/`, `src/` and `tests/`;
  - the examples that use the banning handler in the `write-unit-test` skill and in
    `docs/testing/refactoring-patterns/prose-first-arrange-act-assert-verification.md`.
- The accepted ADRs that rely on the ban, in the forms of ADR
  `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md` and the `create-adr` skill:
  - `- Status: Superseded by`: the exact-IP-counters ADR of `udp-core`.
  - `- Status: Partly superseded by`, naming the replaced part: the ADR on client error texts
    (20261125175726), for its section 6 and the `Connection cookie` and `Banned IP` rows of its table of
    replies.
  - A banner and an entry in `## Amendments`, because their decision still stands: the shared-services ADR
    (20260727180000, and its row in `docs/adrs/index.md`); 20260727000000, whose worked example is the ban
    handler; 20261021184946 (shutdown order); 20261111170611 (malformed values); and, on `develop`,
    20261215153316 (losing statistics events).
- An operator note on source-address filtering and firewall limits.
- Keeping the four API v1 statistics at `0` with their deprecation documented (D5), and adding their
  removal to the "v1 deprecations carried to v2" list of EPIC #144.
- Updating EPIC #2411: cases A8, A12 and A13, the evidence of case A1, the "Existing Controls" table and
  "Why This Is Needed", which count the ban as a protection.
- The section of the migration guide from which the release notes are written (D7).
- Aligning the #3205 specification or its tests with D2, whichever exists when this work lands.

### Out of Scope

- Any rate limit inside the tracker (EPIC #2411, rate-limiting design, after 4.0.0).
- Moving `connection_id_validation` to each UDP listener (D9, a follow-up issue before 4.0.0).
- A release-notes file, a changelog or a release roadmap (D7, a separate EPIC).
- Removing the four API v1 statistics (EPIC #144, API v2).
- Replies to other invalid requests from unproven addresses.
- Changing how the connection ID is built or its lifetime.

## Architectural Decisions

- Related ADRs: `packages/udp-core/docs/adrs/20260829204258_use_exact_ip_counters_for_udp_banning.md`
  (superseded by this work), `docs/adrs/20260727180000_shared_services_across_tracker_instances.md`
  (names the ban service as a shared service; amended), `docs/adrs/20260727000000_events_are_objective_facts.md`,
  `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`
  (partly superseded: its section 6 and the `Connection cookie` and `Banned IP` rows of its table).
- ADRs to create: "Remove the UDP IP ban and ignore requests with an invalid connection ID", in root
  `docs/adrs/` because it spans `udp-core`, `udp-server`, `configuration` and the application.

## Design and Ownership Review

The work removes a shared service, an event listener and an application job, so T1 must state:

- which component owned each removed resource, and that nothing else waits on it at shutdown (the
  banning listener is part of the ordered shutdown in
  `docs/adrs/20261021184946_order_shutdown_by_event_flow_and_drain_event_listeners.md`);
- that the request path no longer takes the ban lock, and what it does on an invalid ID;
- whether `connection_id_validation` stays global, and why. The shared-services ADR and the
  documentation of the field give the shared ban service as the reason, which no longer holds. This
  issue does not move the setting; T1 gives the reason that is left, or names the follow-up;
- that the UDP server event bus stays always on. One of its two reasons, the banning listener, is gone
  (comment in `packages/udp-server/src/container.rs`). Whether it can be turned off belongs to the draft
  [optimize-event-publication-without-consumers](../../drafts/optimize-event-publication-without-consumers/ISSUE.md).

No new asynchronous resource is added.

## Bug-Fix Process

Not applicable as a bug fix: the defect is removed with the feature. The reproduction of the lockout
is still run before and after (M1), as a like-for-like check.

## Regression Test Strategy

- A contract test in `packages/udp-server/tests/server/contract.rs`: more invalid-ID requests than
  the old limit from one address, then a valid `connect` from the same address is answered.
- A contract test for D2: under `strict`, an announce and a scrape with an invalid ID get no reply.
- A contract test for `disabled`: an announce and a scrape with an invalid ID still get their normal
  reply.
- Contract tests, if #3205 has landed: under `strict`, an announce with event 5 and an invalid ID gets no reply, and
  one with event 5 and a valid ID gets the event error. Under `disabled`, one with event 5 and an
  invalid ID gets the event error.
- A test that the counters do not change: an announce and a scrape with an invalid ID each add one to
  `udp_tracker_server_errors_total` for their request kind, and only the announce adds one to
  `udp_tracker_server_connection_id_errors_total`.
- Existing tests that expect a reply to an invalid ID, or the ban, and change in T4:
  - `packages/udp-server/tests/server/contract.rs`:
    `should_tell_the_client_to_send_a_new_connect_request_and_no_clock_value_when_the_connection_id_is_wrong`
    becomes the no-reply test of D2; `should_ban_the_client_ip_if_it_sends_more_than_10_requests_with_a_cookie_value_not_normal`
    is replaced by the lockout test, and the tests of the published banned-IPs total in both modes are
    removed;
  - the two `tests/metrics/udp_error_*_port_zero.rs` targets stay, because they are about metrics, not
    the ban. Their helper `send_invalid_connection_id_announce` in `tests/common/udp_requests.rs` no
    longer waits for a reply. The metrics-enabled target waits until the error counter grows. The
    metrics-disabled target cannot wait for a counter that must not change, and reading it at once would
    also pass with the filtering reverted. So it waits for the `UdpError` event of its request on the UDP
    server event bus, then sends a `connect` to the metrics-enabled listener and waits until the
    connection counter grows. The statistics listener handles the events in order, so it has then handled
    the error event too, and the target checks that the error counter did not change. T4 shows that this
    target fails with the filtering reverted;
  - `it_should_keep_the_request_kind_in_the_error_response_event_when_a_parsed_request_fails` in
    `packages/udp-server/src/server/processor.rs` waits for the error reply to a scrape with an invalid ID.
    It keeps its purpose with a request that still gets an error reply: an announce with a valid ID whose
    `port` field is `0`, which is refused after the ID check. The expected request kind changes from
    `Scrape` to `Announce`. The source port of the datagram must not be `0`, because the processor discards
    such a request without a reply. A scrape for a torrent that is not whitelisted does not work here: it
    gets zeroed statistics, not an error. A new test next to it checks that an invalid ID publishes
    `UdpError` and no `UdpResponseSent`;
  - the three `tests/banning/` targets and the two `..._until_banned` helpers are removed;
  - the unit tests of the client text in `packages/udp-server/src/error.rs` and
    `packages/udp-server/src/handlers/error.rs`.
- A configuration test: a file with a removed key is rejected with an error that names the key (D4).
- REST API tests: `/stats` and `/metrics`, in JSON and Prometheus text, still list the four ban
  statistics with value `0` after invalid-ID requests (D5).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                             | Notes / Expected Output                                                                                         |
| --- | ------ | ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Write the ADR                                    | D1 to D6 decided, with the evidence of this spec; old banning ADR gets the status `Superseded by`. The three directions of the observation weighed; the ADR on client error texts (20261125175726) gets the status `Partly superseded by`, with the parts listed in the scope; the points of the design and ownership review stated. D8, D9 and D11 recorded. Delivered in its own pull request (D10), with a line that says issue #3295 implements it. |
| T2  | TODO   | Reproduce the lockout on current `develop`       | M1 run before any change; output in `manual-verification-evidence.md`.                                          |
| T3  | TODO   | Add the contract tests                           | The tests of the strategy; the lockout test is red on current code.                                             |
| T4  | TODO   | Apply D2 and D3 to invalid-ID requests           | Under `strict`, no reply and the `debug` level; under `disabled`, still processed and answered. Both error counters count as before, also when no reply is sent. If #3205 has landed, a `udp-server` contract test for event 5 with an invalid ID expects no reply under `strict` and the event error under `disabled`; the `udp-core` test of #3205 still expects the connection-ID error. The existing tests that change are listed in the test strategy; the workspace tests pass without the ban tests. |
| T5  | TODO   | Remove the ban from `udp-server` and `udp-core`  | No ban check, service, listener or event left, and no code that updates a ban metric. The two `/metrics` families and the two `/stats` fields stay, at `0` (D5). `cargo machete` clean. Committed together with T6. |
| T6  | TODO   | Remove the cleanup job and the wiring            | `udp_ban_cleanup` gone from the application and from the jobs documentation; shutdown order still documented. Committed together with T5. |
| T7  | TODO   | Remove the configuration keys                    | v3 schema, default files, the `manual-torrent-cleanup-e2e` skill, migration guide, its section for the release notes (D7, with the response counters of D8) and the rejection test.                                                  |
| T8  | TODO   | Keep the API v1 ban statistics at `0`            | `/stats` and `/metrics` list them with value `0` and the new help text; both `/metrics` families are set to `0` at start-up, each as one sample without labels, because a metric without a sample is left out of the Prometheus text; a test checks that sample; EPIC #144 lists their removal for v2.    |
| T9  | TODO   | Update the documentation and EPIC #2411          | The documents and the ADR amendments listed in the scope; a search of the whole tree for the ban finds only what AC5 allows; A8, A12 and A13 closed in the inventory, and A1 and the controls updated; if #3205 has not landed, its AC4, its "Order of the checks" design item and its other statements about event 5 with an invalid connection ID changed to "no reply" under `strict`, with no mention of counting for the ban, and with the event error kept under `disabled`.                                                  |
| T10 | TODO   | Final recheck and acceptance review              | M1 and M2 after the last production change, naming the commit.                                                  |

Strategy: progressive, in the order above, in two pull requests (D10): T1 with the answers of
2026-12-30 first, then T2 to T10 on a branch cut from `develop` after the first one is merged. T4 goes before T5 so that the tracker
never replies without limit to forged sources between two commits. T5 and T6 are one commit: the
application imports `BanService`, `PublicationOrder` and `reset_bans` from the two UDP packages and passes
`ban_service` on (`src/bootstrap/jobs/udp_tracker_server.rs`, `src/container.rs`), so the workspace does
not compile with T5 alone, and the pre-commit hook builds it.

## Commit Points

| Task   | Coherent change set                              | Commit policy                                        |
| ------ | ------------------------------------------------ | ---------------------------------------------------- |
| T1     | ADR                                              | Commit, then review in its own pull request (D10).   |
| T2, T3 | Red contract tests and reproduction evidence     | Commit after focused validation and design review.   |
| T4     | Invalid-ID answer and log level                  | Commit after focused validation and required review. |
| T5, T6 | Ban, its cleanup job and its wiring removed      | Commit after focused validation and required review. |
| T7     | Configuration keys removed                       | Commit after focused validation.                     |
| T8     | API v1 ban statistics kept at `0`                | Commit after focused validation.                     |
| T9     | Documentation and EPIC inventory                 | Commit after the linters pass.                       |
| T10    | Final evidence and spec progress                 | Commit separately from code.                         |

For test-producing work use the `write-unit-test` skill and record the prose-first
Arrange-Act-Assert review for each increment. Use a Conventional Commit message with the narrow
affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3295-2411-remove-udp-ip-ban/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-14 11:38 UTC - Claude Code (Claude Sonnet 5.5) - Draft written after verifying da2ce7's observation against `torrust/develop` (`634d859f6`) and reproducing the lockout on a local tracker.
- 2026-12-14 19:13 UTC - Claude Code (Claude Fable 5.2) - Redrafted as a removal after the maintainer leaned towards removing the feature: read issue #1096 for the original purpose, reviewed five other trackers (research by a Claude Sonnet subagent, in `research-other-trackers.md`), measured request and reply sizes on a local tracker, and listed the affected code.
- 2026-12-14 20:06 UTC - Claude Code (Claude Opus 5.5) - The maintainer decided D2: a request with an invalid connection ID gets no reply, as BEP 15 says. D5 and the parent EPIC are still open.
- 2026-12-15 07:34 UTC - Claude Code (Claude Opus 5.5) - The maintainer decided D5: the API v1 ban statistics stay, always `0`, with the reason and their removal in the next major API version documented. The reference for that version is EPIC #144 (API v2), not #2734 as an earlier draft said. The parent EPIC is still open.
- 2026-12-15 07:38 UTC - Claude Code (Claude Opus 5.5) - The maintainer made this a subissue of EPIC #2411 (spam and abuse resistance); the draft folder now carries the EPIC number.
- 2026-12-15 16:53 UTC - Claude Code (Claude Opus 5.5) - The maintainer approved the spec. Created GitHub issue #3295 and moved the spec from `drafts/` to `open/`. Compared it with `develop` at `22a5a7b4c`: #1166 decided the log level of D3 on 2026-12-14, so D3 now cites it, and the overlap with #1166 and #3205 is described. The code this spec describes did not change between `634d859f6` and that commit, apart from documentation.
- 2026-12-15 17:07 UTC - Claude Code (Claude Opus 5.5) - PR #3297, review round 1 (`coderabbitai[bot]`, four Minor findings, all valid): D2, T4 and AC2 now apply to `strict` only, with a test that `disabled` still answers; the overlap with #3205 says how the order of the two issues changes the result for event 5, and T4 and T9 align its AC4 and tests; T5 keeps the two ban metric families at `0`, as D5 requires.
- 2026-12-15 19:15 UTC - Claude Code (Claude Opus 5.5) - PR #3297, review round 2 (`coderabbitai[bot]`, two Minor findings, both valid): the event-5 rules name `strict` and keep the event error under `disabled`; AC3, M2, T4 and D3 now match what the two error counters count in the code (the connection-ID counter counts announces only), and the counters stay unchanged.
- 2026-12-15 19:24 UTC - Claude Code (Claude Opus 5.5) - PR #3297, review round 3 (`coderabbitai[bot]`, one point raised again, valid): D2 and AC2 apply to requests that the parser accepts, so AC2 no longer contradicts the event-5 order described in the overlap with #3205.
- 2026-12-15 19:54 UTC - Claude Code (Claude Opus 5.5) - PR #3297, review round 4 (`coderabbitai[bot]`, one Minor finding, valid): T9 and the overlap text now also cover the design text of #3205, not only its AC4 and test plan.
- 2026-12-16 08:53 UTC - Claude Code (Claude Opus 5.5) - PR #3297, review round 5 (`coderabbitai[bot]`, one Minor finding, valid): the check that event 5 with an invalid ID gets no reply is a `udp-server` contract test; the `udp-core` test of #3205 keeps the connection-ID error.
- 2026-12-17 11:21 UTC - Claude Code (Claude Opus 5.5) - Where the maintainer's decisions were given, which the entries above do not say: D2 (2026-12-14), D5 and the parent EPIC (2026-12-15), and the approval of the spec (2026-12-15) were all given in the Claude Code session of this issue. D3 was decided in #1166. The maintainer has not confirmed the two limits that the review of PR #3297 added to D2 (`strict` only, and only requests that the parser accepts).
- 2026-12-17 11:21 UTC - Claude Code (Claude Opus 5.5) - PR #3297, review round 6 (`da2ce7`, twelve findings, none blocking, all valid; the maintainer approved this extra round in the session of this issue on 2026-12-17): the ADR on client error texts is named and partly superseded; T5 and T6 are one commit; T4 lists the existing tests that change; AC5 has its missing exceptions; the documentation list is complete and T9 ends with a search; the event count, the effect of a restart, the observation and the analysis, and the limits of the research are corrected.
- 2026-12-17 11:53 UTC - Claude Code (Claude Opus 5.5) - The maintainer confirmed the two limits of D2 on 2026-12-17, in the Claude Code session of this issue: it applies only under `strict` validation, and only to requests that the parser accepts.
- 2026-12-17 11:53 UTC - Claude Code (Claude Opus 5.5) - PR #3297, review round 7 (`da2ce7`, four findings, none blocking, all valid; the maintainer approved this extra round in the same session): the metrics-disabled test waits for something that shows the error event was handled, which the round 6 text got wrong; the processor test is in the list of tests that change; the ADR changes use the forms of ADR 20261211161701; the document list is completed.
- 2026-12-22 17:48 UTC - Claude Code (Claude Opus 5.6) - PR #3297, review round 8 (`da2ce7`, one finding, not blocking, valid; the maintainer approved this extra round on 2026-12-22 in the same session): the example request for the processor test is an announce with `port` `0`, because the scrape that the round 7 text gave gets zeroed statistics and not an error.
- 2026-12-30 10:40 UTC - Claude Code (Claude Fable 5.2) - Compared the spec with `develop` at `0da9fb502`: the design still matches the code, and #3205 has not landed. The maintainer answered five questions on 2026-12-30, in the Claude Code session that implements this issue, recorded as D7 to D11 in "Decisions of 2026-12-30": the release-note text goes in the migration guide; the drop of the response counters is accepted and documented; `connection_id_validation` stays global here and a follow-up issue moves it to each listener before 4.0.0; the ADR gets its own pull request and the implementation branch is cut after it is merged; the banned share of the demo's traffic is not measured. Cases A12 and A13 of the EPIC are added to T9 and AC9.
- 2026-12-30 14:30 UTC - Claude Code (Claude Fable 5.2) - T1 done: wrote the ADR `docs/adrs/20261230142741_remove_the_udp_ip_ban_and_ignore_requests_with_an_invalid_connection_id.md`, registered it in the index, and added the status `Superseded by` to the exact-IP-counters ADR of `udp-core` and `Partly superseded by` to the ADR on client error texts. The ADR says that this issue implements it and that the code still has the ban until then.
- 2026-12-30 14:45 UTC - Claude Code (Claude Fable 5.2) - Opened PR #3444 with the answers of 2026-12-30 and the ADR (D10). The implementation follows in a second pull request.
- 2026-12-30 14:50 UTC - Claude Code (Claude Fable 5.2) - PR #3444, review round 1 (`coderabbitai[bot]`, four Minor findings, all valid): the frontmatter of the ADR names the issues instead of their spec paths; the ADR and this spec say that 11 replies before the ban were observed, not guaranteed; the ADR and D8 state what the error counters do not show; the labels of the two ban metric families that stay at `0` are specified (one sample without labels), for the maintainer to confirm in that pull request.
- 2026-12-30 15:01 UTC - Claude Code (Claude Fable 5.2) - PR #3444, review round 2 (`coderabbitai[bot]`, two follow-ups on fixed threads, both valid): the ADR says that the ban counter was updated independently of the error reply; row D5, "Decisions of 2026-12-30" and the ADR name the label change of the banned-requests counter as a breaking change of API v1, proposed as accepted for 4.0.0, for the maintainer to confirm in that pull request.
- 2026-12-30 15:25 UTC - Claude Code (Claude Fable 5.2) - PR #3444, review round 3 (`greptile-apps[bot]` one finding, `coderabbitai[bot]` three, all valid): the body of the ADR no longer links into `docs/issues/open/`; the ADR and D8 say that the response counters can rise, because the valid requests that the ban dropped are answered again; two corrections of the review audit record.

## Acceptance Criteria

- [ ] AC1: No number of requests with an invalid connection ID from an address stops the tracker from answering a valid request from that address.
- [ ] AC2: Under `strict` validation, an announce or scrape that the parser accepts and that has an invalid connection ID gets no reply (D2), and is logged at `debug` (D3). An announce with event 5 is such a request only once #3205 has landed; until then it keeps the event error. Under `disabled`, it is still processed and answered.
- [ ] AC3: `udp_tracker_server_errors_total` still counts every such request by request kind, and `udp_tracker_server_connection_id_errors_total` still counts every such announce.
- [ ] AC4: The tracker keeps no state per source address for invalid connection IDs.
- [ ] AC5: No ban service, ban event, ban job or ban setting, and no code that updates a ban metric, remains in the code, the default configuration files, the skills or the documentation. The exceptions are: the ADRs, issue specs, resolved question records, reports and release notes that record history; the v2 configuration schema; the migration guide and the test that rejects a removed key (AC6); and the four API v1 statistics of D5.
- [ ] AC6: A configuration file that still has a removed key is rejected with an error that names the key, and the migration guide says what to do.
- [ ] AC7: `/stats` and `/metrics` still return the four ban statistics, in JSON and Prometheus text, with their names and types and value `0`, each `/metrics` family as one sample without labels; their help text and the API documentation say why they are `0` and that they are removed in API v2; the migration guide has the section from which the release notes are written (D7), which says so and names the response counters of D8; EPIC #144 lists their removal.
- [ ] AC8: The ADR records why the ban was removed and weighs the three directions of the observation; the old banning ADR has the status `Superseded by`, the ADR on client error texts has `Partly superseded by` with the replaced parts named, and each ADR that the scope lists for it has its amendment entry.
- [ ] AC9: Cases A8, A12, A13 and A1, "Existing Controls" and "Why This Is Needed" of EPIC #2411 no longer count the ban as a protection.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test --workspace`, because the removal crosses packages
- `cargo machete`
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                   | Human-oriented command/steps                                                                                                                                                                                                  | Expected Result                                                                                                       | Status | Evidence                                     |
| --- | ------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | No lockout of a third party                | Start a local tracker with the defaults and one UDP listener. From a victim IP (a loopback alias such as `127.0.0.2`) send a `connect`. From the same IP and another port send 13 scrapes with connection ID `0xdeadbeef`. Send the victim's `connect` again. | Before: the 12th scrape and the second `connect` get no reply. After: the second `connect` is answered.                | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | An invalid ID is cheap                     | Send one scrape and one announce with an invalid connection ID; read the tracker log at the default level and the metrics endpoint.                                                                                            | No reply; no log line at the default level; `udp_tracker_server_errors_total` grew by one for `announce` and by one for `scrape`; `udp_tracker_server_connection_id_errors_total` grew by one (the announce).                       | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | An old configuration file                  | Start the tracker with a file that sets `max_connection_id_errors_per_ip`.                                                                                                                                                    | The tracker refuses to start and names the key.                                                                       | TODO   | `manual-verification-evidence.md` section V3 |

Notes: a loopback alias stands for a forged source, because the tracker only sees the source
address. Record the toolchain and runtime with every recorded command result.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence           |
| ----- | ---------------------- | ------------------ |
| AC1   | TODO                   | {test/log/PR link} |
| AC2   | TODO                   | {test/log/PR link} |
| AC3   | TODO                   | {test/log/PR link} |
| AC4   | TODO                   | {test/log/PR link} |
| AC5   | TODO                   | {search output}    |
| AC6   | TODO                   | {test/log/PR link} |
| AC7   | TODO                   | {test/log/PR link} |
| AC8   | TODO                   | {ADR link}         |
| AC9   | TODO                   | {EPIC diff}        |

## Risks and Trade-offs

- Broken clients are no longer cut off: each of their requests is still received and checked. The
  cost left is one decryption and three server events for each (received, accepted, error). If the demo shows this matters,
  the answer is the rate-limiting design of EPIC #2411, not a per-address penalty.
- The share of the demo's UDP traffic that the ban drops today
  (`udp_tracker_server_requests_banned_total`) was not measured. T1 should record it if the
  maintainer can read it, so the effect of the removal is known in advance.
- D2 changes what clients see: an expired ID gets silence instead of an error. A client that relied
  on the error to reconnect waits for its timeout first. After a tracker restart this also happens to
  conforming clients, because the IDs issued before it are no longer valid. The research found trackers on both sides.
- Operators lose two settings, and the four ban statistics drop to `0`: dashboards keep working, but
  an alert on them never fires again. The release notes and the migration guide must say so.
- A metric that is registered but never updated may not appear in `/metrics` at all. T8 must check it
  and, if needed, set the two families to `0` explicitly at start-up.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise add a progress-log
  entry saying why none was needed.

## References

- Review comment: <https://github.com/torrust/torrust-tracker/pull/3236#issuecomment-7631029067>
- Related issues: #1096 (original ban), #1453 and #2083 (its settings), #2114 (exact counters), #2411 (EPIC, case A8), #144 (EPIC, API v2)
- Related PRs: #3236
- Research: [research-other-trackers.md](research-other-trackers.md)
- Parent EPIC: #2411, [EPIC.md](../2411-spam-and-abuse-resistance/EPIC.md)

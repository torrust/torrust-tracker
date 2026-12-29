---
doc-type: log-inventory
issue-spec: docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
last-updated-utc: "2026-12-29 13:41"
---

# Lifecycle Log Inventory

Every startup and shutdown line of the tracker of EPIC #2387, with its source, level, target, message, fields and the sub-issue that changes it. It is the map from the lines of today to the lines of the target state described in [`docs/logging.md`](../../../logging.md) and in the ADR [Define the lifecycle logging convention](../../../adrs/20261214173840_define_the_lifecycle_logging_convention.md).

## How to read this inventory

- **Base.** The lines come from the three text captures beside this file ([baseline](baseline-lifecycle-logs.md), [debug](baseline-lifecycle-logs-debug.md), [statistics disabled](baseline-lifecycle-logs-statistics-disabled.md)), which predate #2766 and SI-1, and from the code of `develop` `ac0e08779` (2026-12-14). The text of the messages and the fields is the one of the captures, checked against the code; the captures are `full`-style text, but the tracker now writes JSON records on stderr (`kind` `log`, the record shape is in [`docs/logging.md`](../../../logging.md)). SI-23 recaptures them.
- **Target.** The target as the code gives it. A line without a named target has the Rust module path of its source as target (`torrust_tracker_lib::…`); the list is in the section "Targets" of `docs/logging.md`. `torrust_tracker` is written by two constants, `PROCESS_LOG_TARGET` (`src/app.rs:163`) and `STANDALONE_TARGET` (`src/bootstrap/logging/record.rs:27`); SI-5 and SI-6 cover both (D2).
- **Level.** The level of today. Rows that D9 or SI-14 change say so in "Becomes".
- **Becomes.** The sub-issue that changes the line and what changes. "Stays" says the line is correct as it is, and why.
- **Not in this inventory.** Request logs (the `request` and `response` lines of the readiness request in the baseline, lines 174 to 181, logged by the HTTP services and the health check API), which are not lifecycle lines, the DEBUG lines of third-party crates (`sqlx`, `hyper`, `reqwest`, `rustls`, `tower_http`), the `UDP CLIENT` and `torrust_tracker_client` lines of the health check's UDP probes, and the per-request DEBUG lines of the UDP handlers and statistics, which are request handling (issue #1166); and the logs of tests and test support.
- Source locations are file and line of `develop` `ac0e08779`; they move with every edit, so search for the message text.

Sub-issues: SI-3 private mode, SI-5 add targets, SI-6 rename targets, SI-7 no trailing slash, SI-8 one identity field, SI-9 durations, SI-10 three start lines, SI-11 readers use fields, SI-12 identity-only spans, SI-13 job names, SI-14 levels, SI-15 configuration line, SI-16 build and run identity, SI-17 `Tracker started`, SI-18 job stop duration and `Tracker stopped`, SI-20 automated check, SI-21 metrics summary, SI-22 `run_id` on every record.

## 1. Process lines

| Line (message) | Source | Level | Target | Fields | Becomes |
| --- | --- | --- | --- | --- | --- |
| `Logging initialized` | `src/bootstrap/logging.rs:210` | INFO | `torrust_tracker_lib::bootstrap::logging` | none | SI-5: target `APPLICATION`. Logged by the main crate, not by `packages/configuration` (which no longer installs a subscriber). The end-to-end runners log the same text (`src/console/ci/e2e/runner.rs:136`, `src/console/ci/qbittorrent_e2e/runner.rs:151`) and the test helper too (`packages/test-helpers/src/logging.rs:36`): runners and test support, not tracker lifecycle; they follow the same target when SI-5 lands |
| `Could not change the trace filter` and the second warning | `src/bootstrap/logging.rs:200`, `:204` | WARN | module path | `error` | SI-5: `APPLICATION`. Stays WARN: the tracker continues, the operator should know (D9) |
| `Loading base configuration from explicit configuration file` | `packages/configuration/src/lib.rs:197` | INFO | `torrust_tracker_configuration` | `path` | SI-5: `APPLICATION` |
| `Loading extra configuration from default configuration file: …`, `… from file: …` | `packages/configuration/src/lib.rs:220`, `:224` | INFO | `torrust_tracker_configuration` | none (path in the message) | SI-5: `APPLICATION`. The path is a value a tool may read: it becomes a `path` field (rule 1) |
| `Configuration:` followed by the indented JSON | `src/bootstrap/app.rs:84` | INFO | `torrust_tracker_lib::bootstrap::app` | none (the JSON is in the message, over about 110 lines in the text style) | SI-15: one event `Loaded configuration` with `configuration` as a compact JSON field, and the new line `Enabled services` |
| `Using https: cert path: …`, `Using https: key path: …` | `packages/axum-server/src/tls.rs:38-39` | INFO | `torrust_tracker_axum_server::tls` | none (paths in the message) | SI-5: a named target and `cert_path` and `key_path` fields. Logged between the `Starting` line (HTTP tracker only) and the bind of an HTTP tracker or the REST API |
| `No services enabled in configuration` | `src/app.rs:365` | WARN | module path | none | Stays WARN: deliberate configuration, on the list of allowed warnings of `docs/logging.md`. SI-5: `APPLICATION` |
| `Could not start UDP trackers while in private mode. UDP is not safe for private trackers!` | `src/app.rs:521` | WARN | module path | none | Removed by SI-3 (#3405): the configuration is rejected at startup (exit `2`) |
| `No UDP trackers configured`, `No HTTP blocks in configuration`, `No API block in configuration`, `Peers inactivity update job is disabled.` | `src/app.rs:523`, `:708`, `:775`, `:809` | INFO | module path | none | SI-5: `APPLICATION`. SI-15's `Enabled services` line says the same with counts; these four stay as the per-service record of a service that is not started (INFO: a state, once) |
| `Tracker shutdown signal handlers installed.` | `src/app.rs:236`, `:265` (the two platform variants) | INFO | `torrust_tracker` (`PROCESS_LOG_TARGET`) | none | SI-6: `APPLICATION`. Two readers match the text: the native test fixture (`tests/common/native_tracker/mod.rs:48`) and the hung-component tests; they are updated with the rename. SI-17 adds `Tracker started` after every job has started |
| `Torrust tracker shutting down (SIGTERM) ...` | `src/app.rs:180` | INFO | `torrust_tracker` | none; the signal name is in the message | SI-6: `APPLICATION`. The signal becomes a `signal` field (rule 1); `tests/lifecycle/signals.rs` reads the text today |
| `Torrust tracker successfully shutdown.` | `src/app.rs:196` | INFO | `torrust_tracker` | none | SI-18 replaces it with `Tracker stopped` (`outcome`, counts, `elapsed_in_ms`, `exit_code`) |
| `Torrust tracker shutdown was incomplete: a component failed, panicked, or was aborted at the shutdown deadline.` | `src/app.rs:198` | ERROR | `torrust_tracker` | `incomplete_components` | SI-18: the `Tracker stopped` line with `outcome=incomplete`. Stays ERROR (D9) |
| JSON records `startup_failure`, `usage_error`, `help`, `panic` | `src/bootstrap/logging/report.rs`, `src/bootstrap/logging/record.rs` | ERROR for failures, panics and usage errors; INFO for `help` | `torrust_tracker` (`STANDALONE_TARGET`) | `error`, `exit_code`, `location`, `thread`, `backtrace` (see the kinds table of `docs/logging.md`) | SI-6 renames the target or excludes these records explicitly (D2); the decision is SI-6's, and the second constant must not be forgotten |

## 2. Job manager lines

All in `src/bootstrap/jobs/manager.rs`, target `torrust_tracker_lib::bootstrap::jobs::manager`, a job name in the `job` field. SI-5 gives the manager the target `JOB_MANAGER`.

| Line (message) | Source | Level | Fields | Becomes |
| --- | --- | --- | --- | --- |
| `Waiting for job to finish under the shared shutdown deadline` | `:727` | INFO | `timeout_seconds` | SI-9: `shutdown_deadline_in_secs` (D6 rule 3) |
| `Job shutdown deadline expired; aborting remaining jobs` | `:735` | WARN | `timeout_seconds` | SI-9: the field name; SI-14: stays WARN or ERROR by the level table; the aborted jobs each log `Job was aborted…` as ERROR |
| `Requested the job to stop: it waits for no other job` | `:815` | INFO | `job` | SI-13: job name by role and index, plus `service_role` and `instance_index` for service jobs. Stays INFO: it is the state change "asked to stop" |
| `Job will be asked to stop after the jobs it waits for have completed` | `:818` | INFO | `job`, `waiting_for` | SI-14: DEBUG (how the stop is ordered, D9) |
| `Requested the job to stop: every job it waited for has completed` | `:828` | INFO | `job`, `last_completed_job` | SI-14: DEBUG |
| `Job was never asked to stop because the jobs it waits for had not completed` | `:838` | WARN | `job`, `waiting_for` | SI-14: ERROR: a configured job did not stop cleanly and the process exits `1` |
| `Job completed`, `Job completed after cooperative cancellation` | `:847`, `:851` | INFO | `job` | SI-18: `elapsed_in_ms` on each outcome line |
| `Job reported a failure` | `:855` | WARN | `job`, `error` | SI-14: ERROR (the process exits `1`); SI-18: `elapsed_in_ms` |
| `Job panicked` | `:859` | WARN | `job`, `message` | SI-14: ERROR; SI-18: `elapsed_in_ms` |
| `Job was aborted after the shutdown deadline` | `:863` | WARN | `job` | SI-14: ERROR; SI-18: `elapsed_in_ms` |

Job names of today hold the index and the configured bind address (`udp_instance_0_0.0.0.0:6868`, `http_instance_1_0.0.0.0:7171`); the other jobs are `udp_ban_cleanup`, `torrent_cleanup`, `peers_inactivity_update`, `http_api`, `health_check_api` and the event listeners (`swarm_coordination_registry_event_listener`, `tracker_core_in_memory_event_listener`, `tracker_core_persistent_completed_statistics_event_listener`, `http_core_event_listener`, `udp_core_event_listener`, `udp_server_stats_event_listener`, `udp_server_banning_event_listener`). SI-13 renames the service jobs.

## 3. UDP tracker

| Line (message) | Source | Level | Target | Fields | Becomes |
| --- | --- | --- | --- | --- | --- |
| `Starting UDP tracker instance` | `src/bootstrap/jobs/udp_tracker.rs:65` | INFO | module path (`torrust_tracker_lib::bootstrap::jobs::udp_tracker`) | `bind_address` (configured, before the bind), `tracker_usage_statistics` | SI-6/SI-10: `UDP_TRACKER`; the `Starting UDP tracker` line with `service_role`, `instance_index` and the settings (`connection_id_validation`, `cookie_lifetime_in_secs`, `udp_request_drain_in_secs`, D5) |
| `Starting on: <socket address>` | `packages/udp-server/src/server/launcher.rs:423` | INFO | `UDP TRACKER` | none (a bare socket address in the message; it is a UDP address, not a URL) | SI-10/SI-11: removed; replaced by `Bound UDP tracker socket` |
| `Started on: udp://…` | `launcher.rs:435` | INFO | `UDP TRACKER` | none (URL in the message; the E2E runner and the native fixture read it) | SI-11: readers move to `service_binding` of the `Started` line; SI-10: removed |
| `Started UDP tracker` | `packages/udp-server/src/server/states.rs:118`, `:120` | INFO | `UDP TRACKER` | `service_binding` (quoted today at five launcher sites), `public_url` when configured | SI-10: moves to after the registration in the `Registar`; SI-8: unquoted; SI-7: no slash (UDP has none) |
| `Draining UDP request processors` | `launcher.rs:134` | INFO | `UDP TRACKER` | `service_binding`, `active`, `deadline` (a `Debug` of a `Duration`) | SI-9: `deadline_in_secs` or `_in_ms`; SI-12: span arguments removed |
| `UDP request processors drained` | `launcher.rs:148`, `:150` | WARN when something failed or was aborted, else INFO | `UDP TRACKER` | `service_binding`, `completed`, `failed`, `aborted`, `evicted`, `elapsed` (`Debug`) | SI-9: `elapsed_in_ms` |
| `UDP request drain deadline reached: aborting …` | `launcher.rs:88` | WARN | `UDP TRACKER` | `service_binding`, `remaining`, `deadline` | SI-9; SI-14 decides the level with the other deadline lines |
| `UDP request processor failed during shutdown drain` | `launcher.rs:110` | ERROR | `UDP TRACKER` | `error` | Stays ERROR |
| `UDP connection ID validation is DISABLED for this listener. …` | `launcher.rs:429` | WARN | `UDP TRACKER` | none | Stays WARN: deliberate configuration, on the list of allowed warnings |
| `UdpSocket::bind (binding)` | `packages/udp-server/src/server/bound_socket.rs:33` | DEBUG | `UDP TRACKER` | `bind_addr` (the configured address as a quoted `udp://` URL, before the bind) | SI-6: `UDP_TRACKER`; SI-8: `bind_address`, because it is logged before the bind (D3a) |
| `UdpSocket::bind (bound)` | `bound_socket.rs:39` | DEBUG | `UDP TRACKER` | `local_addr` (a `udp://` URL) | SI-6: `UDP_TRACKER`; SI-8: `service_binding` replaces `local_addr` |
| `Udp::start_receive_loop::task (listening...)` | `packages/udp-server/src/server/launcher.rs:196` | DEBUG | `UDP TRACKER` | `local_addr` (a `udp://` URL) | SI-6: `UDP_TRACKER`; SI-8: `service_binding` |
| `Udp::run_udp_server (cancelled: stop admitting requests)` | `launcher.rs:267` | DEBUG | `UDP TRACKER` | `local_addr` | SI-6: `UDP_TRACKER`; SI-8: `service_binding` |
| `Wait for the UDP receive loop to finish ...` | `src/bootstrap/jobs/udp_tracker.rs:95` | DEBUG | `UDP_TRACKER_LOG_TARGET` | none | Stays: DEBUG says how a transition happens |
| `Starting UDP IP-ban cleanup job` | `src/bootstrap/jobs/udp_tracker_server.rs:95` | INFO | `UDP TRACKER` | `reset_interval_in_secs` | Stays: already named, with the unit. SI-6: rename of the target only |
| `Stopping UDP IP-ban cleanup job ...` | `udp_tracker_server.rs:107` | INFO | `UDP TRACKER` | none | Stays |

## 4. HTTP tracker

| Line (message) | Source | Level | Target | Fields | Becomes |
| --- | --- | --- | --- | --- | --- |
| `Starting HTTP tracker instance` | `src/bootstrap/jobs/http_tracker.rs:70` | INFO | module path | `bind_address`, `tracker_usage_statistics` | SI-6/SI-10: `HTTP_TRACKER`; `Starting HTTP tracker` with `service_role` and `instance_index` |
| `Using https: cert path`, `… key path` | `packages/axum-server/src/tls.rs:38-39` | INFO | `torrust_tracker_axum_server::tls` | none | See section 1 |
| `Starting on: http://…/` and `Started on: http://…/` | `packages/axum-http-server/src/server.rs:284-285` | INFO | `HTTP TRACKER` | none (URL in the message) | SI-10/SI-11: replaced by `Bound HTTP tracker socket`; SI-7: no trailing slash |
| `Started HTTP tracker` | `server.rs:238`, `:240` | INFO | module path (no `target:` in the call) | `service_binding`, `public_url` when configured | SI-5/SI-6: `HTTP_TRACKER`; SI-10: after the registration (`server.rs:244`) |
| `HTTP server stopped with an error`, `HTTP TLS server stopped with an error` | `server.rs:133`, `:119` | ERROR | module path | `error` | SI-5: `HTTP_TRACKER`. Stays ERROR |
| `!! Shutting down HTTP server on socket address: … in 15s !!` | `packages/axum-server/src/signals.rs:33` | INFO | `torrust_tracker_axum_server::signals` | none; address and duration are in the message | SI-14: a plain sentence with fields; SI-9: `drain_in_secs`; the shared code logs under the service's target (D2) |
| `All connections closed, shutting down server in address …` | `signals.rs` (the `graceful_shutdown_on_cancellation` function) | INFO | `torrust_tracker_axum_server::signals` | `address` is a span field | SI-8: `service_binding` |

## 5. REST API

Traced in the section "Start sequences of the REST API and the health check API".

| Line (message) | Source | Level | Target | Fields | Becomes |
| --- | --- | --- | --- | --- | --- |
| (no `Starting` line) | | | | | SI-10: adds `Starting REST API` before the bind |
| `Starting on: http://…` and `Started on: http://…` | `packages/axum-rest-api-server/src/server.rs:225-226` | INFO | `API` | none (URL in the message) | SI-10/SI-11: replaced by `Bound REST API socket`; SI-6: target `REST_API` |
| `Started tracker API` | `server.rs:139`, `:141` | INFO | `API` | `service_binding`, `public_url` when configured | SI-10: after the registration (`server.rs:145`) |
| `Tracker API server stopped with an error`, `… TLS server …` | `server.rs:215`, `:197` | ERROR | module path | `error` | SI-5: `REST_API`. Stays ERROR |
| `!! Shutting down tracker API server on socket address: … in 15s !!`, `All connections closed…` | `signals.rs` | INFO | `torrust_tracker_axum_server::signals` | as for the HTTP tracker | As for the HTTP tracker |

## 6. Health check API

| Line (message) | Source | Level | Target | Fields | Becomes |
| --- | --- | --- | --- | --- | --- |
| `Starting on: http://<configured address>` | `packages/axum-health-check-api-server/src/server.rs:88` | INFO | `HEALTH CHECK API` | none | SI-10: replaced by `Starting health check API` with `service_role`, `instance_index`, `bind_address`; this line is logged before the bind, so it already has the meaning D4 gives it |
| `Started health check API` | `server.rs:111-118` | INFO | `HEALTH CHECK API` | `service_role` (quoted today), `instance_index`, `service_binding` | SI-10: after the registration, and the `Bound health check API socket` line between the bind and the spawn; SI-8: `service_role` unquoted |
| `Started on: http://…` | `server.rs:134` | INFO | `HEALTH CHECK API` | none | SI-11: removed; the E2E runner and the native fixture read `service_binding` instead |
| `Stopped server running on: http://…` | `src/bootstrap/jobs/health_check_api.rs:67` | INFO | `HEALTH CHECK API` | none (address in the message) | SI-14: a plain sentence with a `service_binding` field |
| `the health check job failed` | `handlers.rs:65` | ERROR | module path | `service_binding`, `join_error` | Stays ERROR |
| `!! Shutting down health check API server on socket address: … !!`, `All connections closed…` | `signals.rs` | INFO | `torrust_tracker_axum_server::signals` | as for the HTTP tracker | As for the HTTP tracker |

## 7. Event listeners

| Line (message) | Source | Level | Target | Fields | Becomes |
| --- | --- | --- | --- | --- | --- |
| `Starting swarm coordination registry event listener` | `packages/swarm-coordination-registry/src/statistics/event/listener.rs:43` | INFO | `SWARM_COORDINATION_REGISTRY` | none | Stays: a state change, once. Already named and in underscore style |
| `Starting tracker core in-memory statistics event listener`, `… persistent completed statistics event listener` | `packages/tracker-core/src/statistics/event/listener.rs:68`, `:84` | INFO | `TRACKER_CORE` | none | Stays |
| `Starting HTTP tracker core event listener` | `packages/http-core/src/statistics/event/listener.rs:51` | INFO | `HTTP TRACKER` | `enabled_instances`, `disabled_instances` (SI-1) | SI-6: `HTTP_TRACKER` |
| `Starting UDP tracker core event listener`, `… server event listener`, `… server event listener (banning)` | `packages/udp-core/src/statistics/event/listener.rs:48`, `packages/udp-server/src/statistics/event/listener.rs:49`, `packages/udp-server/src/banning/event/listener.rs:61` | INFO | `UDP TRACKER` | `enabled_instances`, `disabled_instances` on the first two | SI-6: `UDP_TRACKER` |
| `Received cancellation request, draining … event listener` (seven listeners) | the same files (`listener.rs:58`, `:106`, `:134`, `:76`, `:73`, `:150`, `:140`) | INFO | the listener's target | none | Stays INFO: the state change "draining". SI-6: target rename |
| `Event listener drained its queue after cancellation` | `packages/events/src/drain.rs:152` (WARN variant at `:142`) | INFO | listener's target | `listener` (quoted), `outcome` (quoted), `processed`, `lost_to_lag` | SI-8/SI-9: quote and duration cleanup if a duration is added; SI-6: target |
| `… event listener finished`, `… receiver closed`, `… receiver lagged by N events` | the listener files | INFO / INFO / WARN | listener's target | none (count in the message for the lag line) | The lag line is a WARN about lost events: stays. The count becomes a field with SI-5/SI-9 if touched; not a lifecycle line of a clean run |
| `… listener … unknown` (statistics policy lookup returns `None`) | `http-core` `listener.rs:144`, `udp-core` `:141`, `udp-server` `:140` | ERROR | listener's target | `service_role`, `instance_index` | Stays ERROR (SI-1, D8) |

## 8. Periodic jobs

| Line (message) | Source | Level | Target | Fields | Becomes |
| --- | --- | --- | --- | --- | --- |
| `Cleaning up torrents (executed every N secs) ...`, `Cleaned up torrents in: N ms` | `src/bootstrap/jobs/torrent_cleanup.rs:59`, `:61` | INFO | module path | none (values in the message) | SI-5: a named target for the job; SI-9: `interval_in_secs`, `elapsed_in_ms` fields; SI-14: DEBUG, one line per tick (the lifecycle is the start and the stop) |
| `Stopping torrent cleanup job ...` | `torrent_cleanup.rs:53` | INFO | module path | none | SI-5: named target |
| `Stopping peers activity metrics update job ...` (and the weak-pointer variant) | `packages/swarm-coordination-registry/src/statistics/activity_metrics_updater.rs:44`, `:51` | INFO | module path | none | SI-5: named target |
| `Starting … job` of the two periodic jobs | none today | | | | SI-5/SI-10: the periodic jobs get a start line with their own target (D2: one target for each periodic job) |

## 9. Metrics registration

| Line (message) | Source | Level | Target | Fields | Becomes |
| --- | --- | --- | --- | --- | --- |
| 28 lines `type="counter" name="…" unit=Some(Count) description=Some(MetricDescription("…"))` | the crate `torrust-metrics` (outside this repository), span `initialize` | INFO | `METRICS` | `type`, `name`, `unit`, `description` as `Debug` values | SI-21 (blocked on a `torrust-metrics` release): the crate logs at DEBUG with `Display` values; the tracker logs one `Registered metrics counters=<n> gauges=<n>` |

## Start sequences of the REST API and the health check API

Traced in the code of `develop` `ac0e08779`, as decision D4 asks (D4 had traced only the UDP and HTTP trackers).

**REST API** (`src/bootstrap/jobs/tracker_apis.rs`, `packages/axum-rest-api-server/src/server.rs`):

1. `tracker_apis.rs:89-93`: TLS material is loaded first when configured (`make_rust_tls`, which logs `Using https: cert path` and `key path` from `tls.rs:38-39`). It fails with `Error::Tls` before any bind.
2. `server.rs:171`: `std::net::TcpListener::bind(launcher.bind_to)` binds the socket (`Error::Bind` on failure), then `set_nonblocking` and `local_addr` (each can fail with `Error::Listener`), then `ServiceBinding::new`, the router and the server future are built.
3. `server.rs:225-226`: `Starting on: <protocol>://<local_addr>` and `Started on: <protocol>://<local_addr>`, one after the other, both after the bind and both before the serving task is spawned (`:227`). There is **no** `Starting` line before the bind.
4. `server.rs:139-141`: `Started tracker API` with `service_binding` (and `public_url`), after the runtime is started and **before** the registration.
5. `server.rs:145`: `form.register(ServiceRegistration::new(…))`. On failure the token is cancelled, both tasks are aborted and `Error::Registration` is returned.

**Health check API** (`src/bootstrap/jobs/health_check_api.rs`, `packages/axum-health-check-api-server/src/server.rs`): there is no job-level `Starting` line.

1. `server.rs:88`: `Starting on: http://<configured bind address>`, **before** the bind: the one start line that is true when it is printed.
2. `server.rs:90` onward: bind, `set_nonblocking`, `local_addr`, `ServiceBinding::new`, the server built from the listener (`custom_axum_server`); the failures are `Error::Bind` and `Error::Listener`. The health check API loads no TLS (HTTP only; HTTPS goes through a reverse proxy).
3. `server.rs`, after the build: the serving task and the shutdown controller are spawned.
4. `server.rs:111-118`: `Started health check API` with `service_role`, `instance_index` and `service_binding` as event fields, **before** the registration.
5. `server.rs:120-131`: it registers itself; on failure it cancels, aborts and returns `Error::Registration`.
6. `server.rs:134`: `Started on: http://<local_addr>`, **after** the registration.

**Result.** D4 holds for both services without a structural change: each has the three moments "before the bind", "socket bound", "registered", and between the second and the third something can fail (`ServiceBinding::new`, building the server, the registration). The differences D4 and its SIs must keep in mind:

- The REST API prints its `Starting on:` after the bind (like the UDP and HTTP trackers) and has no `Starting` line before it; SI-10 adds one. The health check API already prints a `Starting on:` line before the bind with the configured address; SI-10 turns it into `Starting health check API` with fields rather than adding a second line.
- The health check API logs `Started on:` after the registration while the other three log it before; SI-11 removes the text in all four, so the difference disappears.
- TLS is loaded before the bind in the HTTP tracker and the REST API only. The `Starting` line of the HTTP tracker is before TLS loading (`http_tracker.rs:70`, TLS `:76`); the `Starting` line of the REST API will be too.

## Findings against the decisions

None contradicts a decision. Four points the later sub-issues should know:

1. **Two target constants for `torrust_tracker`.** `PROCESS_LOG_TARGET` and `STANDALONE_TARGET` name the same string. D2 renames `torrust_tracker` to `APPLICATION` for process lines; SI-6 must decide for the `startup_failure`, `usage_error`, `help` and `panic` records (rename them too, or exclude them explicitly) and update both constants.
2. **JSON records carry no span fields.** An identity that only a span carries (`service_role`, `instance_index` on the lines logged inside `start_job`) is not in the default output. This is the open point of D5 and of SI-12; this issue only records it.
3. **`service_role` and `service_binding` print quoted** at the health check line (`service_role`) and at five UDP launcher sites (`service_binding`); SI-8 fixes the form.
4. **Readers.** The E2E runner, the native fixture, the signal and shutdown-policy tests and the hung-component tests read the texts listed in the "Programs that read the log text" table of [decisions.md](decisions.md); each sub-issue that changes a line updates its readers in the same pull request.

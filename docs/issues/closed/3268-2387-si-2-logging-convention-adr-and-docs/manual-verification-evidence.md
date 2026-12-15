---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3268-2387-si-2-logging-convention-adr-and-docs/ISSUE.md
last-updated-utc: "2026-12-14 20:13"
---

# Manual Verification Evidence

## Purpose

Record how the reference was used by a reader (M1) and by a contributor (M2). This issue changes no code, so there is no tracker run: the verification reads the documents the way their readers do.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-14 17:41
- Artifact under test: the pull request of issue #3268 (commits `docs(adrs): [#3268] define the lifecycle logging convention`, `docs(logging): [#3268] add the convention and the catalogue of lifecycle lines`, and the inventory and skill commits that follow it).
- Operating system / environment: Linux, `develop` `ac0e08779`; the baseline is the text capture `baseline-lifecycle-logs.md` of 2026-11-23 (it predates #2766 and SI-1, which the inventory notes).
- Prerequisites and setup performed: none beyond the checkout.

## Verification Processes

### V1 - Use the reference as an operator

- Goal: ten lines taken at random from the baseline capture are each found, using only `docs/logging.md` and the inventory, with what they look like in the target state.
- Initial state: the documents of this pull request.
- Status: `DONE`

#### Steps Performed

1. Listed the records of `baseline-lifecycle-logs.md`: the lines that start with a timestamp, which are 142 (the capture's 254 lines include the indented lines of the configuration dump). Chose ten with `random.sample` seeded with the issue number (`random.seed(3268)`). The sample gives indices into that list of 142; the table gives each as `index (line of the file)`.
2. For each, searched the inventory and `docs/logging.md` for the message text with `grep -n`.

#### Observed Result

| Index (file line) | Message | Found in |
| --- | --- | --- |
| 7 (159) | `METRICS` registration of `swarm_coordination_registry_torrents_inactive_total` | inventory section 9 (28 lines, SI-21 replaces them with one summary line); `docs/logging.md` catalogue, row `Registered metrics` |
| 18 (170) | `METRICS` registration of `http_tracker_core_requests_received_total` | the same |
| 29 (181) | `METRICS` registration of `udp_tracker_server_performance_avg_processing_time_ns` | the same |
| 48 (200) | `Starting on: http://0.0.0.0:7070` | inventory section 4 (HTTP tracker): replaced by `Bound HTTP tracker socket` (SI-10, SI-11, SI-7 for the slash); catalogue rows `Starting <service>`, `Bound <service> socket` |
| 59 (211) | `Started health check API` | inventory section 6 and the traced start sequence; catalogue row `Started <service>` |
| 65 (217) | `HTTP TRACKER: request …` (a request log of the readiness request) | not a lifecycle line: the baseline lists lines 174 to 181 as "Readiness request … request logs, not lifecycle logs"; the inventory says so in "Not in this inventory", which was added after this check |
| 95 (247) | `Stopping peers activity metrics update job ...` | inventory section 8 (named target, SI-5) |
| 103 (255) | `All connections closed, shutting down server in address 0.0.0.0:7070` | inventory section 4 (`signals.rs`, SI-8 for the identity field) |
| 110 (262) | `Event listener drained its queue after cancellation` (UDP tracker core) | inventory section 7; catalogue row for the listeners in the stop table |
| 131 (283) | `Event listener drained its queue after cancellation` (tracker core) | the same |

#### Conclusion

Nine of the ten lines are lifecycle lines and each is found with its target state. The tenth is a request log, which is outside the lifecycle by the baseline's own words; the first draft of the inventory did not say that, so the sentence "Not in this inventory" was added. The expected result is met.

### V2 - Use the skill as a contributor

- Goal: follow the skill for a made-up new lifecycle line and reach one answer with no contradiction between the skill and the documents.
- Initial state: the skill `structured-runtime-logging`, `docs/logging.md` and the ADR of this pull request.
- Status: `DONE`

#### Steps Performed

1. Made-up line: the UDP IP-ban cleanup job finishes a pass and wants to say how many bans it removed and how long it took.
2. Followed the skill: step 1 (the convention section and the nearest catalogue row: the periodic jobs and the per-tick cleanup row of the inventory); step 2 (target, level, fields from the page).

#### Observed Result

- Target: `UDP_TRACKER` ("UDP tracker services, their event listeners and the IP-ban cleanup job", table "Targets"; today `UDP TRACKER`, SI-6).
- Level: `DEBUG`: it is a line per tick, not a state change (table "Levels"; the inventory gives the same level to the torrent cleanup tick).
- Fields: `elapsed_in_ms` (a measured duration, "Fields" and "Values") and a count field of its own; no `Debug` values.
- Steps 4 to 6 of the skill: update the readers, add a row to the catalogue (and an entry to "Changes in 4.0.0" only if an operator would see a change), stop and ask when a rule must change.
- The skill, the page and the ADR give the same answer (section 1 "Targets", section 5 "Durations", section 6 "Levels" of the ADR).

#### Conclusion

The skill and the documents give one answer for target, level and fields. The expected result is met.

## Failures and Follow-up

V1 found one gap (request logs were not said to be out of scope); fixed in the inventory in the same pull request. No other failure.

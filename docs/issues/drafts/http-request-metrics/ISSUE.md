---
schema-version: 1
doc-type: issue
issue-type: feature
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/http-request-metrics/ISSUE.md
branch: "{issue-number}-http-request-metrics-spec"
related-pr: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/drafts/request-log-levels/EPIC.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
    - packages/axum-http-server/src/v1/routes.rs
    - packages/axum-rest-api-server/src/routes.rs
    - packages/axum-health-check-api-server/src/server.rs
    - packages/http-core/src/event.rs
    - docs/adrs/20261105132341_define_the_stats_and_metrics_endpoints_and_require_help_and_type_in_prometheus_output.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Count requests by status and measure latency in the three HTTP services

**Follow-up of the draft EPIC** [`request-log-levels`](../request-log-levels/EPIC.md) (Log refused requests at DEBUG). It is not part of that EPIC and it is not planned for 4.0.0. The maintainer decided this on 2026-12-15 ([decision of 2026-12-15](../../closed/1166-review-tracing-levels/ISSUE.md#later-decision-2026-12-15-the-counters-are-split-out)): the EPIC changes log levels only, and the counters are created after the error-event contract is defined. This draft was sub-issue SI-7 of the EPIC until then. It does not need the error-event contract (a request count by status is not an error event), but it is a new feature that the decision leaves out of 4.0.0.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decision 5 and the principle; three rows of "Metrics that are missing today". The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: sub-issues SI-4 and SI-5 of the EPIC; the kind of latency metric (see Open Questions).
- Evidence of today's behavior: the [runtime check of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

The status and the latency of the requests of the HTTP tracker, the REST API and the health check API are in the metrics, so an operator does not need the access lines for them.

## Background

The access lines carry the status code and `latency_ms` of every request. After sub-issues SI-4 and SI-5 of the EPIC they are at `DEBUG` (the REST API keeps `INFO` for authenticated requests). The metrics do not have this data:

| Service | Metric today |
| --- | --- |
| HTTP tracker | `http_tracker_core_requests_received_total`: a count of requests, with no status |
| REST API | None |
| Health check API | None |

UDP has a model for latency: `udp_tracker_server_performance_avg_processing_time_ns`, a moving average per request kind.

The HTTP tracker answers `200` to a refused request, so its status label says little; the refusals are the follow-up draft `request-refusal-counters`. The status matters for `408` (the 5 s handler timeout, row H5 of the inventory, a symptom of load or of a fault) and for `5xx`.

## Scope

### In Scope

- For each of the three services: a counter of responses with a closed status label. The specification decides between the code and the class (`2xx`, `4xx`, `5xx`), and how an unknown code is bounded.
- For each of the three services: latency, in the metric kind chosen under the open question below.
- Where the measurement is taken (the request layer or the handlers) and how it reaches the counters. In the HTTP tracker and the REST API the `408` of the handler timeout is built outside the trace layer today, so a measurement inside that layer does not see it, unless SI-4 and SI-5 have moved the timeout. The REST API and the health check API have no event bus and no metrics repository today; the specification proposes one design for both.
- Whether the probes of the health check API are counted as requests of the probed services (row C5), and with which label if they are.
- A cardinality review before any code.
- Documentation of each metric; the entries of `docs/logging.md` that SI-4 and SI-5 of the EPIC wrote updated to name it.

### Out of Scope

- Refusals by reason: the follow-up draft [`request-refusal-counters`](../request-refusal-counters/ISSUE.md).
- Labels per route with client-controlled values, per client or per token.
- Histogram support in `torrust-metrics`, if the answer to the open question needs it: that is work in another repository, proposed to the maintainer and not done here.
- A log line for repeated timeouts: the follow-up draft [`repeated-request-timeout-warning`](../repeated-request-timeout-warning/ISSUE.md).
- UDP metrics.

## Architectural Decisions

- Related decisions: the [maintainer's decisions of 2026-12-14](../../closed/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14). After the ADR of issue #1166 is merged, that ADR governs this work.
- ADRs to create: none known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

Not applicable at draft time. The session that completes this draft fills it in if the design it proposes adds asynchronous work, a shared resource or a reusable test fixture.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Read what `torrust-metrics` supports and propose the latency metric | The open question answered by the maintainer |
| T2 | TODO | Design where the three services publish and store these metrics | The design in the specification |
| T3 | TODO | Cardinality review | Approved by the maintainer before code |
| T4 | TODO | Implement one service at a time | One pull request per service |
| T5 | TODO | Document | Metrics documentation; the entry in `docs/logging.md` for the release that ships the metrics, which is after 4.0.0 |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Read what `torrust-metrics` supports and propose the latency metric | Commit after focused validation and review. |
| T2 | Design where the three services publish and store these metrics | Commit after focused validation and review. |
| T3 | Cardinality review | Commit after focused validation and review. |
| T4 | Implement one service at a time | Commit after focused validation and review. |
| T5 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/http-request-metrics/ISSUE.md`
- [ ] Draft completed by the sub-issue session and approved by the maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the agent.

- 2026-12-14 18:03 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Drafted with the draft EPIC from the maintainer's decisions of 2026-12-14 and the inventory of #1166. Not approved as a final specification; no GitHub issue created.
- 2026-12-14 18:20 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 1 of PR 3276 (finding F4): M1 no longer expects an increase of exactly one; the metrics reads and the health check probes are requests too.
- 2026-12-15 12:50 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer split the counters and metrics out of the EPIC `request-log-levels` on 2026-12-15. This draft was its sub-issue SI-7 (folder `request-log-levels-si-7-http-request-metrics`) and is now a follow-up after 4.0.0. It takes open question 3 of the EPIC.
- 2026-12-22 16:21 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the measurement has to see the `408` of the handler timeout, which is built outside the trace layer (finding F19).
- 2026-12-22 16:23 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the documentation task no longer writes into "Changes in 4.0.0" (finding F28).
- 2026-12-22 16:51 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - The `408` is a symptom of load or of a fault; the log line for repeated timeouts is in the new follow-up draft `repeated-request-timeout-warning`.

## Acceptance Criteria

- [ ] AC1: After one request to each service, its response counter increases with the right status label.
- [ ] AC2: A request that hits the handler timeout of the HTTP tracker is counted with its own status value.
- [ ] AC3: Latency is readable for each service from `GET /api/v1/metrics`.
- [ ] AC4: Every label has a closed value set, and the worst-case series count is recorded.
- [ ] AC5: The three rows of "Metrics that are missing today" name the new metrics.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- Relevant tests for changed components, including tests that assert log output
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | One request per service | Read `GET /api/v1/metrics`; send one announce, one REST API request and one health check poll; read the metrics again | The specification states the expected increase of each counter under the counting policy it chose, because the two metrics reads are REST API requests themselves and one health check poll probes the HTTP tracker and the REST API. Without those, each counter increases by one with the status of the reply. Latency has a value | TODO | `manual-verification-evidence.md` section V1 |

Notes:

- Manual verification is mandatory even when automated tests pass. Record the actual commands, output and relevant tracker logs in `manual-verification-evidence.md`, created from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- Every recorded command result names the toolchain or runtime that produced it when one can affect behavior.

### Disposable Verification Scripts

None planned. If one is needed, record its path, purpose and removal owner here before creating it.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | Not yet verified |
| AC2 | TODO | Not yet verified |
| AC3 | TODO | Not yet verified |
| AC4 | TODO | Not yet verified |
| AC5 | TODO | Not yet verified |

## Risks and Trade-offs

- The REST API would count its own metrics requests, and the health check probes would count on the probed services. The specification says what is counted.
- The design may need an event bus for the REST API and the health check API, which is larger than a counter. The specification sizes it before the maintainer approves.
- A status label by code grows with every code a layer can return. Mitigation: a closed list plus `other`.
- Until this issue is done, the status and the latency of a request are in the `DEBUG` access lines only (the REST API keeps `INFO` for authenticated requests). Accepted by decision 3 and the decision of 2026-12-15.

## Open Questions for the Maintainer

It was open question 3 of the draft EPIC. It is asked when this issue is taken, not before.

1. **Which kind of metric carries latency?** The metrics the tracker exposes today are counters and gauges; UDP publishes a moving average (`udp_tracker_server_performance_avg_processing_time_ns`). Options: the same average per service; a histogram, which needs support in `torrust-metrics` first; or a small fixed set of latency buckets as counters. Recommended: decide in task T1 after reading what `torrust-metrics` supports; this draft does not guess.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.

## References

- The EPIC this follows (draft): [EPIC.md](../request-log-levels/EPIC.md)
- Decisions and inventory: [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md)
- Runtime check: [manual-verification-evidence.md](../../closed/1166-review-tracing-levels/manual-verification-evidence.md)

---
schema-version: 1
doc-type: issue
issue-type: feature
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels-si-6-refusal-counters/ISSUE.md
branch: "{issue-number}-request-log-levels-si-6-refusal-counters-spec"
related-pr: null
last-updated-utc: "2026-12-14 18:03"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/drafts/request-log-levels/EPIC.md
    - docs/issues/open/1166-review-tracing-levels/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/drafts/generalize-error-events/EPIC.md
    - docs/issues/drafts/inbound-rejection-counter/ISSUE.md
    - docs/adrs/20260727000000_events_are_objective_facts.md
    - docs/architecture/events.md
    - packages/udp-server/src/event.rs
    - packages/http-core/src/event.rs
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Count refused requests by reason, including refusals by policy

**Parent EPIC:** not created yet. Draft [`request-log-levels`](../request-log-levels/EPIC.md) - Log refused requests at DEBUG and count them. Sub-issue SI-6 of 8. `epic:` is `null` until that EPIC has a GitHub issue.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decisions 1 and 4 and the principle; three rows of "Metrics that are missing today". The decisions and the inventory are in the [specification of #1166](../../open/1166-review-tracing-levels/ISSUE.md).
- Depends on: Open Question 1 of the EPIC (the error-event contract); the answer to Open Question 2 (the border with `inbound-rejection-counter`).
- Working order and rules common to all sub-issues: [EPIC.md](../request-log-levels/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: the [runtime check of #1166](../../open/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

An operator reads from the metrics how many requests each server refused and why, without reading the log.

## Background

Phase 1 of the EPIC moves the lines of refused requests to `DEBUG`. The principle of the maintainer is that the data of a moved line must be in the metrics. Three kinds of data are missing (table "Metrics that are missing today" of #1166):

| Data | Today |
| --- | --- |
| The reason of a refused UDP request | `udp_tracker_server_errors_total` has no reason label, and it does not tell a refusal from a failure of the tracker |
| A refused HTTP tracker request, by reason | Nothing. `http_tracker_core_requests_received_total` counts requests only |
| A refusal by policy: torrent not whitelisted, announce key, API token | Nothing |

Decision 4 adds a reason of its own for policy refusals: they help maintainers find bugs in the application.

Two things constrain the design:

- Every counter is fed by an event ([Events ADR](../../../adrs/20260727000000_events_are_objective_facts.md)), and on 2026-08-19 the maintainer decided that no one-off error event is added before an error-event contract exists (draft EPIC [`generalize-error-events`](../generalize-error-events/EPIC.md)). The comments in `udp-server/src/event.rs` and `http-core/src/event.rs` say the same.
- The REST API has no event bus and no metrics of its own today, so a counter for refused tokens needs a place to live.

## Scope

### In Scope

- A closed set of refusal reasons shared by the servers, for example: malformed request, connection id, announce key (missing, unknown, expired), torrent not whitelisted, API token, feature disabled by configuration. The specification fixes the set and its names.
- UDP tracker: refusals counted by reason, and separately from failures of the tracker.
- HTTP tracker: refusals counted by reason.
- REST API: refused tokens counted. The specification decides where the counter lives.
- The events that feed the counters, under the error-event contract.
- A cardinality review before any code, like task T0 of the `inbound-rejection-counter` draft: the worst-case number of series and the size of the metrics responses.
- Documentation of each metric, its labels and their closed values; the entries of "Changes in 4.0.0" of Phase 1 updated to name the metric.

### Out of Scope

- A counter per malformed field and the UDP/HTTP parity tests: the draft `inbound-rejection-counter`.
- Requests by status and latency (SI-7).
- Labels with client-controlled values: the address, the peer id, the info hash, the token, the error text.
- Banning on refusals.

## Architectural Decisions

- Related decisions: the [maintainer's decisions of 2026-12-14](../../open/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14). After the ADR of issue #1166 is merged, that ADR governs this work.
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
| T1 | TODO | Settle the contract dependency with the maintainer | Open Question 1 of the EPIC answered |
| T2 | TODO | Fix the reason set and the border with `inbound-rejection-counter` | A table in the specification |
| T3 | TODO | Cardinality review | Approved by the maintainer before code |
| T4 | TODO | Events and counters, one server at a time | One pull request per server |
| T5 | TODO | Document | Metrics documentation; "Changes in 4.0.0" |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Settle the contract dependency with the maintainer | Commit after focused validation and review. |
| T2 | Fix the reason set and the border with `inbound-rejection-counter` | Commit after focused validation and review. |
| T3 | Cardinality review | Commit after focused validation and review. |
| T4 | Events and counters, one server at a time | Commit after focused validation and review. |
| T5 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/request-log-levels-si-6-refusal-counters/ISSUE.md`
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

## Acceptance Criteria

- [ ] AC1: For each refusal the runtime check of #1166 produced (invalid action, bad connection id, torrent not whitelisted on UDP and HTTP, missing parameter, no API token), a counter with the matching reason increases by one.
- [ ] AC2: A failure inside the tracker does not increase a refusal counter.
- [ ] AC3: Every label has a closed value set, documented, and the worst-case series count is recorded.
- [ ] AC4: The three rows of "Metrics that are missing today" name the new metrics.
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
| M1 | Refusals in the metrics | Repeat the requests of the runtime check of #1166; read `GET /api/v1/metrics` before and after | Each refusal adds one to the counter with its reason | TODO | `manual-verification-evidence.md` section V1 |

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

## Risks and Trade-offs

- Blocked for a long time on the contract. Then the reason of a refusal stays at `DEBUG` only. The EPIC tracks it; it is not silently dropped.
- Two counters count the same malformed request (this one by cause, `inbound-rejection-counter` by field). Mitigation: the documentation of both says so; neither is summed with the other.
- A reason set that is too fine becomes an API that is hard to change; one that is too coarse does not help find bugs. The specification justifies each value with a case of the inventory.
- Whether these metrics are on by default is Open Question 4 of the EPIC.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- Send a short final report to the EPIC coordinator: the pull request links and anything that affects another sub-issue.

## References

- Parent EPIC (draft): [EPIC.md](../request-log-levels/EPIC.md)
- Decisions and inventory: [specification of #1166](../../open/1166-review-tracing-levels/ISSUE.md)
- Runtime check: [manual-verification-evidence.md](../../open/1166-review-tracing-levels/manual-verification-evidence.md)

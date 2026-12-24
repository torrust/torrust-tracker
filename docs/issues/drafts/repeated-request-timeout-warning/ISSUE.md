---
schema-version: 1
doc-type: issue
issue-type: feature
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/repeated-request-timeout-warning/ISSUE.md
branch: "{issue-number}-repeated-request-timeout-warning-spec"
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
    - docs/issues/drafts/http-request-metrics/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Warn when requests time out repeatedly

**Follow-up of the draft EPIC** [`request-log-levels`](../request-log-levels/EPIC.md) (Log refused requests at DEBUG). It is not part of that EPIC and it is not planned for 4.0.0: on 2026-12-22, in the session of issue #1166, the maintainer asked for it as a future improvement to detect malfunctions that must not stop the release.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decision 6 (a condition that repeats per request is reported as a state, not as a line per request), for inventory row H5 and the same case in the REST API. The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: sub-issues SI-4 and SI-5 of the EPIC, which write the `408` record of one request. It does not need the error-event contract, because it adds a log line and no event.
- Line numbers are those of `develop` at `8d788161f`.

## Goal

When many requests of the HTTP tracker or the REST API time out in a short time, the default log says so once, and says once when it is over, so an operator learns that something may not be working.

## Background

The HTTP tracker and the REST API answer `408` to a request that takes more than 5 seconds (`DEFAULT_REQUEST_TIMEOUT` in `packages/axum-http-server/src/v1/routes.rs:30` and `packages/axum-rest-api-server/src/routes.rs:33`). After SI-4 and SI-5 each of them writes one record with the status `408`: at `DEBUG`, or at `INFO` for an authenticated REST API request.

One timeout says little. Many in a short time say that something is wrong, and high load is only one of the causes. The maintainer's example: a deployment adds database tables without indexes, and the queries are slow even when the server is idle. A lock, or a dependency that does not answer, looks the same from outside.

Without this issue the default log does not show that situation: the lines are at `DEBUG` or are mixed with the access lines of the REST API, and no metric counts them until the follow-up draft [`http-request-metrics`](../http-request-metrics/ISSUE.md) is done. A line per timeout at `WARN` is not the answer, because it floods the log during the incident, which is what the EPIC removes.

## Scope

### In Scope

- One `WARN` line when the timeouts of a listener reach a threshold inside a time window. It names the service and the listener (the `service_binding` field that the request lines already have, because a tracker can have several HTTP listeners), the number of timeouts and the window. It says that requests are timing out; it does not guess the cause.
- One `INFO` line, with the same `service_binding`, when the listener has had no such condition for a time the specification defines. On an idle server no request may arrive to notice it, so the end needs a timer or a task for each listener, which stops with the listener.
- Where the shared state lives. `packages/axum-server` already holds the request code that both servers share (`request_log.rs`, `request_id.rs`).
- The threshold, the window and the rule that keeps the state from changing back and forth. The specification proposes the values, and says whether they are constants or configuration.
- The HTTP tracker and the REST API, with one shared design and a separate state for each listener.
- Whether the design is shared with the state-change lines that SI-3 of the EPIC may add for the UDP tracker (a full request ring, a failed send).
- Documentation in `docs/logging.md`: the two lines and what to check when the `WARN` appears.

### Out of Scope

- The record of one timed-out request: SI-4 and SI-5 of the EPIC.
- A counter of `408` replies and the latency: the follow-up draft [`http-request-metrics`](../http-request-metrics/ISSUE.md). With it, an operator who has a monitoring system can alert on the same condition.
- Finding the cause of the timeouts (for example a log of slow database queries).
- The value of the timeout, and the reply sent to the client.
- Restarting, banning or any other automatic reaction.

## Architectural Decisions

- Related decisions: the [maintainer's decisions of 2026-12-14](../../closed/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14). After the ADR of issue #1166 is merged, that ADR governs this work.
- ADRs to create: none known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

It applies: the end of the condition needs asynchronous work for each listener (see the scope). The session that completes this draft fills it in as part of T1: who owns the timer or task, how it stops with its listener, and what happens to it at shutdown.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Design the state: threshold, window, end of the condition | The design in the specification, with its place, the timer or task that notices the end, and the design and ownership review; approved by the maintainer |
| T2 | TODO | Implement the state, apart from the servers | Unit tests with a stopped clock: below the threshold, at it, and back to normal |
| T3 | TODO | Use it in the HTTP tracker and the REST API | One test per server with a handler that never answers |
| T4 | TODO | Document | The lines in `docs/logging.md` and the entry for the release that ships them, which is after 4.0.0 |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Design the state: threshold, window, end of the condition | Commit after focused validation and review. |
| T2 | Implement the state, apart from the servers | Commit after focused validation and review. |
| T3 | Use it in the HTTP tracker and the REST API | Commit after focused validation and review. |
| T4 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/repeated-request-timeout-warning/ISSUE.md`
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

- 2026-12-22 16:51 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Drafted at the request of the maintainer, given in that session on 2026-12-22 while he reviewed the level of a timeout in PR 3276. Not approved as a final specification; no GitHub issue created.
- 2026-12-22 17:22 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 8 of PR 3276 (da2ce7): the risk names the `INFO` case (F41); the lines name the listener (F42); the end of the condition needs a timer or a task for each listener, and the place of the state is part of the design (F43).

## Acceptance Criteria

- [ ] AC1: When the timeouts of a listener reach the threshold inside the window, the default log has one `WARN` record with the service, its `service_binding`, the number of timeouts and the window.
- [ ] AC2: While the condition lasts, more timeouts write no further `WARN` record, unless the specification defines a bounded repetition.
- [ ] AC3: When the condition ends, the default log has one `INFO` record with the same `service_binding`, also when no other request arrives.
- [ ] AC4: Timeouts below the threshold write no `WARN` record.
- [ ] AC5: The state of one listener does not change that of another.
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
| M1 | Slow requests on an idle server | Make the requests of one service exceed the timeout (the specification names how, for example a database that answers slowly); send enough requests to reach the threshold; stop the fault and wait | One `WARN` record, then one `INFO` record after the fault is gone; no other record at `WARN` or above for the timeouts | TODO | `manual-verification-evidence.md` section V1 |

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

- A bad threshold makes the line useless: too low and it is noise, too high and it never appears. The specification gives the reason for its values, for a small and for a busy tracker.
- A client may be able to cause timeouts on purpose. The state bounds what it can write: one line per change, not one per request.
- Until this issue is done, no line of the default log says that timeouts repeat. Each one is at `DEBUG`, or at `INFO` among the access lines for an authenticated REST API request, so an operator has to look for them or use a monitor outside the tracker. Accepted by the maintainer on 2026-12-22, so that 4.0.0 is not delayed.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.

## References

- The EPIC this follows (draft): [EPIC.md](../request-log-levels/EPIC.md)
- Decisions and inventory: [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md)
- Runtime check: [manual-verification-evidence.md](../../closed/1166-review-tracing-levels/manual-verification-evidence.md)

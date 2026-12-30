---
schema-version: 1
doc-type: issue
issue-type: feature
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-refusal-counters/ISSUE.md
branch: "{issue-number}-request-refusal-counters-spec"
related-pr: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/drafts/request-log-levels/EPIC.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/drafts/generalize-error-events/EPIC.md
    - docs/issues/drafts/inbound-rejection-counter/ISSUE.md
    - docs/adrs/20260727000000_events_are_objective_facts.md
    - docs/architecture/events.md
    - packages/udp-server/src/event.rs
    - packages/http-core/src/event.rs
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Count refused requests by reason, and replies that could not be sent

**Follow-up of the draft EPIC** [`request-log-levels`](../request-log-levels/EPIC.md) (Log refused requests at DEBUG). It is not part of that EPIC and it is not planned for 4.0.0. The maintainer decided this on 2026-12-15 ([decision of 2026-12-15](../../closed/1166-review-tracing-levels/ISSUE.md#later-decision-2026-12-15-the-counters-are-split-out)): the EPIC changes log levels only, and the counters are created after the error-event contract is defined. This draft was sub-issue SI-6 of the EPIC until then.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decisions 1, 4 and 6 and the principle; four rows of "Metrics that are missing today". The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: the error-event contract (sub-issue 1 of the draft EPIC [`generalize-error-events`](../generalize-error-events/EPIC.md)), which does not exist yet; the border with `inbound-rejection-counter` (see Open Questions).
- Evidence of today's behavior: the [runtime check of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

An operator reads from the metrics how many requests each server refused and why, without reading the log.

## Background

The EPIC `request-log-levels` moves the lines of refused requests to `DEBUG`. The principle of the maintainer is that the data of a moved line must be in the metrics. Four kinds of data are missing (table "Metrics that are missing today" of #1166):

| Data | Today |
| --- | --- |
| The reason of a refused UDP request | `udp_tracker_server_errors_total` has no reason label, and it does not tell a refusal from a failure of the tracker |
| A refused HTTP tracker request, by reason | Nothing. `http_tracker_core_requests_received_total` counts requests only |
| A refusal by policy: torrent not whitelisted, announce key, API token | Nothing |
| A UDP reply that could not be sent (row U8) | Nothing. Its `WARN` line goes to `DEBUG` in sub-issue SI-3 of the EPIC |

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
- UDP tracker: replies that could not be sent, counted (decision 6). It is not a refusal, but it needs a new event and waits for the same contract.
- The events that feed the counters, under the error-event contract.
- A cardinality review before any code, like task T0 of the `inbound-rejection-counter` draft: the worst-case number of series and the size of the metrics responses.
- Documentation of each metric, its labels and their closed values; the entries of `docs/logging.md` that the EPIC wrote for the moved lines updated to name the metric.

### Out of Scope

- A counter per malformed field and the UDP/HTTP parity tests: the draft `inbound-rejection-counter`.
- Requests by status and latency: the follow-up draft [`http-request-metrics`](../http-request-metrics/ISSUE.md).
- Labels with client-controlled values: the address, the peer id, the info hash, the token, the error text.
- Banning on refusals.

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
| T1 | BLOCKED | Wait for the error-event contract | The contract exists and this specification is checked against it |
| T2 | TODO | Fix the reason set and the border with `inbound-rejection-counter` | A table in the specification |
| T3 | TODO | Cardinality review | Approved by the maintainer before code |
| T4 | TODO | Events and counters, one server at a time | One pull request per server |
| T5 | TODO | Document | Metrics documentation; the entry in `docs/logging.md` for the release that ships the metrics, which is after 4.0.0 |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Wait for the error-event contract | Commit after focused validation and review. |
| T2 | Fix the reason set and the border with `inbound-rejection-counter` | Commit after focused validation and review. |
| T3 | Cardinality review | Commit after focused validation and review. |
| T4 | Events and counters, one server at a time | Commit after focused validation and review. |
| T5 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/request-refusal-counters/ISSUE.md`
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
- 2026-12-15 12:50 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer split the counters out of the EPIC `request-log-levels` on 2026-12-15. This draft was its sub-issue SI-6 (folder `request-log-levels-si-6-refusal-counters`) and is now a follow-up after 4.0.0, blocked on the error-event contract. It also takes the failed-send counter from SI-3 and open questions 2 and 4 of the EPIC.
- 2026-12-15 13:04 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - Review round 3 of PR 3276 (finding F15): the risk of a long block says that the reason of an HTTP tracker refusal is not at `DEBUG` either unless Open Question 7 of the EPIC is answered yes.
- 2026-12-15 16:54 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - The maintainer answered Question 7 of the EPIC: SI-4 adds the reason of an HTTP tracker refusal at `DEBUG`. The risk of a long block is updated.
- 2026-12-22 16:23 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the documentation task no longer writes into "Changes in 4.0.0" (finding F28).

## Acceptance Criteria

- [ ] AC1: For each refusal the runtime check of #1166 produced (invalid action, bad connection id, torrent not whitelisted on UDP and HTTP, missing parameter, no API token), a counter with the matching reason increases by one.
- [ ] AC2: A failure inside the tracker does not increase a refusal counter.
- [ ] AC3: Every label has a closed value set, documented, and the worst-case series count is recorded.
- [ ] AC4: A send that fails increases the failed-send counter by one.
- [ ] AC5: The four rows of "Metrics that are missing today" name the new metrics.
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
| AC5 | TODO | Not yet verified |

## Risks and Trade-offs

- Blocked for a long time on the contract. Then the reason of a refusal stays at `DEBUG` only (for the HTTP tracker, SI-4 of the EPIC adds it there; its closed list of reasons is a start for the one of this counter). The close-out of the EPIC records this draft as the owner of each missing metric, and the ADR of #1166 lists them; it is not silently dropped.
- Adding these counters after 4.0.0 may be a breaking change for readers of the metrics (a new label on `udp_tracker_server_errors_total`). The maintainer accepted this on 2026-12-15.
- Two counters count the same malformed request (this one by cause, `inbound-rejection-counter` by field). Mitigation: the documentation of both says so; neither is summed with the other.
- A reason set that is too fine becomes an API that is hard to change; one that is too coarse does not help find bugs. The specification justifies each value with a case of the inventory.

## Open Questions for the Maintainer

They were open questions 2 and 4 of the draft EPIC. They are asked when this issue is taken, not before.

1. **Who counts what, between this issue and `inbound-rejection-counter`?** Recommended: that draft keeps the per-field counter for malformed values (its ADR asks for it); this issue adds one counter per layer with a closed `reason` label, where "malformed value" is one reason among the others. The two are read for different questions (which field breaks clients; why requests are refused), so a malformed request is in both, and the documentation says so.
2. **Are these metrics for operators or for maintainers?** Question 10 of the `inbound-rejection-counter` draft (same endpoint always on, off by default, or a separate endpoint) is still open and applies here. Recommended: decide it once, there, and this issue follows.
3. **Is the failed-send event an "error event" under the decision of 2026-08-19?** It reports what the server did, like the existing response events, and not why a client was refused. If it is not, it could be added before the contract.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.

## References

- The EPIC this follows (draft): [EPIC.md](../request-log-levels/EPIC.md)
- Decisions and inventory: [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md)
- Runtime check: [manual-verification-evidence.md](../../closed/1166-review-tracing-levels/manual-verification-evidence.md)

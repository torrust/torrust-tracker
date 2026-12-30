---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels-si-3-udp-per-request-warnings/ISSUE.md
branch: "{issue-number}-request-log-levels-si-3-udp-per-request-warnings-spec"
related-pr: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/drafts/request-log-levels/EPIC.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
    - packages/udp-server/src/server/request_buffer.rs
    - packages/udp-server/src/server/processor.rs
    - docs/issues/drafts/request-refusal-counters/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Do not write a `WARN` line per request for a full UDP request ring or a failed send

**Parent EPIC:** not created yet. Draft [`request-log-levels`](../request-log-levels/EPIC.md) - Log refused requests at DEBUG. Sub-issue SI-3 of 6. `epic:` is `null` until that EPIC has a GitHub issue.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decision 6, for the log lines; inventory rows U7 and U8. The counter for a reply that could not be sent is not here: by the maintainer's [decision of 2026-12-15](../../closed/1166-review-tracing-levels/ISSUE.md#later-decision-2026-12-15-the-counters-are-split-out) it is in the follow-up draft [`request-refusal-counters`](../request-refusal-counters/ISSUE.md). The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: the ADR of issue #1166.
- Working order and rules common to all sub-issues: [EPIC.md](../request-log-levels/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: the [runtime check of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

Under load or on a broken network path, the UDP tracker does not write one `WARN` line per request: the log shows at most the change of state.

## Background

Two `WARN` lines repeat per request without being refusals:

- Row U7, `packages/udp-server/src/server/request_buffer.rs:113`: the ring of active requests is full and the oldest unfinished request is aborted. One line per aborted request. `udp_tracker_server_requests_aborted_total` already counts it.
- Row U8, `packages/udp-server/src/server/processor.rs:166`: the reply could not be sent (`send_to` failed). The line carries the whole payload (`?payload`). Nothing counts it.

Decision 6: a condition that repeats per request is a state and a counter. Under overload these lines are written at the rate of the traffic, at the moment the tracker can least afford it. The runtime check of #1166 did not run these rows (they need a load or a fault); they were read in the code.

## Scope

### In Scope

- Row U7 goes to `DEBUG`.
- Row U8 goes to `DEBUG` and loses the payload. Today its fields are the error, `bytes_count` and the payload: the client address is only in the span, which the default `json` style does not write, and the request id is nowhere. The line keeps the error and `bytes_count` and gains the client address and the request id. The request id has to be passed from `handle_packet` to `send_response`, the same change that SI-2 needs for row U9: the first of the two to land makes it.
- The span of `send_response` (`#[instrument(skip(self))]`, `processor.rs:123`) also records `response`, the decoded reply, and the text styles (`full`, `pretty`, `compact`) print the span with the line. The span skips it, so that the reply does not come back through the span. The span also records `opt_req_kind`, which for an announce holds the whole decoded request (`packages/udp-server/src/event.rs:75`), with the peer id and the info hash. The span skips it too, or records only the kind of the request.
- Decide, in the specification, whether one `WARN` is written when the state changes (the ring fills for the first time; sends start to fail) and one `INFO` when it clears, and how the state is bounded in time so that it cannot flap once per request.
- The entries in "Changes in 4.0.0".

### Out of Scope

- A counter for replies that could not be sent. It needs a new event, so it waits for the error-event contract with the other counters: the follow-up draft [`request-refusal-counters`](../request-refusal-counters/ISSUE.md). Until then a failed send is visible at `DEBUG` only, and "Changes in 4.0.0" says so.
- The size or the policy of the request ring.
- Row U9 (its fields are in SI-2) and row U10.
- The payload of a successful send. `processor.rs:171-175` adds `?payload` to the `sent ...` record only when the `TRACE` level is enabled, so it is never written at the `debug` threshold or above. It stays as it is.
- The `Handling Packets` record (`packages/udp-server/src/handlers/mod.rs:92`), which writes the raw request with its payload at `DEBUG`. It is a developer's line that is off by default, and the [ADR of #1166](../../../adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md) leaves it as it is.
- Refusals (SI-2).

## Architectural Decisions

- Related decisions: the [maintainer's decisions of 2026-12-14](../../closed/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14). After the ADR of issue #1166 is merged, that ADR governs this work.
- ADRs to create: none known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

Not applicable at draft time. The session that completes this draft fills it in if the design it proposes adds asynchronous work, a shared resource or a reusable test fixture.

## Bug-Fix Process

The work changes levels by a decision, but what it changes is a defect in substance (Bug-Fix Process of the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md#bug-fix-process)), so the session follows the [`fix-bug`](../../../../.claude/skills/fix-bug/SKILL.md) skill:

- Defect: two conditions that last for a time write one `WARN` line per request, at the rate of the traffic, and one of them carries the whole payload.
- Reproduction: not done yet. The runtime check of #1166 did not run rows U7 and U8, which need a load or a fault. The session that completes this draft reproduces them, or records why it cannot, before the specification is reviewed.
- Red before green: task TR adds the regression test and records its failing run in `manual-verification-evidence.md` before the fix.
- Recheck: the manual scenarios below repeat the reproduction on the fixed build, after the last production change.

## Regression Test Strategy

A test at the level of the two functions: the ring aborts several requests, and several sends fail, with at most one record at `WARN` in each case. That fits both answers to T1 (a state-change line or none). The specification names the seam of the failed send (a socket that fails). Both fail today because there is one `WARN` line per request.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Decide the state-change lines | The design in the specification, approved by the maintainer |
| TR | TODO | Regression test, seen red before the fix | Several aborted requests and several failed sends each fail because of one `WARN` line per request |
| T2 | TODO | Move the two lines to `DEBUG`; remove the payload | Tests at the level of the two functions |
| TG | TODO | Green run and recheck | TR passes; the manual scenarios are repeated on the build of the last production change, both recorded in `manual-verification-evidence.md` |
| T3 | TODO | Document | The entries in "Changes in 4.0.0", which say that a failed send has no counter yet |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Decide the state-change lines | Commit after focused validation and review. |
| TR | Regression test | Run it red and record the run; commit it with the fix that makes it green, so that every commit passes its tests. |
| T2 | Move the two lines to `DEBUG`; remove the payload | Commit after focused validation and review. |
| TG | Green run and recheck | Commit the evidence. |
| T3 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/request-log-levels-si-3-udp-per-request-warnings/ISSUE.md`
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
- 2026-12-14 18:20 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 1 of PR 3276 (finding F3): AC3 is about the threshold, and the payload of a successful send (written only when `TRACE` is enabled) is named as out of scope.
- 2026-12-14 18:41 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 2 of PR 3276 (finding F8): AC3 is only about the failed-send record; the `Handling Packets` record, which carries the request payload at `DEBUG`, is named as out of scope.
- 2026-12-15 12:50 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer split the counters out of the EPIC on 2026-12-15: the EPIC changes log levels only. The failed-send event and counter left this draft (scope item, task T3, the second half of AC2) and are in the follow-up draft `request-refusal-counters`; the title changed with it.
- 2026-12-22 16:21 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the failed-send line gains the client address and the request id, which it does not have today, and the span no longer records the reply (finding F20); the bug sections link `fix-bug` and name the regression test (finding F23), with task TR before the fix.
- 2026-12-22 16:54 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 7 of PR 3276 (da2ce7): the regression test and AC2 fit both answers to T1 (F34); the span does not print the decoded request either (F38). The plan has a task for the green run and the recheck (F35), and the reason for committing the test with its fix is corrected (F36).
- 2026-12-22 18:13 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - The ADR of issue #1166 is written: it does not decide the level of the `Handling Packets` record, which stays as it is.
- 2026-12-22 20:13 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - The maintainer decided on 2026-12-22 that the `Handling Packets` record stays at `DEBUG` with the raw packet; the ADR now says so, which corrects the entry of 18:13 UTC.

## Acceptance Criteria

- [ ] AC1: With the request ring full, the default log has no line per aborted request.
- [ ] AC2: The default log has no line per failed send.
- [ ] AC3: The record of a failed send has the client address, the request id and the error, and no payload, no decoded request and no decoded reply, in its own fields or in those of its span, at any threshold and in every style.
- [ ] AC4: If state-change lines are added, a test shows they are written once per change and not once per request.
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
| M1 | Full ring | Start the tracker with a small ring (the specification names how) and send more concurrent requests than it holds | No `WARN` per request; `udp_tracker_server_requests_aborted_total` increases | TODO | `manual-verification-evidence.md` section V1 |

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

- Between this sub-issue and the follow-up draft `request-refusal-counters`, nothing counts a failed send and the default log does not show one. Accepted by decision 3 and the decision of 2026-12-15. Mitigation: the state-change line, if the maintainer wants it, and the entry in "Changes in 4.0.0".
- A failed send is hard to produce in a test. The specification names the seam (a socket that fails) before the implementation starts.
- Without any line, an operator may not notice overload. Mitigation: the existing counter of aborted requests, and the state-change line if the maintainer wants it.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- Send a short final report to the EPIC coordinator: the pull request links and anything that affects another sub-issue.

## References

- Parent EPIC (draft): [EPIC.md](../request-log-levels/EPIC.md)
- Decisions and inventory: [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md)
- Runtime check: [manual-verification-evidence.md](../../closed/1166-review-tracing-levels/manual-verification-evidence.md)

---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels-si-2-udp-refusals-at-debug/ISSUE.md
branch: "{issue-number}-request-log-levels-si-2-udp-refusals-at-debug-spec"
related-pr: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/drafts/request-log-levels/EPIC.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
    - packages/udp-server/src/handlers/error.rs
    - packages/udp-server/src/error.rs
    - packages/udp-server/tests/server/contract.rs
    - docs/issues/closed/1447-change-logging-threshold-connection-id-error/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Log UDP refusals at `DEBUG` and tracker failures as one `ERROR`

**Parent EPIC:** not created yet. Draft [`request-log-levels`](../request-log-levels/EPIC.md) - Log refused requests at DEBUG. Sub-issue SI-2 of 6. `epic:` is `null` until that EPIC has a GitHub issue.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decisions 1, 2 and 4; inventory rows U1, U2 and U3, and the missing fields of row U9. The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: SI-1 (the absence assertion).
- Working order and rules common to all sub-issues: [EPIC.md](../request-log-levels/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: the [runtime check of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

A UDP packet the tracker refuses because of the client writes no line above `DEBUG`, and a failure inside the tracker writes one `ERROR` line with the request id.

## Background

The UDP error handler has two log functions (`packages/udp-server/src/handlers/error.rs`): `log_connection_cookie_error` writes `WARN` (row U1, lines 103 and 105) and `log_non_cookie_error` writes `ERROR` for every other error (rows U2 and U3, lines 119 and 121). The second one does not tell a client's mistake (a packet that does not parse, an invalid announce event, a torrent that is not whitelisted) from a failure of the tracker. The runtime check of #1166 measured a 471-byte `ERROR` record for a 16-byte packet.

A good UDP request writes nothing at `INFO`, so these lines are the only output a client can cause, and UDP source addresses can be forged. This is the flooding case A9 of EPIC #2411 and the noise of issue #1448.

Decision 2 moves the connection-id line to `DEBUG` too. That reverses issue #1447, which chose `WARN` because the log was then the main way to see these errors; today `udp_tracker_server_connection_id_errors_total` counts them and the ban service acts on them.

## Scope

### In Scope

- Classify every variant of the server's `Error` in one place as caused by the client or by the tracker. The specification lists the variants one by one with their class. A variant that cannot be classified stays `ERROR`.
- Client-caused: one `DEBUG` line with the fields of today's line (rows U1 and U2).
- Tracker-caused: one `ERROR` event with the request id, as rule 7 of ADR `20261125175726` asks (row U3).
- Row U9 (`packages/udp-server/src/server/processor.rs:156`, the reply could not be encoded) is a failure of the tracker and stays at `ERROR`, but its line has only the error. It gains the client address and the request id, so that AC3 holds for it. The request id is created in `handle_packet` (`packages/udp-server/src/handlers/mod.rs`) and does not reach `send_response` today; the specification says how it gets there (for example `handle_packet` returns it with the response). SI-3 needs the same change for row U8: the first of the two to land makes it.
- `Error::AuthRequired` is never built outside tests today; classify it as client-caused.
- Change `packages/udp-server/tests/server/contract.rs:498` (it asserts the `WARN` line) and add tests for the `DEBUG` line of a refusal and the `ERROR` line of an internal failure.
- The entries in "Changes in 4.0.0": the `Invalid action` / `Invalid announce event` lines and the connection-id line.

### Out of Scope

- A `reason` label on `udp_tracker_server_errors_total`: the follow-up draft [`request-refusal-counters`](../request-refusal-counters/ISSUE.md), not part of this EPIC.
- The `WARN` lines of a full request ring and of a failed send (SI-3).
- The ban service and its counters.
- The text of the error reply sent to the client.
- Rows U5 and U6 (source port `0`, banned IP): they already follow the rule.
- Row U10 (the receive loop failed): a failure of the tracker outside any request, unchanged. The level of row U9 does not change either.

## Architectural Decisions

- Related decisions: the [maintainer's decisions of 2026-12-14](../../closed/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14). After the ADR of issue #1166 is merged, that ADR governs this work.
- ADRs to create: none known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

Not applicable at draft time. The session that completes this draft fills it in if the design it proposes adds asynchronous work, a shared resource or a reusable test fixture.

## Bug-Fix Process

The work changes levels by a decision, but what it changes is a defect in substance (Bug-Fix Process of the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md#bug-fix-process)), so the session follows the [`fix-bug`](../../../../.claude/skills/fix-bug/SKILL.md) skill:

- Defect: a client's mistake and a failure of the tracker share one `ERROR` line, and a forged packet of 16 bytes writes a record of 471 bytes, so a client controls the volume of the log.
- Reproduction: section V1 of the [evidence of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md) shows it on a tracker built from `develop` `8d788161f`. The session repeats it on the current `develop` before the specification is reviewed.
- Red before green: task TR adds the regression test and records its failing run in `manual-verification-evidence.md` before the fix.
- Recheck: the manual scenarios below repeat the reproduction on the fixed build, after the last production change.

## Regression Test Strategy

An integration test in `packages/udp-server/tests/server/contract.rs`: an announce with an invalid event, matched by the transaction id the test chose, and no record at `WARN` or `ERROR` for it (the assertion SI-1 adds). It fails today because the `ERROR` line exists. A packet with an invalid action is a second case and is matched by the client address, whose port the test knows: the parser returns that error without a transaction id (`packages/udp-protocol/src/request.rs:162`), so its line has none and an assertion by transaction id would pass before the fix. The classification of each variant is a unit test of the error handler.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | List the error variants with their class | A table in the specification, approved by the maintainer |
| TR | TODO | Regression test, seen red before the fix | A refused packet fails the absence assertion because of its `ERROR` line |
| T2 | TODO | Classify in the error handler and log by class | Tests for one refusal and one internal failure; row U9 has the client address and the request id |
| T3 | TODO | Move the connection-id line to `DEBUG` | `contract.rs:498` asserts no `WARN` line for its transaction id |
| TG | TODO | Green run and recheck | TR passes; the manual scenarios are repeated on the build of the last production change, both recorded in `manual-verification-evidence.md` |
| T4 | TODO | Document | The entries in "Changes in 4.0.0"; a note for issues #1448 and #3205 |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | List the error variants with their class | Commit after focused validation and review. |
| TR | Regression test | Run it red and record the run; commit it with the fix that makes it green, so that every commit passes its tests. |
| T2 | Classify in the error handler and log by class | Commit after focused validation and review. |
| T3 | Move the connection-id line to `DEBUG` | Commit after focused validation and review. |
| TG | Green run and recheck | Commit the evidence. |
| T4 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/request-log-levels-si-2-udp-refusals-at-debug/ISSUE.md`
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
- 2026-12-14 18:20 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 1 of PR 3276 (finding F2): AC2 and M2 count the refusal record only, not every `DEBUG` record of the request.
- 2026-12-15 12:50 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer split the counters out of the EPIC on 2026-12-15: the EPIC changes log levels only. The `reason` label is now in the follow-up draft `request-refusal-counters`.
- 2026-12-22 16:21 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): row U9 gains the client address and the request id (finding F21); the bug sections link `fix-bug` and name the regression test (finding F23), with task TR before the fix.
- 2026-12-22 16:54 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 7 of PR 3276 (da2ce7): the regression test uses a packet whose line has a transaction id, or matches the client address (F31). The plan has a task for the green run and the recheck (F35), and the reason for committing the test with its fix is corrected (F36).

## Acceptance Criteria

- [ ] AC1: At the default threshold, a packet with an invalid action, an invalid announce event, a bad connection id or a torrent that is not whitelisted writes no record.
- [ ] AC2: At `debug`, each of them writes exactly one refusal record (the "response error" event of the error handler) with the client address, the request id and the error. The other `DEBUG` records of the same request, such as `send response` and `sent ...` of `processor.rs`, are not counted.
- [ ] AC3: A failure inside the tracker during a UDP request writes exactly one `ERROR` record with the request id, also when the reply cannot be encoded (row U9).
- [ ] AC4: The counters of today (`udp_tracker_server_errors_total`, `udp_tracker_server_connection_id_errors_total`) count as before.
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
| M1 | Refused packets at the default threshold | Repeat the five packets of the runtime check of #1166 (its `evidence/m1-send-udp.py`) against the new build | No record for any of them; the replies are unchanged | TODO | `manual-verification-evidence.md` section V1 |
| M2 | The same at `debug` | Set `trace_filter = "debug"` and repeat | One `DEBUG` refusal record per refused packet, matched by its request id or transaction id. The `send response` and `sent ...` records of the reply are also there and are not refusal records | TODO | `manual-verification-evidence.md` section V2 |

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

- An internal failure classified as the client's is hidden. Mitigation: the variant table is reviewed by the maintainer, and unknown variants stay `ERROR`.
- Operators who watch the connection-id `WARN` line lose it. Mitigation: the counter exists; the entry in "Changes in 4.0.0" names it.
- Issue #3205 reads the refused event number from this line. It is then at `DEBUG`; tell its owner.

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

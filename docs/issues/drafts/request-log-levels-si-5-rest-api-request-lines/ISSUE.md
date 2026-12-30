---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md
branch: "{issue-number}-request-log-levels-si-5-rest-api-request-lines-spec"
related-pr: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/drafts/request-log-levels/EPIC.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
    - packages/axum-rest-api-server/src/routes.rs
    - packages/axum-rest-api-server/src/v1/middlewares/auth.rs
    - packages/axum-rest-api-server/src/v1/responses.rs
    - packages/axum-rest-api-server/tests/server/v1/contract/authentication.rs
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - REST API: `INFO` access lines only after authentication, `ERROR` only for tracker failures

**Parent EPIC:** not created yet. Draft [`request-log-levels`](../request-log-levels/EPIC.md) - Log refused requests at DEBUG. Sub-issue SI-5 of 6. `epic:` is `null` until that EPIC has a GitHub issue.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decisions 4 and 5; inventory rows A1 to A5 and C5. The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: SI-1 (the absence assertion).
- Working order and rules common to all sub-issues: [EPIC.md](../request-log-levels/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: the [runtime check of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

The REST API logs at `INFO` the requests of an authenticated caller, which are the record of admin actions; a caller with no valid token writes nothing at the default threshold; and a failure inside the tracker writes one `ERROR` line.

## Background

The request layer of the REST API (`packages/axum-rest-api-server/src/routes.rs`) logs `request` at `INFO` (line 91), `response` at `INFO` below `500` (122) or at `ERROR` (111), and `response failed` at `ERROR` (138).

API v1 answers `500` for mistakes of the caller: no token, a wrong token, a malformed `Authorization` header (`v1/middlewares/auth.rs:173`, `:179`, `:188`), a key that already exists, a whitelist route while the whitelist is disabled. Each writes two `ERROR` lines (rows A2 and A3). The runtime check of #1166 confirmed it for a request with no token. The port answers anybody who reaches it, so these lines are written for strangers too. A real internal failure writes the rule-7 line (`v1/responses.rs:99`) and then the same two: three `ERROR` lines for one failure (row A4).

Decision 5 keeps the access lines at `INFO` only for a request that passed authentication, because they record admin actions and no counter can carry that. A request with no token or a wrong one is a refusal by policy (decision 4).

## Scope

### In Scope

- The `request` and `response` lines are written at `INFO` only for a request that passed authentication, and at `DEBUG` otherwise. The specification says how the layer knows (for example a marker the authentication middleware puts on the request and the response), and what happens to the `request` line, which is written before authentication runs.
- A `500` that is the caller's mistake (rows A2 and A3) writes no `ERROR`. When the caller is authenticated (a key that already exists, a whitelist route while the whitelist is disabled) its access lines stay at `INFO`, although the status is `500`: the access lines depend neither on the status nor on who failed; only the `ERROR` line depends on who failed. The specification lists each place API v1 builds a `500`, with its class.
- A failure inside the tracker writes exactly one `ERROR` event, the rule-7 one; the layer does not repeat it (row A4).
- The access lines of an authenticated request stay at `INFO` when the tracker failed too, next to that `ERROR` event, which has neither the method nor the path.
- Row A5: the three key stores (`packages/tracker-core/src/databases/driver/*/auth_key_store.rs`) write a `WARN` when a delete does not remove exactly one row and when an insert affects no rows, and the request then writes the `ERROR` lines of row A4. Both `WARN` lines go to `DEBUG`. Deleting a key that does not exist is the caller's mistake, so it writes no `ERROR`; the other cases are failures of the tracker. The specification says how the REST API tells them apart. `Error::DeleteFailed` holds the number of deleted rows, but it does not reach the REST API server: the adapter turns every failed delete into `AuthKeyError::Database` with a text (`packages/rest-api-runtime-adapter/src/v1/adapters/auth_key.rs:57`). So the adapter and `AuthKeyError` (`packages/rest-api-protocol/src/v1/context/auth_key/resources/auth_key.rs:40`) need a case for an unknown key. A key is unknown only when it is in neither the database nor the memory of the tracker: the handler writes the database first and the memory second (`packages/tracker-core/src/authentication/handler.rs`, `add_expiring_peer_key` and `remove_peer_key`), so a key that is in memory and not in the database is an inconsistency of the tracker, and its failed delete keeps the `ERROR` line. The status and the text of the reply do not change here.
- A `5xx` the server did not classify writes one `ERROR` line, with the request id. Today `response` has the request id and `response failed` does not.
- A request over the handler timeout has no `response` line today, for the same reason as in the HTTP tracker (SI-4): `TimeoutLayer` is outside `TraceLayer` (`packages/axum-rest-api-server/src/routes.rs:151-157`). It writes one record with the status `408` and the request id: at `INFO` when the request had passed authentication, at `DEBUG` otherwise, and never at `ERROR` (SI-4 gives the reason). It needs the same design as SI-4, and the first of the two to land makes it. One part is only needed here: authentication is the innermost layer (`routes.rs:72`) and the timeout drops its future, so a mark on the request or on the response never reaches the `408`. The specification proposes something that outlives that future (for example a flag shared through the request extensions). The signal for many timeouts in a short time is the follow-up draft [`repeated-request-timeout-warning`](../repeated-request-timeout-warning/ISSUE.md), after 4.0.0.
- The access lines of a route that needs no token (the health check route the health check API probes) are at `DEBUG` (Question 6 of the EPIC, answered yes on 2026-12-15). External monitoring systems call this route too.
- Read the 29 assertions of the contract tests that match an `ERROR` line (`authentication.rs` 5, `context/auth_key.rs` 11, `context/whitelist.rs` 7, `context/torrent.rs` 4, `context/stats.rs` 2) and decide each: caller's mistake (no `ERROR` line for its request id) or internal failure (exactly the rule-7 line).
- The entries in "Changes in 4.0.0".

### Out of Scope

- The status codes of API v1. A `500` for a missing token stays a `500` here.
- A counter for refused tokens (follow-up draft [`request-refusal-counters`](../request-refusal-counters/ISSUE.md)) and requests by status (follow-up draft [`http-request-metrics`](../http-request-metrics/ISSUE.md)). Neither is part of this EPIC.
- What the access line contains. The redaction of #2999 is not touched.
- The HTTP tracker and the health check API (SI-4).

## Architectural Decisions

- Related decisions: the [maintainer's decisions of 2026-12-14](../../closed/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14). After the ADR of issue #1166 is merged, that ADR governs this work.
- ADRs to create: none known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

Not applicable at draft time. The session that completes this draft fills it in if the design it proposes adds asynchronous work, a shared resource or a reusable test fixture.

## Bug-Fix Process

The work changes levels by a decision, but what it changes is a defect in substance (Bug-Fix Process of the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md#bug-fix-process)), so the session follows the [`fix-bug`](../../../../.claude/skills/fix-bug/SKILL.md) skill:

- Defect: API v1 answers `500` to a caller's mistake (Case 2 of issue #1166), and each one writes two `ERROR` lines, so anybody who reaches the port can write errors in the log without a token.
- Reproduction: section V1 of the [evidence of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md) shows it on a tracker built from `develop` `8d788161f`. It covers a request with no token. The session repeats it on the current `develop` before the specification is reviewed.
- Red before green: task TR adds the regression test and records its failing run in `manual-verification-evidence.md` before the fix.
- Recheck: the manual scenarios below repeat the reproduction on the fixed build, after the last production change.

## Regression Test Strategy

Two tests, in test binaries that capture every level (`logging::setup_capturing_every_level`):

- A request with no token writes no record at `WARN` or `ERROR` for its request id (the absence assertion of SI-1), in `tests/request_logging.rs`. It fails today because of its two `ERROR` lines.
- An internal failure writes exactly one `ERROR` record for its request id, in `tests/database_failure.rs`, which already forces one by dropping a table. It fails today because there are three.

They need every level because `response failed` has no `request_id` of its own, and the span that has it is at `INFO`. The 29 assertions that match an `ERROR` line today are in the `integration` binary, whose tests call `logging::setup()` (`WARN` and above), and a binary has only one global subscriber. So they stay there and check only the lines that carry their own request id: for a caller's mistake each becomes an absence assertion, and for an internal failure it matches the rule-7 line. They do not see a `response failed` that stays; the two tests above do.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | List every `500` of API v1 with its class | A table in the specification, approved by the maintainer |
| T2 | TODO | Design how the layer learns that the request authenticated | The design in the specification; a decision on the `request` line |
| TR | TODO | Regression test, seen red before the fix | A request with no token fails because of its `ERROR` lines; an internal failure fails because it has three |
| T3 | TODO | Apply the levels | Tests: authenticated request at `INFO`; no token at `DEBUG` only; internal failure with one `ERROR` |
| T4 | TODO | Change the 29 assertions | Each one asserts absence or the rule-7 line |
| TG | TODO | Green run and recheck | TR passes; the manual scenarios are repeated on the build of the last production change, both recorded in `manual-verification-evidence.md` |
| T5 | TODO | Document | The entries in "Changes in 4.0.0" |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | List every `500` of API v1 with its class | Commit after focused validation and review. |
| T2 | Design how the layer learns that the request authenticated | Commit after focused validation and review. |
| TR | Regression test | Run it red and record the run; commit it with the fix that makes it green, so that every commit passes its tests. |
| T3 | Apply the levels | Commit after focused validation and review. |
| T4 | Change the 29 assertions | Commit after focused validation and review. |
| TG | Green run and recheck | Commit the evidence. |
| T5 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/request-log-levels-si-5-rest-api-request-lines/ISSUE.md`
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
- 2026-12-15 12:50 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer split the counters out of the EPIC on 2026-12-15: the EPIC changes log levels only. The counter for refused tokens and the request metrics are now follow-up drafts.
- 2026-12-15 16:19 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - The maintainer answered Question 6 of the EPIC: the access lines of the public health route go to `DEBUG`. The scope already said so; it is now decided.
- 2026-12-22 16:21 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the `INFO` lines of an authenticated request do not depend on the status, only on whether the tracker failed (finding F22); the timeout has AC5 (finding F19); the one `ERROR` line of a `5xx` carries the request id (finding F21); the bug sections link `fix-bug` and name the regression test (finding F23), with task TR before the fix.
- 2026-12-22 16:51 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - The maintainer pointed out that many timeouts in a short time can be a malfunction and not only load, and decided that detecting it is a future improvement that must not hold back 4.0.0. The signal is in the follow-up draft `repeated-request-timeout-warning`. No criterion of this draft changes.
- 2026-12-22 16:54 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 7 of PR 3276 (da2ce7): the tests capture every level, because `response failed` has no request id of its own (F32); the timeout design is shared with SI-4, and the mark of an authenticated request has to outlive the dropped future (F33). The plan has a task for the green run and the recheck (F35), and the reason for committing the test with its fix is corrected (F36).
- 2026-12-22 17:22 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 8 of PR 3276 (da2ce7): the strategy says which test binary each regression test goes in, and what the 29 assertions can and cannot see (F39).
- 2026-12-22 18:58 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 1 of PR 3331 (da2ce7): the access lines stay at `INFO` when the tracker failed too, and the `WARN` lines of the key stores are in scope (new row A5).
- 2026-12-22 20:42 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 2 of PR 3331 (da2ce7): the access lines of an authenticated request do not depend on who failed, and the two files that must tell an unknown key from a database failure are named.
- 2026-12-23 09:32 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 4 of PR 3331 (CodeRabbit): a key is unknown only when it is in neither the database nor the memory; otherwise the failed delete keeps its `ERROR` line.

## Acceptance Criteria

- [ ] AC1: A request with no token, a wrong token or a malformed header writes no record at the default threshold.
- [ ] AC2: A request with a valid token writes its access records at `INFO`, whatever its status, also when the tracker failed. A `500` that is the caller's mistake (a key that already exists, deleting a key that does not exist, a whitelist route while the whitelist is disabled) writes no `ERROR` record.
- [ ] AC3: A failure inside the tracker writes exactly one `ERROR` record with the operation and the request id.
- [ ] AC4: A probe of the health check API writes no record at the default threshold on the REST API.
- [ ] AC5: A request over the handler timeout writes one record with the status `408` and the request id, at `INFO` if it had passed authentication and at `DEBUG` otherwise.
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
| M1 | No token | `curl` an API route with no token; read the log at the default threshold | No record; the reply is unchanged | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Valid token | `curl` the stats route with the token | The access records at `INFO` | TODO | `manual-verification-evidence.md` section V2 |
| M3 | Health check poll | `curl` the health check API once | No record on the REST API | TODO | `manual-verification-evidence.md` section V3 |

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

- The `request` line is written before the server knows whether the caller is authenticated. Options for the specification: write it at `DEBUG` always and keep only the `response` line at `INFO`; or write both when the response is produced. The first loses the `INFO` line of a request that never gets a response.
- Failed logins disappear from the default log, and an operator may want to see an attack on the API port. Mitigation: the counter of the follow-up draft `request-refusal-counters`, which is after 4.0.0; until then the line is at `DEBUG` (decision 3). The specification states this plainly in "Changes in 4.0.0".
- A caller's mistake and an internal failure share the status `500`, so the classification cannot come from the status. It comes from the place that builds the response.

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

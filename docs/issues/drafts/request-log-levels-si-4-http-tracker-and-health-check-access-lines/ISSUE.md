---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md
branch: "{issue-number}-request-log-levels-si-4-http-tracker-and-health-check-access-lines-spec"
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
    - packages/axum-health-check-api-server/src/server.rs
    - packages/axum-health-check-api-server/src/handlers.rs
    - packages/tracker-client/src/udp/client.rs
    - docs/issues/drafts/2387-si-19-request-log-latency-field/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Move the access lines of the HTTP tracker and the health check API to `DEBUG`

**Parent EPIC:** not created yet. Draft [`request-log-levels`](../request-log-levels/EPIC.md) - Log refused requests at DEBUG. Sub-issue SI-4 of 6. `epic:` is `null` until that EPIC has a GitHub issue.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: decision 5; inventory rows H1, H4, H5 and C1 to C5. The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: SI-1 (the absence assertion).
- Working order and rules common to all sub-issues: [EPIC.md](../request-log-levels/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: the [runtime check of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

At the default threshold the HTTP tracker and the health check API write no line per request, a shutdown poll writes no `ERROR`, and a `5xx` writes one `ERROR` line and not two. At `debug`, the response line of a refused HTTP tracker request says that it was refused and why.

## Background

Both servers use a `TraceLayer` whose callbacks pick the level from the status code:

- HTTP tracker, `packages/axum-http-server/src/v1/routes.rs`: `request` at `INFO` (line 97), `response` at `INFO` (128) or `ERROR` for a `5xx` (117), and `response failed` at `ERROR` (144). Every request writes two `INFO` lines (row H1). A refused request answers `200`, so its lines are those of a good request. A `5xx` would write two `ERROR` lines (row H4); no handler builds one today.
- Health check API, `packages/axum-health-check-api-server/src/server.rs`: the same shape (lines 166, 183, 179, 192). It answers `503` while the tracker shuts down (`handlers.rs:30`), which is an expected state, and each poll then writes one `INFO` and two `ERROR` records (row C2; the runtime check of #1166 saw it three times before the port closed).

The runtime check also found row C5: the health check API probes the HTTP tracker and the REST API over HTTP, so one poll writes six `INFO` records. An orchestrator that polls every few seconds fills the default log with them.

## Scope

### In Scope

- HTTP tracker: the `request` and `response` lines at `DEBUG` for every status the server classifies (`200`, `404`).
- HTTP tracker: a request over the 5 s handler timeout writes one `DEBUG` record with the status `408` and the request id. Today it has no `response` line at all: `TimeoutLayer` is outside `TraceLayer` (`packages/axum-http-server/src/v1/routes.rs:155-161`), so when it fires the inner request is dropped, `on_response` never runs and `HandleErrorLayer` builds the `408` outside the trace layer (read in the layer order, not run). `DEBUG` and not `ERROR`, because the condition repeats per request (decision 6) and one timeout does not say what is wrong. It is a symptom with several possible causes: load, but also a fault, such as a slow query on a table without an index while the server is idle. Many timeouts in a short time are therefore a signal of malfunction, and the follow-up draft [`repeated-request-timeout-warning`](../repeated-request-timeout-warning/ISSUE.md), which is after 4.0.0, turns them into one `WARN` line. The specification says how the record is written (for example with the timeout inside the trace layer) and where it gets the request id, which is also set inside the timeout layer today. The health check API has no timeout layer. The REST API needs the same design (SI-5): the first of the two to land makes it.
- Health check API: the `request` and `response` lines at `DEBUG`, including the `503` of a tracker that is shutting down.
- A `5xx` the server did not classify writes one `ERROR` line, not two: decide which of `response` and `response failed` stays, the same way in both servers. The line that stays carries the request id; today only `response` has it.
- The `DEBUG` response line of the HTTP tracker says that the request was refused and why (Question 7 of the EPIC, answered yes on 2026-12-15). The reason is a value of a closed list, never the client's text; the specification lists the values and the field name. A refusal is built in four places: `failure_response` (`v1/handlers/mod.rs`) and the announce, scrape and key extractors (`v1/extractors/`). The specification says how the reason reaches the layer (for example a response extension).
- A failure inside the tracker also goes through `failure_response`. It is not a refusal: its response line does not say "refused", and its `ERROR` line of rule 7 does not change.
- The `DEBUG` record that SI-1 keeps for a whitelist refusal stays; the response line does not replace it. It is written in `tracker-core` for UDP and HTTP, and a scrape needs it: a scrape gives zeroed data for an info hash that is not whitelisted (`packages/tracker-core/src/scrape_handler.rs:170-190`) and succeeds, so no refusal reaches the response line. A refused HTTP announce then has both at `debug`.
- A second scrape case has no line at any level: on a private tracker, an HTTP scrape with no key, or with a key that authentication rejects, also succeeds with zeroed data (`packages/http-core/src/services/scrape.rs:109`). Authentication rejects an unknown key, and an expired one unless `private_mode.check_keys_expiration` is `false`: then the expired key is accepted and the scrape is a normal one (`packages/tracker-core/src/authentication/service.rs:94-109`). Its response line does not say "refused", because the reply is not an error. The specification proposes how this case is visible at `DEBUG` (for example a record where the key is checked).
- Find the tests that match an access line of these two servers (the specification of #1166 did not count them) and change them.
- The `ERROR` line of a probe job that panicked or was cancelled (row C3, `packages/axum-health-check-api-server/src/handlers.rs:65`) gains the request id. There is one line for each failed job, because each is a failure of its own and names a different service (rule 6 of the ADR counts per failure). Today it has only the service binding and the error, and the JSON record has no span fields.
- The UDP probe (row C4, `packages/tracker-client/src/udp/client.rs:278`) writes a `WARN` line with the address of the service when no reply comes within two seconds, like the HTTP probes when their service does not answer (rule 8 of the ADR). Today it writes nothing and only the report of the health check says so. A valid reply that is not a connect response stays without a line: as with an HTTP service that answers an error status, the report says what came back. A reply that the probe cannot read keeps the `WARN` it has today (`client.rs:290`). The maintainer confirmed this item on 2026-12-23 (Decision History of the specification of #1166).
- The entries in "Changes in 4.0.0".

### Out of Scope

- The REST API (SI-5).
- Counters for requests by status and latency: the follow-up draft [`http-request-metrics`](../http-request-metrics/ISSUE.md), not part of this EPIC and not planned for 4.0.0. Until it is done, this data is at `DEBUG` only (decision 3).
- The `latency_ms` field name (SI-19 of EPIC #2387, same blocks: the second one to land rebases).
- The `ERROR` line of rule 7 of the HTTP tracker (row H3) and the probe warnings that exist today (row C4): unchanged.
- The `503` status itself (issue #2697).

## Architectural Decisions

- Related decisions: the [maintainer's decisions of 2026-12-14](../../closed/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14). After the ADR of issue #1166 is merged, that ADR governs this work.
- ADRs to create: none known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

Not applicable at draft time. The session that completes this draft fills it in if the design it proposes adds asynchronous work, a shared resource or a reusable test fixture.

## Bug-Fix Process

The work changes levels by a decision, but what it changes is a defect in substance (Bug-Fix Process of the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md#bug-fix-process)), so the session follows the [`fix-bug`](../../../../.claude/skills/fix-bug/SKILL.md) skill:

- Defect: the health check API answers `503` while the tracker shuts down, which is an expected state, and writes two `ERROR` lines per poll. The access lines let whoever calls the port decide the volume of the log.
- Reproduction: section V1 of the [evidence of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md) shows it on a tracker built from `develop` `8d788161f`. The session repeats it on the current `develop` before the specification is reviewed.
- Red before green: task TR adds the regression test and records its failing run in `manual-verification-evidence.md` before the fix.
- Recheck: the manual scenarios below repeat the reproduction on the fixed build, after the last production change.

## Regression Test Strategy

An integration test of each server with the absence assertion of SI-1: no `ERROR` record for a health check request answered `503` during shutdown, and no record at `INFO` for a refused announce with the request id or the info hash the test chose. Both fail today because the lines exist.

The tests capture every level (`logging::setup_capturing_every_level`, in the `tests/request_logging.rs` binary of the package): the access lines are at `INFO`, and `response failed` has the request id only in its span, which is at `INFO` too. With the `WARN` threshold of `logging::setup()` neither is seen by an assertion on the request id.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Find the tests that match these lines | The list in the specification |
| TR | TODO | Regression test, seen red before the fix | The `503` poll fails because of its `ERROR` lines; the refused announce fails because of its `INFO` lines |
| T2 | TODO | HTTP tracker: levels of the request layer | Tests: no record at `INFO` for a good and for a refused announce; one `DEBUG` record with `408` for a request over the timeout |
| T3 | TODO | Health check API: levels of the request layer | Tests: no `ERROR` for a `503` during shutdown |
| T4 | TODO | One `ERROR` line for an unclassified `5xx` | A test that forces a `5xx` in each server |
| T5 | TODO | HTTP tracker: the reason of a refusal in the `DEBUG` response line | Tests: one refusal from each of the four places has its reason; a good request and an internal failure have none. A scrape zeroed because of its key has its own record |
| T7 | TODO | Health check API: the request id in the `ERROR` line of a failed probe job | Tests: a job that panics and a job that is cancelled, each with one `ERROR` line that has the service binding and the request id (AC8) |
| T8 | TODO | UDP probe: a `WARN` line when no reply comes in time | Test: a UDP peer that never replies leaves one `WARN` line with its address (AC9) |
| TG | TODO | Green run and recheck | TR passes; the manual scenarios are repeated on the build of the last production change, both recorded in `manual-verification-evidence.md` |
| T6 | TODO | Document | The entries in "Changes in 4.0.0" |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Find the tests that match these lines | Commit after focused validation and review. |
| TR | Regression test | Run it red and record the run; commit it with the fix that makes it green, so that every commit passes its tests. |
| T2 | HTTP tracker: levels of the request layer | Commit after focused validation and review. |
| T3 | Health check API: levels of the request layer | Commit after focused validation and review. |
| T4 | One `ERROR` line for an unclassified `5xx` | Commit after focused validation and review. |
| T5 | HTTP tracker: the reason of a refusal in the `DEBUG` response line | Commit after focused validation and review. |
| T7 | Health check API: the request id in the `ERROR` line of a failed probe job | Commit after focused validation and review. |
| T8 | UDP probe: a `WARN` line when no reply comes in time | Commit after focused validation and review. |
| TG | Green run and recheck | Commit the evidence. |
| T6 | Document | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md`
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
- 2026-12-15 12:50 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer split the counters out of the EPIC on 2026-12-15: the EPIC changes log levels only. The request metrics are now the follow-up draft `http-request-metrics`.
- 2026-12-15 16:54 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - The maintainer answered Question 7 of the EPIC: the `DEBUG` response line of the HTTP tracker gets the refusal and its reason. Added to the goal, the scope, task T5 (the documents are T6), AC5 and scenario M3.
- 2026-12-15 17:07 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - Review round 4 of PR 3276 (finding F17): the whitelist record of SI-1 stays, because a scrape answered with zeroed data never reaches the response line as a refusal. Checking it found a second case, a scrape with a missing, unknown or expired key on a private tracker; it is now in the scope, task T5 and AC6.
- 2026-12-15 18:52 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - Review round 5 of PR 3276 (finding F18): an expired key makes a scrape zeroed only when the tracker checks the expiration of keys (`private_mode.check_keys_expiration`). This corrects the entry of round 4.
- 2026-12-22 16:21 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): a request over the handler timeout has no response line today, so it is a scope item of its own with AC7 (finding F19); the one `ERROR` line of a `5xx` carries the request id (finding F21); the bug sections link `fix-bug` and name the regression test (finding F23), with task TR before the fix.
- 2026-12-22 16:23 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the verification table has rows for AC5, AC6 and AC7 (finding F27).
- 2026-12-22 16:51 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - The maintainer pointed out that many timeouts in a short time can be a malfunction and not only load, and decided that detecting it is a future improvement that must not hold back 4.0.0. The reason for the `DEBUG` level of the `408` record is corrected; the signal is in the follow-up draft `repeated-request-timeout-warning`. No criterion of this draft changes.
- 2026-12-22 16:54 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 7 of PR 3276 (da2ce7): the tests capture every level (F32); the timeout design is shared with SI-5 (F33). The plan has a task for the green run and the recheck (F35), and the reason for committing the test with its fix is corrected (F36).
- 2026-12-22 18:58 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 1 of PR 3331 (da2ce7): the `ERROR` line of a failed probe job gains the request id (row C3).
- 2026-12-23 09:13 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 3 of PR 3331 (Greptile): a poll writes one `ERROR` line for each failed probe job, not one for the request (row C3, AC8).
- 2026-12-23 09:32 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 4 of PR 3331 (CodeRabbit): AC8 covers a cancelled probe job too and does not count the `panic` record, and the request id of row C3 has its task, T7, and its commit point.
- 2026-12-23 16:26 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 5 of PR 3331 (da2ce7): the UDP probe gains a `WARN` line when no reply comes in time (row C4, T8, AC9), which the maintainer confirms with this draft. T7 and T8 come before the recheck TG. Rule 6 of the ADR counts per failure, so the probe jobs are no exception to it; this corrects the wording of rounds 3 and 4.
- 2026-12-23 20:55 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3331 (da2ce7 and CodeRabbit): the maintainer confirmed the `WARN` of the UDP probe, so it is no longer open in this draft. Only a valid reply that is not a connect response has no line; one that cannot be read keeps its `WARN`.

## Acceptance Criteria

- [ ] AC1: At the default threshold, an announce, a scrape and a health check poll write no record, on the server and on the servers the health check probes that are in scope here.
- [ ] AC2: A health check poll during shutdown writes no `ERROR` record.
- [ ] AC3: A `5xx` that no handler classified writes exactly one `ERROR` record, with the request id.
- [ ] AC4: At `debug`, the request and response lines have the fields they have today.
- [ ] AC5: At `debug`, the response line of a refused HTTP tracker request has its reason, a value of the closed list with nothing the client sent; the line of a good request, of a scrape answered with zeroed data and of a failure inside the tracker has none.
- [ ] AC6: At `debug`, an HTTP scrape answered with zeroed data because it has no key or its key is rejected leaves a record that says so.
- [ ] AC7: A request to the HTTP tracker over the handler timeout writes no record at the default threshold and, at `debug`, one record with the status `408` and the request id.
- [ ] AC8: Each probe job that panicked or was cancelled writes exactly one `ERROR` record, with its service binding and the request id of the health check request. The `panic` record that a panic also writes is not counted. A test covers each of the two cases.
- [ ] AC9: A UDP probe that gets no reply in time writes exactly one `WARN` record, with the address of the service.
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
| M1 | One poll, default threshold | Start the tracker; `curl` the health check once; read the log | No record from the health check API or the HTTP tracker (two from the REST API remain until SI-5) | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Poll during shutdown | Send `SIGTERM` and poll the health check until the port closes | `503` replies and no `ERROR` record | TODO | `manual-verification-evidence.md` section V2 |
| M3 | Reason of a refusal at `debug` | Start the tracker with `trace_filter = "debug"`; `curl` a good announce and one without `info_hash`; read the two response lines | Only the second line says refused, with its reason | TODO | `manual-verification-evidence.md` section V3 |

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
| AC6 | TODO | Not yet verified |
| AC7 | TODO | Not yet verified |
| AC8 | TODO | Not yet verified |
| AC9 | TODO | Not yet verified |

## Risks and Trade-offs

- Operators who read the access lines for traffic data lose them until the follow-up draft `http-request-metrics` adds the metric, which is after 4.0.0. Accepted by decision 3; the entry in "Changes in 4.0.0" says how to get them back.
- Lowering `response failed` could hide a real failure of a connection. Mitigation: only classified statuses go down; the rest stays `ERROR`.
- The same blocks are edited by EPIC #2387 (SI-19) and were hardened by #2999 (`RedactedMakeSpan`). The redaction is not touched.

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

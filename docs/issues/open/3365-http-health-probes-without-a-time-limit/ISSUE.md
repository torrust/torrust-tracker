---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p3
epic: null
github-issue: 3365
spec-path: docs/issues/open/3365-http-health-probes-without-a-time-limit/ISSUE.md
branch: "3365-http-health-probes-without-a-time-limit-spec"
related-pr: 3369
last-updated-utc: "2026-12-28 10:21"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - packages/axum-http-server/src/server.rs
    - packages/axum-rest-api-server/src/server.rs
    - packages/axum-health-check-api-server/src/handlers.rs
    - docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md
---

<!-- skill-link: create-issue -->

# Issue #3365 - The health check never answers when an HTTP service accepts the probe and stays silent

## Goal

The health check always answers within a few seconds. A service that accepts the connection but does not reply is
reported as a failed check, with a `WARN` line in the log.

## Background

Source: da2ce7's hardening note on PR 3331,
[comment 8003652687](https://github.com/torrust/torrust-tracker/pull/3331#issuecomment-8003652687). The maintainer
asked to file it on 2026-12-25, in the session that closed issue #1166. The behavior predates that pull request.

### What happens

`GET /health_check` asks each service of the tracker whether it is well, waits for all the answers and builds one
report.

1. The probes of the HTTP tracker and of the REST API send one request with `reqwest::Client::new()`, which has no time
   limit (`check_fn` in `packages/axum-http-server/src/server.rs` and `packages/axum-rest-api-server/src/server.rs`).
2. If the service accepts the connection and then stays silent, that probe never ends.
3. `probe_services` in `packages/axum-health-check-api-server/src/handlers.rs` waits for every probe with `join_all`,
   also without a limit. So the whole report waits, including the services that are well.
4. The client of the health check gives up. The probe is a separate task, so it goes on waiting. It keeps its
   connection open, and each new health check adds one more.

The UDP probe is different: it gives up after 2 seconds and reports a failed check.

### What it violates

The health check exists to say which service is not working. When a service refuses the connection, it does that within
milliseconds and writes a `WARN`. When a service is stuck, it says nothing, to the client or in the log. Rule 8 of the
ADR on request log levels expects a `WARN` when a health check cannot reach its service.

### Impact

- A monitor sees a timeout and cannot tell which service is stuck. The container image is still marked unhealthy,
  because its `HEALTHCHECK` has its own limit of 5 seconds.
- The tracker collects one waiting task and one open connection per health check while the service stays stuck.
- It should not happen in normal operation: the probed services are the tracker's own, and their requests have a time
  limit of 5 seconds. It is a gap for the day one of them is stuck, which is when the health check matters most.
- Nobody can cause it through the health check itself.

### What the fix changes for a monitor

Today a stuck service turns the container unhealthy, but only because the health check does not answer at all. After
the fix the report arrives in time and says which service failed, in its body: the status is `Error`, and the HTTP
status code is `200`, as for every failed check today. `probe_services` returns the report with no status code of its
own. The container's check, `http_health_check`, counts any 2xx answer as healthy. So after the fix:

- The container no longer turns unhealthy when the HTTP tracker or the REST API is stuck. It already stays healthy when
  a service refuses the connection; the closed specification of issue #2726 records that.
- A monitor that reads only the HTTP status code sees a healthy tracker. A monitor has to read the `status` field of
  the report.

The maintainer accepted this change on 2026-12-28 (Q3 in Design Decisions).

### Verified against `torrust/develop` at `bd8aebd13` (2026-12-25)

Reproduction outcome: **Reproduced** for the HTTP tracker (V1) and for the REST API (V2), in
`manual-verification-evidence.md`. A network rule simulated the stuck service. V1 was run on 2026-12-25. Both were run
on 2026-12-28 from this specification's branch, which has the same code; the table shows V1 of 2026-12-25, and V2 gave
the same answers for the REST API.

| Service | Answer of the health check | Log line about the service |
| ------- | -------------------------- | -------------------------- |
| Works | `200` in 5 ms, status `Ok` | none |
| Refuses the connection | `200` in 17 ms, status `Error`, "the service did not answer" | `WARN` |
| Accepts and stays silent | none in 30 s | none |

After seven health checks whose clients gave up, the tracker still had seven connections open to the silent service,
also 10 seconds later. Every run gave these numbers.

## Scope

### In Scope

- A time limit on the probes of the HTTP tracker and of the REST API, that covers the whole request.
- A failed check with a clear message, and the existing `WARN` line, when the limit is reached.
- Regression tests for both probes.

### Out of Scope

- The UDP probe, which already has a limit.
- The time limits of the probed services themselves.
- Repeated `WARN` lines while a service stays down: the ADR accepts them.
- The HTTP status code of a report with a failed check, and what the container's check does with it. Changing either
  would also change the answer for a service that refuses the connection, so it is not part of this bug (Q3).

## Design Decisions

The maintainer (josecelano) approved this specification with every recommendation of the table on 2026-12-25, in the
session that wrote it, with the words "Approve, open both". So the answers are Q1 (a) and Q2 (a).

Q3 came later, from da2ce7's review of the pull request of this specification
([comment 5060440301](https://github.com/torrust/torrust-tracker/pull/3369#discussion_r5060440301)). The maintainer
answered it on 2026-12-28 at 10:12 UTC, in the session that processed that review, with the words "Accept and
record". So the answer is Q3 (a).

| ID | Question | Options | Recommendation |
| -- | -------- | ------- | -------------- |
| Q1 | How long does a probe wait? | (a) 2 seconds, fixed, as the UDP probe does. (b) Another fixed value. (c) A configuration option. | (a). The probes run at the same time, so the report takes about 2 seconds at worst. That is inside the 5 seconds of the container `HEALTHCHECK`. Nobody has asked for an option. Q3 says what an answer in time changes for the container. |
| Q2 | Does the health check API also limit how long it waits for any probe? | (a) No, each probe owns its limit. (b) Yes, as a second protection against a future probe without one. | (a). It is the smaller change, and each probe can say why it failed. With (b) the handler must also stop the task, or tasks still pile up. |
| Q3 | After the fix the report for a stuck service arrives in time and with HTTP `200`, so the container no longer turns unhealthy for it. Is that accepted? | (a) Accept it and record it: a monitor reads the `status` field. (b) The fix also makes a failed check turn the container unhealthy. (c) Leave the specification as it was. | (a). It is what already happens when a service refuses the connection. (b) changes the answer for every failed check and for every monitor, so it needs its own issue. |

## Architectural Decisions

- Related ADRs: `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md`, rule 8 (a health
  check that cannot reach its service writes a `WARN`).
- ADRs to create: `None known`.

## Design and Ownership Review

- **Responsibility:** each probe owns its time limit and turns it into a failed check. The handler only collects
  results.
- **Where the limit goes:** on the request inside `check_fn_with_client`, not on the client that `check_fn` builds.
  Then it also holds for callers that pass their own client, as the tests do.
- **Where the value lives:** one constant in `packages/axum-server` (`torrust-tracker-axum-server`), used by both
  probes. Both server packages already depend on it, and it already has the `error_chain` function that both probes
  use for their `WARN` line. The UDP probe keeps its own value.
- **Lifetime:** when the limit is reached the request is dropped, which closes the connection and ends the task, also
  when the client of the health check has already gone.
- **Deadline:** one limit covers connecting, sending and waiting for the answer.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

- Analysis: the section "What happens".
- Reproduction: done, V1 in `manual-verification-evidence.md`.
- Regression tests: written and seen red before the fix (T1).
- Fix, green run and like-for-like recheck with the same script and commands as V1 and V2 (T2 and T3).

## Regression Test Strategy

The boundary is the contract tests of the health check API,
`packages/axum-health-check-api-server/tests/server/contract.rs`, one per service. They already cover a service that
refuses the connection, and a UDP service that never answers. The new tests register a listener that accepts and never
replies. Every wait in them has an absolute limit, so that the red run fails instead of hanging. A unit test of the
probe alone would not show that the report is delivered, which is what the user sees.

Each test below exists once for the HTTP tracker and once for the REST API:

| Test | What it does | What it asserts | Criteria |
| ---- | ------------ | --------------- | -------- |
| R1 | Registers the silent listener as the service, and next to it a service whose probe passes, as the test of the probe that panicked does. Asks for the health check. | The answer comes within the limit of Q1 plus one second, with HTTP `200` and the status `Error`. The entry of the silent service is the failed check with the message of T2. The entry of the other service is its real result, `Ok`. | AC1, AC2 |
| R2 | The same request as R1, in the same test or one of its own. | The captured log has exactly one `WARN` line of the probe that names the URL of the silent listener. Its port belongs to this test only, so lines of other tests are not counted. | AC3 |
| R3 | Asks for the health check with a client that gives up before the limit of Q1. Then the silent listener reads from the connection it accepted. | The read ends with the end of the stream within the limit of Q1 plus one second: the probe closed its connection, although nobody waits for the report. | AC4 |

AC5 needs no new test: the existing tests of a service that works and of one that refuses the connection must pass
unchanged. The test helper `torrust_tracker_test_helpers::logging` already captures `WARN` lines for tests. R2 needs
the `WARN` line to name the probed URL when the limit is reached, as it does today for a refused connection; T2 keeps
that.

The manual scenarios M1 and M2 repeat the reproduction on a real tracker. No criterion depends on them alone.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO | Regression tests, seen red | R1, R2 and R3 of the Regression Test Strategy for each service, with a listener that accepts and stays silent; the red output is in the evidence file. |
| T2  | TODO | Add the time limit to both probes | The tests of T1 pass. The message says that the service did not answer in time, like the UDP one. The `WARN` line is written and names the probed URL. |
| T3  | TODO | Recheck and close | V1 and V2 repeated with the same script and commands on the final code; acceptance criteria and completion review. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1, T2 | The regression tests and the fix, so that no commit has failing tests; the red run is in the evidence file | Commit after focused validation and required review. |
| T3 | Recheck evidence and acceptance updates | Commit after review. |

For tests, follow the `write-unit-test` skill and record the design review of each increment before its commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/http-health-probes-without-a-time-limit/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (open questions answered)
- [x] GitHub issue created and issue number added to this spec
- [ ] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-25 12:55 UTC - Claude Code (Claude Opus 5.6) - Drafted from da2ce7's note on PR 3331. Reproduced for the HTTP tracker, and found that every abandoned health check leaves a connection open. Q1 and Q2 are open for the maintainer - `manual-verification-evidence.md`
- 2026-12-25 13:09 UTC - Claude Code (Claude Opus 5.6) - The maintainer approved the specification and the recommended answers: Q1 (a) and Q2 (a). The approval includes creating the public GitHub issue.
- 2026-12-25 13:10 UTC - Claude Code (Claude Opus 5.6) - Created GitHub issue #3365 and moved this specification from `docs/issues/drafts/` to `docs/issues/open/`. - <https://github.com/torrust/torrust-tracker/issues/3365>
- 2026-12-28 10:12 UTC - Claude Code (Claude Fable 5.2) - The pull request of this specification is #3369, opened on 2026-12-25 (<https://github.com/torrust/torrust-tracker/pull/3369>). da2ce7's review of it raised that the fix makes the container report healthy while an HTTP service is stuck. The maintainer answered Q3 with (a), "Accept and record", in the session that processed the review.
- 2026-12-28 10:21 UTC - Claude Code (Claude Fable 5.2) - Processed the review of #3369: Q3 and the change for monitors are recorded, the regression tests R1 to R3 cover AC1 to AC4, and the script takes the port as an argument and deletes its network rule on exit. Ran V1 again and V2, the REST API, for the first time: both reproduced. - `manual-verification-evidence.md`

## Acceptance Criteria

A reviewer ticks a criterion once it is verified; the author of the work leaves the criteria unticked.

- [ ] AC1: When the HTTP tracker or the REST API accepts the probe and does not answer, the health check answers within
      the limit of Q1 plus one second.
- [ ] AC2: That report is served with HTTP `200`, has the status `Error`, names the stuck service as failed, and shows
      the real result of the other services.
- [ ] AC3: The tracker writes one `WARN` for each probe that reaches the limit.
- [ ] AC4: No connection of a probe stays open after its limit, also when the client of the health check gave up first.
- [ ] AC5: The reports for a service that works and for one that refuses the connection do not change.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker-axum-health-check-api-server`, and the tests of the two server packages
- Pre-push checks

### Manual Verification Scenarios

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | The HTTP tracker accepts and stays silent | `unshare -rn bash evidence/v1-stuck-service.sh <tracker binary> evidence/v1-tracker.toml <run directory>` | Before the fix: no answer in 30 s and connections pile up. After it: a failed check, a `WARN` and no open connections | IN_PROGRESS | V1 (before the fix, done) |
| M2  | The same for the REST API | The command of M1 with the port of the REST API, `11212`, as a fourth argument | As M1 | IN_PROGRESS | V2 (before the fix, done) |

The scripts in `evidence/` are disposable: they automate a reproduction that needs a real tracker and an outside
actor, and the maintained protection is the regression tests. They stay in this folder with the closed spec. The one
Python part only opens a listener that accepts connections and never answers, where a Rust program would add a crate
for a few lines.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |
| AC4 | TODO | |
| AC5 | TODO | |

## Risks and Trade-offs

- A service that is well but slower than the limit is reported as failed. Mitigation: the health endpoints do no work
  that waits, and 2 seconds is what the UDP probe already allows.
- The tests need about 2 seconds each. Mitigation: they run at the same time as the others.
- The container no longer turns unhealthy when an HTTP service is stuck, and a monitor that reads only the HTTP status
  code no longer notices it. Accepted by the maintainer (Q3). Mitigation: the report names the failed service in its
  `status` and `details` fields, and the tracker writes a `WARN`.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.

## References

- Source comment: <https://github.com/torrust/torrust-tracker/pull/3331#issuecomment-8003652687>
- Related issues: #1166, #2867 (a UDP probe that panicked)
- Related PRs: #3331, #3369 (this specification)
- Related ADRs: `docs/adrs/20261222181317_choose_the_log_level_of_a_request_by_who_has_to_act.md`

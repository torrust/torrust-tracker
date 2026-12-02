---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: 2993
github-issue: 3116
spec-path: docs/issues/closed/3116-2993-si-c-health-check-failure-and-drain-evidence/ISSUE.md
branch: "3116-si-c-health-check-failure-and-drain-evidence"
related-pr: "3129"
last-updated-utc: "2026-12-02 10:57"
semantic-links:
  skill-links:
    - create-issue
    - write-unit-test
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/issues/open/2993-secrets-and-client-error-text/EPIC.md
    - docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md
    - docs/issues/closed/3000-2993-si-b-client-error-text-policy/manual-verification-evidence.md
    - docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md
    - packages/axum-health-check-api-server/tests/server/contract.rs
    - tests/lifecycle/shutdown_policy.rs
---

<!-- skill-link: create-issue -->

# Issue #3116 - SI-C Close the health-check scenario M6b left open by SI-B

Sub-issue of EPIC #2993 (Keep secrets out of errors, logs and client replies, and make client error text safe).

## Goal

Close scenario M6b of SI-B (#3000) with evidence: the health-check API answers a failed probe with the ADR text, and answers `503` with `shutting down` on the real tracker binary while it drains. Amend the archived SI-B specification so that neither M6b nor M4b is left `BLOCKED` without a pointer.

## Background

SI-B (#3000) is closed, but two of its manual scenarios are `BLOCKED` in `docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md`:

- **M4b**, database down on MySQL or PostgreSQL. Not run: no MySQL or PostgreSQL database was started.
- **M6b**, health-check API failures. Not run: nothing safe can make one registered service fail on a running tracker without code changes. It has two cases:
  1. a registered service fails while the tracker runs, so `GET /health_check` reports a failed probe;
  2. `GET /health_check` during shutdown answers `503`.

The EPIC's Outcome lists both under "Left open". The maintainer decided on 2026-12-01, in the SI-B session, that the health-check topics become a new sub-issue of #2993 with a spec-only pull request first, and that the slow reply when the database is unreachable becomes a standalone issue outside the EPIC. The facts below were checked against `develop` `aa0f6d7ce` on 2026-12-01.

### M6b case 1: a registered service fails

The contract tests in `packages/axum-health-check-api-server/tests/server/contract.rs` register the **real** probe functions of the REST API, the HTTP tracker and the UDP tracker against sockets that really fail: a held TCP address that refuses connections, a UDP socket that never answers, and a UDP peer that answers junk. They call the real health-check API over HTTP and assert the status `200`, the message `health check failed` and the exact per-service text of the ADR:

| Test | Failing service | Asserted text |
| --- | --- | --- |
| `api::it_should_return_error_when_the_registered_api_service_refuses_the_check` | REST API refuses the connection | `the service did not answer` |
| `http::it_should_return_error_when_the_registered_http_service_refuses_the_check` | HTTP tracker refuses the connection | `the service did not answer` |
| `udp::it_should_return_error_when_the_registered_udp_service_never_answers_the_check` | UDP tracker never answers | `the service did not answer within 2 seconds` |
| `udp::it_should_return_error_when_the_registered_udp_service_answers_the_check_with_junk` | UDP tracker answers junk | `the service answered with an invalid response` |

Exact equality is a stronger check than the manual expectation "no `reqwest` or UDP client text". The module `failed_probe_job` also covers a probe job that panics.

A manual run on the full tracker binary has no safe trigger. A port taken at startup makes the tracker exit before it is ready. Making one service fail while the others run needs a firewall rule (`sudo`), a network namespace (`unshare -rn`, not tried), or getting `127.0.0.1` banned on the UDP tracker (not tried); each needs set-up outside the tracker and tests the set-up as much as the tracker.

### M6b case 2: `503` during shutdown

The behaviour comes from #2697 and SI-B did not change it. `begin_shutdown` in `src/app.rs` marks the application not ready before it cancels any component, and the health-check API is the one stop-last component (`job_manager.reserve_stop_last("health_check_api")`): it is cancelled only after every other component has completed. So it answers `503` with the message `shutting down` for the whole drain.

The module `readiness` of the contract tests covers this in process: `it_should_answer_503_without_probing_any_service_when_the_application_is_not_ready` and `it_should_answer_503_on_every_request_after_the_transition_and_never_return_to_ready`. **Gap:** no test calls `/health_check` on the real binary during the drain, so nothing checks that the binary wires `begin_shutdown` and the stop-last order together.

`tests/lifecycle/shutdown_policy.rs` already has the harness for it: it starts the real binary with configured shutdown budgets (`NativeTrackerShutdownBudgets`), holds a partial request open on the HTTP tracker so the HTTP drain lasts (`hold_partial_request_open`), signals the exact PID (`send_signal`), and `NativeTracker::health_check_address` gives the health-check address. Unlike case 1, a manual run of case 2 is also practical: hold a partial request with a shell, send `SIGTERM` and call `curl` before the held connection ends. The HTTP listener closes a connection that has not sent a complete first request after 5 s (`first_request` and `http1_header_read` in `packages/axum-server/src/custom_axum_server.rs`), so the window is about 5 s whatever the drain budget; the three steps run as one scripted line.

### M4b: why it stays outside this sub-issue

`packages/http-core/src/services/error_mapping.rs` maps every non-refusal error to `HttpProtocolErrorResponse::internal(<operation>)`; the database error is discarded before the reply is built, and the unit test `it_should_treat_a_database_failure_as_an_internal_failure_that_names_the_operation_only` covers it. A MySQL or PostgreSQL run would therefore show the same client text as SQLite (M4a). What it would show that is new is the timing: the sqlx pool (`sqlx-core` 0.8.6) retries a refused connection until its `acquire_timeout`, 30 s by default, and the tracker sets no timeout. That is the subject of the standalone issue #3121, outside the EPIC, which owns the stopped-database test and the M4b evidence.

## Scope

### In Scope

- Waive the manual run of M6b case 1 and cite the four contract tests above as its evidence.
- One executable-boundary test in `tests/lifecycle/shutdown_policy.rs`: during the drain of the real binary, `GET /health_check` answers `503` with the message `shutting down`.
- One manual run of M6b case 2 on the tracker binary, recorded in this issue's `manual-verification-evidence.md`.
- Amend the archived SI-B specification (`docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md`): row M6b gets its evidence and the status `DONE`; row M4b keeps `BLOCKED` and points at the standalone database issue; the AC2b evidence names the new test.
- Update the EPIC: a row for this sub-issue in the Subissues table (added by the spec-only pull request, status `TODO`), then the AC6 evidence and the "Left open" list of the Outcome (T4).

### Out of Scope

- The stopped-database test, the M4b manual run, and the slow reply when the database is unreachable: the standalone issue #3121.
- Any change to the health-check API, its texts or its statuses. This issue adds evidence only.
- A hook that makes one service fail on a running tracker.
- Closing EPIC #2993 (the maintainer decides it).

## Decisions

Proposed in this specification; the maintainer approves or changes them when he reviews it.

### D1: waive the manual run of M6b case 1, cite the contract tests

| | |
| --- | --- |
| Decision | M6b case 1 is closed by the four contract tests named in the Background, not by a manual run. The SI-B row records the waiver and the test names. |
| Pros | The tests use the real probe functions, real failing sockets and the real health-check API over HTTP, and assert the exact ADR text; a manual run would assert less. They run on every CI run, while a manual run is checked once. No `sudo`, firewall or namespace set-up. |
| Cons | The full tracker binary is not involved: the wiring between `app.rs` and the registered probes is not exercised when a probe fails. The SI-B row asked for a run "on a running tracker", so this changes the scenario, not just runs it. |
| Alternative | A manual run with `unshare -rn` or a firewall rule that drops one port. Rejected: needs privileges or an untested set-up, and checks the set-up as much as the tracker. The wiring is already exercised by the all-services-up case M6a of SI-B. |

### D2: add one executable-boundary test for M6b case 2

| | |
| --- | --- |
| Decision | Add `it_should_answer_503_shutting_down_on_the_health_check_while_the_tracker_drains` (final name chosen in the test-design review) to `tests/lifecycle/shutdown_policy.rs`. |
| Pros | Closes the real gap: the only test of the real binary that calls `/health_check` after the signal. Guards the stop-last order and the readiness wiring against regressions. Small: it reuses `ready_tracker`, `hold_partial_request_open`, `send_signal` and `health_check_address`. |
| Cons | One more test that starts the real binary (a few seconds of CI time). Unix only, like the rest of the file. A wrong design could make it timing dependent (see the Design and Ownership Review). |
| Alternative | Rely on the in-process `readiness` tests. Rejected: they set readiness by hand and never run `begin_shutdown` or the job manager. The in-process tests in `src/app.rs` guard the order inside the process: `it_should_mark_the_application_not_ready_before_any_component_observes_its_cancellation` (mark before cancel) and `it_should_stop_every_started_component_cooperatively_and_each_producer_before_its_listeners_when_the_manager_is_cancelled` (stop order). Neither calls `/health_check` on the real binary, which is the gap D2 closes. |

### D3: also run M6b case 2 by hand

| | |
| --- | --- |
| Decision | Run the case once on the tracker binary with `curl` (scenario M1 below), because the repository requires a human-oriented manual run and this one needs no special set-up. |
| Pros | Real evidence of what an operator or an orchestrator sees, as SI-B asked. |
| Cons | Overlaps with D2's test. |

### D4: amend the archived SI-B specification in place

| | |
| --- | --- |
| Decision | Edit the M6b and M4b rows, the AC2b evidence and the progress log of `docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md`, each change dated and pointing at this issue. M6b becomes `DONE`. M4b stays `BLOCKED` (it was not run) and its evidence names the standalone database issue. |
| Pros | A reader of the archived SI-B spec finds where each open row went. No new status value. |
| Cons | Edits an archived record; the progress-log entry and the link to this issue keep the history visible. |
| Alternative for M4b | Mark M4b `DONE` by argument (the reply text does not depend on the driver). Rejected: the scenario was not run, and the standalone issue may still find something on a real database (the 30 s wait). |

### D5: the stopped-database test stays in the standalone issue

The test of a stopped MySQL or PostgreSQL database is the main evidence of the standalone issue about the slow reply, which is outside the EPIC and has its own session. Putting it here would split one behaviour over two issues.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md` (the health-check texts).
- ADRs to create: None known. The issue adds evidence and one test; it changes no behaviour.

## Design and Ownership Review

The new test drives a child process and network readiness.

- **Responsibilities.** `NativeTracker` owns the child process, its output and its exit; the test owns the held TCP connection; `reqwest` owns each `GET`. The test adds no fixture type; a named helper is allowed only to hide incidental mechanics (for example, polling until the first non-`200` answer).
- **Normal path.** Start a ready tracker with `BUDGETS_THAT_END_A_HELD_CONNECTION` (the 5 s header-read cap of the held connection bounds the window, so a longer drain budget gains nothing), hold a partial request on the HTTP tracker, send `SIGTERM`, call `/health_check` until it answers something other than `200`, assert `503`, `Content-Type: application/json`, status `error` and message `shutting down`. Then drop the held connection and wait for the exit.
- **Failure and drop paths.** The held connection is a local `TcpStream`, closed on drop; `NativeTracker` kills its child on drop. A failed assertion therefore leaks neither the process nor the socket.
- **Deadlines.** Startup readiness is bounded by `wait_until_ready`. The poll after the signal is bounded by one absolute deadline shorter than the window (the HTTP drain budget or the 5 s header-read cap of the held connection, whichever is shorter), so a tracker that never answers `503` fails the test instead of hanging; each `GET` has its own timeout. `wait_for_exit` is bounded by the fixture's own 30 s `SHUTDOWN_DEADLINE` (`tests/common/native_tracker/mod.rs`), after which it kills and reaps the child; the configured process deadline bounds the tracker itself.
- **Race.** The signal handler marks the application not ready shortly after the signal, not at once. The test must not send one `GET` and expect `503`: it polls until the first non-`200` answer within the deadline and asserts on that answer. The held connection keeps the HTTP drain running, so the health-check API, which stops last, is still up while the test polls.
- **Checkpoint.** After the test first passes, stop for a design review (prose-first Arrange-Act-Assert comparison) before the commit.

## Bug-Fix Process

Not applicable: no behaviour is broken; the issue adds missing evidence.

## Regression Test Strategy

Not applicable (not a bug). The new test is a guard for existing behaviour; to show it can fail, the implementation records one mutation run (for example, removing the `mark_not_ready()` call from `begin_shutdown`, or reserving the health-check API with `reserve` instead of `reserve_stop_last`; swapping `cancel()` and `mark_not_ready()` would leave the test green, because readiness is still marked within the same synchronous call and the order is guarded by the `src/app.rs` test named in D2) in `manual-verification-evidence.md`, then reverts it.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Add the executable-boundary drain test | The test of D2 in `tests/lifecycle/shutdown_policy.rs` passes with `cargo test --test lifecycle-shutdown-policy`; design review recorded; one red mutation run recorded and reverted; stop for maintainer review after the final test increment, before final verification, commit or pull request. Depends on nothing. |
| T2 | DONE | Run M6b case 2 by hand | Scenario M1 run on the binary built from the branch; commands, output and log lines in `manual-verification-evidence.md`. Depends on nothing. |
| T3 | DONE | Amend the archived SI-B specification | Rows M6b and M4b, AC2b evidence and a progress-log entry, as D1 and D4 describe. Depends on T1 and T2 (their evidence) and on the standalone issue's number. |
| T4 | DONE | Update the EPIC specification | Subissues row status, AC6 evidence and "Left open" of the Outcome (the row itself is added by the spec-only pull request). Depends on T3. |
| T5 | IN_PROGRESS | Final verification and review | `linter all`, the lifecycle tests, AC review and completion review; the independent Task Reviewer does the final pre-PR review of the completed issue. Depends on T1 to T4. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | The new test in `tests/lifecycle/shutdown_policy.rs`, with its evidence in this spec | Commit after focused validation and the test-design review. |
| T2 | `manual-verification-evidence.md` with the M1 run | Commit after the run. |
| T3 | The archived SI-B spec amendment | Commit after `linter markdown`. |
| T4 | The EPIC spec update | Commit after `linter markdown`. |
| T5 | Spec progress, AC review and completion review | Commit after `linter all`. |

The spec-only pull request has one commit point of its own: this specification.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/closed/3116-2993-si-c-health-check-failure-and-drain-evidence/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec (#3116; the bot cannot set the issue type or the GitHub sub-issue link, the maintainer does both)
- [x] Spec-only PR merged into `develop` before implementation (pull request 3118, merged 2026-12-01 19:54 UTC)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks) (pull request 3129: `linter all` and the pre-commit gate passed before each push; every CI check passed on the merged head, the two macOS builds after a maintainer re-run)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes (the maintainer and `da2ce7` wrote `ACK 6863bec8b7628e4d` on the merged head; `da2ce7` approved it)
- [x] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/` (#3116 closed by pull request 3129 on 2026-12-02 10:42 UTC; archived by this close-out)

### Progress Log

- 2026-12-01 17:59 UTC - Claude Code (Claude Opus 5.5), SI-C session - Drafted the specification from the SI-B hand-over research, rechecked against `develop` `aa0f6d7ce`: the four failed-probe contract tests, `begin_shutdown`, the stop-last reservation, and the `shutdown_policy.rs` harness. Not approved; no GitHub issue created.
- 2026-12-01 18:03 UTC - Claude Code (Claude Fable 5.2), SI-C session - The maintainer approved the draft in the session. Created #3116 as `josecelano-bot` and moved the specification to `docs/issues/open/`. The standalone database issue still has no number; the placeholder stays until the maintainer or the coordinator gives it. Spec-only pull request; no code.
- 2026-12-01 18:38 UTC - Claude Code (Claude Fable 5.2), SI-C session - Review round 1 of pull request 3118 (`da2ce7`): the Background, the Design and Ownership Review and M1 state the 5 s life of the held connection; AC2 and the Regression Test Strategy name mutations the planned test catches, and D2 cites the in-process order tests; the Deadlines bullet names the fixture's 30 s bound; T4 and Scope say the EPIC row was added by the spec-only pull request.
- 2026-12-01 18:51 UTC - Claude Code (Claude Fable 5.2), SI-C session - Review round 2 (`coderabbitai[bot]`): T1 and T5 carry the maintainer stop and the Task Reviewer stop; M1 polls for the first non-`200` answer.
- 2026-12-01 19:17 UTC - Claude Code (Claude Fable 5.2), SI-C session - Review round 3 (`da2ce7`): the audit record no longer quotes a branch commit id, the EPIC checkpoints match its reopened AC1, and this log and date are brought up to date.
- 2026-12-01 20:19 UTC - Claude Code (Claude Fable 5.2), SI-C session - Pull request 3118 merged (19:54 UTC). Implemented on the branch `3116-si-c-health-check-failure-and-drain-evidence`: the drain test (maintainer approved it before the commit), the manual run M1 and the mutation runs (`manual-verification-evidence.md`), the amendment of the archived #3000 spec (M6b `DONE`, M4b pointing at #3121) and the EPIC update. (The observation recorded here at 20:19 UTC about the failure mode of mutation A was withdrawn at the task review; see the entry below.) The independent Task Reviewer step and the pull request are next.
- 2026-12-01 20:26 UTC - Claude Code (Claude Fable 5.2), SI-C session - Independent task review, round 1 (a general-purpose agent on Opus following the task-reviewer instructions, because the `task-reviewer` agent type was not registered in the session): `REVIEW_PASSED`, no blocker, reply file `agent-replies/task-reviewer-t5-r1.json`. Its minor finding was right: the test's 3 s poll deadline was longer than the 2 s drain budget, so the earlier statement that the specification had predicted the failure of mutation A wrongly was itself wrong. The deadline is now 1.5 s, the response body read has a 2 s timeout, the mutation runs were repeated (A now fails at the deadline as predicted, B and the swap as before) and the evidence, the EPIC AC4 evidence, the `branch` field and the generic checkpoints are corrected.
- 2026-12-01 20:53 UTC - Claude Code (Claude Fable 5.2), SI-C session - Review round 1 of pull request 3129 (`da2ce7`, approved, two Nits): the author, not the task reviewer, ticked AC1 to AC5 in the commit that records the implementation (before the task review) and the generic criteria after it; every tick is backed by the verification matrix of `agent-replies/task-reviewer-t5-r1.json`, and the checkpoint "Reviewer validated acceptance criteria" stays unticked until the maintainer's review. The EPIC's AC1 evidence now says `IN_PROGRESS` like its Subissues row. The task review reply holds six findings (two Minor, four Nit), all fixed.
- 2026-12-02 10:57 UTC - Claude Code (Claude Sonnet 5.5), SI-C session - Pull request 3129 merged on 2026-12-02 (10:42 UTC) after five review rounds, the maintainer's and `da2ce7`'s `ACK` on the head and a maintainer re-run of the two macOS builds that CI had cancelled; #3116 closed with it. This close-out archives the specification, ticks the four remaining checkpoints with their evidence and sets the EPIC row to `DONE`. The GitHub sub-issue link and the Task type of #3116 are still the maintainer's to set.

## Acceptance Criteria

- [x] AC1: The archived SI-B specification's row M6b is `DONE`. Its evidence names the four failed-probe contract tests (case 1, waived manual run, decision D1), the new executable-boundary test, and scenario M1 of this issue (case 2).
- [x] AC2: A test in `tests/lifecycle/shutdown_policy.rs` starts the real binary, sends `SIGTERM` while a request is held open, and asserts that `GET /health_check` answers `503` with the JSON message `shutting down`. A recorded mutation run shows the test fails when `begin_shutdown` does not mark the application not ready, or when the health-check API is reserved with `reserve` instead of `reserve_stop_last`.
- [x] AC3: The archived SI-B specification's row M4b names the standalone database issue as the place where it is closed, and states that it was not run.
- [x] AC4: The EPIC lists this sub-issue in its Subissues table, and its AC6 evidence and "Left open" list reflect AC1 and AC3.
- [x] AC5: No production code changes.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test --test lifecycle-shutdown-policy` (stable Rust toolchain), several runs to look for flakiness
- `cargo test -p torrust-tracker-axum-health-check-api-server --test integration` for the cited contract tests (stable Rust toolchain)
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Health check during shutdown (SI-B M6b case 2) | Start the tracker binary with the default development configuration. `curl -i http://127.0.0.1:1313/health_check`. In one scripted line, hold a partial request on the HTTP tracker (`exec 3<>/dev/tcp/127.0.0.1/7070; printf 'GET /health_check HTTP/1.1\r\nHost: tracker\r\n' >&3`), send `SIGTERM` to the tracker PID, then poll `curl -i http://127.0.0.1:1313/health_check` every 100 ms for at most 3 s until the first answer that is not `200` (the signal handler marks the application not ready shortly after the signal, so one request sent at once can still return `200`); the held connection ends after about 5 s, so typed one command at a time the tracker has usually exited. Close the held connection (`exec 3>&-`). | Before the signal: `200` with status `Ok`. The first non-`200` answer, within the 3 s: `503`, `Content-Type: application/json`, message `shutting down`, no service details. The tracker exits when the held connection ends (about 5 s) or the drain budget ends. | DONE | `manual-verification-evidence.md` section V1 |
| M2 | Failed probe on a running tracker (SI-B M6b case 1) | Waived (decision D1). | The four contract tests pass. | DONE | `manual-verification-evidence.md` section V2 (test run output) |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | DONE | The M6b row of the archived SI-B spec is `DONE` and names the four contract tests, the new test and scenario M1; `manual-verification-evidence.md` V1 to V3. |
| AC2 | DONE | `it_should_answer_503_shutting_down_on_the_health_check_while_the_tracker_drains` in `tests/lifecycle/shutdown_policy.rs`: 10 of 10 green runs, red for both mutations (`manual-verification-evidence.md` V3). |
| AC3 | DONE | The M4b row of the archived SI-B spec stays `BLOCKED`, says it was not run, and points at #3121. |
| AC4 | DONE | The EPIC Subissues table lists SI-C (row 3); its AC6 evidence, manual-verification checkpoint and "Left open" list are updated. |
| AC5 | DONE | `git diff --name-only torrust/develop...HEAD` lists only `tests/lifecycle/shutdown_policy.rs` and files under `docs/`; no file under `src/` or `packages/` changed. |

## Risks and Trade-offs

- **The drain test is timing dependent.** Mitigation: poll to the first non-`200` answer inside an absolute deadline, and keep the HTTP drain open with a held connection (see the Design and Ownership Review).
- **The waiver of D1 is a judgement.** The maintainer may still want a run on the binary. Mitigation: D1 lists the alternative; if he chooses it, the run becomes a scenario here.
- **The standalone database issue had no number when this specification was written.** It is #3121 (created 2026-12-01), now cited in the M4b amendment.

## Implementation Completion Review

- Retrospective: Not needed. The implementation followed the plan; the one deviation (a 3 s poll deadline longer than the 2 s drain budget, found by the task review) was fixed in the test and is recorded in `manual-verification-evidence.md` V3 and in the progress log.
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise add a progress-log entry explaining why none was needed.

## References

- EPIC: #2993
- SI-B: #3000 (archived spec `docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md`)
- Readiness and stop-last behaviour: #2697
- Standalone issue for the unreachable database: #3121
- ADR: `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`

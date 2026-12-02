---
schema-version: 1
doc-type: issue
issue-type: enhancement
status: done
priority: p2
epic: 2993
github-issue: 3000
spec-path: docs/issues/closed/3000-2993-si-b-client-error-text-policy/ISSUE.md
branch: "3000-si-b-client-error-text-policy"
related-pr: 3089
last-updated-utc: "2026-12-02 10:58"
semantic-links:
  skill-links:
    - create-issue
    - create-adr
    - handle-errors-in-code
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/create-adr/SKILL.md
    - .claude/skills/handle-errors-in-code/SKILL.md
    - docs/issues/open/2993-secrets-and-client-error-text/EPIC.md
    - docs/adrs/20261118045443_errors_do_not_record_source_locations.md
    - docs/issues/open/144-api-v2-correct-response-codes/EPIC.md
---

<!-- skill-link: create-issue -->

# Issue #3000 - SI-B Define and apply the client error text policy

Parent EPIC: [Keep secrets out of errors, logs and client replies, and make client error text safe](../../open/2993-secrets-and-client-error-text/EPIC.md) (#2993). Sub-issue SI-B.

## Goal

An accepted ADR says what an error reply may tell a client of the HTTP tracker, the UDP tracker, the REST API and the health-check API, and all four follow it: the text helps a legitimate user fix the problem, and carries no database driver text, no internal error nesting, no server timing value and no Rust type name.

## Background

Section B of the EPIC inventory lists what each protocol sends today, reproduced on a running tracker (commands and output in the EPIC's [`manual-verification-evidence.md`](../../open/2993-secrets-and-client-error-text/manual-verification-evidence.md)):

- HTTP tracker: `Tracker announce error: Database error: <sqlx text>`; nested prefixes that mirror the Rust error tree; query parse texts that echo the client's own values.
- UDP tracker: the full `Display` chain of the server error. A wrong connection id returns `cookie value is expired: <value>, expected > 1795353220.6572893` (the server clock and the decoded cookie); a short packet returns `error parsing request: SendableRequestParseError { message: "Couldn't parse action", ... }` (a Rust type name).
- REST API: every key, whitelist and reload failure, and a missing or wrong token, is a 500 with `Unhandled rejection: Err { reason: "..." }`; database failures put `e.to_string()` of the driver error in it (`UNIQUE constraint failed: keys.key`); a malformed JSON body returns serde's own text.
- A database server message can name the database user and the client address (`Access denied for user 'db_user'@'172.17.0.1'`). Today it reaches the operator only; it would reach a client wherever driver text is forwarded (EPIC item A11).
- The UDP error event payload (`packages/udp-server/src/event.rs:114-153`) holds the same errors as text, but not always in the same format as the reply. For a parse error the reply is the `Debug` of the struct (`error parsing request: SendableRequestParseError { message: ..., opt_connection_id: ..., opt_transaction_id: ... }`, `packages/udp-server/src/error.rs:23`), while `ErrorKind::RequestParse` holds its own `Display` (`SendableRequestParseError: message: ..., connection_id: ..., transaction_id: ...`, `error.rs:74-82`, `event.rs:127`). Both carry the type name; the ADR's table lists the reply text and the event text separately.
- The health-check API (added to the scope on 2026-11-23) has two kinds of failure reply, with different statuses. While the application is shutting down it returns 503 with the report `shutting down` and probes nothing (`packages/axum-health-check-api-server/src/handlers.rs:28-33`, `responses.rs:19`). When a probe fails or its job panics it returns 200 with the report `health check failed` and, per service, `Err(<reqwest error or status text>)` for an HTTP service, `Err(<receive error Display>)` or `Err(<client construction error Debug>)` for a UDP service (`packages/tracker-client/src/udp/client.rs:245-286`, the UDP check), or `the health check job failed: <join error>` (`handlers.rs:66`, `:82`; `packages/axum-http-server/src/server.rs:331-332`; pinned in `packages/axum-health-check-api-server/tests/server/contract.rs:147-188`, `:711-741`). This issue changes the text only; the statuses stay.

### More client texts found by the recheck

The EPIC inventory was rechecked against `develop` `6bc417424` on 2026-11-23. Section B is still right, apart from the scrape database prefix (`Tracker scrape error:`) and the UDP line numbers that SI-5 of EPIC #2912 (#3001, merged 2026-11-23) moved by one: the parse text is now at `packages/udp-server/src/error.rs:23` and the internal text, without its former source location, at `:35`. These client texts are not in section B and belong in the ADR's table of current texts:

- HTTP tracker: the scrape query parse texts (`packages/http-protocol/src/v1/requests/scrape.rs:39-49`, `:61`); `invalid param value <v> for <name>: it must percent-decode to exactly 20 bytes` and `malformed percent encoding or invalid UTF-8 for ip` (`requests/announce.rs:229`, `:237`, `:245`); the announce `ip` parameter texts sent without a prefix (`packages/http-core/src/services/announce.rs:366-372`, `:424`); the latent `Key could not be verified: <sqlx text>` (`packages/tracker-core/src/authentication/key/mod.rs:170`, nothing builds it today); 408 with an empty body; axum's default 404.
- UDP tracker: the parse messages inside the `Debug` struct (`packages/udp-protocol/src/request.rs:64-159`); the cookie texts `cookie value is not normal: <f64>` and `cookie value is from future: <f64>, expected < <f64>` (`packages/udp-core/src/connection_cookie.rs:112`, `:118`); ``Invalid announce request: `left` must not be negative, got <n>`` (`packages/udp-core/src/services/announce.rs:195`); the scrape texts (`services/scrape.rs:152`, `:156`); `domain tracker requires authentication but is not supported in current UDP implementation` (`AuthRequired`, `packages/udp-server/src/error.rs:39`, a fixed message since #3001; also the `ErrorKind::TrackerAuthentication` event text). Banned IPs get no reply.
- REST API: `Invalid URL: invalid auth key duration: "<n>"` (`packages/axum-rest-api-server/src/v1/context/auth_key/responses.rs:58-59`); 200 `torrent not known` (`v1/context/torrent/responses.rs:23`); the whitelist 409 `listed capability ...`; axum's default path, query and JSON rejections (pinned in `packages/axum-rest-api-server/tests/server/v1/asserts.rs:121`, `:129` and `contract/context/torrent.rs:203`, `:233`); 408 with an empty body.
- Tests that pin today's texts and change with the ADR: `packages/axum-http-server/tests/server/v1/contract/failure_reasons_hold_no_source_path.rs`, `packages/udp-server/tests/server/contract.rs` and the REST `asserts.rs`.
- Not rechecked: whether any event type other than the UDP error event carries an error string.

Rule 4 of the errors ADR says client text is the workspace error's own `Display` and that a source error from a crate the workspace does not control is not formatted into client text. It does not say how much a workspace `Display` may reveal, and the database errors break it today, because their `Display` includes the `sqlx` source.

The maintainer's decisions (2026-11-22): the text for database failures is decided in this issue's ADR, and the principle is to help the legitimate user as much as possible without revealing a secret. The project is public, so the policy does not rely on hiding how the tracker works; it removes what a client cannot act on and what changes with the implementation.

## Scope

### In Scope

1. **An ADR** (root, `docs/adrs/`, because it is a cross-package protocol decision) that decides:
   - the classes of error a client can receive (the client's own bad input; an authorization decision such as not whitelisted or key not registered; a failure inside the tracker) and what each class may say;
   - the text for a failure inside the tracker, including database failures. Options to weigh: a fixed generic text; the name of the failed operation without driver text; either of them with a request id the client can quote, since the HTTP tracker and the REST API already return `x-request-id`;
   - whether a known cause keeps a specific message (a duplicate key is the client's mistake, not an internal failure);
   - whether the reply mirrors the Rust error nesting (`tracker announce error: Tracker core whitelist error: ...`) or is one sentence;
   - whether client text may echo the client's own input, and with what limits (length, escaping);
   - what the UDP connection-id error says without the server clock;
   - whether any reply text is a contract that clients may match, or all of it is free to change;
   - where the detail goes: a `tracing` event on the server at the site of the failure, with the request id where one exists. Today the REST API logs a 500 with no reason, so the operator cannot tell why a request failed;
   - what an event payload may carry (the UDP `ErrorKind` strings), in line with the events ADR (`docs/adrs/20260727000000_events_are_objective_facts.md`).
2. **The implementation of the ADR**, after the maintainer accepts it: the health-check API (`packages/axum-health-check-api-server/src/`), the HTTP tracker (`packages/http-core/src/services/error_mapping.rs`, `packages/http-protocol`), the UDP tracker (`packages/udp-server/src/error.rs`, `packages/udp-server/src/handlers/error.rs`, `packages/udp-core/src/connection_cookie.rs`), the REST API (`packages/rest-api-runtime-adapter/src/v1/adapters/`, `packages/axum-rest-api-server/src/v1/responses.rs`, the JSON rejection) and the UDP error event. Each old and new text is listed in this specification for approval before the code changes, as the SI-3 and SI-4 specifications of EPIC #2912 do.
3. **The wrong label**: `From<(SqlxError, Driver)>` maps every `sqlx::Error::Database` to `InvalidQuery`, so an authentication failure reads `The MySQL query was malformed`. Fix the mapping or the wording as the ADR decides.
4. **The skill**: update `handle-errors-in-code` with the policy.

### Out of Scope

- Secrets in errors and logs (SI-A).
- Source locations (EPIC #2912).
- REST status codes and the response shape of API v1: v1 is additive-only, and correct codes and a structured error body are API v2 (EPIC #144). This issue changes v1 text only. The ADR should say how the v2 error model relates to this policy so the two do not diverge.
- The general error-event contract (draft `docs/issues/drafts/generalize-error-events/`). This issue changes only what the existing UDP error event carries, if the ADR decides it must change.
- Server-side log content: non-secret driver text in a server log is correct and stays. A driver message that holds a secret (EPIC item A12, the MySQL duplicate-key message) is removed from the error, the reply and the log by SI-A.
- Log levels for client errors (#1166).

## Architectural Decisions

- Related ADRs: `docs/adrs/20261118045443_errors_do_not_record_source_locations.md` (rule 4), `docs/adrs/20260727000000_events_are_objective_facts.md`, `docs/adrs/20260623200526_adopt_contract-first_architecture_for_rest_api.md`.
- ADRs to create: "Client error text policy" (title to settle), in `docs/adrs/`. It may amend rule 4 of the errors ADR; say so in both.

## Design and Ownership Review

Not applicable: the work is a decision record and changes to error text and error mapping. It adds no child process, asynchronous I/O, network readiness, resource cleanup or reusable test fixture.

## Bug-Fix Process

The driver text in client replies and the wrong `InvalidQuery` label are bugs against rule 4 of the errors ADR, so the implementation phase follows `.claude/skills/fix-bug/SKILL.md`: baseline reproduction on a running tracker (the requests of the manual scenarios below), red tests, the change, green tests, and the same reproduction after the last production change, recorded in `manual-verification-evidence.md`. The ADR phase is not a bug fix.

## Regression Test Strategy

- **Unit**: for each error family, a test at the mapping seam (`error_mapping.rs`, the REST adapters, the UDP `From` conversions) that builds the error with a source carrying a unique marker string and asserts the client text does not contain it.
- **Real boundary, REST API**: a test with the existing REST test server asserting that the reply for a forced database failure (a duplicate key insert) holds no driver text, and that the server log holds the detail.
- **Real boundary, HTTP and UDP trackers**: a duplicate insert cannot reach them. An announce updates the in-memory repository and touches the database only in `load_downloads_metric_if_needed` (`packages/tracker-core/src/announce_handler.rs:196-205`), which reads the persisted download count when the torrent is not in memory; scrape reads it in `persisted_downloads.load_many`. So the test needs `core.tracker_policy.persistent_torrent_completed_stat = true`, an info-hash that is not in memory, and a read that fails (a database that was dropped or closed after start, or a test double of the persisted-downloads store that returns a database error). It asserts that the announce and scrape replies of each tracker hold no driver text.
- **UDP**: tests that the connection-id error holds no clock value and the parse error holds no type name.
- **Health-check API**: a test with the existing health-check test server where a probe fails (an unreachable service) and one where the probe job panics, and a malformed UDP response (the existing `it_should_return_error_when_the_registered_udp_service_answers_the_check_with_junk` case of `tests/server/contract.rs:514`), asserting that the per-service text follows the ADR, holds no `reqwest`, UDP client (`Display` or `Debug`) or join-error text, and keeps the 200 status; and that the shutting-down reply keeps its 503 status.
- A helper that forbids known driver markers (`sqlx`, `error returned from database`, `constraint failed`, `Access denied`) in client text, used by the protocol tests.

### Test plan by area (T3)

The approved texts are the tables of the accepted ADR (`docs/adrs/20261125175726_*`, "Current and
proposed texts"); they are not copied here, so there is one list. Each area below starts with its
smallest red test, then the change, then green, then a recorded test-design review.

| Area (commit point) | First red tests | Real-boundary tests |
| --- | --- | --- |
| T4 database errors and the event | `from_statement`/`From<(SqlxError, Driver)>` label for a server-raised error is not `InvalidQuery`; `RedactedMakeSpan` declares `request_id` and `span.record` shows it in a captured log | a tracker with a dropped `torrents` table logs one `ERROR` event with the driver text and the request id |
| T5 HTTP tracker | `error_mapping` unit tests per row of the ADR table; query-parse prefix `Invalid announce request:`; an internal error never holds the marker string of its source; echo limit (64 characters, `escape_debug`) | announce and scrape reply of a tracker with a failing persisted-download read holds no driver marker and the request id of the reply is the one in the log |
| T6 UDP tracker | `Error` to message conversion per row; cookie errors give one text; parse error gives `Invalid request: <msg>`; the event payload keeps its detail | a UDP announce with a wrong connection id and a 3-byte packet; a database failure reply holds no driver marker and the request id matches the log |
| T7 REST API | response functions per row (token texts, duplicate key, database failures with the request id, JSON and query rejections) | duplicate key reply (still 500) holds no driver text and the log holds the reason; bad token, bad JSON, bad query replies |
| T7b health-check API | probe result texts per row; no `reqwest`, UDP client or join-error text | unreachable HTTP service, UDP service answering junk, panicking job (existing contract cases), shutting-down 503 unchanged |

## Implementation Plan

Session (maintainer, 2026-11-23): this issue starts after SI-A (#2999) is merged; one implementation session, Claude Fable 5.2 at high effort.

Test-development loop (required by `docs/templates/ISSUE.md`, "Commit Points", and the `create-issue` skill): the red tests are not written as one batch. Use the `write-unit-test` skill and work one behavior area at a time, in the order of the commit points below (T4 to T7). For each area: write the smallest behavior-focused test, record its red output, make the production change, record the green output, then perform and record an explicit test-design review before starting the next area. The review uses the prose-first Arrange-Act-Assert comparison (write temporary prose for each section, refactor until the code expresses it, remove redundant prose) and confirms that the test exposes the one causal initial-state difference, that its fixture owns only incidental mechanics, and that the production Act and the independently specified expected result stay visible. Record each review in the task's evidence. Commit each reviewed increment before the next one. After the last increment, stop for maintainer review before final verification, the final commit and the pull request.

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Draft the ADR | The decisions listed in the scope, with the options and the reasons; a table of every current client text and its proposed text. Its own pull request. |
| T2 | DONE | Maintainer accepts the ADR | No code before this. Update this specification with the approved texts. |
| T3 | DONE | Baseline reproduction and test plan | Evidence recorded; the list of tests per behavior area (T4 to T7) written. The tests are written red-then-green inside each area, with a recorded test-design review after each passing increment. |
| T4 | DONE | Database errors and the server-side event | Non-secret driver text stays in the source and the log (SI-A has already removed driver messages that hold a secret); the `tracing` event exists; the `InvalidQuery` label is right. |
| T5 | DONE | HTTP tracker text | As the ADR decides. |
| T6 | DONE | UDP tracker text and the error event | As the ADR decides. |
| T7 | DONE | REST API text | As the ADR decides, within v1's additive-only rule. |
| T7b | DONE | Health-check API text | As the ADR decides; the per-service failure text of the HTTP and UDP checks and the report message, with the statuses unchanged (200 for a failed probe, 503 while shutting down). |
| T8 | DONE | Skill and documentation | `handle-errors-in-code`; any documented example reply. |
| T8b | DONE | Maintainer checkpoint | Stop for maintainer review after the last test increment, before final verification, the final commit and the pull request. |
| T9 | DONE | Final recheck | The baseline reproduction repeated after the last production change. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | The ADR and the index entry | Commit after focused validation and required review. |
| T4 | Database error mapping and the tracing event | Commit after the red and green runs and the recorded test-design review. |
| T5 | HTTP tracker text | Commit after the red and green runs and the recorded test-design review. |
| T6 | UDP tracker text and event | Commit after the red and green runs and the recorded test-design review. |
| T7 | REST API text | Commit after the red and green runs and the recorded test-design review. |
| T7b | Health-check API text | Commit after the red and green runs and the recorded test-design review. |
| T8 | Skill and documentation | Commit after focused validation and required review. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation (#2994; refreshed by #3014, which must merge before implementation too)
- [x] ADR accepted (pull request 3063 merged 2026-11-26)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [x] Committer verified spec progress is up to date before commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-22 13:50 UTC - Claude Code (Claude Fable 5.2) - Drafted from the EPIC inventory after the maintainer asked that the sub-issue specifications be part of the EPIC pull request. Not approved; no GitHub issue created.
- 2026-11-23 11:06 UTC - Claude Code (Claude Sonnet 5.5) - The maintainer approved the specification; created #3000 and moved it to `docs/issues/open/`. Merged with the EPIC by pull request #2994.
- 2026-11-23 18:08 UTC - Claude Code (Claude Opus 5.5), EPIC coordinator session - Rechecked against `develop` `6bc417424`: nothing fixed. Listed the client texts section B of the EPIC missed, and recorded the maintainer's answers of 2026-11-23: the health-check API joins the scope, and the implementation session runs after SI-A with Claude Fable 5.2 at high effort.
- 2026-11-23 19:29 UTC - Claude Code (Claude Opus 5.5), EPIC coordinator session - Review of PR 3014: limited AC2 to the three servers that can reach the database and added AC2b for the health-check API.
- 2026-11-25 17:59 UTC - Claude Code (Claude Opus 5.5), SI-B session - T1: drafted the ADR `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md` with the table of current and proposed client texts, rechecked against `develop` `ebe9e42b9`, and the rule-4 amendment note in the errors ADR. One point is left open in the ADR for the maintainer: the status of a duplicate REST key (keep 500, or 409). No code changes before the ADR is accepted (T2).
- 2026-11-26 14:03 UTC - Claude Code (Claude Sonnet 5.5), SI-B session - Review round 1 of PR 3063 (da2ce7): recorded that a duplicate REST key keeps its 500 in v1 with a new text, because a v1 status change is breaking and belongs to API v2 (EPIC #144); a duplicate key is a `409` in v2. Fixed six smaller findings in the ADR and its index row.
- 2026-11-26 14:21 UTC - Claude Code (Claude Sonnet 5.5), SI-B session - Maintainer decision (josecelano, in the SI-B session chat of 2026-11-26): a duplicate REST key keeps its `500` in v1 because a v1 status change is breaking and the correct statuses are the scope of EPIC #144; the maintainer's words were a question, "is that not a breaking change and precisely the scope of EPIC 144?", which I took as the decision and recorded in rule 10 of the ADR. Rebased the branch onto `develop` to resolve the conflict in `docs/adrs/index.md`.
- 2026-11-26 15:57 UTC - Claude Code (Claude Sonnet 5.5), SI-B session - Maintainer decision (josecelano, in the SI-B session chat of 2026-11-26) on CodeRabbit's `public_url` finding of PR 3063: no issue and no ADR change. A secret in an operator-supplied value that a reply or report copies cannot be detected in general (only userinfo is certain; query parameters and path segments are not), and no inference-based test is wanted; the check belongs to the two review passes (self-review in the implementation workflow, then the pull request review). The self-review of each SI-B change asks, for every field a reply or report carries, where its value comes from and whether an operator or a client can put a secret in it. Known-kind leaks are made structurally hard instead (redacting types, as SI-A did, and a canary test over `SECRET_OPTIONS` if a later issue wants one).
- 2026-11-26 17:41 UTC - Claude Code (Claude Sonnet 5.5), SI-B session - Pull request 3063 merged at 17:30 UTC, so T1 and T2 are done. T3: baseline reproduction run on a debug build of `develop` (script and output in `evidence/`, summary in `manual-verification-evidence.md` section V0) and the test plan by area above.
- 2026-11-26 18:13 UTC - Claude Code (Claude Sonnet 5.5), SI-B session - T4 to T8 done and committed, one commit per area, each with its red and green runs and test-design review in `manual-verification-evidence.md`; the full workspace test run passes. Stopped at the maintainer checkpoint (T8b): the final recheck of the baseline reproduction (T9), the final commit and the pull request wait for review of the increments.
- 2026-11-30 16:20 UTC - Claude Code (Claude Sonnet 5.5), SI-B session - Maintainer checkpoint T8b passed: the maintainer approved the increments T4 to T8 in the SI-B session chat ("Approved. Continue"). Rebased the branch on `develop`; the workspace tests and `linter all` pass. T9: repeated the baseline reproduction on the final build (`manual-verification-evidence.md`, `evidence/after-output.txt`); every changed text is the ADR sentence and the database failure replies carry a request id that matches the server's `ERROR` event. The recheck found one defect no test covered, the request id recorded twice in the REST request span, and fixed it. Acceptance criteria ticked with that evidence; the pull request comes next.
- 2026-11-30 17:24 UTC - Claude Code (Claude Sonnet 5.5), SI-B session - Pull request 3089 opened; review round 1 (`coderabbitai[bot]`, five Minor findings) fixed in one push: the SQLite driver tests expect one error variant per case, the authentication refusal assertion of the HTTP tracker keeps its bencoded check, the health-check warnings of the HTTP tracker and the REST API record the source chain, and the reproduction script resolves its paths and keeps the logged events whole (the after output was captured again). Audit: `docs/pr-reviews/pr-3089-review/PR-REVIEW.md`.
- 2026-12-01 09:19 UTC - Claude Code (Claude Sonnet 5.5), SI-B session - Pull request 3089 merged by the maintainer at 09:17 UTC (merge commit `d5964ca86`) after his `ACK` of its last head; the checks passed and the review round 1 findings (`coderabbitai[bot]`, six Minor) were fixed and answered. Issue #3000 closed as completed. Close-out: spec moved to `docs/issues/closed/`, frontmatter and links repaired, the checkpoints "Evidence-based implementation completion review recorded" and "Issue closed and spec moved" ticked, and no retrospective (reason in the Implementation Completion Review). "Reviewer validated acceptance criteria and updated checkboxes" stays unticked: the maintainer's `ACK` names a commit and no record of a criterion-by-criterion validation by a reviewer exists (the acceptance criteria were reviewed by the author in T9, with the evidence beside each one; CodeRabbit finding F1 of the audit of pull request 3102). `evidence/reproduce.sh` is kept as the record of how the evidence was produced; it needs the UDP probe of the EPIC evidence folder.
- 2026-12-01 20:16 UTC - Claude Code (Claude Fable 5.2), SI-C session - Amended in the implementation pull request of #3116: row M6b is `DONE` with its evidence, row M4b stays `BLOCKED` and points at the standalone issue #3121, and the AC2b text and evidence name the new evidence. No other row changed.

## Acceptance Criteria

- [x] AC1: An accepted ADR defines the client error text policy and answers each question listed in the scope.
- [x] AC2: No reply of the HTTP tracker, the UDP tracker or the REST API holds database driver text, shown by a test through each protocol server and on a running tracker. (The health-check API does not reach the database: its probes call the tracker services, and `packages/axum-health-check-api-server/src/` has no database code.)
- [x] AC2b: The health-check API's failed-probe reply holds no `reqwest`, UDP client or join-error text, and its statuses are unchanged (200 for a failed probe, 503 while shutting down), shown by the health-check regression test and scenario M6a; the failed-probe case of M6b is shown by the contract tests (manual run waived) and the shutting-down case by scenario M1 of #3116 and the executable-boundary test of #3116, which closed M6b on 2026-12-01.
- [x] AC3: A database failure leaves a `tracing` event on the server with the detail, and the operator can relate it to the client's reply.
- [x] AC4: The UDP connection-id error holds no server clock value, and the UDP parse error holds no Rust type name.
- [x] AC5: Every changed client text is listed, old and new, in this specification and was approved before the change.
- [x] AC6: The `handle-errors-in-code` skill states the policy.
- [x] AC7: Each test increment has a recorded test-design review, and the maintainer checkpoint after the last increment is recorded in the progress log.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- The unit and protocol tests named in the Regression Test Strategy
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | REST database failure | Add the same key twice through the REST API; read the reply and the server log | The reply follows the ADR and holds no driver text; the log holds the detail | DONE | `manual-verification-evidence.md` V0 (baseline) and T9 row M1: the reply is the ADR sentence with no driver text, the status stays 500 (v1, ADR rule 10). The server log of the `500` holds the status and the request id and no reason (`evidence/after-output.txt`, section "log: lines for the 500 replies"): the expected "log holds the detail" is not shown for a duplicate key, whose reply names its own cause; the log of a database failure with its detail and the request id is shown for the HTTP and UDP servers by M4a, and for the REST API by the real-boundary test of T7 (its log line holds `the database rejected the statement` and the same request id), not by a manual run. |
| M2 | HTTP and UDP whitelist rejection | Announce a non-whitelisted info-hash over HTTP and over UDP | One clear sentence each, no nesting beyond what the ADR allows | DONE | `manual-verification-evidence.md` T9 rows M2 (HTTP and UDP): `The torrent <ih> is not whitelisted on this tracker`. |
| M3 | UDP connection id and short packet | Announce with a wrong connection id; send a 3-byte packet | No clock value; no type name | DONE | `manual-verification-evidence.md` T9 rows M3: `Invalid or expired connection id: send a new connect request` and `Invalid request: Couldn't parse action`; no clock value, no type name. |
| M4a | Database down, SQLite variant | On a SQLite tracker with `persistent_torrent_completed_stat = true`, drop the `torrents` table of the running tracker, then send an HTTP announce, an HTTP scrape and a UDP announce for an info-hash that is not in memory | The client text follows the ADR and names no driver text; the server `ERROR` event holds the full error and the request id of the reply | DONE | `manual-verification-evidence.md` T9 rows M4: the three replies are `Internal tracker error: ... (request id: <id>)` and the id is the `request_id` of one server `ERROR` event with the full error. |
| M4b | Database down, MySQL or PostgreSQL | On a MySQL or PostgreSQL tracker with `persistent_torrent_completed_stat = true`, stop the database and send an HTTP and a UDP announce for an info-hash that is not in memory, a scrape, and a REST key request | The client text follows the ADR and names neither the user nor the host; the log holds them | BLOCKED | Not run. `manual-verification-evidence.md` (Environment and Prerequisites) records that no MySQL or PostgreSQL database was started for the manual run; the mapping from the driver error is shared with SQLite and the driver unit tests cover it. Moved on 2026-12-01 to the standalone issue #3121 (outside EPIC #2993), whose stopped-database test and manual run close it. |
| M5 | REST bad token and bad JSON | Call the API with a wrong token and with a malformed JSON body | Text as the ADR decides, within v1's rules | DONE | `manual-verification-evidence.md` T9 rows M5: bad token, malformed header, malformed JSON, wrong type, no content type and bad query, statuses unchanged. |
| M6a | Health-check API, all services up | On a running tracker, call `GET /health_check` | The report is unchanged and the status is unchanged | DONE | `manual-verification-evidence.md` T9 row M6 (all services up). |
| M6b | Health-check API failures | On a running tracker, make one registered service unreachable (for example block its port) and call `GET /health_check`; repeat with an unreachable UDP tracker; then call it during shutdown | The failed-probe reply is 200 with text as the ADR decides and no `reqwest` or UDP client text; the shutting-down reply is 503 | DONE | Closed on 2026-12-01 by #3116 (SI-C of EPIC #2993), in `docs/issues/closed/3116-2993-si-c-health-check-failure-and-drain-evidence/manual-verification-evidence.md`. Case 1 (a registered service fails): the manual run is waived and the four contract tests `it_should_return_error_when_the_registered_api_service_refuses_the_check`, `it_should_return_error_when_the_registered_http_service_refuses_the_check`, `it_should_return_error_when_the_registered_udp_service_never_answers_the_check` and `it_should_return_error_when_the_registered_udp_service_answers_the_check_with_junk` in `packages/axum-health-check-api-server/tests/server/contract.rs` are the evidence (run in V2 there: 4 passed). Case 2 (during shutdown): scenario M1 of #3116 on the tracker binary (V1: `200` before the signal, then `503` with `shutting down`), and the test `it_should_answer_503_shutting_down_on_the_health_check_while_the_tracker_drains` in `tests/lifecycle/shutdown_policy.rs` (V3). |

Notes: manual verification is mandatory even when automated tests pass. Record the toolchain for every command, and create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.

### Disposable Verification Scripts

A short UDP probe (connect, announce, raw packet) is needed for M2 and M3, because no maintained tool sends a wrong connection id or a truncated packet. Keep it in this issue's folder; the implementer removes it at close-out unless it is promoted to a Rust test. If it is written in Python, record why Rust was not suitable.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | DONE | `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`, accepted by the maintainer (pull request 3063). |
| AC2 | DONE | `manual-verification-evidence.md` T4 to T7 (a test through each protocol server, the database failures at the real boundary in separate test binaries) and T9 rows M4 and M1 (no driver text in any reply). |
| AC2b | DONE | `manual-verification-evidence.md` T7b (the health-check contract tests with the ADR sentences, the shutting-down `503` unchanged) and T9 row M6, which ran the all-services-up case only; M6b was closed by #3116 (see the M6b row). |
| AC3 | DONE | `manual-verification-evidence.md` T9, paragraph after the table: the request id of each reply (HTTP announce, HTTP scrape, UDP announce) is the `request_id` of one `ERROR` event that carries the full error. |
| AC4 | DONE | `manual-verification-evidence.md` T9 rows M3 (`Invalid or expired connection id: send a new connect request`, `Invalid request: Couldn't parse action`) and T6. |
| AC5 | DONE | The ADR table of current and proposed texts, approved with the ADR (pull request 3063), and `manual-verification-evidence.md` V0 (old) against T9 (new). |
| AC6 | DONE | `.claude/skills/handle-errors-in-code/SKILL.md` (version 1.1, section "Text Sent to a Client"). |
| AC7 | DONE | `manual-verification-evidence.md` T4 to T7b (a test-design review in each increment); the maintainer checkpoint T8b is in the progress log (2026-11-30 16:20 UTC). |

## Risks and Trade-offs

- **Hiding detail from the REST administrator.** The administrator is trusted and today reads the driver text in the reply. Mitigation: the detail goes to the server log with the request id; the ADR may allow more for the authenticated REST API than for the public trackers.
- **Clients that match on text.** Mitigation: list old and new texts; the ADR says whether any text is a contract.
- **Divergence from API v2.** Mitigation: the ADR names how the v2 error model (EPIC #144) relates to the policy.
- **Over-generic messages that help nobody.** Mitigation: the maintainer's principle; a known client mistake keeps a specific message.
- **Conflict with SI-A and SI-4.** All three touch the tracker-core errors. Mitigation: SI-4 has merged; run SI-A before this issue's code.
- **Secrets in operator-supplied or client-supplied values that a reply or report copies** (for example the `public_url` of a service in the health-check report). A secret cannot be detected in a free-form URL part, so the policy does not promise it. Mitigation: the self-review question of the progress log entry of 2026-11-26 15:57 for every field of every changed reply or report, redacting types where a secret kind is known, and the pull request review. Rejecting userinfo in `public_url` at configuration validation is the one certain rule and is not part of this issue (maintainer decision, 2026-11-26).

## Implementation Completion Review

- Retrospective: none needed. The two lessons of this issue are recorded where they apply: the request id recorded twice in the REST request span (found only by the final recheck of the reproduction, and fixed with a note in `manual-verification-evidence.md`) and the audit record pushed with its reply URLs `PENDING` (pull request 3089 finding F6, in its audit record). Neither changes a skill or a process.
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise record in the progress log why none was needed.

## References

- Related issues: #2993 (EPIC), #2912, #384 (the 2023 report about what error replies reveal), #144 (API v2), #1166 (log levels)
- Related ADRs: `docs/adrs/20261118045443_errors_do_not_record_source_locations.md`, `docs/adrs/20260727000000_events_are_objective_facts.md`
- Related drafts: `docs/issues/drafts/generalize-error-events/EPIC.md`

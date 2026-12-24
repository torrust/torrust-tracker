---
schema-version: 1
doc-type: epic
status: draft
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels/EPIC.md
epic-owner: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - docs/issues/closed/1166-review-tracing-levels/manual-verification-evidence.md
    - docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md
    - docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
    - docs/issues/drafts/generalize-error-events/EPIC.md
    - docs/issues/drafts/inbound-rejection-counter/ISSUE.md
    - docs/issues/drafts/request-refusal-counters/ISSUE.md
    - docs/issues/drafts/http-request-metrics/ISSUE.md
    - docs/issues/drafts/repeated-request-timeout-warning/ISSUE.md
    - docs/logging.md
---

<!-- skill-link: create-issue -->

# EPIC #[To be assigned] - Log refused requests at DEBUG

**Draft.** Written by issue #1166 (task T4 of its
[specification](../../closed/1166-review-tracing-levels/ISSUE.md)). It is not approved: the
maintainer reviews this EPIC and its sub-issue drafts first. No GitHub issue is created before that
approval.

## Goal

At the default log threshold, a request refused because of the client writes no log line, and a
failure inside the tracker writes exactly one `ERROR` line.

The one exception is a REST API request that passed authentication: by decision 5 its access
lines stay at `INFO` whatever its status, because they are the record of an admin action,
even when the request is refused (for example a malformed info hash, `400`, or a key that already
exists, to which API v1 answers `500`).

This EPIC changes log levels, and adds one field, the reason of a refusal in the `DEBUG` response
line of the HTTP tracker (Question 7), and one line, the `WARN` of a UDP tracker that does not reply to
its health probe in time (row C4). The metrics for the data that leaves the default log are a
follow-up after 4.0.0 (decision of 2026-12-15, below).

## Why This Is Needed

Issue #1166 took an inventory of the log lines a request can cause on the four servers and checked
it on a running tracker
([evidence](../../closed/1166-review-tracing-levels/manual-verification-evidence.md)). It found:

- **A client controls the volume of the log.** A bad UDP packet of 16 bytes writes an `ERROR`
  record of 471 bytes, and two records when the torrent is not whitelisted. UDP needs no handshake
  and the source address can be forged. This is case A9 of EPIC
  [#2411](../../open/2411-spam-and-abuse-resistance/EPIC.md).
- **`ERROR` does not mean the tracker failed.** On UDP a client's mistake and a failure of the
  tracker share one line. The REST API answers `500` to a caller with no token and writes two
  `ERROR` lines. The health check API writes two `ERROR` lines per poll while the tracker shuts
  down. Issue #1448 shows the noise in real logs.
- **The HTTP services write two `INFO` lines for every request**, and one poll of the health check
  writes six, because its probes go through the access lines of the servers it probes.

The maintainer decided the rule on 2026-12-14
([Maintainer Decisions](../../closed/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14)).
Issue #1166 delivers the rule as an ADR and this plan. This EPIC delivers the level changes. The
counters are follow-up work ([Follow-up after this EPIC](#follow-up-after-this-epic)).

### The decisions this EPIC implements

They are quoted from the specification of #1166; the ADR that #1166 writes last is the governing
text once it is merged.

| Decision | What it says |
| --- | --- |
| 1 | A request refused because of the client is logged at `DEBUG` and counted |
| 2 | The UDP connection-id error goes from `WARN` to `DEBUG` (this reverses #1447) |
| 3 | The levels go down now; the missing metrics follow. `docs/logging.md` names the lines that moved and how to get them back |
| 4 | A refusal by policy (torrent not whitelisted, key, API token) is logged at `DEBUG` too, and policy refusals get their own counters |
| 5 | The access lines of the HTTP tracker and the health check API go to `DEBUG`. The REST API keeps `INFO` only for a request that passed authentication |
| 6 | A condition that repeats per request is reported as a state and a counter, not as a line per request (UDP: a full request ring, a reply that could not be sent) |
| 2026-12-15 | The counters are split out. This EPIC changes log levels only, and it is in 4.0.0. The counters are created in follow-up issues, after the error-event contract is defined. This narrows decisions 1, 4 and 6 for this EPIC: "and counted" is the follow-up |
| Principle | Logs are for detecting evident problems; data is read from the metrics. A line may leave the default log before its metric exists, but every such line has, or gets, a metric |

## Scope

### In Scope

- The level changes of the inventory rows of #1166: U1 to U4, U7, U8, U11 (UDP tracker and
  `tracker-core`), H1, H2, H4, H5 (HTTP tracker), A1 to A5 (REST API
  and the key stores of `tracker-core`), C1, C2, C3, C5 (health check API). Row U9 keeps its level and gains the request id. Row C4 keeps its
  level and gains a `WARN` line when a UDP tracker does not reply to its health probe in time.
- The reason of a refusal in the `DEBUG` response line of the HTTP tracker, which no line carries today
  (SI-4, Question 7).
- One `ERROR` event for a failure inside the tracker, where a request writes two or three today.
- The tests that assert these lines, and an assertion for "this request wrote no line at this
  level".
- `docs/logging.md`: one entry in "Changes in 4.0.0" for every line that moves, with the way to get it back, and the metric that carries its data or the statement that
  none exists yet.

### Out of Scope

- New counters, metrics and events. The seven metrics the specification of #1166 lists as missing
  ([table](../../closed/1166-review-tracing-levels/ISSUE.md#metrics-that-are-missing-today)) are
  follow-up work ([Follow-up after this EPIC](#follow-up-after-this-epic)).
- The ADR itself, the amended sentence in ADR `20261125175726` and the section on request levels in
  `docs/logging.md`: issue #1166 writes them (its task T5), before any code of this EPIC.
- Lifecycle lines (start, stop, drain), log targets and the `latency_ms` field: EPIC #2387.
- The status codes of API v1. It answers `500` to a caller's mistake; this EPIC changes the level of
  the line, not the status.
- What the client is told (the reply text): ADR `20261125175726`.
- Rate-limited log lines (option F of #1166). The ADR may allow one later for a named case.
- A counter per malformed field: the draft
  [`inbound-rejection-counter`](../inbound-rejection-counter/ISSUE.md).
- Banning or rate-limiting clients: EPIC #2411.

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

The drafts are unnumbered because this EPIC has no GitHub issue yet. When it gets one, the folders
take its number as prefix and `epic:` is set.

| Order | Issue | Local Spec | Status | Notes |
| --- | --- | --- | --- | --- |
| 1 | #[To be assigned] - Do not log a whitelist refusal as an error in `tracker-core` | [`request-log-levels-si-1-whitelist-refusal-without-error-line`](../request-log-levels-si-1-whitelist-refusal-without-error-line/ISSUE.md) | TODO | Rows U4, H2, U11 (scrape). Also designs the "no line at this level" test assertion that SI-2, SI-4 and SI-5 reuse |
| 2 | #[To be assigned] - Log UDP refusals at `DEBUG` and tracker failures as one `ERROR` | [`request-log-levels-si-2-udp-refusals-at-debug`](../request-log-levels-si-2-udp-refusals-at-debug/ISSUE.md) | TODO | Rows U1, U2, U3, and the request id of row U9. Depends on SI-1. Issue #1448 closes with it |
| 3 | #[To be assigned] - Do not write a `WARN` line per request for a full UDP request ring or a failed send | [`request-log-levels-si-3-udp-per-request-warnings`](../request-log-levels-si-3-udp-per-request-warnings/ISSUE.md) | TODO | Rows U7, U8. Levels and the payload only; the failed-send counter is follow-up work. It can run in parallel with SI-2; they change the same package and share how the request id reaches `send_response` |
| 4 | #[To be assigned] - Move the access lines of the HTTP tracker and the health check API to `DEBUG` | [`request-log-levels-si-4-http-tracker-and-health-check-access-lines`](../request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md) | TODO | Rows H1, H4, H5, C1, C2, C3 (gains the request id), C4 (the UDP probe gains a `WARN` when no reply comes in time), C5. Also adds the reason of a refusal to the HTTP tracker's `DEBUG` response line. Depends on SI-1. Shares with SI-5 how a timed-out request is logged. Same `TraceLayer` blocks as SI-19 of EPIC #2387 |
| 5 | #[To be assigned] - REST API: `INFO` access lines only after authentication, `ERROR` only for tracker failures | [`request-log-levels-si-5-rest-api-request-lines`](../request-log-levels-si-5-rest-api-request-lines/ISSUE.md) | TODO | Rows A1 to A5, C5. Depends on SI-1. Shares with SI-4 how a timed-out request is logged. 29 test assertions to read |
| 6 | #[To be assigned] - Close-out: check the default log and the documents | [`request-log-levels-si-6-close-out`](../request-log-levels-si-6-close-out/ISSUE.md) | TODO | After all the others |

## Follow-up after this EPIC

Decided by the maintainer on 2026-12-15, in the session of issue #1166, as the answer to Open
Question 1. His reason: version 4.0.0 is taking too long, so what enters it is limited. Bugs go
before new features, and a new feature enters only when it is easy to implement and leaving it out
would need a breaking change later. The counters may need a breaking change later, but they are not
easy: they need the error-event contract first.

The first two drafts below were sub-issues SI-6 and SI-7 of this EPIC. They are not part of it now.
The third was added on 2026-12-22, when the maintainer decided that the signal for repeated timeouts
is a future improvement that must not hold back the release. None of the three is planned for 4.0.0:

| Draft | What it adds | Waits for |
| --- | --- | --- |
| [`request-refusal-counters`](../request-refusal-counters/ISSUE.md) | Refusals counted by reason on UDP, HTTP and the REST API, policy refusals included; UDP replies that could not be sent | The error-event contract (sub-issue 1 of the draft EPIC [`generalize-error-events`](../generalize-error-events/EPIC.md)) |
| [`http-request-metrics`](../http-request-metrics/ISSUE.md) | Requests by status and latency in the HTTP tracker, the REST API and the health check API | SI-4 and SI-5 of this EPIC. It does not need the contract, but it is a new feature left out of 4.0.0 by the same decision |
| [`repeated-request-timeout-warning`](../repeated-request-timeout-warning/ISSUE.md) | One `WARN` line when requests of the HTTP tracker or the REST API time out repeatedly in a short time, and one `INFO` line when they stop, to detect a malfunction | SI-4 and SI-5 of this EPIC, which write the `408` record of one request |

Together the first two own the seven rows of "Metrics that are missing today" of #1166. Until they are
done, the data of the moved lines is at `DEBUG` only; the principle allows that for a time, and the
close-out (SI-6) checks that each missing metric names its owner. The reason of an HTTP tracker
refusal, other than the whitelist one, is in no line today; SI-4 adds it to the `DEBUG` response
line (Question 7).

## Delivery Strategy

**Before any code:** the ADR of issue #1166 is merged. A sub-issue that finds the ADR wrong for its
case stops, records the finding and asks the maintainer; the ADR is then amended in place (ADR
`20261211161701`).

**Each sub-issue** is taken by its own session. That session completes the draft (file lists, exact
messages, test boundaries), stops for the maintainer's approval, and only then creates the GitHub
issue and opens the specification pull request, before any code.

For each subissue implementation in this EPIC, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run manual verification scenarios and record evidence.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an issue-local retrospective
   for reusable lessons, material design changes, or meaningful deviations from the plan; otherwise
   record why one was unnecessary in the issue progress log.

Rules common to all sub-issues:

- **One entry in "Changes in 4.0.0" per moved line**, in the same pull request as the change: the
  line, its old and new level, how to see it again (`trace_filter`), and the metric that carries
  its data or the sub-issue that will add it.
- **The `DEBUG` line keeps the fields of the line it replaces**, unless the sub-issue says otherwise
  (the payload of row U8 is removed and the client address and the request id are added; SI-4 adds
  the reason of a refusal).
- **Tests follow the explicit-identifier ADR** (`20260826124959`): a line is matched by a value the
  test chose, plus the level and the target.
- **Line numbers in the drafts are those of `develop` at `8d788161f`** (the inventory of #1166).
  The session that takes a sub-issue rechecks them.

### Phase 1: levels (SI-1 to SI-5)

- Outcome: at the default threshold a refused request writes no line, and a failure inside the
  tracker writes one `ERROR` line. This closes case A9 of EPIC #2411 for the log.
- Order: SI-1 first (small, and it designs the test assertion the others need). Then SI-2 and SI-3
  for UDP, where the flooding risk is. Then SI-4 and SI-5. After SI-1, the four can run in
  parallel, because none waits for another. Two pairs share a piece of design, and the first of
  each pair to land makes it: how the request id reaches `send_response` (SI-2 and SI-3), and how a
  timed-out request is logged (SI-4 and SI-5). SI-2 and SI-3 both change `packages/udp-server`,
  and all four add entries to `docs/logging.md`, so whichever lands second rebases.
- Exit criteria: the runtime check of #1166 (scenario M1), repeated, shows no record at `INFO` or
  above for the refused requests, except the `INFO` access records of an authenticated REST API
  request (decision 5), and one `ERROR` record for a forced internal failure.
- This phase does not wait for the metrics (decision 3 and the decision of 2026-12-15).

### Phase 2: close-out (SI-6)

- Outcome: the documents agree with the code, each missing metric names the follow-up that owns
  it, and the issues that waited for #1166 are told.

### Order with other work

- **EPIC #2387.** SI-19 (rename `latency_ms`) edits the same three `TraceLayer` blocks as SI-4 and
  SI-5; SI-5 and SI-6 of that EPIC rename log targets that tests of this EPIC match. Neither EPIC
  blocks the other: whichever sub-issue lands second rebases and updates its tests. The
  level table that SI-2 of that EPIC planned for `docs/logging.md` is on `develop`, so issue #1166
  adds the request levels next to it.
- **The draft `inbound-rejection-counter`** counts a refusal per malformed field. The follow-up
  draft `request-refusal-counters` counts a refusal per cause; the border between the two is an
  open question of that draft.
- **The draft EPIC `generalize-error-events`** holds the maintainer's decision of 2026-08-19 that no
  one-off error event or metric is added before an error-event contract exists. This EPIC adds no
  event, so it does not wait for it; the follow-up `request-refusal-counters` does.

## Open Questions for the Maintainer

The numbers are those of the first version of this draft, so that the answers can be traced. None is
open: four are answered and three moved to the follow-up drafts.

### Answered

- **Question 1.** **Do the refusal counters wait for the error-event contract?** Answered on 2026-12-15, in the
  session of issue #1166: **yes, and they leave this EPIC.** The issue is split: this EPIC changes
  log levels only; the counters are created in follow-up issues after the error-event contract is
  defined, and they are not planned for 4.0.0. The draft recommended doing the contract and the
  counters together inside this EPIC; the maintainer chose the smaller scope to limit what enters
  4.0.0. See [Follow-up after this EPIC](#follow-up-after-this-epic).
- **Question 5.** **Priority: is this EPIC in 4.0.0?** Answered on 2026-12-15, in the session of
  issue #1166: **yes, it is in 4.0.0**, because it should be an easy change. The sub-issues keep
  `p2`, with SI-1 to SI-3 first (the UDP flooding of case A9). The follow-up drafts stay at `p3`
  and are after 4.0.0 (Question 1).
- **Question 6.** **Do the access lines of the public REST API health route go to `DEBUG`?**
  Answered on 2026-12-15, in the session of issue #1166: **yes, `DEBUG`**, as recommended. The route
  (`/api/health_check`) needs no token, so by decision 5 its lines are not at `INFO`. The health
  check API probes it on every poll (row C5), and the maintainer added that external monitoring
  systems call the health check URLs of the services too: the hosting provider of the old tracker
  demo called them every minute and sent a notification when a service did not answer or answered
  with a wrong status code. Those calls fill the log with noise. The monitor reads the status code,
  not the log, so it loses nothing.
- **Question 7.** **Does the `DEBUG` response line of the HTTP tracker say that a request was refused, and
  why?** Answered on 2026-12-15, in the session of issue #1166: **yes, add the reason**, as
  recommended. A refused request answers `200`, so today its access lines are those of a good request,
  and only the whitelist refusal has a line of its own. SI-4 adds the reason, from a closed list and
  never from the client's text. Without it, the rule "the detail is still at `DEBUG`" would not hold
  for the HTTP tracker.

### Moved to the follow-up drafts

They are about the counters, so they are asked when those drafts are taken.

- Question 2 (who counts what, between the refusal counters and `inbound-rejection-counter`) and
  question 4 (are these metrics for operators or for maintainers): [`request-refusal-counters`](../request-refusal-counters/ISSUE.md).
- Question 3 (which kind of metric carries latency): [`http-request-metrics`](../http-request-metrics/ISSUE.md).

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [ ] Epic spec reviewed and approved by user/maintainer
- [ ] ADR of issue #1166 merged
- [ ] GitHub epic issue created and issue number added to this spec
- [ ] Subissues created and linked in this spec
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the
agent, for example `GitHub Copilot (Claude Opus 5.5)`, so later reviews can relate outcomes to
the model that produced them.

- 2026-12-14 18:03 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Drafted with its eight sub-issue drafts from the maintainer's decisions of 2026-12-14 and the inventory of #1166 (read at `develop` `8d788161f`, checked at runtime the same day). Not approved; no GitHub issue created. - [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md)
- 2026-12-14 18:20 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 1 of PR 3276 (CodeRabbit, six findings, all fixed in the sub-issue drafts SI-1, SI-2, SI-3, SI-7 and SI-8); Open Question 7 now says that the whitelist refusal keeps its `DEBUG` record in SI-1. - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-14 18:41 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 2 of PR 3276 (CodeRabbit, five findings, all fixed). One is a new inventory row, U11: a scrape writes one `ERROR` line per info hash that is not whitelisted. SI-1 covers it. - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-15 12:51 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer answered Open Question 1 in that session: the counters are split out of this EPIC and wait for the error-event contract; they are not planned for 4.0.0. Sub-issues SI-6 (refusal counters) and SI-7 (HTTP request metrics) became the follow-up drafts `request-refusal-counters` and `http-request-metrics`; the failed-send counter moved from SI-3 to the first; the close-out is SI-6 of 6 (it was SI-8); open questions 2, 3 and 4 moved with the drafts; the title lost "and count them". Questions 5, 6 and 7 are still open. - [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md#later-decision-2026-12-15-the-counters-are-split-out)
- 2026-12-15 13:04 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - Review round 3 of PR 3276 (CodeRabbit, findings F12 to F16). The goal and AC1 name the exception of decision 5 (an authenticated REST API request keeps its `INFO` access records even when refused); the observability risk says that the reason of an HTTP tracker refusal reaches `DEBUG` only if Open Question 7 is answered yes. - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-15 13:07 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - The maintainer answered Open Question 5 in that session: this EPIC is in 4.0.0 ("it should be an easy change"); the sub-issues keep `p2`. Questions 6 and 7 are still open.
- 2026-12-15 16:19 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - The maintainer answered Open Question 6 in that session: the access lines of the public health route of the REST API go to `DEBUG`. SI-5 assumed it, so its scope does not change. Question 7 is still open.
- 2026-12-15 16:54 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - The maintainer answered Open Question 7 in that session: SI-4 adds the refusal and its reason to the `DEBUG` response line of the HTTP tracker. No question of this EPIC is open; the drafts wait for his approval.
- 2026-12-22 16:21 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the exception for an authenticated REST API request has one reading, "whatever its status, unless the tracker failed", in the goal, the exit criteria and SI-5 (finding F22); AC2 says what a timeout is (finding F19); row U9 gains the request id (finding F21). - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-22 16:23 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3276 (da2ce7): the section on request levels in `docs/logging.md` belongs to issue #1166 only, and the level table it joins is on `develop` (finding F24); the reason why SI-2 to SI-5 can run in parallel is corrected (finding F25).
- 2026-12-22 16:51 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - The maintainer pointed out that many timeouts in a short time can be a malfunction and not only load, and decided that detecting it is a future improvement that must not hold back 4.0.0. The reason in AC2 is corrected, and the follow-up draft `repeated-request-timeout-warning` is added.
- 2026-12-22 16:54 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 7 of PR 3276 (da2ce7): the text on parallel work names the two pieces of design that sub-issues share (F33).
- 2026-12-22 17:22 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 8 of PR 3276 (da2ce7): the notes of SI-3, SI-4 and SI-5 name the design they share (F40); the timeout risk says that an authenticated REST API request is at `INFO` (F41).
- 2026-12-22 18:58 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 1 of PR 3331 (da2ce7): row A5 (the key stores) is new and belongs to SI-5; row C3 gains the request id in SI-4; the access lines of an authenticated REST API request stay at `INFO` when the tracker failed too.
- 2026-12-23 16:26 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 5 of PR 3331 (da2ce7): row C4 is in SI-4, for the UDP probe that writes no line when its service does not reply in time.
- 2026-12-23 20:55 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3331 (da2ce7 and CodeRabbit): row C4 is not a change of level: it gains one `WARN` line, which the maintainer confirmed on 2026-12-23.

## Acceptance Criteria

- [ ] AC1: At the default threshold, a request refused because of the client (malformed, wrong or expired credential, refused by policy) writes no log record on any of the four servers, except the `INFO` access records of a REST API request that passed authentication (decision 5).
- [ ] AC2: A failure inside the tracker during a request writes exactly one `ERROR` record, with the request id. A request over the handler timeout is not counted as such a failure, because one timeout does not say what is wrong (load or a fault): it writes one record with the status `408` below `ERROR` (SI-4, SI-5).
- [ ] AC3: An expected state (the health check during shutdown) writes no `ERROR` record.
- [ ] AC4: Each of the seven rows of "Metrics that are missing today" of #1166 names the follow-up draft or issue that owns it. This EPIC adds no metric.
- [ ] AC5: "Changes in 4.0.0" of `docs/logging.md` has an entry for every line that moved, and each entry says which metric carries the data or that none exists yet.
- [ ] AC6: Every inventory row of #1166 in scope is `DONE` in a sub-issue, or recorded as not changed with the reason.
- [ ] All required subissues are created and linked.
- [ ] Implementation order is explicit and justified.
- [ ] Dependencies and blockers are documented and current.
- [ ] Epic status reflects actual state of linked subissues.
- [ ] Every completed subissue includes automated verification evidence.
- [ ] Every completed subissue includes manual verification evidence.
- [ ] Every completed subissue includes post-implementation acceptance criteria review.
- [ ] Every completed subissue includes an implementation completion review.
- [ ] Documentation and governance updates are included when required.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | Repeated runtime check (SI-6) and the tests of SI-1, SI-2, SI-4, SI-5 |
| AC2 | TODO | Tests of SI-2, SI-4, SI-5 |
| AC3 | TODO | Test of SI-4 |
| AC4 | TODO | Table in SI-6 |
| AC5 | TODO | `docs/logging.md` |
| AC6 | TODO | Table in SI-6 |

## Risks and Trade-offs

- **Observability goes down until the follow-up is done**, which is after 4.0.0. The reason of a
  refusal, a failed send, and the status and latency of an HTTP request are then only in the `DEBUG`
  lines. Accepted by decision 3 and the decision of 2026-12-15. Mitigation: "Changes in 4.0.0" says
  how to get each line back, SI-4 adds the reason of an HTTP tracker refusal, which no line carries
  today, and the follow-up exists as two drafts, not as an idea.
- **A fault that shows as timeouts is not in the default log of 4.0.0** (for example a slow query): each
  timeout is at `DEBUG`, or at `INFO` among the access lines for an authenticated REST API request, no
  line says that they repeat, and no metric counts them yet. The default log does not say it today
  either: a timed-out request leaves only its `request` line. Accepted by the maintainer on 2026-12-22; the
  follow-up draft [`repeated-request-timeout-warning`](../repeated-request-timeout-warning/ISSUE.md)
  adds the signal.
- **A real failure is classified as the client's mistake and disappears.** Mitigation: the rule
  lowers only what the code classifies; anything not classified keeps `ERROR` (rule 8 of the
  recommendation of #1166). Each sub-issue lists the error variants it classifies, one by one.
- **Tests that assert "no line" can pass for the wrong reason** (the line was pushed out of the
  shared buffer, or the test subscriber's threshold hid it). Mitigation: SI-1 designs the assertion
  once and the others reuse it.
- **The follow-up depends on a contract that does not exist.** If it stays blocked, the data of the
  moved lines stays at `DEBUG` only, which the principle allows for a time but not for good.
- **Adding the counters after 4.0.0 may be a breaking change** for readers of the metrics (for
  example a new label on `udp_tracker_server_errors_total`). Accepted by the decision of
  2026-12-15.
- **Two EPICs edit the same lines** (#2387). Mitigation: no blocking order; the second one rebases.

## References

- Issue #1166 and its specification: [ISSUE.md](../../closed/1166-review-tracing-levels/ISSUE.md)
  (inventory, decisions, missing metrics, tests that assert on log lines)
- Runtime check: [manual-verification-evidence.md](../../closed/1166-review-tracing-levels/manual-verification-evidence.md)
- Related issues: #1448 (noise at `ERROR`), #1447 (closed; reversed for row U1), #3205 (refused UDP
  event number), #2411 (case A9), #2387 (lifecycle logs)
- Follow-up drafts: [`request-refusal-counters`](../request-refusal-counters/ISSUE.md), [`http-request-metrics`](../http-request-metrics/ISSUE.md), [`repeated-request-timeout-warning`](../repeated-request-timeout-warning/ISSUE.md)
- Related drafts: [`inbound-rejection-counter`](../inbound-rejection-counter/ISSUE.md),
  [`generalize-error-events`](../generalize-error-events/EPIC.md),
  [`2387-si-19-request-log-latency-field`](../2387-si-19-request-log-latency-field/ISSUE.md)
- Related ADRs:
  [`20261125175726`](../../../adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md)
  (rule 7: one `ERROR` event for an internal failure),
  [`20261111170611`](../../../adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md)
  (count rejections),
  [`20260826124959`](../../../adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md)
  (test log assertions),
  [`20260727000000`](../../../adrs/20260727000000_events_are_objective_facts.md) (events),
  [`20261211161701`](../../../adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md)
  (amending an ADR)

---
schema-version: 1
doc-type: epic
status: draft
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels/EPIC.md
epic-owner: null
last-updated-utc: "2026-12-14 18:41"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/open/1166-review-tracing-levels/ISSUE.md
    - docs/issues/open/1166-review-tracing-levels/manual-verification-evidence.md
    - docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md
    - docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
    - docs/issues/drafts/generalize-error-events/EPIC.md
    - docs/issues/drafts/inbound-rejection-counter/ISSUE.md
    - docs/logging.md
---

<!-- skill-link: create-issue -->

# EPIC #[To be assigned] - Log refused requests at DEBUG and count them

**Draft.** Written by issue #1166 (task T4 of its
[specification](../../open/1166-review-tracing-levels/ISSUE.md)). It is not approved: the
maintainer reviews this EPIC and its sub-issue drafts first. No GitHub issue is created before that
approval.

## Goal

At the default log threshold, a request refused because of the client writes no log line, a failure
inside the tracker writes exactly one `ERROR` line, and every piece of data that left the default
log is available in the metrics.

## Why This Is Needed

Issue #1166 took an inventory of the log lines a request can cause on the four servers and checked
it on a running tracker
([evidence](../../open/1166-review-tracing-levels/manual-verification-evidence.md)). It found:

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
([Maintainer Decisions](../../open/1166-review-tracing-levels/ISSUE.md#maintainer-decisions-2026-12-14)).
Issue #1166 delivers the rule as an ADR and this plan. This EPIC delivers the code and the counters.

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
| Principle | Logs are for detecting evident problems; data is read from the metrics. A line may leave the default log before its metric exists, but every such line has, or gets, a metric |

## Scope

### In Scope

- The level changes of the inventory rows of #1166: U1 to U4, U7, U8, U11 (UDP tracker and
  `tracker-core`), H1, H2, H4, H5 (HTTP tracker), A1 to A4 (REST API), C1, C2, C5 (health check
  API).
- One `ERROR` event for a failure inside the tracker, where a request writes two or three today.
- The seven metrics the specification of #1166 lists as missing
  ([table](../../open/1166-review-tracing-levels/ISSUE.md#metrics-that-are-missing-today)).
- The tests that assert these lines, and an assertion for "this request wrote no line at this
  level".
- `docs/logging.md`: a section on request levels and one entry in "Changes in 4.0.0" for every line
  that moves, with the way to get it back and the metric that replaces it.

### Out of Scope

- The ADR itself and the amended sentence in ADR `20261125175726`: issue #1166 writes them.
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
| 2 | #[To be assigned] - Log UDP refusals at `DEBUG` and tracker failures as one `ERROR` | [`request-log-levels-si-2-udp-refusals-at-debug`](../request-log-levels-si-2-udp-refusals-at-debug/ISSUE.md) | TODO | Rows U1, U2, U3. Depends on SI-1. Issue #1448 closes with it |
| 3 | #[To be assigned] - Report a full UDP request ring and failed sends as a state and a counter | [`request-log-levels-si-3-udp-per-request-warnings`](../request-log-levels-si-3-udp-per-request-warnings/ISSUE.md) | TODO | Rows U7, U8. Independent of SI-2 except for the same package |
| 4 | #[To be assigned] - Move the access lines of the HTTP tracker and the health check API to `DEBUG` | [`request-log-levels-si-4-http-tracker-and-health-check-access-lines`](../request-log-levels-si-4-http-tracker-and-health-check-access-lines/ISSUE.md) | TODO | Rows H1, H4, H5, C1, C2, C5. Depends on SI-1. Same `TraceLayer` blocks as SI-19 of EPIC #2387 |
| 5 | #[To be assigned] - REST API: `INFO` access lines only after authentication, `ERROR` only for tracker failures | [`request-log-levels-si-5-rest-api-request-lines`](../request-log-levels-si-5-rest-api-request-lines/ISSUE.md) | TODO | Rows A1 to A4, C5. Depends on SI-1. 29 test assertions to read |
| 6 | #[To be assigned] - Count refused requests by reason, including refusals by policy | [`request-log-levels-si-6-refusal-counters`](../request-log-levels-si-6-refusal-counters/ISSUE.md) | TODO | Three of the missing metrics. Blocked on Open Question 1 (the error-event contract) |
| 7 | #[To be assigned] - Count requests by status and measure latency in the three HTTP services | [`request-log-levels-si-7-http-request-metrics`](../request-log-levels-si-7-http-request-metrics/ISSUE.md) | TODO | Three of the missing metrics. Needs the design of Open Question 3 |
| 8 | #[To be assigned] - Close-out: check the default log and the documents | [`request-log-levels-si-8-close-out`](../request-log-levels-si-8-close-out/ISSUE.md) | TODO | After all the others |

The seventh missing metric (a reply that could not be sent) is in SI-3, with the line it replaces.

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
  (the payload of row U8 is removed).
- **Tests follow the explicit-identifier ADR** (`20260826124959`): a line is matched by a value the
  test chose, plus the level and the target.
- **Line numbers in the drafts are those of `develop` at `8d788161f`** (the inventory of #1166).
  The session that takes a sub-issue rechecks them.

### Phase 1: levels (SI-1 to SI-5)

- Outcome: at the default threshold a refused request writes no line, and a failure inside the
  tracker writes one `ERROR` line. This closes case A9 of EPIC #2411 for the log.
- Order: SI-1 first (small, and it designs the test assertion the others need). Then SI-2 and SI-3
  for UDP, where the flooding risk is. Then SI-4 and SI-5. After SI-1, the four can run in parallel:
  they touch different packages.
- Exit criteria: the runtime check of #1166 (scenario M1), repeated, shows no record at `INFO` or
  above for the refused requests, and one `ERROR` record for a forced internal failure.
- This phase does not wait for Phase 2 (decision 3).

### Phase 2: metrics (SI-6 and SI-7)

- Outcome: the data of every moved line is in the metrics.
- Order: SI-7 does not depend on SI-6. SI-6 waits for the answer to Open Question 1.
- Exit criteria: each row of the table "Metrics that are missing today" of #1166 names an existing
  metric.

### Phase 3: close-out (SI-8)

- Outcome: the documents agree with the code, and the issues that waited for #1166 are told.

### Order with other work

- **EPIC #2387.** SI-19 (rename `latency_ms`) edits the same three `TraceLayer` blocks as SI-4 and
  SI-5; SI-5 and SI-6 of that EPIC rename log targets that tests of this EPIC match. Neither EPIC
  blocks the other: whichever sub-issue lands second rebases and updates its tests. SI-2 of that
  EPIC writes the level table of `docs/logging.md`; the request-level section is added to the same
  table by whichever lands second.
- **The draft `inbound-rejection-counter`** counts a refusal per malformed field. SI-6 counts a
  refusal per cause. See Open Question 2.
- **The draft EPIC `generalize-error-events`** holds the maintainer's decision of 2026-08-19 that no
  one-off error event or metric is added before an error-event contract exists. See Open Question 1.

## Open Questions for the Maintainer

1. **Do the refusal counters wait for the error-event contract?** Every counter of the tracker is
   fed by an event, and the decision of 2026-08-19 (draft EPIC
   [`generalize-error-events`](../generalize-error-events/EPIC.md)) says no error event is added
   before its contract is designed. The counters of SI-6 are exactly such events. Options:
   (a) SI-6 is blocked on sub-issue 1 of that EPIC (the contract);
   (b) SI-6 and that contract are done together, with SI-6 as its first consumer;
   (c) SI-6 adds narrowly scoped events now, as an exception.
   Recommended: (b). The contract has waited since August with no consumer; SI-6 gives it a concrete
   set of cases (malformed, connection id, key, whitelist, API token), and Phase 1 does not wait for
   it. Option (a) is the same work with one more hand-over.
2. **Who counts what, between SI-6 and `inbound-rejection-counter`?** Recommended: that draft keeps
   the per-field counter for malformed values (its ADR asks for it); SI-6 adds one counter per layer
   with a closed `reason` label, where "malformed value" is one reason among the others. The two are
   read for different questions (which field breaks clients; why requests are refused), so a
   malformed request is in both, and the documentation says so.
3. **Which kind of metric carries latency?** The metrics the tracker exposes today are counters and
   gauges; UDP publishes a moving average (`udp_tracker_server_performance_avg_processing_time_ns`).
   Options: the same average per service; a histogram, which needs support in `torrust-metrics`
   first; or a small fixed set of latency buckets as counters. Recommended: decide in the
   specification of SI-7 after reading what `torrust-metrics` supports; this draft does not guess.
4. **Are these metrics for operators or for maintainers?** Question 10 of the
   `inbound-rejection-counter` draft (same endpoint always on, off by default, or a separate
   endpoint) is still open and applies to SI-6. Recommended: decide it once, there, and SI-6
   follows.
5. **Priority.** Recommended: Phase 1 at `p2` or higher, because it closes an abuse case (A9), with
   SI-1 to SI-3 first; Phase 2 at `p3`. The drafts carry these values; change them as you see fit.
6. **The level of an access line of a public REST API route.** The health check of the REST API
   (the route the health check API probes) needs no token. By decision 5 only an authenticated
   request keeps `INFO`, so this line goes to `DEBUG`, which also removes the last two `INFO`
   records of a health check poll (row C5). Recommended: yes, `DEBUG`. SI-5 assumes it.
7. **A refused HTTP tracker request says nowhere that it was refused**, not even at `DEBUG` (it
   answers `200` and its access line is the same as a good request's). The whitelist refusal is
   the exception: it has a record today, and SI-1 keeps one at `DEBUG` whatever the answer here. Should SI-4 add the refusal
   and its reason to the `DEBUG` response line? Recommended: yes; the rule "the `DEBUG` line keeps
   the developer's detail" has nothing to keep here otherwise.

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

- 2026-12-14 18:03 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Drafted with its eight sub-issue drafts from the maintainer's decisions of 2026-12-14 and the inventory of #1166 (read at `develop` `8d788161f`, checked at runtime the same day). Not approved; no GitHub issue created. - [specification of #1166](../../open/1166-review-tracing-levels/ISSUE.md)
- 2026-12-14 18:20 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 1 of PR 3276 (CodeRabbit, six findings, all fixed in the sub-issue drafts SI-1, SI-2, SI-3, SI-7 and SI-8); Open Question 7 now says that the whitelist refusal keeps its `DEBUG` record in SI-1. - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`
- 2026-12-14 18:41 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 2 of PR 3276 (CodeRabbit, five findings, all fixed). One is a new inventory row, U11: a scrape writes one `ERROR` line per info hash that is not whitelisted. SI-1 covers it. - `docs/pr-reviews/pr-3276-review/PR-REVIEW.md`

## Acceptance Criteria

- [ ] AC1: At the default threshold, a request refused because of the client (malformed, wrong or expired credential, refused by policy) writes no log record on any of the four servers.
- [ ] AC2: A failure inside the tracker during a request writes exactly one `ERROR` record, with the request id.
- [ ] AC3: An expected state (the health check during shutdown) writes no `ERROR` record.
- [ ] AC4: Each of the seven rows of "Metrics that are missing today" of #1166 names an existing metric, documented with its labels and their closed value sets.
- [ ] AC5: "Changes in 4.0.0" of `docs/logging.md` has an entry for every line that moved.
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
| AC1 | TODO | Repeated runtime check (SI-8) and the tests of SI-1, SI-2, SI-4, SI-5 |
| AC2 | TODO | Tests of SI-2, SI-4, SI-5 |
| AC3 | TODO | Test of SI-4 |
| AC4 | TODO | SI-3, SI-6, SI-7 |
| AC5 | TODO | `docs/logging.md` |
| AC6 | TODO | Table in SI-8 |

## Risks and Trade-offs

- **Observability goes down between Phase 1 and Phase 2.** The reason of a refusal is then only in
  the `DEBUG` line. Accepted by decision 3. Mitigation: "Changes in 4.0.0" says how to get each line
  back, and Phase 2 is tracked in this EPIC, not left as an idea.
- **A real failure is classified as the client's mistake and disappears.** Mitigation: the rule
  lowers only what the code classifies; anything not classified keeps `ERROR` (rule 8 of the
  recommendation of #1166). Each sub-issue lists the error variants it classifies, one by one.
- **Tests that assert "no line" can pass for the wrong reason** (the line was pushed out of the
  shared buffer, or the test subscriber's threshold hid it). Mitigation: SI-1 designs the assertion
  once and the others reuse it.
- **New labelled metrics add series.** Mitigation: closed label sets only; the cardinality review
  of the `inbound-rejection-counter` draft (its task T0) is the model for SI-6 and SI-7.
- **Phase 2 depends on a contract that does not exist** (Open Question 1). If it stays blocked,
  the data of the moved lines stays at `DEBUG` only, which the principle allows for a time but not
  for good.
- **Two EPICs edit the same lines** (#2387). Mitigation: no blocking order; the second one rebases.

## References

- Issue #1166 and its specification: [ISSUE.md](../../open/1166-review-tracing-levels/ISSUE.md)
  (inventory, decisions, missing metrics, tests that assert on log lines)
- Runtime check: [manual-verification-evidence.md](../../open/1166-review-tracing-levels/manual-verification-evidence.md)
- Related issues: #1448 (noise at `ERROR`), #1447 (closed; reversed for row U1), #3205 (refused UDP
  event number), #2411 (case A9), #2387 (lifecycle logs)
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

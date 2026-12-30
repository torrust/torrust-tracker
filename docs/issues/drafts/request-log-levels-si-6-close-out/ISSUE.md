---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/request-log-levels-si-6-close-out/ISSUE.md
branch: "{issue-number}-request-log-levels-si-6-close-out-spec"
related-pr: null
last-updated-utc: "2026-12-24 12:12"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/drafts/request-log-levels/EPIC.md
    - docs/issues/closed/1166-review-tracing-levels/ISSUE.md
    - .claude/skills/create-issue/SKILL.md
    - docs/logging.md
    - docs/issues/closed/1166-review-tracing-levels/manual-verification-evidence.md
    - docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Close-out: check the default log and the documents

**Parent EPIC:** not created yet. Draft [`request-log-levels`](../request-log-levels/EPIC.md) - Log refused requests at DEBUG. Sub-issue SI-6 of 6. `epic:` is `null` until that EPIC has a GitHub issue.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: the acceptance criteria of the EPIC. The decisions and the inventory are in the [specification of #1166](../../closed/1166-review-tracing-levels/ISSUE.md).
- Depends on: SI-1 to SI-5.
- Working order and rules common to all sub-issues: [EPIC.md](../request-log-levels/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: the [runtime check of #1166](../../closed/1166-review-tracing-levels/manual-verification-evidence.md). Line numbers are those of `develop` at `8d788161f`.

## Goal

The default log and the documents agree with the rule, and the issues that waited for it are told.

## Background

Five sub-issues change log levels in several packages. Each one documents its own change. This sub-issue checks the whole: it repeats the runtime check of #1166 on the result and reads the documents once more against the code.

## Scope

### In Scope

- Repeat the runtime check of #1166 (its scenario M1 and `evidence/` files) at the default threshold and at `debug`, and record both captures.
- Force one internal failure per server and record the `ERROR` record it writes (scenario M2). The runtime check of #1166 did not produce one.
- A table with every inventory row of #1166 in scope: the sub-issue that changed it, or why it was not changed.
- Read "Changes in 4.0.0" and the section "Levels of request lines" of `docs/logging.md` against the captures, and remove the paragraph of that section that says the code does not follow it yet.
- Check that each row of "Metrics that are missing today" names the follow-up draft or issue that owns it, that the ADR's list says the same, and that "Changes in 4.0.0" names, for each moved line, the metric that already carries its data (for example `udp_tracker_server_requests_aborted_total` for row U7) or, when there is none, says so and names the follow-up that owns it. The metrics themselves are not part of this EPIC (decision of 2026-12-15).
- Update case A9 of EPIC #2411 with the result.
- Tell the owners of issues #1448 and #3205 and of the draft `inbound-rejection-counter` what changed for them.

### Out of Scope

- New level changes. A line found wrong here goes back to the sub-issue that owns it, or to a new issue.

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
| T1 | TODO | Repeat the runtime check | Two captures in the issue folder |
| T2 | TODO | Fill the row table | Every row accounted for |
| T3 | TODO | Read the documents against the captures | Corrections, if any, in one pull request |
| T4 | TODO | Update EPIC #2411 and tell the owners | The links in the progress log |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Repeat the runtime check | Commit after focused validation and review. |
| T2 | Fill the row table | Commit after focused validation and review. |
| T3 | Read the documents against the captures | Commit after focused validation and review. |
| T4 | Update EPIC #2411 and tell the owners | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/request-log-levels-si-6-close-out/ISSUE.md`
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
- 2026-12-14 18:20 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 1 of PR 3276 (findings F5 and F6): added scenario M2, a forced internal failure, because repeating section V1 of #1166 cannot produce the `ERROR` record of AC1; the commands of V1 are corrected in the evidence file of #1166.
- 2026-12-14 18:41 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - Review round 2 of PR 3276 (finding F9): scenario M2 no longer suggests an unreachable database as the fault; with the configuration of V1 the HTTP handlers do not query it.
- 2026-12-15 12:50 UTC - Claude Code (Claude Fable 5.2), session of issue #1166 - The maintainer split the counters out of the EPIC on 2026-12-15: the EPIC changes log levels only. This draft was sub-issue SI-8 of 8 (folder `request-log-levels-si-8-close-out`) and is now SI-6 of 6. It no longer checks that the metrics exist, only that each missing one has an owner. Priority `p2`, like the level changes it closes.
- 2026-12-15 13:04 UTC - Claude Code (Claude Opus 5.5), session of issue #1166 - Review round 3 of PR 3276 (findings F12, F13): "Changes in 4.0.0" names an existing metric where there is one (row U7); M1 and AC1 allow the `INFO` access records of the authenticated REST API request of step 5.
- 2026-12-22 18:13 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - The section on request levels of `docs/logging.md` is written by issue #1166 as a target state; this sub-issue removes that note.
- 2026-12-23 20:55 UTC - Claude Code (Claude Opus 5.6), session of issue #1166 - Review round 6 of PR 3331 (da2ce7 and CodeRabbit): scenario M2 counts one `ERROR` record per failure and not per request, because a health check poll can have several failed probe jobs.

## Acceptance Criteria

- [ ] AC1: The capture at the default threshold has no record for the refused requests, except the `INFO` access records of the authenticated REST API request (step 5 of V1, decision 5), and one `ERROR` record for the forced internal failure.
- [ ] AC2: Every inventory row in scope is accounted for.
- [ ] AC3: `docs/logging.md` matches the captures.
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
| M1 | Repeat M1 of #1166 | The commands of its `manual-verification-evidence.md`, section V1, on the new build | No record at `INFO` or above for the refused requests. The one exception is step 5 (a REST API request with a valid token and a malformed info hash): its two access records stay at `INFO` by decision 5, and no `ERROR` record | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Forced internal failure | Section V1 of #1166 has no internal failure, so this is a scenario of its own. Make one request of each server fail inside the tracker; the specification names a fault for each server and shows that it reaches the handler. An unreachable database alone is not enough with the configuration of section V1: persistent completed statistics are off there, so an HTTP announce or scrape does not query the database (`packages/tracker-core/src/container.rs:109-135`, `packages/tracker-core/src/torrent/persisted_downloads.rs:45-49`) | Exactly one `ERROR` record per failure, with the request id. On the health check API the failure is a probe job, so one poll can have several; the `panic` record that a panic also writes is not counted. If a server's failure cannot be produced by hand, the specification names the test that covers it | TODO | `manual-verification-evidence.md` section V2 |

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

## Risks and Trade-offs

- The rows that need a fault or a load (U3, U7 to U10, H3 to H5, A3, A4, C3, C4) were never run in #1166. The specification names how each is produced here, or records that it is covered by a test only.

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

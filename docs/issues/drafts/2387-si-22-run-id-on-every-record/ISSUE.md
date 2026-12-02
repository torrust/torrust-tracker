---
schema-version: 1
doc-type: issue
issue-type: feature
status: draft
priority: p3
epic: 2387
github-issue: null
spec-path: docs/issues/drafts/2387-si-22-run-id-on-every-record/ISSUE.md
branch: "{issue-number}-2387-si-22-run-id-on-every-record-spec"
related-pr: null
last-updated-utc: "2026-12-02 17:50"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
    - docs/issues/open/2387-review-tracker-lifecycle-logs/decisions.md
    - .claude/skills/create-issue/SKILL.md
    - docs/issues/closed/2766-2758-daemon-json-logging/ISSUE.md
    - packages/configuration/src/v3_0_0/logging.rs
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Add `run_id` to every log record

**Parent EPIC:** #2387 - Make Tracker Startup and Shutdown Logs Coherent for Operators. Sub-issue SI-22 of 23.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: D10, in [decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md).
- Depends on: #2766 (daemon JSON logs) and SI-16.
- Working order and rules common to all sub-issues: [EPIC.md](../../open/2387-review-tracker-lifecycle-logs/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: [baseline-lifecycle-logs.md](../../open/2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md) and the two captures beside it.

## Goal

Every log record carries the `run_id` of its run, so any single line can be attributed to a run and one filter returns a whole run.

## Background

SI-16 puts `run_id` on the start line. To find the lines of a run an operator still needs the time range after that line. Decision D10 chose to add the field to every record, in the formatter and not as a root span: a root span would print in every span list and is lost in tasks that do not inherit it. Issue #2766 replaces the formatter with JSON output, so this issue comes after it to avoid writing the change twice. Under order B′ (D1, 2026-11-24) #2766 is merged before SI-2, so this issue is no longer blocked: it runs in its place in the order, after SI-16.

## Scope

### In Scope

- Add `run_id` to each record in the logging setup of the root crate (`src/bootstrap/logging.rs` and `src/bootstrap/logging/record.rs`, `flat_record`); `tracker_client` and `packages/test-helpers/src/logging.rs` are excluded.
- Cover records from every task and thread, including ones outside any span.
- Decide in the specification pull request whether the text styles that remain after #2766, if any, also carry it.
- Tests of the field's presence in records from the main task and from a spawned task.
- Update the catalogue of lifecycle lines and the section "Changes in 4.0.0" in `docs/logging.md` for every line this issue changes.

### Out of Scope

- Generating the `run_id` (SI-16).
- Propagating the `run_id` to clients or to other processes.

## Findings of the coordinator's check (2026-11-24)

The EPIC coordinator compared this draft with the code at `develop` `6a058dd4d` on 2026-11-24. Nothing changed since the draft was written; these are cases the draft did not name. The session that completes the draft checks each one and decides how its specification uses it.

- The `run_id` is generated in the root crate (SI-16), and the formatter lives in `packages/configuration`, so its `setup(&Logging)` needs an API change. Two more setups exist: `packages/configuration/src/logging.rs` (v2) and `packages/test-helpers/src/logging.rs:19-36`. Since the first pull request of issue #2766 this is no longer so: the formatter and its setup live in the root crate (`src/bootstrap/logging.rs`), the configuration crate has no `setup`, and `packages/configuration/src/logging.rs` is deleted.
- #2766's specification reserves a per-record field hook for this issue.

The bullets below come from the recheck of 2026-12-01 against `develop` `c5d7f8017`, after the JSON logs of #2766 (PRs 3083, 3103 and 3114).

- The JSON record is built in one place, `flat_record` in `src/bootstrap/logging/record.rs`, which `FlatJson::format_event` and `standalone_record` (the help, usage-error, startup-failure and panic records) both call; a field added in `FlatJson` alone would miss those four kinds, and `run_id` goes on every record. The `full`, `pretty` and `compact` styles use the stock formatters of `tracing-subscriber`, so the text styles do not show a field added there; the specification says which styles show `run_id` (open in the `decisions.md` of #2766, section Consequences). `run_id` is not a reserved key.

The bullets below come from the recheck of 2026-12-02 against `develop` `7db78c6a5`, after #2766 closed (PR 3136; the JSON logs landed in PRs 3083, 3103, 3114 and 3127). Line numbers in this draft are as of the commit named in the paragraph that introduced them; the session that takes this sub-issue rechecks the draft at its start (see the EPIC, Progress Log of 2026-12-02).

- The logging setup that adds `run_id` is `src/bootstrap/logging.rs` and `src/bootstrap/logging/record.rs` (`flat_record`, used by `FlatJson` and `standalone_record`), not `packages/configuration`. `tracker_client` (its own JSON shape, issue #3122 open) and `packages/test-helpers/src/logging.rs` are excluded from this issue.
- `console/tracker-client/docs/contracts/tracker-cli-io-contract.md:156` lists `run_id` as a recommended field: align the semantics of the two.

## Architectural Decisions

- Related decisions: D10 of the EPIC. After SI-2 is merged, the logging ADR it creates governs this work.
- ADRs to create: none expected. Related: the ADR that #2766 creates for the log format.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. If a decision of the EPIC does not hold in the code, stop, record the finding and ask the maintainer.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | TODO | Read the logging setup after #2766 | Where a per-record field is added |
| T2 | TODO | Add the field | With tests |
| T3 | TODO | Recapture | Every record of a run has the same `run_id` |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Read the logging setup after #2766 | Commit after focused validation and review. |
| T2 | Add the field | Commit after focused validation and review. |
| T3 | Recapture | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2387-si-22-run-id-on-every-record/ISSUE.md`
- [ ] Draft completed by the sub-issue session and approved by the maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer reports recorded in issue-local `agent-review-reports.md` when reviewers received this folder-style specification
- [ ] Committer verified spec progress is up to date before commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the agent.

- 2026-11-23 16:16 UTC - Claude Code (Fable 5.2) - Drafted with EPIC #2387 from the maintainer's decisions of 2026-11-21 and 2026-11-23. Not approved as a final specification; no GitHub issue created.
- 2026-11-23 16:53 UTC - Claude Code (Fable 5.2) - Renumbered the sub-issues by working order after review round 1 of PR 3010 (finding F4); this draft's number and its references to other sub-issues follow the new numbers.
- 2026-11-23 17:29 UTC - Claude Code (Fable 5.2) - Corrected after the CodeRabbit review of PR 3010 (audit findings F15 to F22): this draft now names the maintainer's approval before the GitHub issue is created; the drafts of SI-4, SI-8, SI-9, SI-13 and SI-23 have one more correction each.
- 2026-11-24 12:46 UTC - Claude Code (Opus 5.5), EPIC coordinator - Compared with the code at `develop` `6a058dd4d`: corrected the claims the code contradicts, recorded the maintainer's answers of 2026-11-24 that concern this draft, and added "Findings of the coordinator's check" (order B′ of D1 places #2766 after SI-1 and before SI-2).
- 2026-12-01 17:51 UTC - Claude Code (Sonnet 5.5), EPIC coordinator - Rechecked against `develop` `26fffbcfe` after the JSON logs of #2766 (PRs 3083 and 3103) and recorded what changes for this draft.
- 2026-12-01 19:49 UTC - Claude Code (Sonnet 5.5), EPIC coordinator - Review round 2 of PR 3115 (da2ce7): dated the lead-in of the recheck bullets.
- 2026-12-01 20:14 UTC - Claude Code (Sonnet 5.5), EPIC coordinator - Review round 3 of PR 3115 (da2ce7): the one place is `flat_record`.
- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5), spec sync session - Rechecked against `develop` `7db78c6a5` after #2766 closed: corrected the facts the code contradicts and added the missing cases (recheck bullets of 2026-12-02).

## Acceptance Criteria

- [ ] AC1: Every record of a run has `run_id`, with the value of the start line.
- [ ] AC2: Records from spawned tasks have it.
- [ ] AC3: It is documented in `docs/logging.md`.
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
| M1 | One run | Start and stop the tracker; count the records without `run_id` | Zero | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Two runs in one file | Append the logs of two runs to one file and filter by one `run_id` | Exactly the records of that run | TODO | `manual-verification-evidence.md` section V2 |

Notes:

- Manual verification is mandatory even when automated tests pass. Record the actual commands, output and relevant tracker logs in `manual-verification-evidence.md`, created from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- Every recorded command result names the toolchain or runtime that produced it when one can affect behavior.
- The capture steps are the ones of the baseline: start the release binary, poll the health check, wait one second, send `SIGTERM`, strip ANSI codes.

### Disposable Verification Scripts

None planned. If one is needed, record its path, purpose and removal owner here before creating it.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | TODO | {test/log/PR link} |
| AC2 | TODO | {test/log/PR link} |
| AC3 | TODO | {test/log/PR link} |

## Risks and Trade-offs

- #2766 is delayed. Under order B′ it holds the whole EPIC from SI-2 on, not only this issue; the EPIC's risks cover it.
- The design of #2766 makes a per-record field hard. Mitigation: this need is written into the specification of #2766.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- Send a short final report to the EPIC coordinator: the pull request links and anything that affects another sub-issue.

## References

- Parent EPIC: #2387, [EPIC.md](../../open/2387-review-tracker-lifecycle-logs/EPIC.md)
- Decisions: [decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md) (D10)
- Baseline: [baseline-lifecycle-logs.md](../../open/2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md)

---
schema-version: 1
doc-type: issue
issue-type: enhancement
status: in-progress
priority: p2
epic: 2387
github-issue: 3405
spec-path: docs/issues/open/3405-2387-si-3-reject-private-mode-with-udp-trackers/ISSUE.md
branch: "3405-2387-si-3-reject-private-mode-with-udp-trackers"
related-pr: 3432
last-updated-utc: "2026-12-31 09:34"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
    - docs/issues/open/2387-review-tracker-lifecycle-logs/decisions.md
    - .claude/skills/create-issue/SKILL.md
    - src/app.rs
    - packages/configuration/src/v3_0_0/mod.rs
    - packages/configuration/src/validator.rs
    - packages/test-helpers/src/configuration.rs
    - tests/configuration/cli_configuration.rs
    - docs/logging.md
    - docs/architecture/application-jobs.md
    - packages/configuration/docs/migrate-v2-to-v3.md
---

<!-- skill-link: create-issue -->

# Issue #3405 - Reject private mode with UDP trackers configured at startup

**Parent EPIC:** #2387 - Make Tracker Startup and Shutdown Logs Coherent for Operators. Sub-issue SI-3 of 23.

The maintainer approved this specification on 2026-12-28. The specification pull request merges before any code.

- Implements: D9, in [decisions.md](../2387-review-tracker-lifecycle-logs/decisions.md).
- Depends on: Nothing.
- Working order and rules common to all sub-issues: [EPIC.md](../2387-review-tracker-lifecycle-logs/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: [baseline-lifecycle-logs.md](../2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md) and the two captures beside it.

## Goal

A configuration with `private = true` and one or more UDP trackers does not start. The tracker exits with a message that says why and what to change.

## Background

Today the tracker logs `WARN Could not start UDP trackers while in private mode. UDP is not safe for private trackers!` and runs without the configured UDP trackers (`log_udp_tracker_services_not_started` in `src/app.rs`). A configured service silently does not run. By the level rule that is an `ERROR`, and an `ERROR` on every start of a tracker that otherwise works is not acceptable either. Rejecting the configuration removes the question: the configuration does what it says or the tracker does not start.

## Scope

### In Scope

- Reject, in the cross-field validation of the v3 configuration (before any service starts), a configuration with `core.private = true` and at least one `[[udp_trackers]]` section.
- Remove the `WARN` and the branch that skips the UDP trackers.
- An ADR for the decision.
- The test helpers, the documents and the shipped configurations that describe or build this combination.
- The catalogue of lifecycle lines and the section "Changes in 4.0.0" in `docs/logging.md`.

### Out of Scope

- Supporting private mode over UDP.
- Other configuration validations.
- The `No UDP trackers configured` line, which stays as an `INFO` (its target comes from SI-5).
- The v2 configuration types, which the tracker does not load.
- Tests that build a private configuration with a UDP tracker from `ephemeral()` and compose containers directly, without the validation (REST API tests). The REST API test environment requires a UDP tracker section to compose its containers.

## Behavior

### The rule

| `core.private` | `udp_trackers` | Result |
| --- | --- | --- |
| `true` | one or more | Rejected: exit `2` |
| `true` | absent or `[]` | Starts; logs `No UDP trackers configured` (`INFO`) |
| `false` | any | As today |

`listed` does not change the result. The configuration reports one consistency error at a time: the new check runs after the `core` check and before the shutdown budgets.

### What the user sees

A new variant, `SemanticValidationError::UdpTrackersInPrivateMode`, with the text:

```text
UDP trackers cannot run in private mode because they do not check authentication keys, but `core.private` is `true` and `[[udp_trackers]]` are configured. Remove every `[[udp_trackers]]` section, or set `core.private = false` and remove `[core.private_mode]` if it is present.
```

The tracker writes one `startup_failure` record on standard error and exits with `2`:

```json
{"timestamp":"…","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"Tracker setup failed. Correct the reported configuration or dependency problem and restart: Tracker configuration is inconsistent. Correct the reported settings and restart: <the text above>","exit_code":2}
```

The record shape comes from the code (`src/main.rs`, `src/bootstrap/logging/report.rs`); T6 captures the real one.

## Changes by file

| File | Change |
| --- | --- |
| `packages/configuration/src/validator.rs` | The new variant |
| `packages/configuration/src/v3_0_0/mod.rs` | The check in `impl Validator for Configuration` (`Core::validate` cannot see `udp_trackers`), with its unit tests |
| `packages/configuration/src/v3_0_0/core.rs` | Rustdoc of `private`: no UDP trackers |
| `src/app.rs` | `should_start_udp_tracker_services` no longer reads `private`; `log_udp_tracker_services_not_started` keeps only the `INFO` line; the unit test `it_should_not_start_udp_tracker_services_for_a_private_tracker` is removed |
| `packages/test-helpers/src/configuration.rs` | `ephemeral_private()` and `ephemeral_private_and_listed()` set `udp_trackers = None`, so they build configurations the tracker accepts. Their 28 use sites (HTTP core, HTTP server, tracker core) read no UDP tracker section |
| `tests/configuration/cli_configuration/` | Process test: exit `2`, one `startup_failure` record naming both settings, no service `Starting` line |
| `src/bootstrap/config.rs` | The unit test that loads every shipped configuration template also validates it, so a template this rule rejects fails the test |
| `docs/logging.md` | See below |
| `docs/architecture/application-jobs.md` | The UDP service group is gated on configured listeners only |
| `packages/configuration/docs/migrate-v2-to-v3.md` | A step and a checklist item: private trackers remove their UDP trackers |
| `docs/issues/open/2387-review-tracker-lifecycle-logs/lifecycle-log-inventory.md` | The row of the removed `WARN` |
| `docs/adrs/`, `docs/adrs/index.md` | The ADR |

Changes in `docs/logging.md`:

- remove the row of the `Could not start UDP trackers while in private mode…` warning from "Warnings a clean run may log";
- add item 10 to "Changes in 4.0.0": "**A private tracker with UDP trackers configured does not start** (exit `2`). Earlier versions logged the `WARN` `Could not start UDP trackers while in private mode. UDP is not safe for private trackers!` and ran without them. Remove every `[[udp_trackers]]` section, or set `core.private = false` and remove `[core.private_mode]` if it is present.";
- remove "UDP trackers in private mode are rejected at startup (SI-3)" from the announced changes.

No shipped configuration under `share/default/config/` has `private = true`, so none changes.

## Test Boundaries

| Boundary | What it proves |
| --- | --- |
| Unit, configuration crate | The rule table: private with one UDP tracker is rejected; private with no section and with `[]` is accepted; public with a UDP tracker is accepted |
| Process test, root package | The binary exits `2` with the record and starts no service (AC1) |
| Existing tests | `it_should_not_start_udp_tracker_services_without_udp_trackers` and the empty-list and public cases in `src/app.rs` stay; the HTTP and tracker core private-mode tests pass with the changed helpers |

## Architectural Decisions

- Related decisions: D9 of the EPIC. After SI-2 is merged, the logging ADR it creates governs this work.
- ADR to create: a root ADR in `docs/adrs/`, "Reject private mode with UDP trackers configured". It records the alternatives (keep the warning, reject, start UDP anyway, support keys over UDP), the reason (the UDP packages do not check authentication keys), and the consequence for existing configurations.
- Related ADR: [Separate configuration value invariants from consistency validation](../../../adrs/20260723184019_separate_configuration_value_invariants_from_consistency_validation.md); this rule depends on two options, so it belongs in `Validator`.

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
| T1 | DONE | Record today's behavior | Capture of a private tracker with a UDP tracker configured: the `WARN`, and that UDP does not listen |
| T2 | DONE | Write the ADR | Accepted before code |
| T3 | DONE | Add the validation and its error | Unit tests of the validation |
| T4 | DONE | Remove the skip and the `WARN` | Application code and tests |
| T5 | DONE | Fix configurations and documents | No shipped configuration is rejected |
| T6 | DONE | Recheck | The same configuration as T1 does not start |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Record today's behavior | Commit after focused validation and review. |
| T2 | Write the ADR | Commit after focused validation and review. |
| T3 | Add the validation and its error | Commit after focused validation and review. |
| T4 | Remove the skip and the `WARN` | Commit after focused validation and review. |
| T5 | Fix configurations and documents | Commit after focused validation and review. |
| T6 | Recheck | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2387-si-3-reject-private-mode-with-udp-trackers/ISSUE.md`
- [x] Draft completed by the sub-issue session and approved by the maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer reports recorded in issue-local `agent-review-reports.md` when reviewers received this folder-style specification
- [x] Committer verified spec progress is up to date before commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the agent.

- 2026-11-23 16:16 UTC - Claude Code (Fable 5.2) - Drafted with EPIC #2387 from the maintainer's decisions of 2026-11-21 and 2026-11-23. Not approved as a final specification; no GitHub issue created.
- 2026-11-23 16:53 UTC - Claude Code (Fable 5.2) - Renumbered the sub-issues by working order after review round 1 of PR 3010 (finding F4); this draft's number and its references to other sub-issues follow the new numbers.
- 2026-11-23 17:29 UTC - Claude Code (Fable 5.2) - Corrected after the CodeRabbit review of PR 3010 (audit findings F15 to F22): this draft now names the maintainer's approval before the GitHub issue is created; the drafts of SI-4, SI-8, SI-9, SI-13 and SI-23 have one more correction each.
- 2026-11-24 12:46 UTC - Claude Code (Opus 5.5), EPIC coordinator - Compared with the code at `develop` `6a058dd4d`: corrected the claims the code contradicts, recorded the maintainer's answers of 2026-11-24 that concern this draft, and added "Findings of the coordinator's check" (order B′ of D1 places #2766 after SI-1 and before SI-2).
- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5), spec sync session - Rechecked against `develop` `7db78c6a5` after #2766 closed: corrected the facts the code contradicts and added the missing cases (recheck bullets of 2026-12-02).
- 2026-12-28 12:08 UTC - Claude Code (Sonnet 5.6), SI-3 session - Completed the draft against `develop` `bd4d189bf`: behavior, message, file list and test boundaries. Correction: the private-mode test helpers break no test (only the bootstrap runs the validation); they change so they build accepted configurations.
- 2026-12-28 18:24 UTC - Claude Code (Opus 5.6), SI-3 session - The maintainer approved the completed draft as written. Created issue #3405 and moved the specification to `docs/issues/open/`.
- 2026-12-28 18:31 UTC - Claude Code (Opus 5.6), SI-3 session - Opened the specification pull request, PR 3406.
- 2026-12-28 18:40 UTC - Claude Code (Opus 5.6), SI-3 session - Review of PR 3406 (finding F1): the message and the "Changes in 4.0.0" text also tell the operator to remove `[core.private_mode]` when switching to public mode, because `Core::validate` rejects that section in a public tracker.
- 2026-12-29 13:40 UTC - Claude Code (Opus 5.6), SI-3 session - PR 3406 merged; implemented T1 to T6 on `develop` `b9ee521a6`. One addition to the file list: the unit test of the shipped templates only loaded them, so it could not detect a template that the validation rejects; it now validates them too. Manual scenarios M1 to M3 are in `manual-verification-evidence.md`. No retrospective: the code matched the specification, and nothing material was found.
- 2026-12-29 13:48 UTC - Claude Code (Opus 5.6), SI-3 session - Independent review before the pull request passed (`agent-replies/task-reviewer-t6-r1.json`); its findings are fixed: these timestamps, the name of one unit test, the comments that point from the code to the ADR, and this note: `log_udp_tracker_services_not_started` is removed, not reduced, because only its `INFO` line was left; the caller logs it. The reply file cites the old name of the test, `it_should_accept_udp_trackers_only_in_a_public_tracker`, now `it_should_accept_a_tracker_that_is_public_or_has_no_udp_trackers`.
- 2026-12-29 13:52 UTC - Claude Code (Opus 5.6), SI-3 session - The pre-commit gate (with `linter all`) passed on every commit and the pre-push gate on the push. Opened the implementation pull request, PR 3432.
- 2026-12-29 15:47 UTC - Claude Code (Opus 5.6), SI-3 session - Review of PR 3432 (finding F1): AC3 was checked while four of the seven shipped configurations were only validated, not started. All seven were started; the results are in `manual-verification-evidence.md` section V4.
- 2026-12-30 12:55 UTC - Claude Code (Opus 5.6), SI-3 session - Merged `develop` into the branch to fix the conflicts with #3357 in the ADR index, `docs/logging.md` and the migration guide. Both sides are kept: the log change is now item 11 and the migration step is Step 14. The temporary `WARN` row that `develop` had kept in `docs/logging.md` until SI-3 is removed, and the new `docs/security/operator-guide.md` now says that the tracker refuses to start.
- 2026-12-31 09:34 UTC - Claude Code (Opus 5.6), SI-3 session - Review of PR 3432 by `da2ce7` (findings F3 to F8). The merge of `develop` brought in #3356, which requires a database TLS mode, and the AC3 record was not checked again: at that head the MySQL and PostgreSQL files no longer started unchanged. AC3 now says so, and the seven files were started again (`manual-verification-evidence.md` section V5). The rule of this issue rejects none of them. The unit test of the shipped templates validates the seven again, and the EPICs #2411 and #2993 no longer describe the skip as current.

## Acceptance Criteria

- [x] AC1: A private configuration with a UDP tracker exits `2` before any service starts, with a `startup_failure` record that names both settings.
- [x] AC2: A private configuration without UDP trackers and a public configuration with UDP trackers start as before.
- [x] AC3: Every configuration file shipped in the repository starts. The MySQL and PostgreSQL container files start once the operator sets the database TLS mode that #3356 requires; the other five start unchanged.
- [ ] AC4: The ADR is accepted.
- [x] AC5: The change is listed in "Changes in 4.0.0".
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- Relevant tests for changed components, including tests that assert log output
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Rejected configuration | Set `private = true` in a copy of the development configuration, which has two UDP trackers, and start | No service starts; the message says what to change; exit code `2` | DONE | `manual-verification-evidence.md` section V1 |
| M2 | Private without UDP | Remove the UDP trackers from that copy and start | It starts with no `WARN` | DONE | `manual-verification-evidence.md` section V2 |
| M3 | Public with UDP | Start with the unchanged development configuration | It starts as before | DONE | `manual-verification-evidence.md` section V3 |

Notes:

- Manual verification is mandatory even when automated tests pass. Record the actual commands, output and relevant tracker logs in `manual-verification-evidence.md`, created from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- Every recorded command result names the toolchain or runtime that produced it when one can affect behavior.
- The capture steps are the ones of the baseline: start the release binary, poll the health check, wait one second, send `SIGTERM`, strip ANSI codes.

### Disposable Verification Scripts

None planned. If one is needed, record its path, purpose and removal owner here before creating it.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | DONE | Process test `inconsistent_settings::it_should_fail_startup_before_any_service_starts_when_a_private_tracker_has_a_udp_tracker`; `manual-verification-evidence.md` section V1; rerun by the reviewer |
| AC2 | DONE | Unit test `it_should_accept_a_tracker_that_is_public_or_has_no_udp_trackers`; `manual-verification-evidence.md` sections V2 and V3; rerun by the reviewer |
| AC3 | DONE | `it_should_load_every_shipped_configuration_template` loads and validates the seven templates, the MySQL and PostgreSQL ones with a database TLS mode override. Five files start unchanged and exit `0`; those two exit `2` without a TLS mode (#3356) and start and exit `0` with one: `manual-verification-evidence.md` section V5. Section V4 is the same check before #3356 was merged into the branch |
| AC4 | TODO | ADR `20261229133322` is written and indexed and records decision D9; an ADR is accepted when its pull request merges |
| AC5 | DONE | `docs/logging.md`, "Changes in 4.0.0", item 11 (the plan said item 10; `develop` took that number first) |

## Risks and Trade-offs

- Deployments that rely on the silent skip stop starting after the upgrade. Mitigation: a major release, a clear message, and the entry in "Changes in 4.0.0".
- The exit code: #2766 (closed) made configuration errors exit `2`. Mitigation: the rejection is a semantic-validation error and exits `2` like them.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: not needed (progress log, 2026-12-29).
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- Send a short final report to the EPIC coordinator: the pull request links and anything that affects another sub-issue.

## References

- Parent EPIC: #2387, [EPIC.md](../2387-review-tracker-lifecycle-logs/EPIC.md)
- Decisions: [decisions.md](../2387-review-tracker-lifecycle-logs/decisions.md) (D9)
- Baseline: [baseline-lifecycle-logs.md](../2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md)

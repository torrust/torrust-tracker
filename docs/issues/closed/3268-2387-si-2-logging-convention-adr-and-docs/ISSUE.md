---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p1
epic: 2387
github-issue: 3268
spec-path: docs/issues/closed/3268-2387-si-2-logging-convention-adr-and-docs/ISSUE.md
branch: "3268-2387-si-2-logging-convention-adr-and-docs"
related-pr: 3275
last-updated-utc: "2026-12-14 20:13"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
    - docs/issues/open/2387-review-tracker-lifecycle-logs/decisions.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/structured-runtime-logging/SKILL.md
    - docs/index.md
    - docs/adrs/index.md
---

<!-- skill-link: create-issue -->

# Issue #3268 - Record the logging convention: ADR, `docs/logging.md`, inventory and skill

**Parent EPIC:** #2387 - Make Tracker Startup and Shutdown Logs Coherent for Operators. Sub-issue SI-2 of 23.

**Approved specification.** The goal, the scope and the decisions below were completed by the sub-issue session and approved by the maintainer on 2026-12-14; the GitHub issue (#3268) and this specification pull request exist. The implementation session starts after this pull request merges and does not repeat those steps.

- Implements: D2, D3, D4, D5, D6, D9, D11, D12, in [decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md).
- Depends on: #2766 (daemon JSON logs; D1, order B′), closed on 2026-12-02, so the dependency is satisfied: it created `docs/logging.md`, which this issue extends.
- Working order and rules common to all sub-issues: [EPIC.md](../../open/2387-review-tracker-lifecycle-logs/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: [baseline-lifecycle-logs.md](../../open/2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md) and the two captures beside it.

## Goal

The lifecycle logging convention the maintainer decided is written where contributors and operators find it: an ADR for the decisions, `docs/logging.md` as the reference, and the `structured-runtime-logging` skill for the workflow. An inventory maps every lifecycle line of today to the line it becomes.

## Background

The decisions of the EPIC are in its `decisions.md`, which moves to `docs/issues/closed/` when the EPIC closes. Rules that bind future code need a lasting place. Every later sub-issue adds its lines and its operator-visible changes to `docs/logging.md`, so that document must exist first. This issue changes no code.

## Scope

### In Scope

- A root ADR in `docs/adrs/` with the decisions D2 to D6, D9, D11 and D12 and their reasons, linked from the ADR index.
- `docs/logging.md`, created by #2766 and linked from `docs/index.md`, extended with (the page has the styles, the record shape, the exit codes and "Changes in 4.0.0" already): the four-address glossary; the list of targets and what each is for; the canonical fields (`service_role`, `instance_index`, `service_binding`, `bind_address`, `public_url`, duration fields, `elapsed_in_ms`, `job`); the value format rules; the span rule; the level table; the list of deliberate-configuration warnings that a clean run may log; a catalogue of lifecycle lines (target, level, message, fields, when it is logged); and entries in the section "Changes in 4.0.0" for operators.
- An issue-local inventory (`lifecycle-log-inventory.md`) of every startup and shutdown line in the baseline: source location, level, target, message, fields, and the sub-issue that changes it. It covers the application layer, the job manager, the UDP and HTTP trackers, the REST API, the health check API, the event listeners and the periodic jobs.
- In the inventory, the start sequence of the REST API and of the health check API, traced in the code line by line: where the socket is bound, where each line is logged and where the service is registered. Decision D4 was traced only for the UDP and HTTP trackers.
- The `structured-runtime-logging` skill links to the ADR and to `docs/logging.md` instead of repeating them, and says that a pull request that changes a lifecycle line updates the catalogue and the list of changes.
- The catalogue describes the target state. Lines not yet implemented are marked with the sub-issue that implements them.

### Out of Scope

- Any change to Rust code, including rustdoc on target constants (each code sub-issue adds the rustdoc for what it touches).
- The level policy for request-handling logs (#1166).
- The private-mode ADR (SI-3).

## Findings of the coordinator's check (2026-11-24)

The EPIC coordinator compared this draft with the code at `develop` `6a058dd4d` on 2026-11-24. Nothing changed since the draft was written; these are cases the draft did not name. The session that completes the draft checks each one and decides how its specification uses it.

- Under order B′ (D1) #2766 is merged before this issue: the captures, the inventory and the catalogue of `docs/logging.md` describe the JSON output.
- The inventory also has lifecycle sources outside `src/`: `Logging initialized` (`src/bootstrap/logging.rs`; the configuration crate no longer sets up logging), configuration loading (`packages/configuration/src/lib.rs:196,210,219,223`) and TLS (`packages/axum-server/src/tls.rs:38-39`).
- `.claude/skills/structured-runtime-logging/SKILL.md` shows `service_binding` without a trailing slash in its example output; real HTTP output has one today.
- ADR `docs/adrs/20260826124959_use_explicit_identifiers_for_test_log_assertions.md` governs tests that match log text; the new ADR and `docs/logging.md` link it.
- Logging styles: `TraceStyle` has `Json`, `Pretty` and `Compact` besides `Full` (`packages/configuration/src/v3_0_0/logging.rs`); `pretty` prints one event over several lines. `packages/test-helpers/src/logging.rs` has its own setup, and `src/console/profiling.rs` repeats process lines.
- Two `WARN` lines come from a deliberate configuration and belong on the convention's list of allowed warnings, or get another level: `No services enabled in configuration` (`src/app.rs:365`) and `UDP connection ID validation is DISABLED…` (`packages/udp-server/src/server/launcher.rs:429`).

The bullets below come from the recheck of 2026-12-01 against `develop` `c5d7f8017`, after the JSON logs of #2766 (PRs 3083, 3103 and 3114).

- #2766 creates `docs/logging.md` (its decision D7, task T8, in the fourth pull request of that issue), so this issue extends the page and does not create it. It starts when #2766 is closed, not when PR 3103 merges. If the page does not exist when this issue starts, stop and ask the maintainer.
- The JSON record owns the keys `timestamp`, `level`, `kind` and `target`, and writes an event field with one of those names as `field_<name>` (and a name that an earlier field took, repeated until it is free); the event's own `message` field is the record's `message` and is not renamed (`src/bootstrap/logging/record.rs`). The field rules of `docs/logging.md` list them as reserved, and the catalogue shows the `kind` of each record. The kinds on `develop` `c5d7f8017` (PR 3114 of #2766 is merged) are `log`, `startup_failure`, `usage_error`, `help` and `panic` (`Kind` in `src/bootstrap/logging/record.rs`); the catalogue lists the kinds that exist when this issue runs.

The bullets below come from the recheck of 2026-12-02 against `develop` `7db78c6a5`, after #2766 closed (PR 3136; the JSON logs landed in PRs 3083, 3103, 3114 and 3127). Line numbers in this draft are as of the commit named in the paragraph that introduced them; the session that takes this sub-issue rechecks the draft at its start (see the EPIC, Progress Log of 2026-12-02).

- `docs/index.md` already links `docs/logging.md` (`docs/index.md:50`): AC2 and T4 only keep that link. `docs/logging.md` has the styles, the exit codes and "Changes in 4.0.0" (7 entries from #2766) but no catalogue of lifecycle lines.
- The inventory of `Logging initialized` also has the sources `src/console/ci/e2e/runner.rs:136` and `src/console/ci/qbittorrent_e2e/runner.rs:151`; the tracker's own line is `src/bootstrap/logging.rs:210`.
- #2766 is closed (2026-12-02), so this sub-issue is no longer held.

The bullets below come from the recheck of 2026-12-11 against `develop` `8ae0065df`, after SI-1 (#3031), the `target =` fix (#3060), PR 3147 and PR 3224.

- Two line numbers of this draft moved and were corrected where the claim is made: `No services enabled in configuration` is `src/app.rs:365`, and the connection-ID warning is `packages/udp-server/src/server/launcher.rs:429`. `Logging initialized` is `src/bootstrap/logging.rs:210`; the end-to-end runners that log it are `src/console/ci/e2e/runner.rs:136` and `src/console/ci/qbittorrent_e2e/runner.rs:151`; `packages/test-helpers/src/logging.rs:36` logs it too and is test support, not a lifecycle source.
- Three operator-visible facts of #2766 that the ADR and the page must describe: output is flat JSON on stderr by default with stdout empty and no ANSI; startup failures, usage errors, help and panics are JSON records with `kind` `startup_failure`, `usage_error`, `help` and `panic`; exit codes are 0, 1 and 2, and configuration and semantic-validation errors exit 2 (`src/bootstrap/exit_code.rs`, `Error::exit_code` in `src/app.rs`). SI-1 removed the per-event statistics-disabled `WARN` (policy lookups now log at `TRACE` when disabled, at `ERROR` when unknown), so the warning list of this issue does not include it.
- Reserved record keys are `timestamp`, `level`, `kind`, `target` and `message`. An event field named `timestamp`, `level`, `kind` or `target` becomes `field_<name>`, and the prefix is repeated until the key is free (`field_field_kind` when `field_kind` is already taken); the event's own `message` field is the record's `message` and is not renamed. `exit_code` and `signal` are not reserved. JSON records carry no span fields (`flat_record` in `src/bootstrap/logging/record.rs`), because spans add nothing in JSON. The page records this as a known limitation and does not decide it: it matters to SI-12 (identity-only lifecycle spans).
- Two constants name the target `"torrust_tracker"`: `PROCESS_LOG_TARGET` in `src/app.rs:163` and `STANDALONE_TARGET` in `src/bootstrap/logging/record.rs:27`. The inventory notes both, and SI-5 and SI-6 cover both.
- The exceptions and open follow-ups the page cites, and does not fix: #3125 (the container entry script writes a `set -x` trace on stderr), #3122 (record shape of `tracker_client`), #3124 (shared output-contract crate), and PR 3225 (spec: the `profiling` binary logs its shutdown line through tracing instead of `println!`), cited only as a related consistency follow-up. The empty-stdout rule applies to the tracker binary; `profiling` is outside the output contract. The ADR and the page quote the exclusion as the ADRs word it: "The `profiling` binary is a developer-only diagnostic harness and is excluded from the normative scope of this contract." (`docs/adrs/20260519000000_define_global_cli_output_contract.md`, section 3) and "It does not apply to developer-only diagnostics: `profiling`, benchmarks, examples and tests." (`docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`).
- The end-to-end panic check works again (PR 3153, `logs_hold_a_panic` in `src/console/ci/e2e/tracker_container.rs`); the page mentions it where it says what a panic record is.
- The three baseline files predate #2766 and SI-1 (they are text captures). This issue does not touch them, and the inventory marks every line it takes from them as "text capture of 2026-11" with the JSON target state; SI-23 recaptures them.
- Files this issue creates or changes: creates `docs/adrs/<timestamp>_define_the_lifecycle_logging_convention.md` and `docs/issues/open/2387-review-tracker-lifecycle-logs/lifecycle-log-inventory.md`; changes `docs/adrs/index.md`, `docs/logging.md` and `.claude/skills/structured-runtime-logging/SKILL.md`. No Rust file changes.

## Architectural Decisions

- Related decisions: D2, D3, D4, D5, D6, D9, D11, D12 of the EPIC. After SI-2 is merged, the logging ADR it creates governs this work.
- ADRs to create: one root ADR, "Define the lifecycle logging convention" (final title in the specification pull request). It is a root ADR because the convention spans the application and several packages.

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
| T1 | DONE | Write the inventory | `lifecycle-log-inventory.md` lists every lifecycle line of the three baseline captures with its source location and the sub-issue that changes it; the REST API and health check API start sequences are traced |
| T2 | DONE | Report inventory findings that contradict a decision | A list for the maintainer, or a note that there is none. Work stops on a contradiction until he answers |
| T3 | DONE | Write the ADR | ADR in `docs/adrs/`, indexed |
| T4 | DONE | Extend `docs/logging.md` | The page that #2766 created, linked from `docs/index.md`, gets the convention (glossary, targets, fields, spans, levels, catalogue); "Changes in 4.0.0" is extended, not replaced |
| T5 | DONE | Update the skill | `structured-runtime-logging` links to both documents; its validation script, if it has one, passes |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Write the inventory | Commit after focused validation and review. |
| T2 | Report inventory findings that contradict a decision | Commit after focused validation and review. |
| T3 | Write the ADR | Commit after focused validation and review. |
| T4 | Write `docs/logging.md` | Commit after focused validation and review. |
| T5 | Update the skill | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2387-si-2-logging-convention-adr-and-docs/ISSUE.md`
- [x] Draft completed by the sub-issue session and approved by the maintainer (in the session, 2026-12-14)
- [x] GitHub issue created and issue number added to this spec (#3268)
- [x] Spec-only PR merged into `develop` before implementation (PR 3270)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all` ran in the pre-commit hook of each commit; docs-only, so no tests apply)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed (progress log, 2026-12-14)
- [x] Reviewer validated acceptance criteria and updated checkboxes (CodeRabbit review loop of PR 3275 and the maintainer's ACK)
- [x] Independent reviewer reports: not applicable, no independent reviewer received this folder; the review audit is `docs/pr-reviews/pr-3275-review/PR-REVIEW.md`
- [x] Committer verified spec progress is up to date before commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the agent.

- 2026-11-23 16:16 UTC - Claude Code (Fable 5.2) - Drafted with EPIC #2387 from the maintainer's decisions of 2026-11-21 and 2026-11-23. Not approved as a final specification; no GitHub issue created.
- 2026-11-23 16:53 UTC - Claude Code (Fable 5.2) - Renumbered the sub-issues by working order after review round 1 of PR 3010 (finding F4); this draft's number and its references to other sub-issues follow the new numbers.
- 2026-11-23 17:29 UTC - Claude Code (Fable 5.2) - Corrected after the CodeRabbit review of PR 3010 (audit findings F15 to F22): this draft now names the maintainer's approval before the GitHub issue is created; the drafts of SI-4, SI-8, SI-9, SI-13 and SI-23 have one more correction each.
- 2026-11-24 12:46 UTC - Claude Code (Opus 5.5), EPIC coordinator - Compared with the code at `develop` `6a058dd4d`: corrected the claims the code contradicts, recorded the maintainer's answers of 2026-11-24 that concern this draft, and added "Findings of the coordinator's check" (order B′ of D1 places #2766 after SI-1 and before SI-2).
- 2026-12-01 17:51 UTC - Claude Code (Sonnet 5.5), EPIC coordinator - Rechecked against `develop` `26fffbcfe` after the JSON logs of #2766 (PRs 3083 and 3103) and recorded what changes for this draft.
- 2026-12-01 18:03 UTC - Claude Code (Sonnet 5.5), EPIC coordinator - Review round 1 of PR 3115: #2766 is recorded as open, and the record kinds are the ones that `develop` emits.
- 2026-12-01 19:49 UTC - Claude Code (Sonnet 5.5), EPIC coordinator - Review round 2 of PR 3115 (da2ce7): removed the sources that #2766 deleted, said that `message` is not renamed, said that the page gets entries and that the kinds on `develop` include those of PR 3114.
- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5), spec sync session - Rechecked against `develop` `7db78c6a5` after #2766 closed: corrected the facts the code contradicts and added the missing cases (recheck bullets of 2026-12-02).
- 2026-12-11 16:50 UTC - Claude Code (Sonnet 5.5), SI-2 session - Rechecked against `develop` `8ae0065df`: corrected two line numbers, added the facts of #2766 and SI-1 that the ADR and the page describe, the file list and the follow-ups to cite. Corrected after the coordinator's message: `profiling` is outside the contract, not an exception to it. Waiting for the maintainer's approval before creating the GitHub issue.

- 2026-12-14 16:04 UTC - Claude Code (Sonnet 5.5), SI-2 session - The maintainer approved the draft. Created issue #3268 (child of #2387 by text only: the bot's native sub-issue link and issue Type calls were refused, the maintainer sets both), moved the spec to `docs/issues/open/` and rebased on `develop` `a28fcedd8`; `docs/logging.md` and `src/bootstrap/logging` are unchanged since the recheck.
- 2026-12-14 16:17 UTC - Claude Code (Sonnet 5.5), SI-2 session - Review round 1 of PR 3270 (CodeRabbit, three findings): the opening paragraph, the dependency line and the reserved-key sentence are corrected; the audit is `docs/pr-reviews/pr-3270-review/PR-REVIEW.md`.
- 2026-12-14 17:41 UTC - Claude Code (Sonnet 5.5), SI-2 session - Implemented after PR 3270 merged: the ADR, the extension of `docs/logging.md` (convention, catalogue, entries 8 and 9 of "Changes in 4.0.0" for #3031 and #3060, and the announced changes), the inventory with the traced start sequences of the REST API and the health check API (D4 holds for both; no decision is contradicted), and version 2.0 of the skill. Manual verification V1 and V2 recorded. No retrospective: no material discovery.
- 2026-12-14 17:58 UTC - Claude Code (Sonnet 5.5), SI-2 session - Review round 1 of PR 3275 (CodeRabbit, four findings): the inventory marker and the four UDP bind DEBUG rows, the sample count of V1 and the startup-failure sentence of the catalogue are corrected; the audit is `docs/pr-reviews/pr-3275-review/PR-REVIEW.md`.
- 2026-12-14 20:13 UTC - Claude Code (Sonnet 5.5), SI-2 session - PR 3275 merged (maintainer ACK on `f73c5fb1b`). Archived the spec to `docs/issues/closed/` (status `done`, relative links repaired). Decision of the maintainer, given in this session on 2026-12-14: the audit record `docs/pr-reviews/pr-3275-review/PR-REVIEW.md` stays in PR 3275 although CodeRabbit's "Out of Scope Changes" pre-merge check asked to remove it, because `process-pr-review` requires an audit per pull request.

## Acceptance Criteria

- [x] AC1: The ADR is accepted and states each decision with its reason.
- [x] AC2: `docs/logging.md` holds the glossary, targets, fields, formats, spans, levels, catalogue and list of changes, and `docs/index.md` links it.
- [x] AC3: The inventory covers every lifecycle line of the three baseline captures, and each line has a target state or a recorded reason to stay as it is.
- [x] AC4: The REST API and health check API start sequences are traced, and D4 is confirmed for them or the difference is reported to the maintainer.
- [x] AC5: The skill links to the documents and duplicates none of their content.
- [x] `linter all` exits with code `0` (pre-commit hook of every commit)
- [x] Relevant tests pass: not applicable, the issue changes no code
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
| M1 | Use the reference as an operator | Take ten lines at random from the baseline capture and find for each, using only `docs/logging.md`, what it will look like | Each line is found in the catalogue or in the inventory | DONE | `manual-verification-evidence.md` section V1 |
| M2 | Use the skill as a contributor | Follow the skill to decide target, fields and level for a made-up new lifecycle line | The skill and the documents give one answer with no contradiction | DONE | `manual-verification-evidence.md` section V2 |

Notes:

- Manual verification is mandatory even when automated tests pass. Record the actual commands, output and relevant tracker logs in `manual-verification-evidence.md`, created from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- Every recorded command result names the toolchain or runtime that produced it when one can affect behavior.
- The capture steps are the ones of the baseline: start the release binary, poll the health check, wait one second, send `SIGTERM`, strip ANSI codes.

### Disposable Verification Scripts

None planned. If one is needed, record its path, purpose and removal owner here before creating it.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| --- | --- | --- |
| AC1 | DONE | `docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md`, indexed in `docs/adrs/index.md`; accepted when merged |
| AC2 | DONE | `docs/logging.md`, sections "The lifecycle logging convention", "Catalogue of lifecycle lines" and "Changes in 4.0.0"; `docs/index.md` link kept |
| AC3 | DONE | `lifecycle-log-inventory.md`, sections 1 to 9; V1 in `manual-verification-evidence.md` |
| AC4 | DONE | `lifecycle-log-inventory.md`, section "Start sequences of the REST API and the health check API"; D4 holds for both, see "Findings against the decisions" |
| AC5 | DONE | `.claude/skills/structured-runtime-logging/SKILL.md` version 2.0 links the ADR and the page; V2 |

## Risks and Trade-offs

- The documents describe lines that do not exist yet. Mitigation: each catalogue entry names the sub-issue that implements it, and SI-23 removes the marks.
- The inventory finds a case the decisions did not foresee. Mitigation: task T2 stops and asks.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: not needed. The work found no invalidated assumption and no design change; the one gap (request logs not said to be out of scope of the inventory) was fixed in the same pull request and is recorded in `manual-verification-evidence.md`.
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- Send a short final report to the EPIC coordinator: the pull request links and anything that affects another sub-issue.

## References

- Parent EPIC: #2387, [EPIC.md](../../open/2387-review-tracker-lifecycle-logs/EPIC.md)
- Decisions: [decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md) (D2, D3, D4, D5, D6, D9, D11, D12)
- Baseline: [baseline-lifecycle-logs.md](../../open/2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md)

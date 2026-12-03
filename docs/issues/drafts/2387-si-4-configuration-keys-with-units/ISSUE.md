---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p2
epic: 2387
github-issue: null
spec-path: docs/issues/drafts/2387-si-4-configuration-keys-with-units/ISSUE.md
branch: "{issue-number}-2387-si-4-configuration-keys-with-units-spec"
related-pr: null
last-updated-utc: "2026-12-02 17:50"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - docs/issues/open/2387-review-tracker-lifecycle-logs/EPIC.md
    - docs/issues/open/2387-review-tracker-lifecycle-logs/decisions.md
    - .claude/skills/create-issue/SKILL.md
    - packages/configuration/src/v3_0_0/core.rs
    - packages/configuration/src/v3_0_0/udp_tracker.rs
    - share/default/config/tracker.development.sqlite3.toml
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - Add the unit to the three duration configuration keys that have none

**Parent EPIC:** #2387 - Make Tracker Startup and Shutdown Logs Coherent for Operators. Sub-issue SI-4 of 23.

**Draft.** This draft fixes the goal, the scope and the decisions it implements. The session that takes this sub-issue completes it (file lists, exact messages, test boundaries) and stops for the maintainer to review and approve it. Only after that approval it creates the GitHub issue and opens the specification pull request, before any code.

- Implements: D6, in [decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md).
- Depends on: Nothing.
- Working order and rules common to all sub-issues: [EPIC.md](../../open/2387-review-tracker-lifecycle-logs/EPIC.md), section Delivery Strategy.
- Evidence of today's behavior: [baseline-lifecycle-logs.md](../../open/2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md) and the two captures beside it.

## Goal

Every duration key of the configuration says its unit. `max_peer_timeout` becomes `max_peer_timeout_in_secs`, `inactive_peer_cleanup_interval` becomes `inactive_peer_cleanup_interval_in_secs`, and the UDP tracker's `cookie_lifetime` becomes `cookie_lifetime_in_secs`.

## Background

The newer keys carry their unit (`deadline_in_secs`, `http_drain_in_secs`, `ip_bans_reset_interval_in_secs`); three older keys do not: `max_peer_timeout` (field of `TrackerPolicy` in `packages/primitives/src/policy.rs`, under `[core.tracker_policy]`, shared with the v2 schema), `inactive_peer_cleanup_interval` (`packages/configuration/src/v3_0_0/core.rs`) and `cookie_lifetime` (`packages/configuration/src/v3_0_0/udp_tracker.rs`). The first two are integers of seconds. `cookie_lifetime` is a `Duration`, which the configuration writes as a table with `secs` and `nanos`. Rule 3 of D6 logs a configured duration under its key name, so the key names must be coherent for the log to be. This is a change of the configuration schema, not of a log line, so it has its own issue.

## Scope

### In Scope

- Rename the three keys in the current configuration schema, in the default configuration files under `share/default/config/`, in tests and in documents.
- `cookie_lifetime` changes how its value is written as well as its name: from a table with `secs` and `nanos` to one number. The form of that number is the decision of the next item. The maintainer approved the first two renames on 2026-11-23; this third one follows the same decision (D6) and was added after the review of PR 3010, so the specification pull request asks him to confirm it. If he declines, record the exception to rule 3 of D6 in the logging convention instead.
- Decide with the maintainer, in the specification pull request, what happens to a sub-second `cookie_lifetime`. Today the table can hold `nanos`, and the UDP server uses the value as a fraction of seconds (`packages/udp-server/src/handlers/mod.rs` takes it as `f64`), so an integer of seconds cannot hold a value such as 0.5 seconds. The alternatives to compare: an integer of seconds, rejecting at startup a configuration whose value has a fraction; a decimal number of seconds under `cookie_lifetime_in_secs`; or an integer under `cookie_lifetime_in_ms`. The first two keep the name `cookie_lifetime_in_secs` that D5, D6 and the SI-9 draft use. The third changes that name, so choosing it means correcting D5, D6 and the SI-9 draft in the same specification pull request. The specification records the choice with pros and cons, and the tracker never rounds a configured value silently.
- Decide with the maintainer, in the specification pull request, how the schema version is handled: the keys change inside the configuration version that 4.0.0 ships, or the schema version is bumped. The specification records the decision and its reason.
- Decide what an old key in a configuration file does: with D12 (clean break), the tracker refuses to start and the message names the new key. Check what the configuration loader does with an unknown key today and record it.
- `TrackerPolicy` is shared with the v2 schema (`packages/configuration/src/v2_0_0/core.rs:45-46`), and it has a serde default and no `deny_unknown_fields`. A serde rename on it would make a v2 `[core.tracker_policy]` table with `max_peer_timeout` fall back silently to the default `900`. The rename must not change how a v2 file is read: the specification chooses how (a v3-only type or serde name for the policy table, or a serde alias on the v2 side) and names the test that loads a v2 file with a non-default `max_peer_timeout` and gets that value.
- Search for any other duration key without a unit and report it.
- Environment-variable overrides and container documents that name the old keys.

### Out of Scope

- Durations in log lines (SI-9).
- Changing the meaning or the effective value of a setting. The only change of representation is the one of `cookie_lifetime` described in scope.
- Changing what older configuration schema versions read. A v2 file keeps its key names, including `max_peer_timeout`.

## Findings of the coordinator's check (2026-11-24)

The EPIC coordinator compared this draft with the code at `develop` `6a058dd4d` on 2026-11-24. Nothing changed since the draft was written; these are cases the draft did not name. The session that completes the draft checks each one and decides how its specification uses it.

- `TrackerPolicy` (`packages/primitives/src/policy.rs:16`) has no `#[serde(deny_unknown_fields)]`. After the rename, an old `max_peer_timeout` key would be ignored silently and the default `900` used, so the clean break (D12) and AC2 need it, or another check. `Core` and `UdpTracker` do deny unknown keys (`core.rs:17`, `udp_tracker.rs:14`). This is read from the serde attributes, not run.
- `TrackerPolicy` is shared with the v2 schema (`packages/configuration/src/v2_0_0/core.rs:46`), so a serde rename on it changes v2 as well. Scope (the v2 bullet), T3 and AC5 say how v2 keeps its key.
- Two more durations without a unit: `[core.announce_policy]` `interval` and `interval_min` (`packages/primitives/src/announce.rs:34,48`, type `AnnounceIntervalInSecs`), also without `deny_unknown_fields`. They mirror BitTorrent protocol names, which may justify a recorded exception.
- Places that name the old keys: `share/default/config/tracker.development.sqlite3.toml:13,36`; `contrib/dev-tools/experiments/dual-stack-sockets/config/tracker.dual-stack.toml:10,15`; `.claude/skills/manual-torrent-cleanup-e2e/SKILL.md:42,48`; `packages/configuration/docs/migrate-v2-to-v3.md:431,442`; `src/lib.rs:179,196`; `packages/tracker-core/src/lib.rs:61,79`; `packages/configuration/src/v3_0_0/mod.rs:229,240,581,592,619,630`; `packages/primitives/src/policy.rs:40,93,116`; `docs/features/shutdown-process/task-inventory.md:132`; `packages/test-helpers/src/configuration.rs:66` and two `udp-server` examples (`cookie_lifetime`).
- No environment-variable override of these keys and no configuration JSON schema exist in the repository.

The bullets below come from the recheck of 2026-12-02 against `develop` `7db78c6a5`, after #2766 closed (PR 3136; the JSON logs landed in PRs 3083, 3103, 3114 and 3127). Line numbers in this draft are as of the commit named in the paragraph that introduced them; the session that takes this sub-issue rechecks the draft at its start (see the EPIC, Progress Log of 2026-12-02).

- Other users of the old duration keys and their Rust identifiers that the draft does not list: `src/bootstrap/jobs/torrent_cleanup.rs`, `src/bootstrap/jobs/udp_tracker.rs:63,77`, `src/bootstrap/jobs/activity_metrics_updater.rs:19`, `src/app.rs:786,938,1272`, `packages/udp-server/src/server/*`, `packages/tracker-core/src/container.rs:394` and `packages/swarm-coordination-registry/src/statistics/activity_metrics_updater.rs`. Most are Rust identifiers, but a TOML and documentation search is still needed.

## Architectural Decisions

- Related decisions: D6 of the EPIC. After SI-2 is merged, the logging ADR it creates governs this work.
- Related ADRs: the configuration ADRs in `docs/adrs/` (the specification pull request links the ones that govern schema changes). ADRs to create: none expected; one if the schema-version decision is material.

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
| T1 | TODO | Record how the schema and unknown keys behave today | Evidence in the specification |
| T2 | TODO | Maintainer decision on the schema version and on old keys | Recorded with alternatives and reason |
| T3 | TODO | Rename in the configuration and primitives packages and their users | Fields, serde names, defaults, tests; `TrackerPolicy` is read by swarm-coordination-registry, tracker-core and `src/bootstrap/jobs/torrent_cleanup.rs`. A v2 file still reads `max_peer_timeout`: a test loads a v2 file with a non-default value and gets it (AC5) |
| T4 | TODO | Rename in default files, tests and documents | No old key left, except in v2 compatibility tests and documents about v2 (AC3) |
| T5 | TODO | Old key behavior | A test for a configuration file with an old key |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T1 | Record how the schema and unknown keys behave today | Commit after focused validation and review. |
| T2 | Maintainer decision on the schema version and on old keys | Commit after focused validation and review. |
| T3 | Rename in the configuration and primitives packages and their users | Commit after focused validation and review. |
| T4 | Rename in default files, tests and documents | Commit after focused validation and review. |
| T5 | Old key behavior | Commit after focused validation and review. |

For test-producing work, use the `write-unit-test` skill and complete the design review it requires after each passing test increment. Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2387-si-4-configuration-keys-with-units/ISSUE.md`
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
- 2026-12-02 17:50 UTC - Claude Code (Sonnet 5.5), spec sync session - Rechecked against `develop` `7db78c6a5` after #2766 closed: corrected the facts the code contradicts and added the missing cases (recheck bullets of 2026-12-02).

## Acceptance Criteria

- [ ] AC1: The three new keys are read and have the same effect as the old ones.
- [ ] AC2: A configuration file with an old key does what the recorded decision says, with a message that names the new key.
- [ ] AC3: No default configuration, test or current document uses an old key, except the v2 compatibility tests of AC5 and the documents about v2 (such as `packages/configuration/docs/migrate-v2-to-v3.md`), which keep the v2 names.
- [ ] AC4: The change is listed for operators in "Changes in 4.0.0" of `docs/logging.md`, or where SI-2 says configuration changes go.
- [ ] AC5: A v2 configuration file with a non-default `max_peer_timeout` loads with that value, proved by a test.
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
| M1 | Start with the new keys | Start the release tracker with the development configuration | It starts; the log shows the three values under the new names once SI-9 is merged | TODO | `manual-verification-evidence.md` section V1 |
| M2 | Start with an old key | Put `max_peer_timeout = 60` in a copy of the configuration and start | The behavior the decision records | TODO | `manual-verification-evidence.md` section V2 |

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
| AC4 | TODO | {test/log/PR link} |
| AC5 | TODO | {test/log/PR link} |

## Risks and Trade-offs

- Deployed configuration files break on upgrade. Mitigation: 4.0.0 is a major release; the error names the new key.
- If SI-2 has not merged when this issue runs, there is no "Changes in 4.0.0" section yet. Mitigation: the working order puts SI-2 before this issue.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- Send a short final report to the EPIC coordinator: the pull request links and anything that affects another sub-issue.

## References

- Parent EPIC: #2387, [EPIC.md](../../open/2387-review-tracker-lifecycle-logs/EPIC.md)
- Decisions: [decisions.md](../../open/2387-review-tracker-lifecycle-logs/decisions.md) (D6)
- Baseline: [baseline-lifecycle-logs.md](../../open/2387-review-tracker-lifecycle-logs/baseline-lifecycle-logs.md)

---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2758
github-issue: 2770
spec-path: docs/issues/open/2770-2758-close-out-adr-and-epic/ISSUE.md
branch: "2770-close-out-adr-and-epic"
related-pr: null
last-updated-utc: "2026-12-02 18:03"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md
    - docs/issues/open/2758-cli-output-contract-tools-migration/EPIC.md
---

<!-- skill-link: create-issue -->

# Issue #2770 - Close the CLI contract migration: update the ADR notes and the EPIC

**Parent EPIC:** #2758 - Migrate the CLI tools to the global output contract. Order 11 of 15, wave 3 (the close-out, after all the others, including EPIC subissues 12 to 15: #3004, #3006, #3122 and #3125).

## Goal

After the migration issues are merged, remove the 'currently non-compliant' notes from the ADR binary table and close the EPIC bookkeeping.

## Background

Sibling issues do not edit the ADR table (only issue 1 and this one do), so the table still says some tools are non-compliant when they are done. This is the EPIC's close-out PR, the last one (the `cleanup-completed-issues` skill covers moving a finished spec): move the EPIC spec to `docs/issues/closed/`, update the Subissues table and acceptance verification. Also remove the scripts-audit follow-ups that became issues, and record leftover non-compliance with its issue.

The global CLI output contract (`docs/adrs/20260519000000_define_global_cli_output_contract.md`), as amended by `docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`, requires: result data only on stdout (one JSON object) for `stdout-result-data` commands, nothing on stdout for `no-stdout-result` commands; every stderr record is one JSON object per line (NDJSON) with a `kind`; no plain text on either channel; exit codes only `0` (did its job, the answer is in the result), `1` (could not do its job) and `2` (usage error or TTY refusal); and TTY refusal for `stdout-result-data` commands. A distinct outcome is a `kind` field: an answer to what the caller asked is a stdout result with exit `0`; "could not answer" is a stderr diagnostic with exit `1`. This issue is part of EPIC #2758, which migrates the tools found non-compliant by the 2026-11-06 audit. The reference implementations are `contrib/dev-tools/checks/ci-gate/src/main.rs` (`stdout-result-data`) and `contrib/dev-tools/checks/shipped-features-check/src/main.rs` (`no-stdout-result`).

## Scope

### In Scope

- Update the ADR table notes to match the final state.
- Update the EPIC spec: statuses, acceptance verification, progress log; move it to `docs/issues/closed/`.
- Repair every live reference to the EPIC's old path: the child specs (open or closed) cite `docs/issues/open/2758-cli-output-contract-tools-migration/EPIC.md` in their `semantic-links.related-artifacts`, and the frontmatter validator reports a moved file as missing. Update them in the same PR as the move, and run the frontmatter validator to confirm.
- Update the `http_health_check` row of the ADR binary table: it is still marked currently non-compliant, but #2764 (PR 2889) made it `no-stdout-result` with NDJSON on stderr. Do the same check for every other row against the merged children (#2761, #2762, #2764, #2765 and the later ones).
- Record the leftovers of the merged children that the audit must account for: the untested write-failure path of `http_health_check` (exit code kept when the stderr write fails; verified by reading the code only, #2764) and the missing tests for the e2e checker helper's log-limit selection (full log on a failure, 64 KiB excerpt on success; finding F28 of the PR 2901 audit, `docs/pr-reviews/pr-2901-review/PR-REVIEW.md`). F28 is a non-blocking test gap that the maintainer decided to leave (record: https://github.com/torrust/torrust-tracker/pull/2921#issuecomment-6956412285); the implemented policy is not reopened. Each leftover is covered by a test elsewhere or recorded with an issue; this issue changes no code.
- Account for the two issues added from the #2768 leftovers: #3004 (the tracker key in `tracker_client` output, a breach of the ADR redaction rule) and #3006 (the schema version rule). #3006 amends the ADR text and must be merged before this issue starts; both must be closed, or their leftover recorded with an issue, before the EPIC closes.
- Account for the two issues added from the #2766 leftovers: #3122 (`tracker_client` to the daemon's flat record shape) and #3125 (the container entry script trace on stderr). Both must be closed, or their leftover recorded with an issue, before the EPIC closes. Record the other #2766 leftovers: acceptance criterion AC8 of #2766 has only partial evidence (no shipped binary can panic on demand, so a panic through the real binary was not run), and #3124 (the shared crate) is a follow-up outside the EPIC.
- The `torrust-tracker` row of the ADR binary table still says "currently non-compliant": #2766 made it compliant, with `trace_style` text styles as an operator's opt-in (ADR `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`). The table also has a third class, `external-protocol`, added by #2904; the audit checks it too.
- Verify with a fresh audit that no in-scope tool is non-compliant, or that the leftover is recorded with an issue.

### Out of Scope

- Any code change.

Files this issue may touch (a sibling issue in the same wave must not touch them):

- `docs/adrs/20260519000000_define_global_cli_output_contract.md`
- `docs/issues/open/2758-cli-output-contract-tools-migration/EPIC.md` (moved to `docs/issues/closed/2758-cli-output-contract-tools-migration/EPIC.md`)
- `docs/issues/{open,closed}/*-2758-*/ISSUE.md` (only the references to the EPIC path)

## Architectural Decisions

Related ADRs: `docs/adrs/20260519000000_define_global_cli_output_contract.md`. ADRs to create: None known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand. Do not create ADRs for routine implementation details.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1 | TODO | Re-run the audit on `develop` | Result recorded. |
| T2 | TODO | Update the ADR table | No stale note. |
| T3 | TODO | Update and move the EPIC spec | EPIC closeable. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | Re-run the audit on `develop` | Commit after focused validation and required review. |
| T2 | Update the ADR table | Commit after focused validation and required review. |
| T3 | Update and move the EPIC spec | Commit after focused validation and required review. |

Use a Conventional Commit message with the narrow affected scope, and sign every commit with GPG. For test-producing work, use the `write-unit-test` skill and complete the design review it requires before each commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2758-close-out-adr-and-epic/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Committer verified spec progress is up to date before commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-06 16:43 UTC - Claude Code (Claude Sonnet 5.5) - Drafted this spec as part of EPIC #2758 from the 2026-11-06 audit.
- 2026-11-06 16:52 UTC - Claude Code (Claude Sonnet 5.5) - Maintainer approved the spec; GitHub issue #2770 created.
- 2026-11-09 10:25 UTC - Claude Code (Claude Sonnet 5.5) - Corrected details after the review rounds on PR 2771 and PR 2774 and fixed the earlier log stamps from the commit and issue creation times.
- 2026-11-09 12:12 UTC - Claude Code (Claude Sonnet 5.5) - Addressed the review of PR 2771 (da2ce7 findings F1 to F27 and Copilot's later comments): specs corrected from the code, reproductions recorded where a spec has a bug-fix section.
- 2026-11-18 19:25 UTC - Claude Code (Claude Sonnet 5.5) - Added the ADR `http_health_check` note and the leftovers of #2764 and #2765 to the scope.
- 2026-11-19 06:58 UTC - Claude Code (Claude Sonnet 5.5) - Named F28 as a missing-test gap with its recorded disposition (Copilot review 5964601313 of PR 2958).
- 2026-11-23 14:03 UTC - Claude Code (Claude Opus 5.5) - Added #3004 and #3006 to the scope; #3006 merges before this issue.
- 2026-11-23 14:25 UTC - Claude Code (Claude Opus 5.5) - Widened the child-spec glob to `*-2758-*` so #3004 and #3006 are covered, and updated the order line (PR 3007 review).
- 2026-11-23 22:06 UTC - Claude Code (Claude Opus 5.5) - Named EPIC subissues 12 and 13 by their issue numbers (PR 3007 review).
- 2026-12-02 18:03 UTC - Claude Code (Claude Opus 5.5) - Added the #2766 leftovers (#3122, #3125, AC8, #3124), the `torrust-tracker` table row and the `external-protocol` class to the scope; EPIC total is now 15.

## Acceptance Criteria

- [ ] AC1: The ADR table matches the code.
- [ ] AC2: The EPIC's acceptance criteria are checked with evidence.
- [ ] AC3: The EPIC spec is under `docs/issues/closed/`.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior or workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- Relevant tests for changed components (`cargo test -p <package>`)
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Audit re-run | Re-check each row of the EPIC's `### Audit result` table against the code on `develop` (for each tool: run it with stdout and stderr redirected to files, read the exit code, and inspect both channels) and record the commands used in `manual-verification-evidence.md` | Every row is compliant or has a recorded issue | TODO | `manual-verification-evidence.md` section V1 |

Manual verification is mandatory even when automated tests pass. Record actual commands, output and the toolchain that produced each result in `manual-verification-evidence.md` (from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`).

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO |  |
| AC2 | TODO |  |
| AC3 | TODO |  |

## Risks and Trade-offs

- A sibling slips. Mitigation: the fresh audit is the gate.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory; otherwise record in the progress log why none was needed.

## References

- Parent EPIC: #2758
- Related issues: #2715, #1798
- Related ADRs: `docs/adrs/20260519000000_define_global_cli_output_contract.md`, `docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`

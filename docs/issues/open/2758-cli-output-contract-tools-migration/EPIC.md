---
schema-version: 1
doc-type: epic
status: in-progress
epic: null
github-issue: 2758
spec-path: docs/issues/open/2758-cli-output-contract-tools-migration/EPIC.md
epic-owner: josecelano
last-updated-utc: "2026-12-30 12:16"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md
    - docs/issues/drafts/cli-output-contract-migration/ISSUE.md
    - docs/issues/closed/2715-cli-output-contract-scope-and-exit-code-policy/ISSUE.md
---

<!-- skill-link: create-issue -->

# EPIC #2758 - Migrate the CLI Tools to the Global Output Contract

**Parent EPIC:** none. Related: #2003 (the AI and CI tools came from there), #2715 (the decision), #1798 (the contract).

## Goal

Bring every first-party program that a script, a CI job or an AI agent calls into line with the global CLI output
contract, as scoped by ADR `20261106102632`: JSON on stdout and stderr, no plain text, exit codes `0`/`1`/`2`
only, a distinct outcome reported as a `kind`, and TTY refusal for `stdout-result-data` commands.

## Why This Is Needed

The two ADRs decide what the contract covers and how exit codes work, but change no code. An audit of the tree
(2026-11-06, base `develop`) found that many programs still break the contract, including some the
ADR table already calls compliant or does not list at all. The older migration draft
(`docs/issues/drafts/cli-output-contract-migration/ISSUE.md`, 2026-05-19, no GitHub issue) is out of date: the
workspace already denies `clippy::print_stdout` and `clippy::print_stderr`, most of its 46 `print!` sites are gone,
and it treats `contrib/dev-tools/` as out of scope, which the new ADR reverses. This EPIC supersedes it; the draft
is left in place as history (it is not edited, to keep older references valid); this EPIC replaces it.

### Audit result

Checked against `develop` at `35ec81000`.

| Program | Class (ADR table) | Finding |
| --- | --- | --- |
| `github-review-threads reply-status` | `stdout-result-data` | A thread without a reply is exit `1` plus a `missing_reply` diagnostic; it is an answer and must be a result with exit `0`. The skill `resolve-review-threads` describes the exit `1`; `fetch-review-threads` describes the tool and its exit text, and the issue checks both. |
| `package-coverage-check` | `stdout-result-data` | Plain-text errors, every failure exits `1` (usage included), no TTY refusal, `summary` prints Markdown. |
| `http_health_check` | `stdout-result-data` | Plain text on stdout (`Health check ...`, `STATUS: ...`), plain `eprintln!` usage, usage error exits `1`. It is the container `HEALTHCHECK`, so it needs exit `1` when unhealthy: reclassify as `no-stdout-result`. |
| `tracker_client` | `stdout-result-data` | No TTY refusal; `tracing` writes plain text to stdout; direct prints in the console layer (`check --format text` prints pretty JSON, which is allowed, but `check` emits a top-level array instead of a single object). |
| `http_tracker_client`, `udp_tracker_client`, `tracker_checker` | not listed | Deprecated; the ADR says remove them. They still exist and print a plain-text warning. |
| `torrust-tracker` (daemon) | `no-stdout-result` | `tracing` writes plain text (ANSI, `full` style) to stdout; startup failure is a plain `eprintln!`. |
| `e2e_tests_runner`, `qbittorrent_e2e_runner` | `no-stdout-result` | Plain `tracing` output on stdout, failures via `anyhow` as plain text. |
| `agent-review-report-contract` | not listed | Plain-text success line on stdout and plain-text failures on stderr; not in the table. |
| `frontmatter-schema` | not listed | Plain-text diagnostics on stderr; not in the table. |
| `workspace-coupling` | not listed | NDJSON on stderr already; not in the table; needs a class and a check of where its report goes. |
| `clippy-allow-reasons`, `frontmatter-validator`, `shipped-features-check`, `ci-gate`, `wait-for-pr-review` | listed | Consistent. |
| Shell and Python scripts under `contrib/dev-tools/` and `.claude/skills/` | not listed | Several are called by CI or agents and write plain text (for example `reply-to-thread.sh`). Not audited yet. |

## Maintainer Decisions (2026-11-06)

1. **No parent EPIC.** The work is half operator binaries, which do not fit #2003's goal. #2003 and #2715 are
   cross-referenced.
2. **`http_health_check` becomes `no-stdout-result`.** Pass/fail by exit code with NDJSON diagnostics on stderr,
   because the container `HEALTHCHECK` needs a non-zero exit when unhealthy. The ADR table is amended.
3. **The daemon's logging is migrated in this EPIC** (JSON on stderr by default), not deferred. It is a visible
   change for operators and is handled as its own issue with release notes.
4. **Scripts: audit only.** One issue audits and classifies them; this EPIC does not rewrite them.

## Scope

### In Scope

- Migrating the programs in the audit table above to the contract, one issue per tool or tool group.
- Aligning the ADR binary table with the audit (new rows, reclassification).
- The skills, workflows and docs that describe or consume a changed tool, in the same issue as the tool.
- An audit of the shell and Python scripts called by CI or agents.

### Out of Scope

- Developer-only diagnostics: `profiling`, benchmarks, examples, tests (ADR 20261106102632).
- Rewriting scripts (only an audit issue).
- A shared CLI infrastructure crate (the contract ADR defers it).
- Changing the exit-code policy or the scope; those are settled by the ADRs.

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`. File sets are disjoint inside a wave, so a wave can run in
parallel; the maintainer sets how many sessions run at once. The `Order` column is a stable row number that the specs cite ("issue 11", "Order 11 of 15"), not the execution order: rows 12 to 15 were added later, and the schedule in the Delivery Strategy below sets the execution order of the remaining work.

| Order | Issue | Local Spec | Status | Files it touches / notes |
| ----- | ----- | ---------- | ------ | ------------------------ |
| 1 | #2760 - Align the ADR binary table with the audit | `docs/issues/closed/2760-2758-adr-binary-table/ISSUE.md` | DONE | Wave 0, docs only: `docs/adrs/20260519000000_define_global_cli_output_contract.md`. Must land first; no other issue edits its table except issue 11 (issue 13 amends its text). |
| 2 | #2761 - `github-review-threads reply-status`: a missing reply is a result | `docs/issues/closed/2761-2758-reply-status-result/ISSUE.md` | DONE | Implemented in PR #2775. Wave 1: `contrib/dev-tools/github/github-review-threads/**`, `.claude/skills/resolve-review-threads/SKILL.md`, `.claude/skills/fetch-review-threads/SKILL.md` |
| 3 | #2762 - `package-coverage-check`: NDJSON errors, usage exit 2, TTY refusal, JSON `summary` | `docs/issues/closed/2762-2758-package-coverage-check-contract/ISSUE.md` | DONE | Implemented in PR #2810. Wave 1: `contrib/dev-tools/checks/package-coverage-check/**`, `.github/workflows/generate_coverage_pr.yaml` |
| 4 | #2763 - Make `agent-review-report-contract` and `frontmatter-schema` emit NDJSON; classify `workspace-coupling` | `docs/issues/open/2763-2758-dev-tool-checks-ndjson/ISSUE.md` | TODO | Wave 1: `contrib/dev-tools/checks/agent-review-report-contract/**`, `contrib/dev-tools/checks/frontmatter-validator/src/bin/frontmatter-schema.rs`, `contrib/dev-tools/analysis/workspace-coupling/**` |
| 5 | #2764 - `http_health_check`: NDJSON diagnostics, usage exit 2 | `docs/issues/closed/2764-2758-http-health-check-no-stdout/ISSUE.md` | DONE | Implemented in PR #2889. Wave 1: `src/bin/http_health_check.rs` and its tests; verify `Containerfile` `HEALTHCHECK` |
| 6 | #2765 - Remove the deprecated tracker client binaries | `docs/issues/closed/2765-2758-remove-deprecated-tracker-clients/ISSUE.md` | DONE | Implemented in PR #2901. Wave 1: `console/tracker-client/src/bin/{http_tracker_client,udp_tracker_client,tracker_checker}.rs`, README, tests, docs that name them, and `src/console/ci/e2e/tracker_checker.rs` (the e2e runner launches the old `tracker_checker`; migrate it to `tracker_client check`) |
| 7 | #2766 - `torrust-tracker` daemon: JSON logs on stderr and JSON startup failure | `docs/issues/closed/2766-2758-daemon-json-logging/ISSUE.md` (PRs #3081, #3083, #3103, #3114, #3127, #3135) | DONE | Wave 1: `packages/configuration/src/{logging.rs,v3_0_0/logging.rs}`, `src/main.rs`, `src/console/ci/e2e/logs_parser.rs` and `docker.rs` (`Docker::logs` reads stdout only), the default configs that set `[logging]` (not `tracker_checker.json`, which issue 6 owns) and docs. Release note: operator-visible change. Starts after #3004 and sub-issue SI-1 of EPIC #2387 (lifecycle logs), a format-independent bug fix; SI-2 to SI-23 of that EPIC come after this issue (maintainer decision, 2026-11-24). |
| 8 | #2767 - Audit and classify the scripts called by CI and agents | `docs/issues/open/2767-2758-scripts-audit/ISSUE.md` | TODO | Wave 1: a new audit document only; no script changes |
| 9 | #2768 - `tracker_client`: TTY refusal, JSON-only output | `docs/issues/closed/2768-2758-tracker-client-json-only/ISSUE.md` | DONE | Implemented in PR #2956. Wave 2, after 6: `console/tracker-client/**` |
| 10 | #2769 - `e2e_tests_runner` and `qbittorrent_e2e_runner`: JSON diagnostics | `docs/issues/open/2769-2758-e2e-runners-json/ISSUE.md` | TODO | Wave 2, after 6 and 7: `src/console/ci/**`, `packages/e2e-tools/src/bin/` |
| 11 | #2770 - Close the migration: update the ADR notes and the EPIC | `docs/issues/open/2770-2758-close-out-adr-and-epic/ISSUE.md` | TODO | Wave 3 (last): ADR "currently non-compliant" notes, `docs/issues/` bookkeeping. The only close-out PR for the EPIC. |
| 12 | #3004 - `tracker_client`: do not write the tracker key in diagnostics or results (bug) | `docs/issues/closed/3004-2758-tracker-client-mask-tracker-key/ISSUE.md` (spec PR #3005, fix PR #3012) | DONE | Found while closing #2768. Runs before #2766: the maintainer puts bugs and security fixes first, with no implementation overlapping it. Files: `console/tracker-client/**`, `packages/tracker-client/src/http/client/**`. |
| 13 | #3006 - `tracker_client`: add a schema version to the results | `docs/issues/open/3006-2758-tracker-client-schema-version/ISSUE.md` (spec PR #3008) | IN_PROGRESS | Spec only for now (maintainer decisions: a global ADR rule, top-level integer `schema_version`, first value `1`). Implementation after issue 10 and before issue 11: it amends the text of `docs/adrs/20260519000000_define_global_cli_output_contract.md`, which issue 11 also edits. Files: `console/tracker-client/**` and that ADR. |
| 14 | #3122 - Move `tracker_client` to the flat JSON record shape of the daemon | Not written yet; the issue session writes it first | TODO | Follow-up of issue 7 (#2766, decision D4 of its `decisions.md`). Its stderr records take the shape of the daemon's: flat, with `kind` on every record. Files: `console/tracker-client/**`, the same as issue 13, so it runs after issue 13. |
| 15 | #3125 - The container entry script writes a shell trace (`set -x`) on stderr, mixed with the JSON logs (bug) | `docs/issues/closed/3125-2758-entry-script-shell-trace-on-stderr/ISSUE.md` (spec PR #3383, fix PR #3421) | DONE | Follow-up of issue 7 (#2766, manual scenario M3 failed): the daemon's stderr in the container is not NDJSON. Files: `share/container/entry_script_sh` and any container test or CI job that reads the trace. |

## Delivery Strategy

Wave 0 first (the table the others cite). Wave 1 issues touch disjoint files and may run in parallel. Wave 2 waits
for its predecessors because it shares files with them (`console/tracker-client/**` with issue 6 for issue 9; for issue 10,
`src/console/ci/e2e/tracker_checker.rs` with issue 6 and the e2e log parser and `docker.rs` with issue 7). Issue 11 runs last, as wave 3. Issue 7 also waits for sub-issue SI-1 of EPIC #2387 (make tracker startup and shutdown logs coherent for operators), a bug fix that does not depend on the log format. The rest of that EPIC (SI-2 to SI-23) comes after issue 7: issue 7 moves today's lines and log readers to JSON, and that EPIC then fixes the content of the lines (see the Dependencies section of its spec). Issue 10 waits for issue 7 as before. Issues 2 to 5 do not depend on the operator-visible changes. Issue 9 runs after issue 6, a breaking removal, and itself changes the output shape of `check` (a top-level array becomes an object), which is also breaking.

Issues 12 and 13 were added after the #2768 leftovers, and the maintainer set the order of the remaining work:

- **Schedule:** issue 12 (#3004, a bug) first, then issue 7 (#2766), issue 15 (#3125, a bug), issue 10 (#2769), issue 13 (#3006), issue 14 (#3122), issues 4 (#2763) and 8 (#2767), and issue 11 (#2770) last.
- **Issues 14 and 15** are follow-ups of issue 7 that the maintainer added on 2026-12-02. Issue 15 was a bug, so it went first; it is done, and issue 10 (#2769) goes next. Issue 14 changes the same files as issue 13, so it runs after it. A third follow-up of issue 7, #3124 (a shared crate for the output contract), stays outside the EPIC.
- **Why issue 12 is first:** bugs and security fixes go before other work, and no other implementation overlaps them.
- **Merge constraint:** issue 13 must merge before issue 11, because both edit the contract ADR.
- **Precedence:** this order is a schedule the maintainer set (one implementation session at a time, bugs first), not a file dependency. For the issues it lists, it takes precedence over the wave 1 rule that lets wave 1 issues run in parallel.

For each subissue, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run manual verification scenarios and record evidence.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an issue-local retrospective for reusable
   lessons, material design changes, or meaningful deviations from the plan; otherwise record why one was
   unnecessary in the issue progress log.

Every issue that changes a tool also changes, in the same PR, each skill, workflow, script or doc that describes or
consumes the old behavior (named in its spec). No issue edits the ADR table except issue 1 and issue 11; issue 13 amends the ADR text (the schema version rule), not the table, and merges before issue 11.

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [x] Epic spec reviewed and approved by user/maintainer
- [x] GitHub epic issue created and issue number added to this spec
- [x] Subissues created and linked in this spec (GitHub sub-issue links pending the maintainer: the bot cannot call the sub-issues API)
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-11-06 16:37 UTC - Claude Code (Claude Sonnet 5.5) - Drafted the EPIC after auditing `develop`; the maintainer chose no parent, the `no-stdout-result` reclassification of `http_health_check`, a daemon logging migration in this EPIC, and an audit-only issue for scripts.
- 2026-11-06 16:41 UTC - Claude Code (Claude Sonnet 5.5) - Maintainer approved the EPIC; created EPIC #2758 as josecelano-bot.
- 2026-11-06 16:52 UTC - Claude Code (Claude Sonnet 5.5) - Maintainer approved the 11 child specs; created issues #2760 to #2770 as josecelano-bot. Linking them as sub-issues returned 404 for the bot, so the maintainer links them.
- 2026-11-09 10:25 UTC - Claude Code (Claude Sonnet 5.5) - Corrected details after the review rounds on PR 2771 and PR 2774 and fixed the earlier log stamps from the commit and issue creation times.
- 2026-11-09 11:26 UTC - Claude Code (Claude Sonnet 5.5) - Corrected details after the round 3 review of PR 2774.
- 2026-11-09 12:12 UTC - Claude Code (Claude Sonnet 5.5) - Addressed the review of PR 2771 (da2ce7 findings F1 to F27 and Copilot's later comments): specs corrected from the code, reproductions recorded where a spec has a bug-fix section.
- 2026-11-09 13:21 UTC - Claude Code (Claude Sonnet 5.5) - Addressed da2ce7's review 5826238636 of PR 2771 on this spec.
- 2026-11-23 14:03 UTC - Claude Code (Claude Opus 5.5) - Added issues 12 (#3004, bug) and 13 (#3006) from the #2768 leftovers; the maintainer set the order: #3004, #2766, #2769, #3006, then #2763 and #2767, and #2770 last.
- 2026-11-23 14:25 UTC - Claude Code (Claude Opus 5.5) - Addressed da2ce7's review 6023338079 of PR 3007: named the #3006 spec PR, refreshed the counts and the row 1 note, and put the maintainer's order in the Delivery Strategy.
- 2026-11-23 14:44 UTC - Claude Code (Claude Opus 5.5) - Addressed round 2 of PR 3007: row 1 now says only issue 11 edits the ADR table, and the order is stated as a schedule that overrides the wave 1 parallel rule.
- 2026-11-23 16:13 UTC - Claude Code (Fable 5.2) - Recorded the maintainer's decision of 2026-11-21 that issue 7 (#2766) starts after EPIC #2387 (subissue table row 7 and Delivery Strategy).
- 2026-11-23 16:15 UTC - Claude Code (Claude Opus 5.5) - Addressed round 3 of PR 3007: the `Order` column is a stable row number, and the Delivery Strategy schedule sets the execution order.
- 2026-11-23 22:06 UTC - Claude Code (Claude Opus 5.5) - Split the remaining-work order into a list and reworded the row 1 note (PR 3007 review).
- 2026-11-24 13:23 UTC - Claude Code (Claude Opus 5.5) - Recorded the maintainer's decision of 2026-11-24 that issue 7 (#2766) waits only for SI-1 of EPIC #2387, not SI-1 to SI-20 (row 7 and Delivery Strategy).
- 2026-11-26 17:09 UTC - Claude Code (Fable 5.2) - Issue 7 (#2766): its spec was refreshed against `develop` and the maintainer decided its migration detail (`decisions.md` of the issue); EPIC #2387 now has 23 sub-issues, so "SI-2 to SI-22" became "SI-2 to SI-23" (row 7 and Delivery Strategy).
- 2026-12-02 13:10 UTC - Claude Code (Sonnet 5.5) - Issue 7 (#2766) is done: its spec moved to `docs/issues/closed/` (PRs #3081, #3083, #3103, #3114, #3127, #3135). M3 (container) failed because of the entry script trace (#3125) and AC8 has partial evidence; follow-ups #3122, #3124 and #3125.
- 2026-12-02 18:03 UTC - Claude Code (Claude Opus 5.5) - Synced the EPIC after issue 7: the maintainer added #3122 (row 14) and #3125 (row 15, a bug, next in the schedule), kept #3124 outside the EPIC, and the status is now `in-progress`. The GitHub sub-issue links of #3004, #3006, #3122 and #3125 are pending the maintainer (the bot gets 404).
- 2026-12-28 11:38 UTC - Claude Code (Claude Fable 5.2) - Issue 15 (#3125): spec written; the maintainer chose to remove `set -x` (the trace stays available with `--entrypoint /bin/sh ... -x`). The entry script's own events and errors as JSON records are a separate issue, still to be filed.
- 2026-12-29 11:02 UTC - Claude Code (Claude Sonnet 5.6) - Issue 15 (#3125): implemented; the entry script writes no trace and the e2e runner fails on any tracker container stderr line that is not a JSON object, which issue 10 (#2769) can rely on.
- 2026-12-30 12:08 UTC - Claude Code (Claude Opus 5.6) - Issue 15 (#3125) is done: its spec moved to `docs/issues/closed/` (PRs #3383, #3421). Issue 10 (#2769) is next in the schedule.

## Acceptance Criteria

- [ ] AC1: Every program in the audit table is compliant with the contract, or its remaining non-compliance is recorded in the ADR with a linked issue.
- [ ] AC2: The ADR binary table lists every in-scope program with the right class and no "currently non-compliant" note remains for a migrated tool.
- [ ] AC3: Every skill, workflow and doc that consumed a changed tool's old output or exit code is updated.
- [ ] AC4: The scripts audit exists and each script it flags has a decision (migrate, exempt, or follow-up issue).
- [ ] AC5: All required subissues are created, linked, and ordered with dependencies documented.
- [ ] AC6: Every completed subissue includes automated and manual verification evidence and an implementation completion review.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |
| AC4 | TODO | |
| AC5 | TODO | |
| AC6 | TODO | |

## Risks and Trade-offs

- **The daemon's log format is operator-visible.** Existing deployments parse the plain text. Mitigation: a release
  note, and the migration detail the maintainer decided on 2026-11-26 (`decisions.md` of issue 7): `json` becomes the default of `trace_style`, and the plain styles stay as an operator's explicit opt-in for the log records. The contract allows no plain text at any verbosity, so the opt-in is an exception for the daemon that the ADR of issue 7 records; the default configuration meets the contract.
- **The `check` output shape changes.** `tracker_client check` emits a top-level array today and the contract requires one object; issue 9 wraps it in an envelope, which breaks consumers of the array (the README documents it). Mitigation: release note and the tracker-client contract doc.
- **Health check semantics.** The container `HEALTHCHECK` must keep failing on an unhealthy service. Mitigation: the
  `no-stdout-result` reclassification, and a manual verification that `docker inspect` reports `unhealthy`.
- **Review load.** Fifteen issues is a lot for one reviewer. Mitigation: the maintainer sets the parallelism; waves are
  a limit, not a target.
- **The ADRs came from PR #2748, now merged.** Specs cite the ADR paths on `develop`; if the ADRs are amended, the close-out issue re-checks the citations.

## References

- Related issues: #2003, #2715, #1798, #2581, #2387 (EPIC whose SI-1 goes before issue 7), #3124 (shared crate for the output contract, a follow-up of issue 7 outside this EPIC)
- Related PRs: #2748 (merged; added the two ADRs)
- Related ADRs: `docs/adrs/20260519000000_define_global_cli_output_contract.md`,
  `docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`,
  `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md` (issue 7)
- Superseded draft: `docs/issues/drafts/cli-output-contract-migration/ISSUE.md`

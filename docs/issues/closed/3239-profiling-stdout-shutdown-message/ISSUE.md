---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p3
epic: null
github-issue: 3239
spec-path: docs/issues/closed/3239-profiling-stdout-shutdown-message/ISSUE.md
branch: "3239-profiling-stdout-shutdown-message-spec"
related-pr: 3245
last-updated-utc: "2026-12-14 09:30"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - docs/logging.md
    - docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md
    - docs/profiling.md
    - src/console/profiling.rs
    - share/default/config/tracker.udp.benchmarking.toml
---

<!-- skill-link: create-issue -->

# Issue #3239 - The profiling binary writes its shutdown message on standard output, not in its logs

## Goal

The `profiling` binary leaves standard output empty, like every other tracker process: its
"successfully shutdown" message becomes an ordinary `tracing` record on standard error, like every other record the
binary writes, and the stale example output in the rustdoc shows what the binary really prints.

## Background

The tracker installs one JSON logger first thing in its entry points
([Write the daemon logs as JSON on stderr by default](../../../adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md),
issue #2766, documented in [`docs/logging.md`](../../../logging.md)); that ADR lists `src/console/profiling.rs` among
the entry points that install it, and the `profiling` binary does: its usage errors, startup failures and log records
are already JSON on standard error.

The output-contract ADRs do **not** cover this binary. [Define the Global CLI Output Contract](../../../adrs/20260519000000_define_global_cli_output_contract.md)
(lines 120-121) says: "The `profiling` binary is a developer-only diagnostic harness and is excluded from the
normative scope of this contract", and its amendment
[Scope the CLI Output Contract ...](../../../adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md)
(line 46) repeats that the contract "does not apply to developer-only diagnostics: `profiling`, benchmarks, examples and
tests". The contract's own specification lists this very `println!` as out of scope
(`docs/issues/closed/1798-global-cli-output-contract-adr/ISSUE.md:269`). The logging ADR classifies the daemon as
`no-stdout-result`, not every tracker process. So the line is **not** a contract violation; it is an inconsistency: the
one record this binary writes outside its logger.

What happens: an operator runs `profiling <seconds>` (alone, under `valgrind` or under `flamegraph`); after the
duration the jobs stop; `run` in [`src/console/profiling.rs`](../../../../src/console/profiling.rs) calls
`println!("Torrust successfully shutdown.")` (line 229), a plain-text line on standard output, and the process exits
`0`. Everything else the binary writes is a JSON record on standard error, so a reader of stderr never sees the
end-of-run message and a reader of stdout sees a lone text line. The file silences `clippy::print_stdout` and
`clippy::print_stderr` at the top for it. The impact is small: the binary is a developer tool and nothing parses its
output. The same text is shown as output in the rustdoc of that file (lines 66-67), together with a
`Loading configuration file: ...` line that no longer exists. [`docs/profiling.md`](../../../profiling.md) already shows
the JSON `Loading extra configuration from file` record and says the logs are JSON lines on standard error, but its
example output (line 62) still contains the `Torrust successfully shutdown.` line.

The tracker binary logs its equivalent line with `tracing::info!(target: PROCESS_LOG_TARGET, ...)` in
`report_shutdown` (`src/app.rs:196`, target `torrust_tracker`).

Found while verifying the specs of EPIC #2387 (lifecycle logs); the draft SI-18
(`docs/issues/drafts/2387-si-18-job-stop-duration-and-tracker-stopped-line/ISSUE.md`) notes it and leaves it out of
its scope. This issue belongs to no EPIC.

### Decision: route through `tracing` (option a), not a documented exception (option b)

Both options are allowed by the ADRs, since the binary is out of the contract's scope. The choice is about consistency.

- **(a) Log the message as a `tracing` record and fix the example output.** Chosen. The binary already installs the
  shared JSON logger, and its two other shutdown messages in `wait_for_shutdown` (`Torrust timed shutdown.`,
  `Torrust tracker shutting down via Ctrl+C ...`, lines 243 and 246) are `tracing` records; the tracker binary logs its
  equivalent the same way. After the change the binary has one output channel, and stdout carries nothing from the
  tracker. No ADR change is needed.
- **(b) Document stdout as a deliberate exception of the profiling binary.** Rejected, though it needs no ADR
  amendment (the binary is already excluded). It keeps two channels for a binary that has only one message left on
  the second, and adds a sentence to the docs to explain why. Its only advantage, a visible end-of-run marker in the
  profiling configuration's output, is not needed: valgrind and flamegraph print their own summaries when the process
  ends.

The new record keeps the default `tracing` target of the module (`torrust_tracker_lib::console::profiling`), like the
two sibling messages; it does not use the `torrust_tracker` target of the main binary, because it is not the main
binary's lifecycle line. Acceptance identifies the record by its level and message.

Known consequence of (a): the profiling configuration
[`tracker.udp.benchmarking.toml`](../../../../share/default/config/tracker.udp.benchmarking.toml) sets
`trace_filter = "error"`, so an `info` record does not appear in the documented profiling run. That is acceptable
and intended (profiling runs should log as little as possible); the documentation must say so instead of showing a
line that is not printed. The level stays `info`, as in `report_shutdown` (`src/app.rs:196`): raising it to `error` to force the line would
report a normal shutdown as an error.

## Scope

### In Scope

- Replace the `println!` in `src/console/profiling.rs` with a `tracing::info!` record; keep the message text.
- Remove the `#![allow(clippy::print_stdout, clippy::print_stderr, ...)]` attribute if nothing else in the file
  needs it (verify with clippy; keep only what is still used, with an accurate reason).
- Fix the example outputs that are still wrong: the rustdoc of `src/console/profiling.rs` (lines 66-67: the stale
  `Loading configuration file` line and the stdout line) and `docs/profiling.md:62` (the stdout line), and say next to
  the example that the profiling configuration hides `info` records, so no end-of-run line appears.
- Add the regression test chosen in "Regression Test Strategy".

### Out of Scope

- Changing the message text, the exit codes or the profiling configuration file.
- Adding a `Tracker stopped` summary line (SI-18 of EPIC #2387 owns the lifecycle lines of the main binary).
- Any other program. A grep for `println!` and `print!` in `src` and `packages` (2026-12-11) found, besides this
  one, only the package examples (demonstration programs for developers) and
  `packages/persistence-benchmark` (which prints its JSON result on stdout on purpose). The implementer repeats the
  grep and files a separate issue only for a program the output contract covers (an operator binary, or a program
  a script, a CI job or an agent consumes; see
  `docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md:41-48`) whose stdout
  breaks its contract class. Programs the ADRs exempt (`profiling`, benchmarks, examples, tests) get no issue.

## Architectural Decisions

- Related ADRs:
  [Write the daemon logs as JSON on stderr by default](../../../adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md),
  [Define the Global CLI Output Contract](../../../adrs/20260519000000_define_global_cli_output_contract.md).
- ADRs to create: None known. The profiling binary is out of the contract's scope; the change aligns it with the
  logging ADR's installation of the shared logger.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable. The behavior breaks no contract or documented promise (the binary is excluded from the output
contract); it is a consistency task. The current behavior is recorded in
[manual-verification-evidence.md](manual-verification-evidence.md) V1 as a baseline.

## Regression Test Strategy

Not applicable as a bug regression test; the task still adds a maintained test, chosen as follows. The behavior is
"what the process writes to which stream", which a unit test of `run` cannot observe (it captures `tracing` events,
not the process's stdout).

- **Preferred boundary:** an executable-boundary test that runs the `profiling` binary for a short duration with
  `trace_filter = "info"` and asserts (AC1) that stdout is empty, (AC2) that the last stderr record is a JSON `log`
  record at `INFO` whose `message` is `Torrust successfully shutdown.`, and that every non-empty stderr line is a JSON
  object. A second case, with the profiling configuration's `trace_filter = "error"`, asserts that stdout is empty and
  that the message is not on stderr. The binary lives in the `torrust-tracker-e2e-tools` package, so
  `CARGO_BIN_EXE_profiling` is only available to a test in that package (or the test builds it with `cargo`); the
  implementer chooses the placement, reusing the spawn helpers of `tests/common/native_tracker/` where they fit, and
  records why. The profiling configuration keeps UDP on `0.0.0.0:3000` and the health check API on
  `127.0.0.1:1313`, so the test writes its own configuration in a temporary directory with free or port-`0`
  addresses and a temporary database path.
- **Red proof:** run the test before the fix and record the failure (stdout contains `Torrust successfully
  shutdown.`).
- **Fallback:** if no deterministic maintained executable test is practical, record the attempted approach, keep
  V1 as manual-only evidence, and mark the criteria it cannot cover as manual-only.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | DONE | Add the executable-boundary regression test and see it red | Fails on stdout content today |
| T2 | DONE | Replace the `println!` with `tracing::info!`, drop unused clippy allows | Test green; `clippy` clean |
| T3 | DONE | Fix the rustdoc (`src/console/profiling.rs:66-67`) and `docs/profiling.md:62` | No stdout line, no stale `Loading configuration file` line, note on the `error` filter |
| T4 | DONE | Final like-for-like recheck (V1) and acceptance review | Evidence recorded |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The regression test | Commit after focused validation and review; red proof recorded. |
| T2 | The production change | Commit after the test is green. |
| T3 | The documentation updates | Commit after `linter markdown` and `linter cspell` pass. |
| T4 | Verification evidence | Commit separately. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/profiling-stdout-shutdown-message/ISSUE.md` (now `docs/issues/open/3239-profiling-stdout-shutdown-message/ISSUE.md`)
- [x] Spec reviewed and approved by user/maintainer (PR 3225, ACK by the maintainer and da2ce7)
- [x] GitHub issue created and issue number added to this spec (#3239)
- [x] Spec-only PR merged into `develop` before implementation (PR 3225)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, pre-push checks)
- [x] Manual verification scenarios executed and recorded in `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded (retrospective or progress-log reason)
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-11 14:07 UTC - Claude Code (Claude Sonnet 5.5) - Drafted the spec and recorded the baseline - [manual-verification-evidence.md](manual-verification-evidence.md)
- 2026-12-11 16:47 UTC - Claude Code (Claude Opus 5.5) - Review round 1 (da2ce7): the output-contract ADRs exclude `profiling`, so reclassified as a task (consistency, not a violation), re-weighed (b), narrowed the docs scope to `docs/profiling.md:62` and the rustdoc, corrected the tracker line to `src/app.rs:196`, made the planned test cover AC2, quoted the `info` run verbatim
- 2026-12-11 17:18 UTC - Claude Code (Claude Opus 5.5) - Review round 2 (da2ce7 nits): replaced the bare `main.rs` reference, dropped the wrong claim that valgrind and flamegraph share stdout, limited follow-up issues to programs the output contract covers
- 2026-12-11 17:53 UTC - Claude Code (Claude Sonnet 5.5) - Spec PR 3225 merged; GitHub issue 3239 created; moved the spec from drafts to open and filled in the number
- 2026-12-11 19:24 UTC - Claude Code (Claude Sonnet 5.5) - Implemented: executable tests seen red, the fix, the docs and the final recheck - [manual-verification-evidence.md](manual-verification-evidence.md) V2 and V3
- 2026-12-11 19:25 UTC - Claude Code (Claude Sonnet 5.5) - Implementation completion review: no retrospective needed; the work matched the spec with no invalidated assumption or design change. `linter all` exits 0; the two new tests and the 84 `console` unit tests of the tracker library pass; the pre-push hook runs when the branch is pushed
- 2026-12-11 20:25 UTC - Claude Code (Claude Sonnet 5.5) - Test placement (recorded as the spec asks): the tests live in `packages/e2e-tools/tests/profiling_output.rs` with their own small spawn code because `CARGO_BIN_EXE_profiling` exists only for tests of the `torrust-tracker-e2e-tools` package, and the root crate's `tests/common/native_tracker` module is not reachable from another package; it also owns a tracker workspace, a health probe and shutdown by signal, none of which a one-second self-terminating run needs
- 2026-12-14 09:30 UTC - Claude Code (Claude Sonnet 5.5) - Implementation PR 3245 merged and issue 3239 closed on 2026-12-14; moved the spec from open to closed and set `status: done` and `related-pr: 3245` (the specification PRs were 3225 and 3240)

## Acceptance Criteria

- [x] AC1: A `profiling` run writes nothing on standard output, with the profiling configuration and with `trace_filter = "info"`.
- [x] AC2: With `trace_filter = "info"`, the end of the run is a JSON `log` record on standard error whose `message` is `Torrust successfully shutdown.`; every stderr line is JSON.
- [x] AC3: The exit code of a normal run is still `0`.
- [x] AC4: The rustdoc of `src/console/profiling.rs` no longer shows the stdout line or the `Loading configuration file` line, `docs/profiling.md` no longer shows the stdout line, and both say that the profiling configuration hides `info` records. (Manual check: the docs already say the logs are JSON on standard error.)
- [x] AC5: A maintained test covering AC1 and AC2 (both `trace_filter` cases) fails before the fix and passes after it, or the fallback is recorded and the uncovered criteria are marked manual-only.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification is executed and documented in `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- The regression test, and `cargo test` for the tracker package
- `cargo clippy` for the profiling binary after removing the allow attribute

### Manual Verification Scenarios

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Baseline, then recheck after the fix | `TORRUST_TRACKER_CONFIG_TOML_PATH=./cfg.toml target/debug/profiling 2 >out.txt 2>err.txt`, once with the profiling configuration and once with `trace_filter = "info"` | Before: `out.txt` has the text line. After: `out.txt` is empty; `err.txt` is JSON lines and, at `info`, ends with the shutdown record | Baseline recorded (before); DONE (after) | `manual-verification-evidence.md` V1 |

Run the final recheck after the last production change, including changes made for review findings.

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | DONE | `manual-verification-evidence.md` V2, V3; `packages/e2e-tools/tests/profiling_output.rs` |
| AC2 | DONE | `manual-verification-evidence.md` V2, V3; `packages/e2e-tools/tests/profiling_output.rs` |
| AC3 | DONE | `manual-verification-evidence.md` V2, V3; `packages/e2e-tools/tests/profiling_output.rs` |
| AC4 | DONE | The commits `docs(profiling): [#3239] show the profiling output as it is written now` (the rustdoc of `src/console/profiling.rs` and `docs/profiling.md:62`) and `docs(profiling): [#3239] fix the reference to output that does not follow the paragraph`; `grep -rn "Torrust successfully shutdown" docs/profiling.md src/console/profiling.rs` matches only the sentence about the hidden `info` record and the `tracing::info!` call |
| AC5 | DONE | `manual-verification-evidence.md` V2, V3; `packages/e2e-tools/tests/profiling_output.rs` |

## Risks and Trade-offs

- The documented profiling run no longer shows a final line (the `error` filter hides it). The docs say so; valgrind and flamegraph still print their own end-of-run output.
- An executable-boundary test starts a tracker process; keep it short (duration of 1 second) and free of fixed ports to avoid flakiness.

## Implementation Completion Review

- Retrospective: Not needed; see the progress-log entry of 2026-12-11.

## References

- Related issues: EPIC #2387 (found by it; the issue belongs to no EPIC), #2766 (the logging ADR and `docs/logging.md`).
- Draft notes: `docs/issues/drafts/2387-si-18-job-stop-duration-and-tracker-stopped-line/ISSUE.md` (section on readers of the old lines).
- Related ADRs: `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`, `docs/adrs/20260519000000_define_global_cli_output_contract.md` (excludes `profiling`)

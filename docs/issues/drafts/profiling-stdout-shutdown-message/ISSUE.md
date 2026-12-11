---
schema-version: 1
doc-type: issue
issue-type: bug
status: draft
priority: p3
epic: null
github-issue: null
spec-path: docs/issues/drafts/profiling-stdout-shutdown-message/ISSUE.md
branch: "{issue-number}-profiling-stdout-shutdown-message-spec"
related-pr: null
last-updated-utc: "2026-12-11 14:07"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - docs/logging.md
    - docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md
    - docs/profiling.md
    - src/console/profiling.rs
    - share/default/config/tracker.udp.benchmarking.toml
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - The profiling binary writes a status line on standard output

## Goal

The `profiling` binary leaves standard output empty, like every other tracker process: its
"successfully shutdown" message becomes an ordinary `tracing` record on standard error, and the profiling
documentation shows what the binary really prints.

## Background

The ADR [Write the daemon logs as JSON on stderr by default](../../../adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md)
(issue #2766, documented in [`docs/logging.md`](../../../logging.md)) classifies the tracker processes as
`no-stdout-result`: nothing on standard output, every record a JSON object on standard error. The ADR lists
`src/console/profiling.rs` among the entry points that install the logging first, and the binary does: its
usage errors, startup failures and log records are already JSON on stderr.

One write was left behind. At the end of a profiling run, `run` in
[`src/console/profiling.rs`](../../../../src/console/profiling.rs) calls
`println!("Torrust successfully shutdown.")`, a plain-text line on standard output. The file silences
`clippy::print_stdout` and `clippy::print_stderr` at the top to allow it. The same text is shown as output in the
rustdoc of that file and in [`docs/profiling.md`](../../../profiling.md), together with a
`Loading configuration file: ...` line that no longer exists (that record is now JSON on stderr).

Step by step: an operator runs `profiling <seconds>` (alone, under `valgrind` or under `flamegraph`); after the
duration, the jobs stop; the process prints one text line on stdout and exits `0`. A program that reads stdout as
"empty or a result" finds text, and one that reads stderr as JSON lines never sees the end-of-run message. It
violates the ADR rule "stdout stays empty" and the contract in `docs/logging.md`. The impact is small: the binary is
a developer tool, nothing parses its output, and no test covers it. The tracker binary already logs the equivalent
line, `Torrust tracker successfully shutdown.`, with `tracing::info!` (`src/main.rs`).

Found while verifying the specs of EPIC #2387 (lifecycle logs); the draft SI-18
(`docs/issues/drafts/2387-si-18-job-stop-duration-and-tracker-stopped-line/ISSUE.md`) notes it and leaves it out of
its scope. This issue belongs to no EPIC.

### Decision: route through `tracing` (option a), not a documented exception (option b)

- **(a) Log the message as a `tracing` record and update the docs.** Chosen. The code and the ADR give no reason
  for an exception: the binary already installs the shared logging, `tracing` is already used for the other two
  shutdown messages in the same function (`Torrust timed shutdown.`, `Torrust tracker shutting down via Ctrl+C ...`),
  and the main binary logs its own equivalent. The ADR lets no process write on stdout; it has no category for a
  developer tool, and the one text style it allows is an opt-in for log records, not for a status line.
- **(b) Document stdout as an exception for profiling.** Rejected. It adds a rule to remember for one developer
  tool, contradicts "Standard output stays empty. ... in every run and every style" in `docs/logging.md`, and
  needs an ADR amendment. Its only advantage, a visible end-of-run marker, is not needed: valgrind and flamegraph
  print their own summaries when the process ends.

Known consequence of (a): the profiling configuration
[`tracker.udp.benchmarking.toml`](../../../../share/default/config/tracker.udp.benchmarking.toml) sets
`trace_filter = "error"`, so an `info` record does not appear in the documented profiling run. That is acceptable
and intended (profiling runs should log as little as possible); the documentation must say so instead of showing a
line that is not printed. The level stays `info`, as in `main.rs`: raising it to `error` to force the line would
report a normal shutdown as an error.

## Scope

### In Scope

- Replace the `println!` in `src/console/profiling.rs` with a `tracing::info!` record; keep the message text.
- Remove the `#![allow(clippy::print_stdout, clippy::print_stderr, ...)]` attribute if nothing else in the file
  needs it (verify with clippy; keep only what is still used, with an accurate reason).
- Update the example output in the rustdoc of `src/console/profiling.rs` and in `docs/profiling.md`: remove the
  stdout line and the stale `Loading configuration file` line, and add a note that the logs go to standard error
  as JSON and that the profiling configuration filters out `info` records.
- Add the regression test chosen in "Regression Test Strategy".

### Out of Scope

- Changing the message text, the exit codes or the profiling configuration file.
- Adding a `Tracker stopped` summary line (SI-18 of EPIC #2387 owns the lifecycle lines of the main binary).
- Any other program. A grep for `println!` and `print!` in `src` and `packages` (2026-12-11) found, besides this
  one, only the package examples (demonstration programs for developers) and
  `packages/persistence-benchmark` (which prints its JSON result on stdout on purpose). The implementer repeats the
  grep and files a separate issue for any other tracker process that writes on stdout.

## Architectural Decisions

- Related ADRs:
  [Write the daemon logs as JSON on stderr by default](../../../adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md),
  [Define the Global CLI Output Contract](../../../adrs/20260519000000_define_global_cli_output_contract.md).
- ADRs to create: None known. The change applies an existing decision.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Follows [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md).

- Analysis: the `println!` at the end of `run` in `src/console/profiling.rs` is the only stdout write of the binary.
- Reproduction: **Reproduced** while drafting (2026-12-11), see
  [manual-verification-evidence.md](manual-verification-evidence.md) V1: with the profiling configuration the
  process writes `Torrust successfully shutdown.` to stdout.
- Regression-test boundary: see the next section.
- Fix: one-line change plus the documentation updates above.
- Recheck: repeat V1 like-for-like after the last production change and record the commit subject.

## Regression Test Strategy

The causal seam is the executable boundary: the defect is "what the process writes to which stream", which no unit
test of `run` can observe, because a unit test captures `tracing` events, not the process's stdout.

- **Preferred boundary:** an executable-boundary test that runs the `profiling` binary with a short duration and
  asserts that stdout is empty and that every non-empty stderr line is a JSON object. The binary lives in the
  `torrust-tracker-e2e-tools` package, so `CARGO_BIN_EXE_profiling` is only available to a test in that package
  (or the test builds it with `cargo`); the implementer chooses the placement, reusing the spawn helpers of
  `tests/common/native_tracker/` where they fit, and records why. The test needs ports and a database path, so it
  uses a temporary directory and port `0` or free ports, like the lifecycle tests.
- **Red proof:** run the test before the fix and record the failure (stdout contains `Torrust successfully
  shutdown.`).
- **Fallback:** if no deterministic maintained executable test is practical, record the attempted approach and keep
  V1 as manual-only evidence, with the follow-up that would make it testable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | TODO | Add the executable-boundary regression test and see it red | Fails on stdout content today |
| T2 | TODO | Replace the `println!` with `tracing::info!`, drop unused clippy allows | Test green; `clippy` clean |
| T3 | TODO | Update the rustdoc and `docs/profiling.md` | No stdout line, no stale `Loading configuration file` line, note on stderr JSON and the `error` filter |
| T4 | TODO | Final like-for-like recheck (V1) and acceptance review | Evidence recorded |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The regression test | Commit after focused validation and review; red proof recorded. |
| T2 | The production change | Commit after the test is green. |
| T3 | The documentation updates | Commit after `linter markdown` and `linter cspell` pass. |
| T4 | Verification evidence | Commit separately. |

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/profiling-stdout-shutdown-message/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, pre-push checks)
- [ ] Manual verification scenarios executed and recorded in `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Implementation completion review recorded (retrospective or progress-log reason)
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-11 14:07 UTC - Claude Code (Claude Sonnet 5.5) - Drafted the spec and reproduced the bug - [manual-verification-evidence.md](manual-verification-evidence.md)

## Acceptance Criteria

- [ ] AC1: A `profiling` run writes nothing on standard output, with the profiling configuration and with `trace_filter = "info"`.
- [ ] AC2: With `trace_filter = "info"`, the end of the run is a JSON `log` record on standard error whose `message` is `Torrust successfully shutdown.`; every stderr line is JSON.
- [ ] AC3: The exit code of a normal run is still `0`.
- [ ] AC4: The rustdoc of `src/console/profiling.rs` and `docs/profiling.md` no longer show the stdout line or the `Loading configuration file` line, and say that the logs are JSON on standard error and that the profiling configuration hides `info` records.
- [ ] AC5: A maintained regression test fails before the fix and passes after it (or the fallback is recorded).
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification is executed and documented in `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- The regression test, and `cargo test` for the tracker package
- `cargo clippy` for the profiling binary after removing the allow attribute

### Manual Verification Scenarios

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Reproduce, then recheck after the fix | `TORRUST_TRACKER_CONFIG_TOML_PATH=./cfg.toml target/debug/profiling 2 >out.txt 2>err.txt`, once with the profiling configuration and once with `trace_filter = "info"` | Before: `out.txt` has the text line. After: `out.txt` is empty; `err.txt` is JSON lines and, at `info`, ends with the shutdown record | Reproduced (before); TODO (after) | `manual-verification-evidence.md` V1 |

Run the final recheck after the last production change, including changes made for review findings.

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1 | TODO | |
| AC2 | TODO | |
| AC3 | TODO | |
| AC4 | TODO | |
| AC5 | TODO | |

## Risks and Trade-offs

- The documented profiling run no longer shows a final line (the `error` filter hides it). The docs say so; valgrind and flamegraph still print their own end-of-run output.
- An executable-boundary test starts a tracker process; keep it short (duration of 1 second) and free of fixed ports to avoid flakiness.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: EPIC #2387 (found by it; the issue belongs to no EPIC), #2766 (the logging ADR and `docs/logging.md`).
- Draft notes: `docs/issues/drafts/2387-si-18-job-stop-duration-and-tracker-stopped-line/ISSUE.md` (section on readers of the old lines).
- Related ADRs: `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`

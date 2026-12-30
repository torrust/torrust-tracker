---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p2
epic: 2392
github-issue: 3303
spec-path: docs/issues/closed/3303-flaky-logging-debug-record-test/ISSUE.md
branch: "3303-flaky-logging-debug-record-test-spec"
related-pr: 3309
last-updated-utc: "2026-12-25 12:52"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
  related-artifacts:
    - docs/issues/open/2392-test-isolation/EPIC.md
    - docs/issues/closed/3171-2392-flaky-udp-listener-release-test/manual-verification-evidence.md
    - .claude/skills/fix-bug/SKILL.md
    - src/bootstrap/logging.rs
    - src/bootstrap/logging/test_support.rs
---

<!-- skill-link: create-issue -->

# Issue #3303 - Flaky `bootstrap::logging` test: a debug record is not written

Parent EPIC: #2392 - Test Isolation (`docs/issues/open/2392-test-isolation/EPIC.md`). The maintainer
made this bug order 14 of the EPIC on 2026-12-15.

## Goal

Make the tests of `src/bootstrap/logging.rs` that change the level of a subscriber pass
deterministically, by fixing the real cause of
`bootstrap::logging::tests::it_should_write_the_debug_records_when_the_configuration_asks_for_them`
failing about 2 times in 1000 runs of the whole `torrust-tracker` lib test binary, so the pre-push
"run all tests" step stops failing without a code change.

## Background

The test builds the tracker's subscriber with a capturing writer, applies a configuration whose
`trace_filter` is `debug`, emits one `tracing::debug!` record inside `tracing::subscriber::with_default`
and asserts the record was written. It failed 2 times in 1000 runs of the lib test binary built with
`--workspace --all-features`, and once in each of two other loops of #3171's investigation
(`docs/issues/closed/3171-2392-flaky-udp-listener-release-test/manual-verification-evidence.md`,
V3 and V4), never when run alone. The failure line is the assertion
(`src/bootstrap/logging.rs`, `assert!(captured.text().contains("a debug record"), ...)`).

### Why it fails, step by step

1. Every `tracing::debug!` call first compares its level with one process-global value,
   `LevelFilter::current()` (tracing-core's `MAX_LEVEL`). When the level is above it, the macro
   returns before it reaches any subscriber.
2. That value is recomputed by `tracing_core::callsite::rebuild_interest_cache()`
   (`callsite.rs`, `Callsites::rebuild_interest`): it reads the maximum level hint of every
   subscriber that exists in the process, then, later and with no exclusive lock over the two steps,
   stores the result with `LevelFilter::set_max`.
3. `reload::Handle::reload` (`tracing-subscriber` `reload.rs`, `modify`) calls that function after it
   changes the level, and so does every `Dispatch::new` (every `with_default`).
4. The tests of `src/bootstrap/logging.rs` run in parallel threads of one process, and each builds its
   own subscriber that starts at `info` and then reloads it to `off`, `error`, `info` or `debug`.
   When another test's rebuild read this test's subscriber while it still was at `info`, and stores its
   result after this test reloaded to `debug` and stored `debug`, the global value is back at `info`.
5. The `debug!` call then returns early, nothing is written, and the assertion fails. The value stays
   stale until the next rebuild.

The contract violated is the one the tests state: a subscriber whose level is reloaded to `debug`
writes the `debug` records. Nothing observable is wrong in the tracker itself: the process installs
one subscriber once (`install`) and reloads it once from the configuration, with no concurrent
rebuild. Only the tests, which create many subscribers in one process, are exposed.
`it_should_pass_the_debug_records_of_the_log_crate_when_the_configuration_asks_for_them` has the same
exposure (it also depends on the global maximum level).

### Reproduction status (see `manual-verification-evidence.md`)

- **Reproduced in isolation (V1):** a stand-alone program with the same dependency versions
  (`tracing` 0.1.44, `tracing-subscriber` 0.3.23, `tracing-core` 0.1.36, the versions in `Cargo.lock` on 2026-12-15), 16 threads, each building a
  subscriber with a reload layer and a capturing writer, half of them reloading to `off` or `error`
  first, all then reloading to `debug`, missed the debug record 36 and 29 times in two runs of 320 000 attempts, and
  in every miss the global maximum level read just before the call was below `debug`. The same program
  with every attempt holding one lock (`WITH_LOCK=1`) missed 0 times in 320 000.
- **In the lib test binary (V2):** the loops of the whole binary are recorded in the evidence file.

### Hypothesis to rule out

A shared environment variable, file or buffer (the `Captured` buffer is per test; there is no file)
or the global default subscriber (none is installed in the lib test binary: `install` is called by
`main` and `profiling` only) are not used by these tests. Nothing else in the binary reloads a level.

## Scope

### In Scope

- Serialize every test of the `torrust-tracker` lib test binary that installs a scoped subscriber
  with `with_default` (in `src/bootstrap/logging.rs`, `src/bootstrap/logging/record.rs` and
  `src/bootstrap/app.rs`) with one test-only lock, so that no two of them rebuild the callsite
  cache at the same time.
- Route every `with_default` of the binary through one test-support helper that takes the lock
  (`src/bootstrap/logging/test_support.rs`), so a new test gets it without knowing why.
- A regression test that stresses the interleaving from several threads.
- Repeated-run evidence for the whole lib test binary, with default features and with
  `--workspace --all-features`.

### Out of Scope

- Reporting the race to `tokio-rs/tracing` (a follow-up, not needed for the fix).
- Any change to production code.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: None known. The lock is a test-only detail.

## Design and Ownership Review

Not applicable beyond this: the `with_exclusive_subscriber` helper owns the lock and the scoped
subscriber; the guard is dropped when the helper returns, also when the scenario panics (a poisoned lock is
recovered, so one failing test does not fail the others with a poisoned-lock error).

## Bug-Fix Process

Follows `.claude/skills/fix-bug/SKILL.md`:

1. **Analysis:** done (the steps above). Hypothesis: a lost update of tracing's global maximum
   level between concurrent rebuilds of the callsite cache.
2. **Reproduction:** V1 (isolation, reproduced) and V2 (lib test binary loops).
3. **Regression-test boundary:** a unit test inside `src/bootstrap/logging.rs`, see below.
4. **Red evidence:** remove the lock from `with_exclusive_subscriber` (mutation, not staged), run the stress test
   repeatedly, record the failures, restore.
5. **Fix:** the lock.
6. **Green and recheck:** the stress test and the module's tests pass; the whole-binary loops of V2
   are rerun on the fixed build.

## Regression Test Strategy

The smallest maintained boundary is a unit test of `bootstrap::logging` that runs the module's own
scenario (`written_by` with levels `off`, `error` and `debug`) from several threads many times and
asserts that every `debug` record is written. The interleaving cannot be forced deterministically
from outside tracing, so the test is a stress test: red with high probability against the
the code without the lock (the rate is measured in the evidence), always green with the lock. Records of
the red and green runs go to `manual-verification-evidence.md`.

The stress test proves one direction only: two tests that both reload their level. The other one, a
reload against a subscriber without a level hint (`record.rs`, `app.rs`), is shown by the isolated
reproduction V5, together with reading that the only `with_default` call in `src/` is in the helper.
No test fails if one of those tests stops using the helper.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| --- | --- | --- | --- |
| T1 | DONE | Find the cause | Reproduction in isolation and source evidence (V1). |
| T2 | DONE | Add the stress regression test and prove it red | Red runs against the code without the lock, recorded. |
| T3 | DONE | Add the lock to every test that installs a subscriber | Stress test and module tests green. |
| T4 | DONE | Recheck the whole binary | Four parallel loops of 250 consecutive runs of the lib binary per feature set, default features and `--workspace --all-features`, 0 failures. |

## Commit Points

| Task | Coherent change set | Commit policy |
| --- | --- | --- |
| T2 | The stress test, written against the helper without the lock | Commit after focused validation. |
| T3 | The lock in the test helpers | Commit after the green run. |
| T4 | Evidence update | Commit after the loops. |

Sign every commit with GPG; Conventional Commit messages with the `logging` scope.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3303-flaky-logging-debug-record-test/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (spec-only PR)
- [x] GitHub issue created (#3303) and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation (PR 3304)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-15 18:56 UTC - Claude Code (Claude Sonnet 5.5) - Drafted the spec after reproducing the
  race in isolation. - `evidence/`, `manual-verification-evidence.md`
- 2026-12-15 19:11 UTC - Claude Code (Claude Sonnet 5.5) - Review round 1 of PR 3304: pinned the isolated
  reproduction to the lockfile's `tracing-core` 0.1.36 and reran it, made the lock switchable
  (`WITH_LOCK`), added the whole-binary procedure, and put every `with_default` of the module in
  the lock's scope. - `manual-verification-evidence.md`
- 2026-12-15 19:44 UTC - Claude Code (Claude Sonnet 5.5) - Made #2392 the parent EPIC (maintainer's
  decision in this session; the folder keeps its name, as the EPIC coordinator asked).

- 2026-12-15 21:48 UTC - Claude Code (Claude Sonnet 5.5) - Implemented: one process-wide lock in the module's test
  helpers, the stress regression test (red 30 of 30 without the lock), and 0 failures in 1000 runs
  of the lib binary per feature set. - `src/bootstrap/logging.rs`, `manual-verification-evidence.md`
- 2026-12-22 18:43 UTC - Claude Code (Claude Sonnet 5.6) - Review of PR 3309 (changes requested): the lock
  moved to a test-support helper used by every test of the lib binary that installs a subscriber,
  after reproducing the second direction of the race (V5). V3 and V4 were rerun on that code, and
  the loops are now described as a weak recheck. - `src/bootstrap/logging/test_support.rs`,
  `manual-verification-evidence.md`
- 2026-12-22 19:52 UTC - Claude Code (Claude Sonnet 5.6) - Second review of PR 3309 (approved, four
  documentation findings): stated which case each proof covers, corrected the explanation in V1,
  dated the runs and named the current place of the lock. - `manual-verification-evidence.md`
- 2026-12-23 08:56 UTC - Claude Code (Claude Sonnet 5.6) - After the rebase onto a
  newer `develop`, repeated V3 with the dependency versions now locked: red in 30 of 30 runs, alone
  and as the module. Status set to `in-progress`. - `manual-verification-evidence.md`
- 2026-12-25 12:51 UTC - Claude Code (Claude Sonnet 5.6) - PR 3309 merged and #3303 closed; spec archived to
  `docs/issues/closed/`. - `ISSUE.md`
- 2026-12-25 12:52 UTC - Task reviewer (Claude Sonnet 5.6) - Verified AC1 to AC3: the only
  `with_default` in `src/` is in the helper; `bootstrap::` (133 tests, then 20 more runs) and the lib
  binary (248 tests) pass; the red proof (AC2) and the 1000-run loops (AC3) were checked against
  the recorded evidence, not rerun. - `ISSUE.md`

## Acceptance Criteria

- [x] AC1: Every test of the lib test binary that installs a subscriber holds the lock for the
      whole scenario.
- [x] AC2: The stress regression test fails against the helper without the lock (recorded red) and
      passes with it.
- [x] AC3: The whole `torrust-tracker` lib test binary passes at least 1000 runs built with default
      features and at least 1000 runs built with `--workspace --all-features`, as four parallel loops
      of 250 consecutive runs per feature set. The number of runs and loops is recorded. These loops
      are a weak recheck, not the proof of the fix: at the rate measured before the fix (1 in 1600,
      V2) 1000 runs without the fix are all clean about 54% of the time (about 14% at 2 in 1000),
      and a 95% chance of seeing one failure needs about 4800 runs. The proof is the stress test
      (AC2) for two tests that reload their level, and V5 for a subscriber without a level hint.
- [x] `linter all` exits with code `0`
- [x] Manual verification scenarios are executed and documented in `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker --lib bootstrap::logging`
- pre-push checks

### Manual Verification Scenarios

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | --- | --- | --- | --- | --- |
| M1 | Race in isolation | copy `evidence/stress-repro-*.txt` to a new cargo project (`Cargo.toml`, `src/main.rs`), `cargo run --release --offline`, then `WITH_LOCK=1 cargo run --release --offline` | misses only without the lock | DONE | V1 |
| M2 | Lib binary loop before the fix | the loop procedure of V2, on the unfixed build, default features (the all-features rate before the fix is the one reported from PR 3289, not remeasured) | failing runs, all of this test | DONE | V2 |
| M3 | Lib binary loop after the fix | the same procedure on the fixed build, both feature sets, as four parallel loops of 250 runs each | 0 failing runs in at least 1000 per feature set | DONE | V4 |

### Acceptance Verification

| AC ID | Status | Evidence |
| --- | --- | --- |
| AC1 | DONE | `src/bootstrap/logging/test_support.rs` (`with_exclusive_subscriber`); no other `with_default` call is left in `src/` |
| AC2 | DONE | V3 |
| AC3 | DONE | V4 |

## Risks and Trade-offs

- The cause is in a dependency (tracing-core). Serializing the tests is a workaround of a test-only
  exposure; production runs one subscriber and is not affected. Reporting it upstream is a follow-up.
- The first version locked only the tests of `src/bootstrap/logging.rs`, on the assumption that a
  subscriber without a level hint cannot be harmed. That covered one direction only (review of
  PR 3309, V5): while a test's subscriber is the only one, its reload rebuilds the maximum without
  any lock, and can store its stale value after a test without a level hint installed its own.
- A new test that calls `with_default` directly is not covered; nothing enforces the helper.
- The stress test cannot force the interleaving; its red proof is statistical.

## Implementation Completion Review

- Retrospective: not created; the lessons are here. The plan locked only the tests of the module
  that failed, on an assumption about subscribers without a level hint that the isolated program did
  not test at a size able to show the failure. Review of PR 3309 found it, and V5 reproduced it.
  When a fix serializes access to process-global state, cover every user of the state in the test
  binary, and treat a run with no failure as evidence only if its size could have produced one.

## References

- Related issues: #2392 (EPIC), #3171 (where the failure was found)
- Related PRs: #3289

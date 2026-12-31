---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p1
epic: 2003
github-issue: 2972
spec-path: docs/issues/closed/2972-2003-fix-flaky-cli-tests-that-reject-pre-push-runs/ISSUE.md
branch: "2972-fix-clippy-allow-reasons-fixture"
related-pr: 3428
last-updated-utc: "2026-12-31 09:34"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
    - write-unit-test
    - run-pre-push-checks
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - .claude/skills/run-pre-push-checks/SKILL.md
    - .claude/skills/wait-for-pr-review/tool/tests/cli.rs
    - .claude/skills/wait-for-pr-review/tool/src/main.rs
    - contrib/dev-tools/checks/shipped-features-check/tests/cli.rs
    - contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs
    - contrib/dev-tools/checks/frontmatter-validator/tests/cli.rs
    - contrib/dev-tools/git/hooks/pre-push.sh
    - docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md
    - docs/issues/closed/2822-2003-wait-for-pr-review-gh-option/manual-verification-evidence.md
    - docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/evidence/m3-run-records.md
    - "issue #2003"
---

<!-- skill-link: create-issue -->

# Issue #2972 - Fix the flaky CLI tests that reject pre-push runs

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Make the CLI tests of the developer tools that have failed a pre-push run and passed on retry
deterministic. Four were reported (F1 to F4). The analysis of 2026-12-22 found that most of them are
symptoms of one shared fixture problem, so the goal covers every test that uses those fixtures. It
removes the causes H1 and H3, not every possible cause: see Out of Scope for the short time budgets.

## Background

The pre-push hook (`contrib/dev-tools/git/hooks/pre-push.sh`) runs the whole workspace test suite
(`cargo +stable test --tests --benches --examples --workspace --all-targets --all-features`). The
developer-tool crates are workspace members, so their CLI tests run in that step.

Several agent sessions reported that one of these tests failed in a pre-push run and passed when
it was run again. **Nobody has reproduced any of these failures in isolation, and the cause of
none of them is known.** Everything below that is called a hypothesis is a guess from reading the
test code. It is not a finding.

That paragraph describes 2026-12-03. The section "Analysis of 2026-12-22" below has what is known
since then.

Classification: `bug`, because a test that fails without a change in the code is broken behaviour
of the test suite.

### What happens

1. A contributor or an agent runs `git push`. The pre-push hook starts the test step, which takes
   several minutes and loads the machine.
2. One CLI test of a developer tool fails. The branch does not touch that tool.
3. The hook rejects the push.
4. The same test passes when it is run alone or when the push is repeated.

This violates the expectation that the pre-push gate fails only when the pushed code is wrong. The
impact is on contributors only: no shipped behaviour is wrong. Each failure costs several minutes
and a retry. A gate that fails at random also teaches contributors and agents to retry without
reading the failure.

### The four reported tests

Paths and test names were checked on `develop` at `939c3dd79`.

| ID  | Test                                                                                                                                                        | Reports                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| F1  | `.claude/skills/wait-for-pr-review/tool/tests/cli.rs`, `it_should_stop_on_sigterm_during_the_lookup_without_running_another_command`                         | The #2866 session reported that it rejected one pre-push run on the close-out PR #2892 (2026-11-16), and that it failed again and passed on retry (final report, 2026-11-17). That session estimated about 1 failure in 3 runs under load. The estimate is the session's, not a measurement.                                                                                                                                                 |
| F2  | `contrib/dev-tools/checks/shipped-features-check/tests/cli.rs`, `it_should_report_a_runtime_error_when_the_shipped_package_is_not_in_the_cargo_tree_output` | The same two reports of the #2866 session.                                                                                                                                                                                                                                                                                                                                                                                                  |
| F3  | A `wait-for-pr-review` CLI test named only as "gh_identity"                                                                                                 | The #2904 session named it at its close-out (2026-12-02) as a flaky pre-push test. The test is not identified: see below.                                                                                                                                                                                                                                                                                                                  |
| F4  | `contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs`, `it_should_accept_supported_documented_attribute_shapes`                                      | Recorded in the tree: on 2026-11-19 it rejected a push of a documentation-only branch of #2904. `git init` of the test fixture reported "File exists". `cargo test -p clippy-allow-reasons --test cli` then passed (10 of 10). See `docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/evidence/m3-run-records.md` and `docs/pr-reviews/pr-2963-review/PR-REVIEW.md`. The #2904 session named the package again on 2026-12-02. |

What the tree records and what it does not:

- The audit record `docs/pr-reviews/pr-2892-review/PR-REVIEW.md` records one push "rejected by a
  test that failed in the pre-push run and passed when rerun" (2026-11-16). It does not name the
  test. The names of F1 and F2 come from the session's report, which is not in the tree.
- The two close-out reports of 2026-12-02 are not in the tree. The folder
  `docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/` does not contain the text
  `gh_identity`.
- **F3 is not identified.** In `tests/cli.rs` of `wait-for-pr-review`, one test has `gh_identity`
  in its name: `it_should_report_the_command_in_wait_started_and_the_login_in_gh_identity`. Four
  other places also assert the `gh_identity` record: two kind-sequence tests,
  `it_should_report_a_null_login_when_the_lookup_fails_and_still_print_the_result`, and the helper
  `start_and_wait_until_running`, which four signal tests use. The first task for F3 is to find out
  which test failed.

### The EPIC finding this specification now owns

The EPIC specification, section "Findings Without an Owning Subissue", records a finding with the
register label `clippy-allow-reasons-cli-test-flake` (OPEN): one test of
`contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs` failed once with `Git command failed`
on a fork mirror of `develop` and passed unchanged elsewhere. That report does not name the test.

**This specification is now the owner of that finding.** F4 covers it. The finding proposes two
changes so that the failure explains itself:

- include the `git` command and its stderr in the assertion message;
- fail loudly when the temporary root of the fixture already exists.

Both are in scope here as part of F4.

### What the test code shows

These are facts read from the code on `develop` at `939c3dd79`. They are not causes.

- F1, F2 and every F3 candidate use the same mechanism: the test writes a `/bin/sh` script to a new
  temporary directory, makes it executable, and runs it at once through the tool under test. In
  `wait-for-pr-review` the script is the fake `gh` (`Sandbox::with_pull`). In
  `shipped-features-check` it is `fake-cargo`, passed through the `CARGO` environment variable.
- Cargo runs the tests of one test binary in parallel threads, and every one of these tests starts
  child processes.
- #2822 already recorded a flaky fake-`gh` scenario in the same file. Its evidence says that in
  seven full runs of `cargo test --test cli` "one run had one failing scenario (a new one, whose
  fake command failed to start)"
  (`docs/issues/closed/2822-2003-wait-for-pr-review-gh-option/manual-verification-evidence.md`).
  #2822 left it to "a separate issue". No such issue was found; this one takes it for the tests
  named here.
- F1 waits a fixed 500 ms after the `wait_started` record and then sends `SIGTERM`. It asserts
  that the fake served no pull request call and no `auth status` call. In `main.rs` the identity
  lookup runs before the `auth status` check.
- F4: `FixtureRepository::new` names its root
  `clippy-allow-reasons-<process id>-<nanosecond timestamp>` under `std::env::temp_dir()`. All
  tests of the binary share the process id, so only the timestamp keeps the names apart. It then
  calls `fs::create_dir_all`, which succeeds when the directory already exists. The `git` helper
  asserts only `"Git command failed"`: it prints neither the command nor its stderr.
- `pre-push.sh` does not set `TMPDIR`. The #2904 record says the F4 fixture was in `.tmp`, so that
  session ran with a temporary directory inside the workspace.

### Hypotheses to check

- H1 (F1, F2, F3): the script sometimes cannot be started because another test thread forks a
  child while the script file is still open for writing, and the kernel refuses to execute a file
  that is open for writing ("Text file busy"). This matches "whose fake command failed to start" in
  the #2822 evidence, but nobody has captured the error text.
- H2 (F1): when the lookup ends early for any reason (for example H1), the poller goes on to
  `auth status` within the 500 ms sleep, and the assertion on `auth status` fails. The fixed sleep
  may also be too short or too long under load.
- H3 (F4): two fixtures get the same root name, or a root is left over from an earlier run, and
  two `git init` calls meet in one directory.

### Analysis of 2026-12-22

The reproduction attempts, the probe sources and the environment are in
[`manual-verification-evidence.md`](manual-verification-evidence.md).

The code facts above were compared with `develop` at `6c4ab494d` and still hold. Two facts were
missing: the identity lookup of the poller is bounded by `min(10 s, --timeout-seconds / 4)`, which is
10 seconds in F1; and the poller installs its signal handlers before it writes `wait_started`, so F1
cannot fail because the signal came before the handler.

**Recorded failures.** The pre-push hook writes one log per step, outside the tree. The logs still
present on the maintainer's machine hold ten failures of these test files. "WPR" is
`wait-for-pr-review`.

| Log time (UTC)   | Tool                     | Test                                                                                                   | Assertion output                                   |
| ---------------- | ------------------------ | ------------------------------------------------------------------------------------------------------ | -------------------------------------------------- |
| 2026-11-26 16:02 | WPR                      | `it_should_report_a_null_login_when_the_lookup_fails_and_still_print_the_result`                       | exit code `Some(1)`, expected `Some(0)`            |
| 2026-12-02 17:56 | WPR                      | `it_should_end_a_stalled_lookup_at_its_own_bound_and_still_print_the_result`                           | exit code `Some(1)`, expected `Some(0)`            |
| 2026-12-10 12:41 | `clippy-allow-reasons`   | F4                                                                                                     | `Git command failed`; `git` error quoted below     |
| 2026-12-11 12:40 | WPR                      | `it_should_leave_stdout_empty_and_exit_one_when_an_api_request_fails`                                  | kind `gh_unavailable`, expected `gh_api_error`     |
| 2026-12-11 17:54 | `shipped-features-check` | F2                                                                                                     | the `runtime_error` message does not name `b`      |
| 2026-12-14 11:03 | WPR                      | `it_should_report_the_command_in_wait_started_and_the_login_in_gh_identity` (F3)                       | `gh_login` is `Null`, expected `"some-account"`    |
| 2026-12-14 18:24 | WPR                      | `it_should_report_an_already_merged_pull_request_immediately`                                          | exit code `Some(1)`, expected `Some(0)`            |
| 2026-12-15 18:56 | WPR                      | `it_should_report_a_reviewer_no_list_names_and_skip_the_authors_own_review_when_no_reviewer_is_given`  | exit code `Some(1)`, expected `Some(0)`            |
| 2026-12-16 12:11 | WPR                      | `it_should_leave_stdout_empty_and_exit_one_when_an_api_request_fails`                                  | kind `gh_unavailable`, expected `gh_api_error`     |
| 2026-12-22 17:26 | WPR                      | `it_should_run_to_a_result_when_the_timeout_is_the_maximum`                                            | exit code `Some(1)`, expected `Some(0)`            |

**F3 is identified** as
`it_should_report_the_command_in_wait_started_and_the_login_in_gh_identity`. It is the only test with
`gh_identity` in its name, and the log of 2026-12-14 shows it failing in a pre-push run. That this is
also the failure reported on 2026-12-02 is likely, not proved: that log is gone. The report was
written by 12:38 UTC that day, so the 17:56 row of the same day, a test that also checks the identity
record, is a different failure. That time is the last activity of the reporting session, read on
2026-12-15 in the session list on the maintainer's machine; it cannot be checked from the repository.
The report may still have meant another test that checks the record. All of them use the same fixture,
so the plan does not depend on it.

**H1 is the cause of F1, F2 and F3.** The loops of 2026-12-25 show it for each of them (sections R8 to R10 of
the evidence).

- Two rows have the kind `gh_unavailable`. The poller reports it when it cannot start the command, and
  also when waiting for a started command fails (`wait_for` in `gh.rs`).
- 30 rounds of the WPR `cli` test binary on 2026-12-15 had one failing round:
  `it_should_kill_a_hung_gh_call_at_the_deadline_without_a_signal_and_exit_one_before_the_baseline`
  got `gh_unavailable`, expected `deadline_exceeded`. In 75 more rounds on 2026-12-22, F3 itself failed
  once, with the assertion output of the table, and another test got `gh_unavailable`.
- F2 failed in 1 of 471 rounds of its test binary on 2026-12-22, with the assertion of the table.
- A probe that is a simplified version of the fixtures (32 threads write a script, make it executable
  and start it) failed in 602 to 711 of 6,400 starts with `Text file busy (os error 26)`. With a
  symbolic link to one existing script, or with a process-wide lock around "write" and "start", 0 of
  19,200 starts failed.
- `Text file busy` was recorded in the real poller tests on 2026-12-23, in two of 13 rounds with the
  temporary patch. In both, another test than F1 or F3 failed (section R6 of the evidence).
- On 2026-12-25, with the reports of T18 and the temporary patch, F1 failed 6 times, F2 16 times and F3 twice,
  each time in a round with a recorded `Text file busy`. The report of the failed test itself shows that error in
  5, 16 and 1 of them. In the other F3 failure, the recorded lookup error names the directory of that test.
- The recorded pre-push failures themselves do not single out H1: exit code `1` is returned for every failure
  that ends the poller, a null login follows any failed lookup, and the F2 message also fits a failed
  `cargo tree`. They have the same assertions as the failures of the loops.

The mechanism: while one test thread has the script open for writing, another thread forks a child.
The child holds a copy of the open file until it executes its own program. If the script is started in
that time, the kernel refuses with "Text file busy".

**H3 is the cause of F4**, in its first form (two fixtures with one name). The log of 2026-12-10 has
the error of `git`:

```text
fatal: cannot copy '/usr/share/git-core/templates/description' to '/tmp/clippy-allow-reasons-<process id>-1796906492355090730/.git/description': File exists
```

- The test binary was repeated without any change: 3 of 2,149 rounds failed, two of them with the
  `git` error "File exists" on such a folder, and in the third two tests failed together. In a second
  run 1 of 2,037 rounds failed, with the same kind of error, and in a third 0 of 1,845.
- Two `git init` started together in one new folder print the same errors. `git init` on a leftover
  repository succeeds, so a leftover folder does not explain the failure.
- Seven of the ten tests create a folder with this name pattern. One uses the prefix `-no-git-` and
  two create no folder. Threads that read the clock at the same time can get the same nanosecond. The
  rate measured for that in a probe is much lower than the rate of the real failures, so it must not
  be used to choose the number of rounds of T15.

**One more fixture has the H1 pattern.** `commit_through_the_validator_hook` in
`contrib/dev-tools/checks/frontmatter-validator/tests/cli.rs` writes a Git hook, makes it executable
and lets `git commit` start it at once. No failure of it is recorded.

## Scope

### In Scope

- Find out which test F3 is (done, see the analysis above).
- Reproduce each of F1 to F4 and record the failure output.
- Find and fix the cause of each, in the test or in the tool, following the `fix-bug` skill.
- For F4, the two changes the EPIC finding proposes (see above).
- Every test that uses the fake `gh` of `wait-for-pr-review`, because the fix is in the fixture they
  share.
- The hook fixture of `frontmatter-validator`, because it has the same cause.
- A check, after the fixes, that the same reproduction no longer fails.

### Out of Scope

- Tests that fail because a loaded machine does not reach a point within a short budget. Five poller
  tests expect a result within 2, 3 or 8 seconds: only the listed logins, resume from a cursor, plain
  timeout, hung call after the baseline, and stalled lookup. The fixture change does not remove that
  cause, so a later failure of that kind does not count against this fix. The output of T18 tells
  the two apart: the calls that the fake received show whether it started.
- Other flaky tests, unless the same cause explains them. If one cause is shared (for example H1),
  the fix covers every test that uses the shared fixture.
- Changing what the pre-push hook runs, or adding a retry to it.
- Changing the behaviour of the tools, unless a tool defect is the cause.
- The tracker's own integration tests and their shared resources: those belong to EPIC #2392.

## Architectural Decisions

- Related ADRs: none known.
- ADRs to create: `None known`.

### Decisions

The maintainer decided D1 to D5 on 2026-12-22, in the implementation session: he accepted each
recommendation. The options are kept for the record. These points were added after his answer. They
are proposed here, and merging this specification accepts them:

- The hook fixture of `frontmatter-validator` is in scope.
- AC4 asks for a clear failure report of all four tests, not only of the ones that cannot be
  reproduced (D2).
- D5 has a limit of 5 seconds and new reasons, and it applies also when `Text file busy` is never seen
  in a real test. The choice itself, an event with a deadline, is the one he accepted.
- The loops use the load that reproduced F2, F3 and F4 (the test binaries of three packages at the same
  time), not the workspace test run that option A of D1 names. Their length is set by the failures to
  expect (see "Regression Test Strategy").
- If the cause of F2 or F3 cannot be shown by a failure of that test itself, it stays open, because it is
  reproduced and D2 is only about failures that are not. The same holds for F1 if it fails again before the fix.
- The poller keeps dropping the error of a failed login lookup, so AC4 asks F1 and F3 to show the calls
  that the fake received instead of that error. The loops read the error through a temporary edit.

| ID  | Decision                                                                                          |
| --- | ------------------------------------------------------------------------------------------------- |
| D1  | Option A, and option B only if A does not show the failure.                                       |
| D2  | Option A.                                                                                         |
| D3  | Option B: one pull request for H1 (F1, F2, F3), then one for F4.                                   |
| D4  | Option A: executable scripts in the tree, reached through a symbolic link.                        |
| D5  | Option B: F1 waits for an event (the fake has logged `api user`), not for a fixed time.           |

**D1. How to reproduce.**

- Option A: repeat the one test binary in a loop (`cargo test -p <package> --test cli`) while a
  full workspace test run loads the machine.
- Option B: repeat the test step of the pre-push hook itself.
- Recommendation: A first, because one round is short. Use B when A does not show the failure,
  because B is the condition in which the failures were seen. The number of rounds is not fixed
  here; the implementer records the number used and the number that failed.

**D2. What to do when a failure cannot be reproduced.**

- Option A: record the attempt as infeasible (commands, number of rounds, blocking constraint), as
  the `fix-bug` skill asks, make the test report its own failure clearly (the command and the error
  text), and close that item. A later failure then explains itself.
- Option B: keep the issue open until the failure is seen again.
- Recommendation: A.

**D3. One pull request or several.**

- Option A: one pull request for all four.
- Option B: one pull request for each independent cause.
- Recommendation: B. The four items are independent unless H1 is true, and a small pull request is
  easier to review. If H1 explains F1, F2 and F3, they share one pull request.

**D4. How to remove the cause H1.**

- Option A: keep the fake `gh` and the fake `cargo` in the tree as executable files. A test links to
  the file from its temporary directory, so the fake still finds its data next to `$0`. No test
  process ever has the script open for writing, so the cause is gone. A comment at the fixture says
  why a test must not write a script and start it. The same is done for the `frontmatter-validator`
  hook if its content, which names the built binary, can be made constant (for example by an
  environment variable); if not, the design review of T19 chooses for it.
- Option B: a process-wide lock around writing a script and starting a process. It works in the
  probe, but every later start of a process in the test binary must take the lock too, and nothing
  reports a forgotten one.
- Rejected: starting the command again after "Text file busy". In the tool it would change shipped
  behaviour for a test problem; in the tests it is the retry that AC6 forbids.
- Recommendation: A.

**D5. The fixed 500 ms wait of F1.**

- Option A: keep it.
- Option B: wait until the `calls` file of the fake contains `api user`, with a deadline of at most 5
  seconds.
- Recommendation: B. An early signal is harmless, because the handlers are installed before
  `wait_started`. The reasons are others: the test then proves that it covers the lookup, and it fails
  with a clear message when the fake never starts. The risk is a late signal: the lookup ends by itself
  after 10 seconds and the poller goes on to `auth status`. The `calls` file shows that the lookup has
  started, not that it is still running, so the deadline must stay well below those 10 seconds.

## Design and Ownership Review

The work touches test fixtures that own child processes and temporary directories. Before a
fixture is changed, the implementer writes down for it:

- who creates the script or the directory, who starts the child, and who removes them;
- that no child outlives its test, also when the test fails;
- the deadline that bounds every wait (today F1 uses a fixed 500 ms sleep and the poller's own
  `--timeout-seconds`); and
- a design-review checkpoint after the first fixed test, before the same change is applied to the
  other tests that share the fixture.

No private type is prescribed here.

## Bug-Fix Process

Follow `.claude/skills/fix-bug/SKILL.md` for each of F1 to F4, in this order:

1. Analysis and local hypothesis (H1 to H3 above are starting points).
2. Reproduction against the real test binary, recorded in issue-local
   `manual-verification-evidence.md` with the command, the toolchain, the number of rounds and the
   failure output. Reproduction outcome on 2026-12-22: F2, F3 and F4 **reproduced**; F1 **trigger
   only** (the fake command failed to start in another test of the binary). The reason of the F2 and
   F3 failures is not shown yet, so T3, T6 and T9 repeat the attempts once the tests print the error
   of the tool (T18) and the temporary edit records the error that the poller drops.
3. Regression-test boundary (see below).
4. Red evidence: the recorded failing rounds before the fix.
5. The fix.
6. Green evidence and the like-for-like recheck: the same loop, the same load, after the fix, with
   the number of rounds that "Regression Test Strategy" asks for.

## Regression Test Strategy

The flaky test is itself the maintained test. The red evidence is the failure rate of the
reproduction loop before the fix; the green evidence is the same loop after the fix with no
failure. A loop cannot prove that a rare failure is gone, so the evidence must also name the cause and
show why the fix removes it.

The loop after the fix must be long enough that the earlier rate would give seven failures. If the fix
does nothing, such a loop still passes about 1 time in 1,100. With the rates of 2026-12-22:

| Test binary              | Failed rounds so far | Rounds after the fix |
| ------------------------ | -------------------- | -------------------- |
| `wait-for-pr-review`     | F3: 1 of 105         | 740 (F1 and F3)      |
| `shipped-features-check` | F2: 1 of 471         | 3,300                |
| `clippy-allow-reasons`   | 4 of 6,031           | 10,600               |

At the recorded pace these take from about 10 minutes to about an hour. The rates of F2 and F3 rest on
one failure each and can be far off. For that reason the loops before the fix (T3, T6 and T9) also run
to the numbers of this table, in every case, also when `Text file busy` appears early; one run covers
the three tasks. The numbers for the loop after the fix are then calculated again from all recorded
rounds before the fix, and written down before that loop starts. F1 has no rate of its own; it shares the binary, the
fixture and the loop of F3. These numbers were calculated on 2026-12-25 and are in section R10 of the evidence:
5,400 rounds of `shipped-features-check` and 5,400 of `wait-for-pr-review`.

When the cause is at a seam that a unit test can reach (for example the helper that creates a
fixture root, or the helper that writes and starts a script), add a deterministic unit test at that
seam and show it red before the fix. When no deterministic test is practical, record why.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Strategy: independent work streams, one for each test, because the four items do not depend on
each other unless H1 is true. Each stream follows the `fix-bug` order.

| ID  | Status | Task                                                    | Notes / Expected Output                                                                                                                                                                         |
| --- | ------ | ------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Decide D1 to D5 with the maintainer                       | The five decisions are recorded in this specification.                                                                                                                                          |
| T2  | DONE   | F3: find out which test "gh_identity" is                | The test name, with its source (the session's report or a new failing run), is recorded here. If it cannot be found, F3 is closed as not identified and the reason is recorded.                 |
| T3  | DONE   | F1: reproduce the `SIGTERM` lookup test failure         | Command, rounds, failures and the failure output in `manual-verification-evidence.md`, or the infeasibility record.                                                                             |
| T4  | DONE   | F1: design review of the fix                            | The cause is named. The fix is compared with at least one alternative. The ownership points of the Design and Ownership Review are written down.                                                |
| T5  | DONE   | F1: fix and recheck                                     | The loop of T3 runs again with no failure. Evidence recorded.                                                                                                                                   |
| T6  | DONE   | F2: reproduce the `shipped-features-check` test failure | As T3.                                                                                                                                                                                          |
| T7  | DONE   | F2: design review of the fix                            | As T4. Says whether the cause is the same as F1's.                                                                                                                                              |
| T8  | DONE   | F2: fix and recheck                                     | As T5, with the loop of T6.                                                                                                                                                                     |
| T9  | DONE   | F3: reproduce the failure of the test found in T2       | As T3. Depends on T2.                                                                                                                                                                           |
| T10 | DONE   | F3: design review of the fix                            | As T4. Says whether the cause is the same as F1's.                                                                                                                                              |
| T11 | DONE   | F3: fix and recheck                                     | As T5, with the loop of T9.                                                                                                                                                                     |
| T12 | DONE   | F4: reproduce the `clippy-allow-reasons` test failure   | Section R1 of the evidence file: `evidence/loop.sh`, 4 failures in 6,031 rounds, with the `git` error text.                                                                                                                                                |
| T13 | DONE | F4: make the fixture failure explain itself             | The `git` helper's assertion message has the command and its stderr. Creating a fixture root that already exists fails with a message that names the path. A test shows each message.           |
| T14 | DONE   | F4: design review of the fix                            | As T4. Compares a unique root from the `tempfile` crate (as the two other test files use) with keeping the hand-made name.                                                                      |
| T15 | DONE | F4: fix and recheck                                     | As T5, with the loop of T12: `evidence/loop.sh`, the same three packages, with the rounds of "Regression Test Strategy".                                                                                                                                                                    |
| T16 | DONE   | Update the EPIC record                                  | The EPIC finding `clippy-allow-reasons-cli-test-flake` names #2972 as its owner and its register row is updated when F4 is done.                                                                |
| T17 | DONE | Final verification                                      | `linter all` exits `0`. The pre-push hook passes. These checks are done for each of the two pull requests, after its last loop and before it is opened: its branch changes nothing under `.claude/skills/wait-for-pr-review/tool/src`, so the temporary patch is not in it. Acceptance criteria reviewed.                                                                                                                 |
| T18 | DONE   | Print the tool's diagnostics when an affected test fails | Runs first, before T3. The tests of `wait-for-pr-review` and `shipped-features-check` that use a fake command show the command, everything the tool printed and, for the poller, the calls that the fake received (AC4).                                       |
| T19 | DONE   | Hook fixture of `frontmatter-validator`                 | Runs with T5, T8 and T11. The fixture no longer writes a script and starts it (D4), or the evidence says why it is safe.                                                                       |

With decision D3, T18, T3 to T11 and T19 are one work stream and one pull request, in this order:

1. T18: make the affected tests print the diagnostics of the tool when they fail. This is a commit
   of its own, before any fix, so the reproduction rounds show the error text.
2. Apply `evidence/lookup-error.patch` to the working tree. T18 cannot show why the lookup of F1 and F3
   failed, because the poller drops that error. With the patch, the poller appends it to the file that
   `LOOKUP_ERROR_LOG` names, and its records stay the same. `evidence/loop.sh` sets that variable and
   keeps the errors of each failed round.
3. Run the reproduction loops (T3, T6, T9). They must show `Text file busy` in a real test. If they
   show another cause, stop and correct this specification.
4. If F1, F2 or F3 still lacks the evidence that the paragraph below asks for, repeat the test step of
   the pre-push hook 20 times (option B of D1), before any fixture is changed: after the fix that
   failure cannot appear any more. The patch is still applied, and each repetition has
   `LOOKUP_ERROR_LOG` set to the absolute path of a new file.
5. Remove the patch, then commit the evidence. The patch is never in the working tree when something is
   committed.
6. Do one design review (T4, T7, T10) and one fix of the fixtures (T5, T8, T11, T19), with D5.
7. Before the fix is committed, apply the patch again, run the same loops, and remove the patch.

D5 is applied to F1 in every case, because its reasons do not depend on H1. Once `Text file busy` is
seen in any real test, D4 is applied to every fixture with the pattern, because the pattern then is a
known cause of failures. That alone does not show the cause of F2 or F3: each of them needs a failure of
its own, in the loops or the hook repetitions before the fix, whose output or recorded lookup error is
`Text file busy`. F1 was not reproduced when this was written, and until it was, such
a failure of any test that uses its fixture would have been enough. If F1 fails again before the fix, it needs a
failure of its own, as F2 and F3 do. It did fail again on 2026-12-25 (section R8 of the evidence).

T13 to T16 are the second pull request. Its loops (M4) also run with the patch, so points 5 and 7 hold for
it too. T17 is done in both pull requests. T12 is done and is committed with this specification.

Two outcomes that this plan allows change the tasks of an item:

- **The cause is not shown.** This outcome is decided for each of F1, F2 and F3 on its own. It begins
  only after the loops of T3, T6 and T9 had the number of rounds in the table of "Regression Test
  Strategy", and the 20 repetitions of the pre-push test step (point 4 above) followed, all without the
  evidence that the paragraph above asks for and without another cause. If F1 did not fail again before
  the fix, it follows decision D2, option A: the infeasibility record says what was tried, T18 has
  already delivered the clear failure report of AC4, and the item is closed. F2 and F3 are reproduced,
  and so is F1 if it failed again before the fix, so D2 does not cover them: the task of the item (T5,
  T8 or T11) is `BLOCKED`, also when D4 or D5 is already applied to its test, this issue stays open,
  and the maintainer decides how to go on. If no real test showed `Text file busy`, D4 is not applied:
  T5 then changes only the wait (D5), and T19 is `BLOCKED` too.
- **F3 is not identified** (T2). T9, T10 and T11 are dropped and marked not applicable with the
  reason of T2, and M3 is not run.

Test changes use the `write-unit-test` skill. After each test change passes focused validation, a
recorded design review (prose-first Arrange-Act-Assert) is done before the next test-producing
task. The work stops for maintainer review after the final test increment, before final
verification, commit and pull request.

## Commit Points

| Task          | Coherent change set                                      | Commit policy                                        |
| ------------- | -------------------------------------------------------- | ---------------------------------------------------- |
| T1, T2        | The decisions and the identified test in this spec       | Commit after the maintainer's answer.                |
| T3, T6, T9, T12 | The reproduction evidence of one test                  | One commit for each test, before its fix. T12 is in the specification-only change. |
| T18           | The diagnostics that the affected tests print on failure | Commit before T3, after focused validation.          |
| T5, T8, T11   | The fixture fix of F1, F2 and F3 and its green evidence  | One commit for each tool, after focused validation and required review. |
| T19           | The hook fixture of `frontmatter-validator`              | Commit after focused validation and required review. |
| T13           | The self-explaining failure messages of the F4 fixture   | Commit after focused validation and required review. |
| T15           | The fix of F4 and its green evidence                     | Commit after focused validation and required review. |
| T16           | The EPIC record                                          | Commit after focused validation.                     |

A design review that changes no file is recorded in the evidence of its task, without an empty
commit. Every commit uses a Conventional Commit message with the narrow scope and is signed with
GPG.

## Progress Tracking

### Workflow Checkpoints

- [ ] Folder-style spec drafted in `docs/issues/drafts/{short-description}/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-03 13:27 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Specification written after the GitHub issue, which was filed on 2026-11-19 without one, to synchronize the repository with GitHub. Not yet reviewed by the maintainer. Claims checked on `develop` at `939c3dd79`.
- 2026-12-22 18:17 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Compared the specification with `develop` at `6c4ab494d` and added the analysis: ten recorded failures, F3 identified, H1 and H3 supported by probes. The maintainer accepted the recommendations D1 to D5 on 2026-12-22 in the session. Scope now covers every test that shares the H1 fixtures and the hook fixture of `frontmatter-validator` (a proposal, not part of his answer); AC4 widened, AC8 and AC9 added. T1 and T2 are done. No test or tool is changed yet.
- 2026-12-22 19:01 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Processed the review of `da2ce7` on PR #3332. Added `manual-verification-evidence.md` with the probe sources; F4 is reproduced in the unchanged test binary. Corrected what the recorded failures prove for H1, the reason and the deadline of D5, and the plan (T18, T19, commit points). Named the short time budgets as a cause that this issue does not remove.
- 2026-12-22 20:21 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Processed the second review of `da2ce7` on PR #3332. Kept the reproduction loop as `evidence/loop.sh` and ran it: F4 failed again and F3 failed for the first time in a loop. T12 is done. The loop after a fix now needs three times the rounds. D5 applies in every case, and the points added after the maintainer's answer are listed under "Decisions".
- 2026-12-22 20:59 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Processed the third review of `da2ce7` on PR #3332 and rebased on `develop`. `evidence/loop.sh` now counts only failed tests; in the run that checked it, F2 failed for the first time in a loop, so F2, F3 and F4 are reproduced. The length of each loop follows from its failure rate, "The cause is not shown" has a minimum effort and no longer closes F2 and F3, and M1 to M4 use one loop.
- 2026-12-22 21:27 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Processed the fourth review of `da2ce7` on PR #3332: the loops before the fix also run to the full length, and `evidence/loop.sh` counts a failed round only with the result line of the test harness.
- 2026-12-23 09:17 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Rebased PR #3332 on `develop` and processed the review of `greptile-apps[bot]`: `evidence/loop.sh` keeps the full output of each failed round, and `evidence/lookup-error.patch`, a temporary edit for the loops, records the lookup error that the poller drops, without which the cause of F1 and F3 could not be shown. AC4 and T18 say what F1 and F3 report instead. No test or tool is changed yet.
- 2026-12-23 09:20 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Processed the review of `coderabbitai[bot]` on PR #3332: F2 and F3 each need a failure of their own to show their cause, and `evidence/start_probe.rs` accepts a relative directory. Correction to the entry of 2026-12-22 20:21 UTC: in that run another test of `clippy-allow-reasons` failed with the same kind of error, not F4. F4 itself failed in two rounds, both in the run of 18:53 UTC.
- 2026-12-23 10:28 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Processed the fifth review of `da2ce7` on PR #3332; the maintainer asked for this sixth round of fixes in the session. The pre-push repetitions come before the fixture change, the patch is removed before every commit and T17 checks that, and `evidence/loop.sh` keeps the lookup errors of each failed round. The run that checked the script recorded `Text file busy` in two failed rounds of the real poller tests, but not for F2 or F3.
- 2026-12-23 16:28 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Processed the second review of `coderabbitai[bot]` and the sixth of `da2ce7` on PR #3332; the maintainer asked for this seventh round of fixes in the session. F1 stays open like F2 and F3 if it fails before the fix and its cause is not shown, T17 checks both pull requests for the patch, and `evidence/loop.sh` stops the poller loop when the patch is missing. Section R6 of the evidence no longer gives the recorded lookup error as the reason of the two failed tests. No test or tool is changed yet.
- 2026-12-25 12:50 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - The specification was merged with PR #3332 on 2026-12-23, and the maintainer said to start the implementation in the session ("Start now"). The first pull request begins with the two findings that were left for it: the loop checks for the patch after every round, and one condition, "F1 fails again before the fix", is used in every place.
- 2026-12-25 12:56 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - T18 is done: a failing test that uses a fake command prints the command, its output and, for the poller, the calls that the fake received. The reports are shown in section R7 of the evidence with a fake that is held open on purpose. No fixture is fixed yet.
- 2026-12-25 14:15 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - T3, T6 and T9 are done. F1, F2 and F3 each failed in the loops before the fix with `Text file busy`, so H1 is shown for all three and the pre-push repetitions are not needed. F3 needed a second run with four loops of the poller tests. The lengths of the loops after the fix are recorded. No fixture is fixed yet.
- 2026-12-25 16:14 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - The design review (T4, T7, T10) is recorded, and the fixtures of T5, T8, T11 and T19 are changed. The loops after the fix had no failure in 11,583 rounds of `shipped-features-check` and 6,490 of `wait-for-pr-review`. T5, T8, T11 and T19 stay open until the maintainer has reviewed the test changes.
- 2026-12-25 19:46 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - The maintainer reviewed the test changes and approved them for commit and pull request on 2026-12-25 in the session. T5, T8, T11 and T19 are done.
- 2026-12-25 19:51 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Final verification of the first pull request: `linter all` and the pre-push hook pass, M1 to M3 are done, and the branch changes nothing under `.claude/skills/wait-for-pr-review/tool/src`. T17 and M6 stay open for the second pull request.
- 2026-12-25 19:54 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Opened PR #3372, the first implementation pull request (F1, F2, F3 and the hook fixture). The second one (F4) follows after its merge.
- 2026-12-28 08:30 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Processed the reviews of `coderabbitai[bot]` and `da2ce7` on PR #3372. This corrects the entry of 2026-12-25 14:15 UTC: the report of one of the six F1 failures does not show `Text file busy` itself; the patch recorded the error in that round (section R8). The fake `gh` no longer leaves a `sleep` behind when it is killed, and section R12 says what the loops after the fix do not show about the lookup errors and the load.
- 2026-12-28 11:43 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - The maintainer said on 2026-12-28 in the session to fix the new findings of `coderabbitai[bot]` on PR #3372. The poller tests no longer have a `PATH` with a real `gh` in it, and the poller loops ran again on the final fixture: 5,865 rounds, no failure (section R13).
- 2026-12-28 19:07 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - PR #3372 was merged on 2026-12-28, and the maintainer said to start the second pull request in the session ("Start PR 2"). A failed fixture of `clippy-allow-reasons` now says what failed (T13), the design review is recorded (T14), and each fixture has its own folder from `tempfile` (T15). The loop after the fix had no failure in 24,725 rounds. T13 and T15 stay open until the maintainer has reviewed the test changes.
- 2026-12-29 13:30 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - The maintainer reviewed the test changes of F4 and approved them and the opening of the second pull request on 2026-12-29 in the session ("Approve, open PR 2"). T13 and T15 are done. The branch was rebased on `develop`, and `linter all`, `cargo machete --with-metadata` and the pre-push hook pass on it, so M6 is done (section V6). T17 stays open for the review of the acceptance criteria.
- 2026-12-29 13:36 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Opened PR #3428, the second and last implementation pull request (F4).
- 2026-12-30 17:40 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - PR #3428 was merged on 2026-12-30 at 17:39 UTC, which closed the GitHub issue. The macOS build job of its last head got no runner; that job does not compile tests. The implementation retrospective is written. The acceptance criteria wait for the independent review.
- 2026-12-30 17:47 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - The first acceptance review failed on AC4 (`agent-replies/task-reviewer-pr3428-r1.json`): the tests of `clippy-allow-reasons` reported a failed `git` command, but not a failed run of the validator. Every assertion about a run now shows the command, the exit status and the output (section R17), and the evidence names four failed rounds whose logs do not have `File exists`. A second review follows.
- 2026-12-30 17:57 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - The second acceptance review passed (`agent-replies/task-reviewer-pr3428-r2.json`). The specification moved to `docs/issues/closed/`.
- 2026-12-30 18:53 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - The maintainer reviewed the test change for AC4 and approved it and the opening of the close-out pull request on 2026-12-30 in the session ("Approve, open the PR").
- 2026-12-31 09:34 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #2972 session) - Two entries in one. Correction to a reviewer reply: `agent-replies/task-reviewer-pr3428-r2.json`, created on 2026-12-30 at 17:55 UTC, says that this log has no entry for the first acceptance review, its failure and the fix. The entry of 17:47 UTC was already there: the commit `docs(issues): [#2972] record the first acceptance review` was made at 17:47:26 UTC. The test change and section R17, which that entry describes as present, came in the next commit, at 17:48:28 UTC. Late entry: after the approval of 18:53 UTC, the reviews of PR #3458 led to more corrections of the test file. A diagnostic that is not UTF-8 is refused again, a diagnostic without a `message` shows the run, the test of the run report covers all its parts, and a failed fixture `git` command also shows its stdout. The review audit of PR #3458 has the details.

## Acceptance Criteria

- [x] AC1: The test reported as "gh_identity" (F3) is named in this specification, or F3 is closed
      as not identified with the reason recorded.
- [x] AC2: For each of F1 to F4, `manual-verification-evidence.md` records the reproduction
      command, the toolchain, the number of rounds, the number of failures and the failure output,
      or the infeasibility record that the `fix-bug` skill asks for.
- [x] AC3: For each reproduced failure, the cause is named and the fix removes that cause. The
      same loop, with the same load and the number of rounds that "Regression Test Strategy" asks
      for, runs after the fix with no failure.
- [x] AC4: Each of F1 to F4, reproduced or not, now reports the command it ran and the error text
      when it fails (decision D2, widened here to the reproduced ones). The poller does not print why
      a login lookup failed, so for that case F1 and F3 report everything the poller printed and the
      calls that the fake received, which show whether the command started.
- [x] AC5: The `git` helper of `contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs`
      reports the command and its stderr when a `git` command fails, and a fixture root that
      already exists is reported as an error that names the path.
- [x] AC6: No test was removed, ignored or given a retry to make it pass.
- [x] AC7: The EPIC finding `clippy-allow-reasons-cli-test-flake` names #2972 as its owner and
      its state matches the result of F4.
- [x] AC8: No test of `wait-for-pr-review`, `shipped-features-check` or `frontmatter-validator`
      writes a script and then starts it (decision D4), or the evidence names the exception and why
      it is safe.
- [x] AC9: F1 sends its signal after an observed event, not after a fixed time, and the wait for
      that event ends well below the 10 second bound of the lookup (decision D5).
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

Define verification before implementation starts and execute it before closing the issue.

### Automatic Checks

- `linter all`
- `cargo test -p wait-for-pr-review`
- `cargo test -p shipped-features-check`
- `cargo test -p clippy-allow-reasons`
- `cargo test -p frontmatter-validator`
- The pre-push hook: `./contrib/dev-tools/git/hooks/pre-push.sh`

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

The loop of M1 to M4 is `evidence/loop.sh`, which is option A of decision D1 with another load: the
loops of three packages at the same time, as that load reproduced F2, F3 and F4. One run covers all four
scenarios if it has enough rounds of each binary. It runs with `evidence/lookup-error.patch` applied, before
and after the fix. The script keeps the full output and the lookup errors of each failed round.

Each loop of M1 to M4 runs the whole test binary. It does not select one test with a name filter.
Hypothesis H1 needs the other tests of the same binary: they run as threads of the same process
and start child processes. A loop that runs one test alone cannot show that cause. The scenario
counts the rounds in which its own test fails. A failure of another test of the binary is recorded
in the same evidence section with its output.

The expected results of M1 to M4 below are for a failure that was reproduced. For the other
outcomes that this plan allows:

- No round fails before the fix. With option A of decision D2, the expected result is the
  infeasibility record (commands, number of rounds, blocking constraint) and one recorded failure
  of the changed test, made on purpose in a local edit that is not committed, whose message shows
  the command it ran and the error text (AC4). The scenario is then `DONE`. With option B of D2,
  the scenario is `BLOCKED` and the issue stays open.
- The test fails again before the fix, but its cause is not shown. The scenario is `BLOCKED` and the issue stays
  open (see "The cause is not shown" in the implementation plan).
- T2 closes F3 as not identified. M3 has no test name to run. Its status is `BLOCKED`, with a
  link to the reason T2 recorded, and it does not block closing the issue (AC1).

| ID  | Scenario                             | Human-oriented command/steps                                                                                                                                                                                              | Expected Result                                                              | Status | Evidence                                     |
| --- | ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | F1 before and after the fix          | From the repository root: `bash docs/issues/closed/2972-2003-fix-flaky-cli-tests-that-reject-pre-push-runs/evidence/loop.sh <seconds> <empty directory> clippy-allow-reasons shipped-features-check wait-for-pr-review`. Count the rounds of `wait-for-pr-review` in which `it_should_stop_on_sigterm_during_the_lookup_without_running_another_command` fails. | Before: at least one failure with its output. After: no failure.             | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | F2 before and after the fix          | The same loop. Count the rounds of `shipped-features-check` in which `it_should_report_a_runtime_error_when_the_shipped_package_is_not_in_the_cargo_tree_output` fails. | As M1.                                                                       | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | F3 before and after the fix          | The same loop. Count the rounds of `wait-for-pr-review` in which the test found in T2 fails. | As M1.                                                                       | DONE   | `manual-verification-evidence.md` section V3 |
| M4  | F4 before and after the fix          | The same loop. Count the failed rounds of `clippy-allow-reasons`. | As M1. A failure before the fix of T13 may show only `Git command failed`.   | DONE   | `manual-verification-evidence.md` section V4 |
| M5  | The F4 failure message               | Make one fixture `git` command fail on purpose in a temporary local edit (not committed) and run `cargo test -p clippy-allow-reasons --test cli`.                                                                          | The failure message shows the `git` command and its stderr.                  | DONE   | `manual-verification-evidence.md` section V5 |
| M6  | The pre-push hook                    | Run `./contrib/dev-tools/git/hooks/pre-push.sh` on the fixed branch.                                                                                                                                                       | Every step passes.                                                           | DONE   | `manual-verification-evidence.md` section V6 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Every recorded command result names the Rust toolchain that produced it, and the machine load
  under which it ran.
- Create `manual-verification-evidence.md` from
  `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing these scenarios. Record the
  actual commands, the number of rounds and the output there.
- If a scenario fails, record the failure and the diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

A loop script that repeats one test command and counts the failures may be used. If one is used,
it is kept in this folder, named in the evidence file, and removed or kept by the implementer's
decision recorded there. The loop used so far is `evidence/loop.sh`. A shell loop is enough;
it is not a maintained test, because it measures a failure rate and does not assert a behaviour.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | F3 is named in "Analysis of 2026-12-22"; it is the only test with `gh_identity` in its name. |
| AC2   | DONE                   | Sections R1 and R8 to R10 of the evidence file. The counts were checked against the raw logs of the loops of 2026-12-25 and 2026-12-28. |
| AC3   | DONE                   | Causes: R8 to R10 and R14. Fixes: PR #3372 and PR #3428. Loops after the fix: R12, R13 and R16, all above the numbers of R10 and R15, no failure. |
| AC4   | DONE                   | Sections R7, R14 and R17 of the evidence file. Each test was made to fail on purpose and printed the command and the error text; F4 did so for a failed `git` command and for a rejected validator run. |
| AC5   | DONE                   | `try_git` and `create_root` in the test file, with one test for each message. A broken `git init` printed the command and its stderr. |
| AC6   | DONE                   | Test names compared before PR #3372 and after PR #3428: none removed, four added (the fourth after PR #3428), no `#[ignore]` and no retry. |
| AC7   | DONE                   | EPIC.md, "Findings Without an Owning Subissue": owner #2972, state DONE, PR #3428. |
| AC8   | DONE                   | No test of the three packages sets a mode or writes a script. The three scripts are tracked with mode 100755. |
| AC9   | DONE                   | F1 waits for the logged `api user` call for 5 seconds at most (`CALL_DEADLINE`); the bound of the lookup is 10 seconds. |

## Risks and Trade-offs

- A rare failure may not show in a loop of practical length. Then the cause stays a hypothesis.
  Decision D2 says what is delivered in that case.
- A loop with no failure after a fix is not a proof. The evidence must name the cause.
- The failures were seen under the load of the whole test suite. A loop without that load may
  never fail and would then say nothing.
- The reports of F1, F2 and F3 come from session notes that are not in the tree. The test of F3
  may never be identified.
- Assumption: the four items are independent. If H1 is true, one fixture change fixes several
  tests, and the same pattern may exist in other test files that write and run a script.
- A fix that only makes a wait longer hides the cause and makes the suite slower. The design
  review of each fix must say why the fix is not such a change.

## Implementation Completion Review

After implementation, compare the result with this specification. Record
invalidated assumptions, material design changes, unexpected validation
findings, and reusable lessons.

- Retrospective: [implementation-retrospective.md](implementation-retrospective.md)
- If needed, create `implementation-retrospective.md` from the repository
  template at `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this issue
  specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining
  why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it
  writes its result as a JSON reply file in the `agent-replies/` folder of the
  specification, named `<agent>-<subject>-r<round>.json` and validated against
  `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #2003 (parent EPIC), #2822 (recorded the flaky fake-`gh` scenarios), #2866 and
  #2904 (the sessions that reported the failures), #2392 (test isolation of the tracker's own
  tests, out of scope here)
- Related PRs: #2892, #2963 (the pull requests whose pushes were rejected)
- EPIC finding: `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`, section
  "Findings Without an Owning Subissue", register label `clippy-allow-reasons-cli-test-flake`
- Related ADRs: none

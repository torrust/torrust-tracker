---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/2972-2003-fix-flaky-cli-tests-that-reject-pre-push-runs/ISSUE.md
last-updated-utc: "2026-12-30 17:57"
---

# Manual Verification Evidence

## Purpose

Record the reproduction attempts made before any fix, and later the verification of the fixes. The
sections of the scenarios M1 to M6 of the specification (V1 to V6) are added with the final verification.

## Environment and Prerequisites

- Artifact under test: the test binaries of the tools. The tools do not change; their fixtures do, from R11 on.
- Operating system: Linux 7.0.0-48-generic for R1 to R6 and 7.0.0-56-generic from R7 on, 32 CPUs
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`; `git version 2.53.0`

## Reproduction Outcome Before Any Fix

| ID  | Outcome          | Basis                                                                                                       |
| --- | ---------------- | ----------------------------------------------------------------------------------------------------------- |
| F1  | Reproduced       | R8: F1 failed in 6 of 2,202 rounds. Five of the six reports have `Text file busy`.                          |
| F2  | Reproduced       | R1 and R9: F2 failed in 17 of 13,069 rounds. The 16 reports of R9 have `Text file busy`.                    |
| F3  | Reproduced       | R1 and R10: F3 failed in 3 of 2,307 rounds. The two of R10 have `Text file busy`.                           |
| F4  | Reproduced       | R1: 4 of 6,031 rounds failed, three of them with the `git` error "File exists". F4 itself failed in two rounds. |

In the runs of R1 the tests did not print the diagnostics of the tool, so the reason was lost. Task T18 added that
output, and T3, T6 and T9 repeated the attempts (R8 to R10). For F1 and F3 the tool itself drops the error of the
login lookup, so those loops also used the patch of section R5.

### R1 - Loops of the real test binaries

First run, 2026-12-15, `wait-for-pr-review` only, no other load: 30 rounds of the `cli` test binary
with `--test-threads=64`. One round failed:

```text
thread 'it_should_kill_a_hung_gh_call_at_the_deadline_without_a_signal_and_exit_one_before_the_baseline' (3541420) panicked at .claude/skills/wait-for-pr-review/tool/tests/cli.rs:435:5:
assertion `left == right` failed
  left: Some("gh_unavailable")
 right: Some("deadline_exceeded")
```

Second run, 2026-12-22 18:53 UTC. The binaries were built with
`cargo test -p <package> --test cli --no-run`. Each was then repeated for 90 seconds with
`--test-threads=64`, the three loops at the same time, so they loaded each other (load average 18 at
the end):

```text
clippy-allow-reasons: rounds=2149 failed=3
shipped-features-check: rounds=250 failed=0
wait-for-pr-review: rounds=28 failed=0
```

The failures of `clippy-allow-reasons`, shortened to the panic and the `git` error:

```text
--- round 385
thread 'it_should_accept_supported_documented_attribute_shapes' panicked at contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs:359:5:
Git command failed
thread 'it_should_detect_an_undocumented_allow_despite_local_git_diff_configuration' panicked at contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs:48:9:
  left: String("runtime_error")
 right: "validation_error"
--- round 952
thread 'it_should_detect_an_undocumented_allow_despite_local_git_diff_configuration' panicked at contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs:359:5:
Git command failed
error: could not lock config file /tmp/clippy-allow-reasons-1972201-1797965632916769797/.git/config: File exists
--- round 1697
thread 'it_should_accept_supported_documented_attribute_shapes' panicked at contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs:359:5:
Git command failed
error: could not lock config file /tmp/clippy-allow-reasons-2102098-1797965660749599165/.git/config: File exists
```

In round 385 two tests failed together, which fits two tests in one folder.

The first two runs were typed as shell loops and not saved. The second one is now
[`evidence/loop.sh`](evidence/loop.sh), with the same binaries, arguments and load. It needs `jq`.
Third run, with that script, 2026-12-22 20:18 UTC (load average 31 at the end, 9 before the start, so
other work ran on the machine too):

```sh
bash docs/issues/open/2972-2003-fix-flaky-cli-tests-that-reject-pre-push-runs/evidence/loop.sh \
  90 "$(mktemp -d)" clippy-allow-reasons shipped-features-check wait-for-pr-review
```

```text
clippy-allow-reasons: rounds=2037 failed=1
shipped-features-check: rounds=74 failed=0
wait-for-pr-review: rounds=28 failed=2
```

The failures, shortened in the same way. The first is of `clippy-allow-reasons`, the others of
`wait-for-pr-review`; the last one is F3:

```text
--- round 387
thread 'it_should_detect_an_undocumented_allow_despite_local_git_diff_configuration' panicked at contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs:359:5:
Git command failed
fatal: cannot copy '/usr/share/git-core/templates/hooks/pre-rebase.sample' to '/tmp/clippy-allow-reasons-3727739-1797970744307720175/.git/hooks/pre-rebase.sample': File exists
--- round 1
thread 'it_should_leave_stdout_empty_and_exit_one_when_gh_is_not_authenticated' panicked at .claude/skills/wait-for-pr-review/tool/tests/cli.rs:260:5:
  left: ["wait_started", "gh_identity", "gh_unavailable"]
 right: ["wait_started", "gh_identity", "gh_not_authenticated"]
--- round 19
thread 'it_should_report_the_command_in_wait_started_and_the_login_in_gh_identity' panicked at .claude/skills/wait-for-pr-review/tool/tests/cli.rs:689:5:
  left: Null
 right: "some-account"
```

In that run the script counted every exit status other than 0 as a failed round. The panics above show
that each counted round was a failed test. The script now counts only exit status 101, stops a loop on
any other result, and ends the loops when it is interrupted. This was checked with stand-in binaries
that pass, fail, do not exist, run no test, exit 3 and kill their loop, and with a `TERM` signal.

Fourth run, with the changed script and the same command for 60 seconds, 2026-12-22 20:58 UTC (load
average 4 before the start). The failure is F2:

```text
clippy-allow-reasons: rounds=1845 failed=0
shipped-features-check: rounds=147 failed=1
wait-for-pr-review: rounds=19 failed=0
--- round 44
thread 'it_should_report_a_runtime_error_when_the_shipped_package_is_not_in_the_cargo_tree_output' panicked at contrib/dev-tools/checks/shipped-features-check/tests/cli.rs:226:5:
assertion failed: records[0]["message"].as_str().unwrap().contains("`b`")
```

After this run the script was changed once more: a failed round also needs the line `test result:
FAILED`. The stand-in binaries were run again, with one more that exits 101 without that line. The
failure of the fourth run has its panic text, so its count does not change. A check of 5 seconds with
the real `clippy-allow-reasons` binary (153 rounds, no failure) is not in the totals.

On 2026-12-23 it was changed again: it keeps the full output of each failed round, because the lines
printed above leave out what a test prints before its panic. This was checked with a stand-in binary
that prints one line before a panic in every third round: that line is in the kept file of each failed
round, and the counts did not change.

Totals of the four runs:

| Test binary              | Rounds | Failed | Failures by test                                      |
| ------------------------ | ------ | ------ | --------------------------------------------------- |
| `wait-for-pr-review`     | 105    | 3      | F3 once, two other tests once each (`gh_unavailable`) |
| `shipped-features-check` | 471    | 1      | F2 once                                             |
| `clippy-allow-reasons`   | 6,031  | 4      | F4 twice, another test three times                  |

### R2 - Probe: starting a script that was just written

Source: [`evidence/start_probe.rs`](evidence/start_probe.rs), built with
`rustc --edition 2024 -O start_probe.rs` and run as `./start_probe <mode> <empty directory>`, three
times for each mode, on 2026-12-22 18:52 UTC:

```text
write: started=5767 text_file_busy=633 other=0
write: started=5798 text_file_busy=602 other=0
write: started=5689 text_file_busy=711 other=0
link: started=6400 text_file_busy=0 other=0
link: started=6400 text_file_busy=0 other=0
link: started=6400 text_file_busy=0 other=0
lock: started=6400 text_file_busy=0 other=0
lock: started=6400 text_file_busy=0 other=0
lock: started=6400 text_file_busy=0 other=0
```

Each `write` run also printed `first error: Text file busy (os error 26)`.

On 2026-12-23 the probe was changed to accept a relative directory: before, the links of the mode `link`
then pointed to a missing file and no script started. The runs above are not affected, because all
6,400 scripts of each `link` run started. With the change, `link` started 6,400 of 6,400 with a relative
directory and with an absolute one.

This is a simplified version of the fixtures. It starts the script directly and at once, while the
fixture of `wait-for-pr-review` writes two more files first and the poller has to start before it runs
the script. The probe shows that the error exists and which designs avoid it. Its rate says nothing
about the rate of the real tests.

### R3 - Probe: two threads that read the same nanosecond

Source: [`evidence/name_probe.rs`](evidence/name_probe.rs), built the same way, 2026-12-22 18:52 UTC:

```text
rounds=299034 rounds_with_equal_names=4
```

The real tests failed far more often (R1), so this rate must not be used to choose the number of rounds.

### R4 - Probe: two `git init` in one folder

`git init` on a repository that already exists exits `0`, so a leftover folder does not explain F4.
Source for two at the same time: [`evidence/init_probe.rs`](evidence/init_probe.rs), built the same
way, 2026-12-22, about 18:55 UTC. 376 of 400 pairs had a failure. Both `git` errors seen in the real
tests are among the messages (the rest name other template files):

```text
pairs=400 pairs_with_a_failure=376
  37 error: could not lock config file <dir>/.git/config: File exists
  86 fatal: cannot copy '/usr/share/git-core/templates/description' to '<dir>/.git/description': File exists
```

### R5 - Reading the lookup error that the poller drops

`report_identity` in `wait-for-pr-review` prints a null login for every failed lookup and drops the
error, so a failure of F1 or F3 cannot name its cause. [`evidence/lookup-error.patch`](evidence/lookup-error.patch)
is a temporary edit for the loops, not a change of the tool: with it, the poller appends the process id,
the command and the error to the file that `LOOKUP_ERROR_LOG` names. Checked on 2026-12-23 09:17 UTC:

- With the patch, the 40 tests of the `cli` test binary passed, and the file had the 27 lookup errors
  that these tests cause on purpose.
- With a fake command that another process holds open for writing, the poller printed the same null login
  as in the failure of F3, and the file had the cause (path and process id shortened):

```text
{"kind":"gh_identity","gh_command":"<directory>/fake","gh_login":null}
<process id> <directory>/fake: `<directory>/fake` cannot be started: Text file busy (os error 26)
```

This shows that the patch records such an error. It does not show that F3 has this cause: at the time of
this check the loops with the patch had not run (R6 is the first run). The patch was removed from the
working tree after the check.

### R6 - A short run with the patch

`evidence/loop.sh` now sets `LOOKUP_ERROR_LOG` itself, empties that file before each round and keeps it for
each failed round. This was checked with stand-in binaries (each kept file has only the error of its own
round, and a binary that writes no error leaves no file), and with the real binaries for 40 seconds, with
the patch applied, on 2026-12-23 10:27 UTC (load average 1.5 before the start):

```text
clippy-allow-reasons: rounds=1139 failed=1
shipped-features-check: rounds=198 failed=0
wait-for-pr-review: rounds=13 failed=2
```

The failure of `clippy-allow-reasons` is again the `git` error "File exists", in a test other than F4. Each
of the two failed rounds of `wait-for-pr-review` had one failed test and a recorded `Text file busy` lookup
error (process id and path shortened):

```text
round 8, failed: it_should_name_the_command_in_a_gh_api_error (gh_unavailable, expected gh_api_error)
<process id> <directory>/gh: `<directory>/gh` cannot be started: Text file busy (os error 26)
round 9, failed: it_should_leave_stdout_empty_and_exit_one_when_gh_is_not_authenticated (gh_unavailable, expected gh_not_authenticated)
<process id> gh: `gh` cannot be started: Text file busy (os error 26)
```

So the real tests of this binary do get `Text file busy` when they start the fake command. The line has no
test name, and all tests of a round write to the same file. It comes from the login lookup, while each of
these two tests reports the error of a later call. So the run does not show why the two tests failed.
F2 and F3 did not fail in this run, so their own cause is still not shown. This run was a check of the
script: it is not in the totals of R1, and the numbers of rounds in the specification do not use it yet.
The patch was removed from the working tree afterwards.

Later the script got a check for a missing patch: the loop of `wait-for-pr-review` stops when its first round
records no lookup error. Checked with the real binaries on 2026-12-23 16:26 UTC (load average 3.0 before the
start). Without the patch, for 8 seconds, that loop stopped after round 1 and the script exited 1. With the
patch, for 30 seconds, all loops ran to the end without a failed round (877, 99 and 10 rounds) and the script
exited 0. The last round of the poller had 27 lookup errors. These rounds are not in the totals of R1 either.

On 2026-12-25 12:51 UTC the check was extended to every round, because a later build can replace the binary during a long
loop. Checked with a stand-in for `cargo` and a stand-in binary that writes a lookup error only in its first
three rounds: the loop stopped after round 4 and the script exited 1. When it writes one in every round, the
loop runs to the end, also with a failed round, and the script exits 0.

### R7 - The affected tests print why they fail (T18)

Since T18 a failing test of `wait-for-pr-review` prints each command that it ran, its output and the calls that
the fake received. The F2 test puts the command and its output in the message of its assertions. To see these
reports, the fake was held open for writing on purpose, in a local edit that was not committed: the fixture
opened the script again and never closed it. Run on 2026-12-25 12:56 UTC with `rustc` 1.100.1 (stable) and
`cargo test -p <package> --test cli`; the paths are shortened.

F1, `it_should_stop_on_sigterm_during_the_lookup_without_running_another_command`:

```text
the stream should hold exactly one JSON value: Error("trailing characters", line: 2, column: 1)
command: PATH="<directory>:/usr/bin:/bin" "<target>/wait-for-pr-review" "--pr-number" "7" "--timeout-seconds" "900"
exit status: 1
stdout:

stderr:
{"kind":"wait_started","gh_command":"gh","pr_number":7,"watch":"all_except_author","reviewers":[],"timeout_seconds":900,"poll_interval_seconds":120}
{"kind":"gh_identity","gh_command":"gh","gh_login":null}
{"kind":"gh_unavailable","message":"`gh` cannot be started: Text file busy (os error 26)"}
calls of the fake gh: []
```

F3, `it_should_report_the_command_in_wait_started_and_the_login_in_gh_identity`:

```text
assertion `left == right` failed
  left: Null
 right: "some-account"
command: PATH="/usr/bin:/bin" "<target>/wait-for-pr-review" "--pr-number" "7" "--gh-command" "<directory>/gh"
exit status: 1
stdout:

stderr:
{"kind":"wait_started","gh_command":"<directory>/gh","pr_number":7,"watch":"all_except_author","reviewers":[],"timeout_seconds":900,"poll_interval_seconds":120}
{"kind":"gh_identity","gh_command":"<directory>/gh","gh_login":null}
{"kind":"gh_unavailable","message":"`<directory>/gh` cannot be started: Text file busy (os error 26)"}
calls of the fake gh: []
```

F2, `it_should_report_a_runtime_error_when_the_shipped_package_is_not_in_the_cargo_tree_output`:

```text
command: cd "<directory>" && CARGO="<directory>/fake-cargo" "<target>/shipped-features-check" "--package" "b"
exit status: 1
stdout:

stderr:
{"kind":"runtime_error","message":"failed to run `cargo tree`: Text file busy (os error 26)","exit_code":1}
```

This shows two things. The reports name the cause when there is one, as AC4 asks. And a fake that is held open
gives the null login of F3 and the runtime error of F2 every time. It does not show that the failures in the
pre-push runs had this cause, because here the file was held open on purpose. In a short race only the first
start fails: the later calls then work and the report has no `Text file busy`, but `api user` is missing from the
calls. That is why the loops also use the patch.

Design review of the change: the reports are in the fixture and not in the assertions, so no assertion of the
poller tests changed. The sandbox owns the directory and the text of the runs. `RunningPoller` owns the child and
its pipes, and ends the child when the test did not, so no poller outlives a failed test; before, a failed
assertion left it running. The fixture still writes the script and the wait of F1 is still 500 ms, so the loops
before the fix test the same race. One test checks the text of the report; it fails without the calls or the
output.

### R8 - The loops before the fix, and F1 (T3)

`evidence/loop.sh` with `evidence/lookup-error.patch` applied, the fixtures unchanged and the reports of T18 in
place. `rustc 1.100.1 (20ddd0171 2026-11-25)`, Linux 7.0.0-56-generic, 32 CPUs, on 2026-12-25.

First run, 12:57 to 13:57 UTC, 3,600 seconds, load average 14.9 before and 9.5 after:

```text
$ bash docs/issues/open/2972-2003-fix-flaky-cli-tests-that-reject-pre-push-runs/evidence/loop.sh 3600 <directory> clippy-allow-reasons shipped-features-check wait-for-pr-review
shipped-features-check: rounds=12598 failed=16
clippy-allow-reasons: rounds=100409 failed=37
wait-for-pr-review: rounds=1098 failed=36
```

Each number is above the one that "Regression Test Strategy" asks for (3,300, 10,600 and 740). F3 did not fail
in this run. So a second run followed, with four loops of the poller tests at the same time, 13:58 to 14:13 UTC,
900 seconds each:

```text
$ bash <the same script> 900 <directory of its own> wait-for-pr-review    # four at the same time
wait-for-pr-review: rounds=276 failed=16
wait-for-pr-review: rounds=276 failed=14
wait-for-pr-review: rounds=276 failed=13
wait-for-pr-review: rounds=276 failed=8
```

[`evidence/failed-rounds-before-the-fix.txt`](evidence/failed-rounds-before-the-fix.txt) lists each failed round
of the poller and of `shipped-features-check` with its tests and errors. `Text file busy` was recorded in each of the 87 failed rounds of the poller, in the
output of the failed test or among the dropped lookup errors. 27 of its 41 tests failed at least once, one of them the test that T18
added: the fixture is the common part, not one test. The failures of `clippy-allow-reasons` belong to the second
pull request.

F1 failed in 6 rounds, three in each run. Five of the six reports are the same, except for the directory:

```text
the stream should hold exactly one JSON value: Error("trailing characters", line: 2, column: 1)
command: PATH="<directory>:/usr/bin:/bin" "<target>/wait-for-pr-review" "--pr-number" "7" "--timeout-seconds" "900"
exit status: 1
stdout:

stderr:
{"kind":"wait_started","gh_command":"gh","pr_number":7,"watch":"all_except_author","reviewers":[],"timeout_seconds":900,"poll_interval_seconds":120}
{"kind":"gh_identity","gh_command":"gh","gh_login":null}
{"kind":"gh_unavailable","message":"`gh` cannot be started: Text file busy (os error 26)"}
calls of the fake gh: []
```

This is the failure of F1 itself, and it names its cause: the poller could not start the fake `gh`, for the lookup
and then for `auth status`. So the poller had ended before the test sent `SIGTERM`.

The sixth report (fourth loop of the second run, round 141) is different. Its last lines, with the calls shortened:

```text
{"kind":"gh_identity","gh_command":"gh","gh_login":null}
{"kind":"interrupted","message":"interrupted by a signal"}
calls of the fake gh: ["auth status", <the four calls of "api ..." for the pull request>]
```

Here only the lookup failed to start, as in F3. The later calls worked, so the poller was still running when the
test sent `SIGTERM`. The test failed because the poller had printed the `gh_identity` record before the signal. The
report itself has no `Text file busy`. The patch recorded one such error in that round, and F1 was the only failed
test in it. That error names the command `gh` without its directory, so it does not identify the test by itself.

F1 is **reproduced**, and the five other reports show the cause by themselves.

### R9 - F2 before the fix (T6)

In the first run of R8, F2 failed in 16 of 12,598 rounds, and no other test of its binary failed. All 16 reports
have the same reason:

```text
command: cd "<directory>" && CARGO="<directory>/fake-cargo" "<target>/shipped-features-check" "--package" "b"
exit status: 1
stdout:

stderr:
{"kind":"runtime_error","message":"failed to run `cargo tree`: Text file busy (os error 26)","exit_code":1}
```

So the check could not start the fake `cargo`. The message has no `` `b` ``, which is why the last assertion of
the test fails.

### R10 - F3 before the fix (T9), and the length of the loops after it

F3 failed in two rounds of the second run of R8. The dropped lookup error names the fake command of the same
test, because the directory is different for every test. In the first of the two only one start failed:

```text
assertion `left == right` failed
  left: Null
 right: "some-account"
command: PATH="/usr/bin:/bin" "<target>/wait-for-pr-review" "--pr-number" "7" "--gh-command" "<directory>/gh"
exit status: 0
stdout:
{"kind":"pr_merged","head_sha":"abc1234"}
stderr:
{"kind":"wait_started","gh_command":"<directory>/gh","pr_number":7,"watch":"all_except_author","reviewers":[],"timeout_seconds":900,"poll_interval_seconds":120}
{"kind":"gh_identity","gh_command":"<directory>/gh","gh_login":null}
calls of the fake gh: [four calls of "api ...", no "api user"]

the dropped lookup error, recorded through the patch:
<process id> <directory>/gh: `<directory>/gh` cannot be started: Text file busy (os error 26)
```

In the other one, the start failed again in the next call, so the report itself also has `Text file busy`, as in
F1. Without the patch the first failure would show only that `api user` is missing from the calls.

F1, F2 and F3 now each have a failure of their own that shows the cause, so the 20 repetitions of the pre-push
test step (option B of D1) are not needed. The patch was removed from the working tree before this was committed.

All recorded rounds before the fix (R1, R8), and the rounds in which the same rate would give seven failures:

| Item | Failed rounds | Rounds for seven failures |
| ---- | ------------- | ------------------------- |
| F1   | 6 of 2,307    | 2,700                     |
| F2   | 17 of 13,069  | 5,400                     |
| F3   | 3 of 2,307    | 5,400                     |

Written down before the loops after the fix: the loop of three packages runs for at least 5,400 rounds of
`shipped-features-check`, and the four loops of the poller run for at least 5,400 rounds together. Both have the
load of the run before the fix that they are compared with. The expected result is no failed round of these two
binaries.

### R11 - Design review of the fixture fix (T4, T7, T10, T19)

F1, F2 and F3 have the same cause (R8 to R10). The hook fixture of `frontmatter-validator` has the same pattern.
It was not seen to fail. The fix is the one of D4 in each case: the script is an executable file of the
repository, so no test opens it for writing.

| Fixture | Before | After |
| ------- | ------ | ----- |
| Fake `gh` (F1, F3) | Written into the directory of each test | `tests/fixtures/fake-gh.sh`. Each directory has a symbolic link `gh` to it. The script finds its data next to the link, through `$0`. |
| Fake `cargo` (F2) | Written into the scratch workspace | `tests/fixtures/fake-cargo.sh`. `CARGO` names the file itself: the script has no data, so it needs no link. |
| Pre-commit hook | Written into `.git/hooks` with the path of the validator in it | `tests/fixtures/hooks/pre-commit`. The path of the validator comes from the variable `FRONTMATTER_VALIDATOR`, so the content is constant. |

Alternatives that were compared:

- A lock around every write and every start in the test binary. It works only while every test, also a new one,
  uses it, and it makes the tests wait for each other.
- A child process that writes the script, so that the test process never has it open. It adds a process for each
  test and keeps a script that is the same every time.
- A retry of the failed start. AC6 excludes it, and it would hide a real failure to start.

The ownership points of the specification:

- **Who creates and removes.** Git owns the scripts and no test changes them. Each test owns its temporary
  directory with the link, the data and the log of the calls, and `TempDir` removes it, also when the test fails.
- **Who starts the children.** The test starts the poller, the check or `git`, and that program starts the script.
  `output()` waits for its child. `RunningPoller` waits in `finish`, or in `Drop` when the test fails.
- **No child outlives its test.** The review found one that did. When a test failed during a stalled call, `Drop`
  sent only `SIGKILL` to the poller, and the fake `gh` went on for up to 30 seconds. A poller that was started by
  hand showed it: after `SIGKILL` its `gh api user` was still in the process list, after `SIGTERM` it was not.
  `Drop` now sends `SIGTERM`, waits up to 5 seconds, and only then kills. A temporary test that failed on purpose
  during the lookup then ended with the `interrupted` record, and its fake `gh` was gone. The
  review of pull request #3372 found more: the kill reached only the shell of the fake, and the `sleep 30` that the
  shell had started went on. After one run of the poller tests, five such processes were still in the process list.
  The fake now replaces itself with the `sleep` (`exec sleep 30`), and after a run none is left. One exception stays
  on purpose: the scenario `auth-leaves-pipe-open`, which two tests use, starts a `sleep 20` that must outlive its
  parent.
- **Deadlines.** F1 waits for the logged call for 5 seconds at most, and then fails with the name of the call. The
  lookup ends by itself after 10 seconds, so the signal arrives inside it. `finish` waits for the end of the
  poller, which its own `--timeout-seconds` bounds.

Checkpoint after the first fixed test: `Sandbox::with_pull` is the only place that creates the fake `gh`, so the
fix of F1 is also the fix of F3 and of the other tests of that binary. The other two fixtures have one user each,
so no shared helper was added.

Prose-first comparison of the changed tests. F1: *arrange* a `gh` whose identity lookup stalls, and wait until
that lookup has started; *act* by sending `SIGTERM`; *assert* exit code 1, one `interrupted` record and no further
command. The code now says the second part of the arrangement itself, which a sleep did not. F2: *arrange* a
`cargo` that prints an unknown format; *act* by running the check; *assert* a runtime error that names the package.
The hook tests kept their prose. No test was added or removed: 41, 10 and 42.

Each fixture was broken on purpose, one at a time, and restored:

| Change | Result |
| ------ | ------ |
| The fake `gh` does not log its calls | F1 fails: `the fake gh did not log api user within 5s` |
| The fake `gh` is not executable | F1 fails, but the poller had found the real `gh` of the machine in the `PATH` and used its login. See below. |
| The hook is not executable | One of the two hook tests fails, the one that expects the hook to reject |
| The fake `cargo` is not executable | F2 fails, and its report has `Permission denied` |
| The poller goes on after the signal (`report_identity` in `main.rs`) | F1 fails: a `gh_identity` record is printed after the signal |

The second row is a risk of the new fixture: before, each test set the mode itself, and now a checkout that lost
the executable bit would run the real `gh`. The poller only reads from GitHub, but a test must not use the login of
a developer. The first fix was a check of the mode in `Sandbox::with_pull`. The review of pull request #3372 showed
that it was not enough: on a file system that does not allow execution the mode is right and the start still fails.

So the tests now start the poller with a `PATH` that has only the directory of the fake `gh`, or no `gh` at all for the
tests of `--gh-command`. The fake sets its own `PATH` for `cat`, `dirname` and `sleep`. The check of the mode is
removed. On 2026-12-28, with the executable bit removed, 27 of the 41 tests failed. The error in their output is
`Permission denied (os error 13)`, and no report has a login.

### R12 - The loops after the fix (T5, T8, T11)

The same script, patch and machine as in R8, on 2026-12-25, with the lengths that R10 set before. The patch was
removed afterwards.

| Loop | Time (UTC) | Rounds | Failed |
| ---- | ---------- | ------ | ------ |
| Three packages, 2,000 s: `shipped-features-check` | 14:17 to 14:51 | 11,583 | 0 |
| Three packages, 2,000 s: `wait-for-pr-review` | 14:17 to 14:51 | 614 | 0 |
| Three packages, 2,000 s: `clippy-allow-reasons` (F4, not fixed yet) | 14:17 to 14:51 | 63,577 | 19 |
| Four loops of the poller, 4,800 s | 14:51 to 16:11 | 4 x 1,469 = 5,876 | 0 |

At the rates before the fix, these rounds would have about 17 failures of F1, 15 of F2 and 8 of F3. The
script keeps the lookup errors of the failed rounds and of the last round of each loop only. There was no failed
round of the poller, so 140 errors were kept, 28 from the last round of each of the five loops. None of them is
`Text file busy`: all come from tests that make the lookup fail. A lookup that failed with `Text file busy` in an
earlier round, without making a test fail, would not have been kept.

The load was probably lower than before the fix, although the commands were the same. The load average was 1.5 at the
start instead of 14.9, and the binaries without fixed waits ran faster: `shipped-features-check` went from 3.5 to 5.8
rounds a second and `clippy-allow-reasons` from 27.9 to 31.8. The poller ran 0.31 rounds a second in both runs, but
fixed waits in its tests set that pace, so it says little about the load. The shared-folder failures of F4 went on, so
the loops still made tests of one binary collide. So the "same load" of AC3 holds for the commands and is not shown
for the machine. The result rests on the removed cause: no test has a script open for writing any more.

Two changes were made after these loops. `Sandbox::with_pull` checks the mode of the fake `gh`, which adds no
write and no child process. The change of `RunningPoller::drop` runs only when a test fails before it finishes
its poller, and none did. The poller tests then ran once more with the change of `drop`, without the patch: 17 rounds in 55
seconds, 0 failed.

### R13 - The poller loops on the final fixture

After R12 the fake `gh` changed twice (`exec sleep 30`, and its own `PATH`), and so did the `PATH` that the tests give the
poller. So the four poller loops ran again on 2026-12-28, 10:23 to 11:43 UTC, with the same script, patch and length as
in R12 (4,800 seconds), `rustc 1.100.1` and Linux 7.0.0-56-generic. The branch was rebased on `develop` in between.

```text
wait-for-pr-review: rounds=1466 failed=0
wait-for-pr-review: rounds=1466 failed=0
wait-for-pr-review: rounds=1467 failed=0
wait-for-pr-review: rounds=1466 failed=0
```

That is 5,865 rounds, above the 5,400 of R10, with no failure. At the rates before the fix, they would have about 15
failures of F1 and 8 of F3. The load average was 15.2 at the start and 45.9 at the end. In R8 it was 14.9 before and
9.5 after the first run. None of the 112 lookup errors of the four last rounds is `Text file busy`. The patch was
removed afterwards. The loop of `shipped-features-check` was not repeated, because its fixture did not change after R12.

### R14 - The F4 fixture says what failed (T13)

The `git` helper of the tests of `clippy-allow-reasons` now reports the command, the folder, the exit status and the
stderr of `git`. The root of a fixture is created with `create_dir`, which fails when the folder exists, instead of
`create_dir_all`. One test shows each message. With `create_dir_all` put back the first test failed, and without the
stderr the second one failed.

With these messages and without the fix, three loops of `clippy-allow-reasons` ran at the same time for 75 seconds on
2026-12-28, about 18:48 UTC: 5,554 rounds, one failure. It shows the cause of F4 itself, the second fixture that gets
the name of the first:

```text
thread 'it_should_report_a_changed_allow_without_a_native_reason' panicked at contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs:190:51:
failed to create the fixture root /tmp/clippy-allow-reasons-2879390-1798483690672582066: File exists (os error 17)
```

### R15 - Design review of the F4 fix (T14), and the length of the loop after it

The cause is H3: two tests of one process read the same nanosecond, so their fixtures have one name. The fix is a root
folder from `tempfile`, as in the tests of the other two tools.

- **A unique folder from `tempfile` (chosen).** The name has a random part, the folder is created only if it does not
  exist, and another name is tried if it does. So two fixtures never share a folder.
- **The hand-made name with a counter.** Also unique in one process, and it needs no dependency. But the tests would
  keep their own code to name, create and remove folders, in two places.
- **The hand-made name with `create_dir`, as after T13.** Two fixtures no longer share a folder, but the test still
  fails when the names are equal.

The ownership points of the specification:

- **Who creates and removes.** Each test owns its folder through `TempDir`, which removes it also when the test
  fails. Before, a fixture whose `git init` failed left its folder behind, because the value that removes it did not
  exist yet.
- **Children and deadlines.** The tests start `git` and the validator with `output()`, which waits for the child. No
  child runs in the background and no test waits for a time, so there is no deadline to set.
- **Checkpoint.** `fixture_root` is now the only place that creates a root, for the fixture with a repository and for
  the one without. The two types with their own `Drop` are replaced by `TempDir`.

`it_should_name_the_fixture_root_that_already_exists` is the deterministic test of the cause: it asks for the name of a
folder that exists and expects an error that names it.

The length of the loop after the fix, written down before it starts. All recorded rounds of `clippy-allow-reasons`
without the fix count, also those of R6, R12 and R14: 62 of 176,710 failed. Seven failures at that rate need 19,951
rounds, so the loop needs at least **20,000 rounds**.

### R16 - The loop after the F4 fix (T15)

The same script, patch and three packages as in R8, for 1,000 seconds on 2026-12-28, 18:50 to 19:07 UTC, with
`rustc 1.100.1` and Linux 7.0.0-56-generic. The patch was removed afterwards.

```text
clippy-allow-reasons: rounds=24725 failed=0
shipped-features-check: rounds=4059 failed=0
wait-for-pr-review: rounds=305 failed=0
```

The 24,725 rounds are more than the 20,000 of R15. At the rate before the fix they would have about 9 failures. The load
average was 13.3 at the start and 22.2 at the end, against 14.9 and 9.5 in R8, and the tests ran 24.7 rounds a second,
against 27.9. After the loop no folder of a fixture was left in the temporary directory.

### R17 - The F4 tests say what the validator printed (AC4)

The first acceptance review found that a test of `clippy-allow-reasons` whose validator run fails printed only
`assertion failed: output.status.success()`. `run_validator` now returns the run with its command, and every assertion
about a run shows the command, the exit status, the stdout and the stderr. A new test covers that report, and it failed
when the stderr was left out of the report.

On 2026-12-30, 17:47 UTC, `rustc 1.100.1`, the base of the F4 test was replaced by `missing-base` in a local edit that was not
committed:

```text
$ cargo test -p clippy-allow-reasons --test cli -- it_should_accept
thread 'it_should_accept_supported_documented_attribute_shapes' panicked at contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs:99:5:
command: clippy-allow-reasons --base-ref missing-base (in /tmp/clippy-allow-reasons-6aV0D0)
exit status: 1
stdout:

stderr:
{"kind":"runtime_error","message":"Git command failed: fatal: Not a valid object name missing-base","exit_code":1}
```

The fixtures did not change, so the loop of R16 still applies.

### V1, V2 and V3 - F1, F2 and F3 before and after the fix (M1, M2, M3)

The commands, the toolchain, the load and the output are in R8 to R10 (before) and in R12 and R13 (after).
R13 is the run on the final fixture of the poller tests.

| Scenario | Failed rounds before the fix | Failed rounds after the fix | Result |
| -------- | ---------------------------- | --------------------------- | ------ |
| M1 (F1) | 6 of 2,307 | 0 of 6,490 (R12) and 0 of 5,865 (R13) | Passed |
| M2 (F2) | 17 of 13,069 | 0 of 11,583 (R12) | Passed |
| M3 (F3) | 3 of 2,307 | 0 of 6,490 (R12) and 0 of 5,865 (R13) | Passed |

### V4 - F4 before and after the fix (M4)

| Failed rounds before the fix | Failed rounds after the fix | Result |
| ---------------------------- | --------------------------- | ------ |
| 62 of 176,710 (R1, R6, R8, R12, R14) | 0 of 24,725 (R16) | Passed |

Four of the failed rounds of R8 and R12 have no `File exists` in their logs: rounds 5471 and 8236 of R8, and rounds
42324 and 60567 of the 2,000-second loop of R12. They fit the same cause. The logs of three of them show a second
`git init` in one folder (`re-init: ignored --initial-branch=develop`). That of round 5471 shows a branch reference that
already existed and a working folder that was gone.

### V5 - The F4 failure message (M5)

On 2026-12-28, about 18:46 UTC, `--initial-branch=develop` was replaced by `--no-such-option` in a local edit that was not
committed. The failed test then shows the command, the folder and the stderr of `git` (the rest is its usage text):

```text
$ cargo test -p clippy-allow-reasons --test cli -- it_should_accept
thread 'it_should_accept_supported_documented_attribute_shapes' panicked at contrib/dev-tools/checks/clippy-allow-reasons/tests/cli.rs:369:59:
`git init --quiet --no-such-option` failed in /tmp/clippy-allow-reasons-2550333-1798483598584179776 with exit status: 129: error: unknown option `no-such-option'
```

### V6 - The pre-push hook on the branch of each pull request (M6)

`./contrib/dev-tools/git/hooks/pre-push.sh` on 2026-12-25, 19:47 to 19:51 UTC, load average 22.88 at the start and
21.65 at the end, `rustc` 1.100.1. All six steps passed, exit code 0. M6 stays open until the hook has also passed on
the branch of the second pull request.

On the branch of the second pull request, rebased on `develop` that day, the same hook ran on 2026-12-29, 13:23 to
13:27 UTC, load average 7.22 at the start and 25.58 at the end, `rustc` 1.100.1. All six steps passed, exit code 0.

## Failures and Follow-up

None.

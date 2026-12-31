---
semantic-links:
  skill-links:
    - fix-bug
    - write-unit-test
  related-artifacts:
    - docs/issues/closed/2972-2003-fix-flaky-cli-tests-that-reject-pre-push-runs/ISSUE.md
---

# Implementation Retrospective — Flaky CLI tests that reject pre-push runs (#2972)

## Purpose

Record what the work on issue #2972 showed about finding and fixing tests that fail only sometimes. This is a
blameless review of the approach.

## Outcome

The four reported tests no longer write a script and start it, or share a folder name. The loops had no failure
after the fixes, and the tests now say why they fail. The [evidence](manual-verification-evidence.md) has every run.

## What Went Well

1. The failure messages were improved before the fixes. The new message of F4 then showed its cause in a loop
   (R14): the folder of the second fixture already existed.
2. The number of rounds after each fix was calculated from the failure rate before it and written down before the
   loop started (R10, R15), so "no failure" has a stated meaning.
3. Each cause was also shown alone with a small probe (R2 to R4).

## What Changed During Implementation

- **One test binary in a loop was not enough load.** The test binaries of three packages at the same time showed
  F2, F3 and F4. Decision D1 had named another load.
- **A fourth package had the same pattern.** The hook fixture of `frontmatter-validator` also wrote a script and
  started it. It was not seen to fail, and it was changed too.
- **The poller drops the error of a failed login lookup.** The tests could not show `Text file busy`, so the loops
  used a temporary patch, and AC4 says what the tests report instead.
- **The fake `gh` had side effects.** Reviews of PR #3372 found that it could leave a `sleep` behind, and that the
  `PATH` of the tests could reach the real `gh`. Both were fixed, and the poller loops ran again (R13).
- **AC4 was met only in part when PR #3428 was merged.** The fixture's `git` commands reported their failure, but a failed
  run of the validator did not. The author checked the messages that the plan named (T13) and not the criterion itself.
  The independent review found it after the merge.

## Root Cause

Each fixture was correct when its test ran alone. The tests of one binary run as threads of one process, so an open
file and the clock are shared state. No written rule said so, and three packages had the script pattern.

## Improvements for Future Work

1. A test never writes a script and then starts it: the script is an executable file in the tree. A temporary folder
   comes from `tempfile`, not from a name made of the time. Owner: `.claude/skills/write-unit-test/SKILL.md`. Not
   changed here: it is outside the scope of the fix, and the maintainer decides whether to add it (finding F10 of
   the PR #3372 review audit).
2. Before a missing CI result holds a merge back, read what the job runs. The macOS job of PR #3428 got no runner in
   several attempts and was run again each time, but it only runs `cargo build`, which does not compile tests. Owner:
   the "Watching the Checks" section of `.claude/skills/wait-for-pr-review/SKILL.md`. Not changed here either.

## Avoiding Overcorrection

- A retry or a longer wait for these tests is not justified: it would hide the cause.
- Running the tests of one binary one after the other is not justified: the causes are removed.

## Evidence

- [Specification](ISSUE.md) and [manual verification evidence](manual-verification-evidence.md)
- PR #3332 (specification), PR #3372 (F1, F2, F3) and PR #3428 (F4)

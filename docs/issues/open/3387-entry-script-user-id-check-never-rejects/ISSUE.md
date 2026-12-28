---
schema-version: 1
doc-type: issue
issue-type: bug
status: planned
priority: p3
epic: null
github-issue: 3387
spec-path: docs/issues/open/3387-entry-script-user-id-check-never-rejects/ISSUE.md
branch: "3387-entry-script-user-id-check-never-rejects-spec"
related-pr: 3390
last-updated-utc: "2026-12-28 12:24"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - share/container/entry_script_sh
    - Containerfile
    - docs/containers.md
    - contrib/dev-tools/containers/tests/test-mounted-no-persistence-configuration.sh
    - .github/workflows/container.yaml
    - docs/issues/closed/2107-1978-activate-persistence-free-v3-runtime-composition/container-regression-test-refactor-plan.md
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #3387 - The container entry script's `USER_ID` check never rejects any value

## Goal

The container entry script rejects an invalid `USER_ID` before it changes anything, with one clear
error message, and the documentation says which values are valid.

## Background

### What happens

The container image starts as root and runs `share/container/entry_script_sh`. The script creates
a `torrust` user with the uid given in the `USER_ID` environment variable (default `1000`),
changes the owner of the storage directories to that uid, and then starts the tracker as that
user. Before creating the user it checks the value:

```sh
if [ -z "$USER_ID" ] && [ "$USER_ID" -lt 1000 ]; then
    echo "ERROR: USER_ID is not set, or less than 1000"
    exit 1
fi
```

The message says "not set, **or** less than 1000", but the condition joins the two tests with
`&&`. The two tests cannot both be true:

1. When `USER_ID` has a value, `-z` is false and `&&` skips the second test.
2. When `USER_ID` is empty, `-z` is true, but `[ "" -lt 1000 ]` is an error in the shell
   (`sh: out of range`), which counts as false.

So the body never runs, and every value goes on to `adduser`. The script has no `set -e`, so when
a later command fails, it continues with the next one.

The check has been like this since the script was added in `5da5a25e7` (2023-08-31).

### What was observed

Reproduced on the release image built from `develop` (see
[`manual-verification-evidence.md`](manual-verification-evidence.md)):

| `USER_ID`        | Result                                                                                                  |
| ---------------- | ------------------------------------------------------------------------------------------------------- |
| `1000` (control) | Tracker runs as uid 1000.                                                                               |
| `999`            | Not rejected. Tracker runs as uid 999.                                                                  |
| `0`              | Not rejected. `adduser` fails, storage is chowned to `0:0`, the script exits 1 at `cd /home/torrust`.   |
| empty or unset   | Not rejected. `[`, `adduser` and `chown` fail, the script exits 1 at `cd /home/torrust`.                |
| `abc`            | Not rejected. `adduser` and `chown` fail, the script exits 1 at `cd /home/torrust`.                     |
| `-5`             | Not rejected. `adduser` fails, `chown` reads the value as an option, the script exits 1.                |
| `65532`          | Not rejected. `adduser` fails (`number 65532 is not in 0..60000 range`), the script exits 1.            |

The message `ERROR: USER_ID is not set, or less than 1000` was printed in no case.

The tracker never ran as root: with `USER_ID=0` the container exits before the tracker starts.
That is an accident of the commands that follow (there is no `torrust` user and no
`/home/torrust`), not the work of the check.

### What it violates

The script's own error message states the rule: `USER_ID` must be set and must not be less than
1000. `docs/containers.md` says nothing about a lower limit; it only tells the operator to pass
`--env USER_ID="$(id -u)"` so the uid matches the owner of the host directories.

### Impact

`USER_ID` is set by the operator who runs the container. Nobody else can set it, so this is not
a security problem: it is a check that does not do its job.

- **An operator who sets an invalid value gets no clear error.** With an empty value, a value
  that is not a number, `0` or a value above 60000, the container exits with code 1 and the last
  error line is `can't cd to /home/torrust: No such file or directory`. The real cause
  (`adduser: invalid number ''`) is a few lines above, among the lines of the shell trace. An
  empty value is easy to produce: `USER_ID=$UNSET_VARIABLE` in a compose file or a script.
- **The script changes mounted directories before it fails.** With `USER_ID=0` and a host
  directory mounted on `/var/lib/torrust/tracker`, the host directory was left owned by
  `root:root` with mode `2770`, and the host user could no longer read it. With `USER_ID=abc` the
  owner did not change, but `chmod -R 2770` was still applied.
- **Values from 1 to 999 work today**, although the message says they are rejected. An operator
  whose host user has such a uid (a system account, for example) runs the tracker with it
  without a problem. Making the check do what the message says would break those deployments,
  so the fix keeps them working; see the decision below.

Nothing is wrong for an operator who uses the default or passes a valid uid of 1000 or more.

This was found while reading the script for issue #3125, which removes the script's shell trace.
After #3125 the failed commands are no longer shown next to their error lines, so a clear message
from the check matters more.

### Decision: which values are valid

The condition and the message disagree, so fixing the bug means choosing the rule. Two options
were considered:

- **Option A (chosen): accept any whole number from 1 to 60000.** Reject an empty value, a value
  that is not a whole number, `0`, and a value above 60000 (the limit of the BusyBox `adduser` in
  the image). Change the message to say so. Uids from 1 to 999 keep working, so no deployment
  that works today breaks. In this image the only users are `root`, `nobody` (65534) and
  `nonroot` (65532), so a uid below 1000 collides with nothing.
- **Option B (rejected): enforce the message as written.** Use `||`, and also reject a value that
  is not a number. Uids from 1 to 999 stop working. This is a breaking change for operators who
  use one.

The maintainer chose option A on 2026-12-28, in the session that drafted this specification.
The limit of 1000 comes from the convention that Linux distributions reserve lower uids for
system accounts. It protects nothing here: the image has no system accounts, the documentation
tells the operator to pass the uid that owns the host directories, whatever it is, and the first
regular user is not 1000 on every system (501 on macOS, for example).

Both options reject `0`: the script's purpose is to drop root, and a root tracker must not become
possible by accident if the later commands change.

## Scope

### In Scope

- Validate `USER_ID` in `share/container/entry_script_sh` before any command that creates a user
  or changes a file, and exit with a non-zero code and one clear message on stderr when it is
  invalid.
- A maintained regression test for the check.
- Document the valid values in `docs/containers.md`, and fix the variable name there: the section
  "Matching Ownership ID's of Host Storage and Container Volumes" calls it `USER_UID`.

### Out of Scope

- Removing the shell trace (`set -x`): issue #3125.
- Adding `set -e` or other general error handling to the script, and the script's `chmod -R 2770`
  on regular files.
- The entry script refactor planned in
  `docs/issues/closed/2107-1978-activate-persistence-free-v3-runtime-composition/container-regression-test-refactor-plan.md`
  (extract the script's policy so it can be tested without Docker). This fix must not make that
  plan harder; it does not implement it.
- Supporting uids above 60000.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: none known. The rule for valid values is an operator-facing contract of the
  image, recorded in this specification and in `docs/containers.md`.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

This work follows [`fix-bug`](../../../../.claude/skills/fix-bug/SKILL.md):

- **Analysis**: done. The condition uses `&&` where the message describes `||`; see Background.
- **Real-artifact reproduction**: done on the release image. Outcome: **Reproduced**. See
  [`manual-verification-evidence.md`](manual-verification-evidence.md).
- **Regression-test boundary**: selected below.
- **Red regression test**: planned (T2), before the fix.
- **Fix**: planned (T3).
- **Green test and like-for-like recheck**: planned (T4), repeating the cases of the evidence
  file on an image built with the fix.

## Regression Test Strategy

The defect is in a shell script that runs as root inside the image and depends on the image's
BusyBox `sh`, `adduser` and `chown`. No unit-test seam exists for it today: creating one is the
entry script refactor that is out of scope. The smallest maintained boundary that can fail for
the defect is a container test: run the release image with a given `USER_ID` and assert on the
exit code, on stderr and on the mounted directory.

The repository already has this boundary:
`contrib/dev-tools/containers/tests/test-mounted-no-persistence-configuration.sh`, which the
`container.yaml` workflow runs against the image it builds. The regression test is a second
script next to it, run by the same workflow job, with these cases:

| Case | `USER_ID`                         | Expected                                                                                                    |
| ---- | --------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| R1   | empty                             | Exit code not 0; the error message on stderr; the mounted directory keeps its owner and mode.               |
| R2   | `abc`                             | Same as R1.                                                                                                 |
| R3   | `0`                               | Same as R1.                                                                                                 |
| R4   | `-5`                              | Same as R1.                                                                                                 |
| R5   | `60001`                           | Same as R1.                                                                                                 |
| R6   | `999`                             | The command given to the entry script runs as uid 999.                                                      |
| R7   | the uid of the user running the test | The command given to the entry script runs as that uid (control).                                        |
| R8   | `1`                                  | The command given to the entry script runs as uid 1 (lowest valid value).                                |
| R9   | `60000`                              | The command given to the entry script runs as uid 60000 (highest valid value).                           |

Each case runs the entry script with a short command (`id -u`) instead of the tracker, as the
existing test does with `true`, so the test needs no ports and no waiting.

Red and green output and the final recheck go in `manual-verification-evidence.md`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                              | Notes / Expected Output                                                                                                                                                      |
| --- | ------ | --------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T0  | DONE   | Reproduce the bug                 | Outcome `Reproduced`, recorded in `manual-verification-evidence.md`.                                                                                                         |
| T1  | DONE   | Record the maintainer's decision  | Option A (1 to 60000), recorded in Background and in the progress log.                                                                         |
| T2  | TODO   | Add the regression test, seen red | The new container test script with cases R1 to R9, run against an image without the fix. Expected output: R1 to R5 fail, R6 to R9 pass; recorded as the red run.    |
| T3  | TODO   | Fix the check                     | `USER_ID` is validated before `adduser`. Depends on T1.                                                                                                                      |
| T4  | TODO   | Green run and recheck             | The regression test passes on an image built with the fix; the cases of the evidence file are repeated on that image and recorded. The workflow runs the new script.          |
| T5  | TODO   | Update the documentation          | `docs/containers.md` states the valid values and uses the name `USER_ID` everywhere.                                                                                         |

## Commit Points

| Task | Coherent change set                                               | Commit policy                                        |
| ---- | ----------------------------------------------------------------- | ---------------------------------------------------- |
| T2   | The regression test script and the workflow step that runs it     | Commit after the red run is recorded.                |
| T3   | The fix in `share/container/entry_script_sh`                      | Commit after focused validation and required review. |
| T4   | The green run and the recheck in `manual-verification-evidence.md` | Commit after the recheck.                            |
| T5   | `docs/containers.md`                                              | Commit after `linter all`.                           |

T1 changed only this specification. Use a Conventional Commit message with the narrow affected
scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/entry-script-user-id-check-never-rejects/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation, or the progress log records that the maintainer agreed that the task is really simple
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-28 11:41 UTC - Claude Code (Claude Fable 5.2) - Drafted the specification. Reproduced the bug on the release image built from `develop`; outcome `Reproduced`. The suspicion came from reading the script during issue #3125. - [`manual-verification-evidence.md`](manual-verification-evidence.md)
- 2026-12-28 12:10 UTC - Claude Code (Claude Fable 5.2) - The maintainer reviewed the draft in the drafting session on 2026-12-28, chose option A (accept `USER_ID` from 1 to 60000) and asked to create the issue. Created issue #3387 and moved the specification to `docs/issues/open/`. GitHub did not store the issue type `Bug`, because the creating account has no push access; a maintainer has to set it. The specification goes in a spec-only pull request (the default).
- 2026-12-28 12:19 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only pull request #3390.

## Acceptance Criteria

- [ ] AC1: With `USER_ID` empty, unset, not a whole number, `0`, negative or above 60000, the
      container exits with a non-zero code and one error message on stderr that names `USER_ID`
      and the valid values.
- [ ] AC2: With `USER_ID` from 1 to 999 the tracker runs as that uid, as before.
- [ ] AC3: When the value is rejected, the script has created no user and has changed no owner
      or mode of a mounted directory.
- [ ] AC4: With the default and with `USER_ID="$(id -u)"` for a uid of 1000 or more, the tracker
      runs as that uid, as before.
- [ ] AC5: The regression test was seen red before the fix and green after it, and the
      `container.yaml` workflow runs it.
- [ ] AC6: `docs/containers.md` states the valid values of `USER_ID` and does not call the
      variable `USER_UID`.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- The new container regression test and the existing
  `contrib/dev-tools/containers/tests/test-mounted-no-persistence-configuration.sh`, both against
  a release image built with the fix
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                  | Human-oriented command/steps                                                                                              | Expected Result                                                           | Status | Evidence                                              |
| --- | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- | ------ | ----------------------------------------------------- |
| M0  | Reproduce the bug before the fix          | `docker run -d -e USER_ID=<value> <image>` for `1000`, `999`, `0`, empty, `abc`, `-5`, `65532`; inspect state, logs, uid  | The check rejects no value (the bug)                                      | DONE   | `manual-verification-evidence.md` sections V1 to V8   |
| M1  | Invalid values are rejected after the fix | The same commands for `0`, empty, `abc`, `-5`, `65532` on an image built with the fix                                     | Exit code not 0, one clear error message, no other error line             | TODO   | `manual-verification-evidence.md`                     |
| M2  | `999` after the fix                       | The same command for `999`                                                                                                | The tracker runs as uid 999                                               | TODO   | `manual-verification-evidence.md`                     |
| M3  | Mounted directory is untouched            | The V7 steps with `USER_ID=0` and `USER_ID=abc`                                                                           | The host directory keeps its owner and mode                               | TODO   | `manual-verification-evidence.md`                     |
| M4  | Valid value still works                   | The same command for `1000`                                                                                               | The tracker runs as uid 1000                                              | TODO   | `manual-verification-evidence.md`                     |

### Disposable Verification Scripts

[`evidence/repro.sh`](evidence/repro.sh) ran the reproduction cases. It verifies nothing by
itself: it runs one container and collects its state, logs and process owner into a text file, so
every case is collected the same way. A maintained Rust test is not suitable for collecting
human-readable evidence of a container run. The script stays in the issue folder as part of the
evidence; the implementer reuses it for the final recheck, and the maintained check is the
regression test of T2.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |

## Risks and Trade-offs

- **Breaking a working deployment.** A container that starts today must still start. Uids from 1
  to 999 stay valid (cases R6 and M2). The values that become rejected already fail today, later
  and less clearly.
- **Number test in BusyBox `sh`.** `[ "$x" -lt 1000 ]` is an error, not false, for a value that is
  not a number. Mitigation: test that the value contains only digits before comparing it, and
  cover it with cases R2 and R4.
- **Assumption**: the runtime image keeps BusyBox `adduser`, whose upper limit is 60000. If the
  base image changes, cases R5 and R9 show it.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Related issues: #3125 (the script's shell trace; this bug was found while reading the script
  for it), #2107 (closed; its container regression-test refactor plan covers the entry script)
- Related PRs: none
- Related ADRs: none

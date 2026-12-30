---
schema-version: 1
doc-type: epic
status: planned
epic: null
github-issue: 3460
spec-path: docs/issues/open/3460-rust-container-entry-point/EPIC.md
epic-owner: null
last-updated-utc: "2026-12-30 23:00"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - share/container/entry_script_sh
    - Containerfile
    - src/console/ci/e2e/tracker_container.rs
    - src/console/ci/e2e/logs_parser.rs
    - src/bootstrap/logging/record.rs
    - docs/logging.md
    - docs/containers.md
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md
    - docs/issues/closed/2107-1978-activate-persistence-free-v3-runtime-composition/container-regression-test-refactor-plan.md
---

<!-- skill-link: create-issue -->

# EPIC #3460 - Replace the container entry script with a Rust entry point that writes JSON records

Standalone. Related: #2758 (the output contract migration), #3125 (the entry script's shell
trace), #3387 (the script's `USER_ID` check), #2766 (the daemon's JSON logs) and #2107 (the entry
script refactor plan).

## Goal

When the tracker container starts, or fails to start, everything its entry point has to say is on
standard error as JSON records in the tracker's record shape, with the target `ENTRYPOINT`, and
nothing is on standard output. A log collector parses the whole stream of the container and finds
the reason of a failed start in it.

To get there, a Rust program replaces the shell entry script, and its behavior is covered by unit
tests and by maintained tests that run the release image.

## Why This Is Needed

### How the container starts

1. The image's entry point is `/usr/local/bin/entry.sh`, a copy of `share/container/entry_script_sh`.
   The runtime image is `gcr.io/distroless/cc-debian13:debug`, so the script runs in BusyBox `sh`
   (BusyBox 1.37.0), with the BusyBox tools and nothing else: no `jq`, no Python, no `iconv`.
2. The script creates the `torrust` user with the uid in `USER_ID`, sets the ownership and the mode
   of three folders, installs a default configuration when none is mounted (which one depends on
   `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER`), writes a message of the day (which
   depends on `RUNTIME`), and ends with `exec /bin/su-exec torrust "$@"`.
3. The `exec` replaces the shell with the tracker, which inherits the same standard output and
   standard error. Since #2766 the tracker writes one flat JSON record per line on standard error
   and nothing on standard output (`docs/logging.md`).

So an operator, and a log collector, see one stream written by two programs.

### What the script writes today

Measured on the release image (`prototype-evidence.md`, sections E3, E5, E7 and E8):

| Source | Stream | Form | After #3125 |
| ------ | ------ | ---- | ----------- |
| The `set -x` trace (66 lines on a normal start) | stderr | plain text | removed |
| `Error: Unsupported Database Type: "<value>".` and its second line, exit `1` | **stdout** | plain text | unchanged |
| `ERROR: running in unknown mode: "<value>"`, exit `1` | **stdout** | plain text | unchanged |
| `ERROR: USER_ID is not set, or less than 1000`, exit `1` | **stdout** | plain text | unchanged; never written today (#3387) |
| The errors of the tools the script calls (`adduser`, `chown`, `chmod`, `mkdir`, `install`, `cd`, `su-exec`) | stderr | plain text | unchanged, except `adduser` on a restart, which #3125 fixes |
| The errors of the shell itself (for example `sh: out of range`) | stderr | plain text | unchanged |
| What the script did on a normal start (the user, the configuration it installed) | nowhere | | nowhere: only the trace showed it |

### The problems

- **A failed start is invisible to a JSON collector.** The two messages that can be reached today
  are plain text on standard output. A collector that reads the JSON stream on standard error gets
  no record at all for a container that exits `1`. The recipe of `docs/logging.md` for this
  question, `jq -c 'select(.kind == "startup_failure")'`, finds nothing.
- **The contract.** The global CLI output contract classifies the daemon as `no-stdout-result`:
  nothing on standard output, NDJSON on standard error, no plain text at any verbosity. Issue #3125
  makes that true for a normal start of the container. It stays false for every failed start, and
  for a start with a configuration mounted read-only.
- **The script does not stop when a step fails.** A wrong `USER_ID` gives four lines from four
  tools, and the exit code comes from the last one.
- **The trace was the only record of what the script did.** After #3125 nothing says which default
  configuration was installed.
- **The logic cannot be tested without the image.** The refactor plan of #2107 already asks for the
  script's policy to be extracted and tested, "before making further non-trivial changes to the
  linked container behavior".

### Why not in shell

A prototype of the records in BusyBox `sh` works on the release image (`prototype-evidence.md`,
E5), and it showed the limits: correct JSON escaping needs a lossy filter, the clock needs a trick,
and the shell's own error lines escape any wrapper unless the whole standard error is captured
through a file and an exit trap. That is not simple orchestration any more, and it can only be
tested by running the image. The comparison of the four options is decision D6.

## Decisions

All taken by the maintainer on 2026-12-30, in the session that drafted this EPIC. The alternatives,
what speaks for and against each, and the reason of each choice are in
[decision-record.md](decision-record.md), under the same identifiers.

| ID  | Question | Decision |
| --- | -------- | -------- |
| D1  | Which events are records | The failures, and three `INFO` state lines on a normal start: `Created the runtime user` or `Kept the existing runtime user` (`user`, `user_id`); `Installed the default configuration` (`source`, `path`) or `Kept the existing configuration` (`path`); `Starting the command as the runtime user` (`user`, `command`, the program path only). |
| D2  | How a reader tells the source | The target `ENTRYPOINT`. No new key. |
| D3  | The failure record | Kind `startup_failure`, level `ERROR`, on standard error, with `error` and `exit_code`, as the tracker's. |
| D4  | Timestamps | The clock of the Rust program, in the tracker's format. Follows from D6. |
| D5  | Failed steps | Every failed step is fatal: the start stops at the first one with one `startup_failure` record. No raw text of a tool reaches standard error. The entry point leaves a mounted configuration untouched: it changes the owner and the mode only of what it installs and of the data and log folders. |
| D6  | Shell or Rust | A Rust entry point. It keeps `su-exec` for the privilege drop and completes items 1 and 2 of the #2107 refactor plan. |
| D7  | EPIC #2758 or standalone | Standalone, related to #2758. |
| D8  | JSON escaping | `serde_json`, through the tracker's record code. Follows from D6. |
| D9  | Exit codes | `2` when the entry point rejects a value of the environment before it does anything (`USER_ID`, the driver, `RUNTIME`); `1` when a step fails after that. |
| D10 | One issue or an EPIC | An EPIC with sub-issues. |
| D11 | Where the entry point's code lives | A package of its own in the tracker workspace, as a default member, so its tests run in the container build with the other product crates. Not a binary of the main crate, not a third workspace. |

Breaking changes are accepted, because 4.0.0 is a major version (D5, D9).

The exact messages and field names of D1 and D3 are fixed in the specification of the sub-issue
that implements them.

## Scope

### In Scope

- A Rust program, in a package of its own in the tracker workspace, that does what
  `share/container/entry_script_sh` does and replaces it as the entry point of the image, with the
  decisions above.
- Unit tests of its policy (which configuration to install, which values to reject) and of its
  records, without Docker.
- Maintained tests that run the release image: a normal start, a restart, a configuration mounted
  read-only, and each failed start.
- An ADR for the Rust entry point.
- Docs: `docs/logging.md` (the table of targets, the kinds, "Changes in 4.0.0"),
  `docs/containers.md` (what the entry point logs, the exit codes, how to debug it).

### Out of Scope

- The `set -x` trace and the restart line of `adduser`: issue #3125, done on 2026-12-30.
- The `USER_ID` check that never rejects: issue #3387, a bug, which lands first. The Rust entry
  point keeps the corrected check.
- `run_id` on the entry point's records. Sub-issue SI-22 of EPIC #2387 plans a `run_id` on every
  record, generated by the tracker; the entry point runs before the tracker exists, so its records
  cannot carry it, and SI-22 must exempt them. This EPIC only records the interaction.
- The tracker's own records.
- Items 3 to 5 of the #2107 refactor plan.
- The line that the close-out of EPIC #2758 (#2770) needs about the entry point's gap. It belongs
  to that issue.

## Dependencies

- **#3125, done on 2026-12-30.** It removed the trace and added the strict check of the e2e runner
  (`non_json_lines` in `src/console/ci/e2e/logs_parser.rs`, which returns the lines that are not
  JSON objects) that the tests of this EPIC reuse. It edited the same script.
- **#3387 first.** It is a bug in the same file, and bugs go before features.
- **#3124** (a shared crate for the output contract) is the clean way to reuse the record code,
  which is in the root package today (`src/bootstrap/logging/record.rs`). It is not a hard
  dependency: if it has not landed when sub-issue 1 starts, the new package depends on the root
  package and the ADR records the move to the crate (D11).

## Architectural Decisions

- Related ADRs: `docs/adrs/20260519000000_define_global_cli_output_contract.md`,
  `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`,
  `docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md`.
- ADR to create, in sub-issue 1: "Replace the container entry script with a Rust entry point". It
  records D5, D6, D9 and D11, and the design questions that are still open:
  - The name and the folder of the package, and how it gets the record code (D11).
  - How the user is created: by the program, or by running the BusyBox tool and capturing its
    output.
  - How the hand-over is done. It must be an `exec` and not a child, so the tracker stays process 1
    and receives the signals, as `docs/containers.md` describes.
  - Whether `share/container/entry_script_sh` is deleted or kept as one `exec` line.

## Subissues

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

The rows are provisional: the Rust entry point was not prototyped, so the split is an estimate. A
row may be split when its specification is written.

| Order | Issue | Local Spec | Status | Notes |
| ----- | ----- | ---------- | ------ | ----- |
| 1 | #[To be assigned] - The entry point's policy and records as tested Rust code, with its ADR | To be drafted | TODO | A new package, a default member of the workspace (D11). No change to what the image runs. The ADR; a module that, from the environment and the state of the configuration folder, returns what to do or a failure; the functions that write the records of D1 and D3. Unit tests only. |
| 2 | #[To be assigned] - Maintained tests that run the release image | To be drafted | TODO | Item 2 of the #2107 plan. A Rust test under `src/console/ci/` that runs the image once per scenario and asserts the exit code, the two streams and the files. It first covers what already holds with the shell script: a normal start with each default configuration, a kept configuration, a restart. It reuses the strict-check function of #3125. It is the safety net for sub-issue 3. Depends on #3125. |
| 3 | #[To be assigned] - The Rust entry point replaces the script in the image | To be drafted | TODO | The program performs the steps, writes the records and runs `su-exec`; the `Containerfile` uses it; the shell logic is removed. The behavior changes of D5 and D9 land here, with their scenarios added to the tests of sub-issue 2 (each failed start, the read-only configuration) and the docs. Depends on 1, 2 and #3387. The largest row; the first candidate for a split. |
| 4 | #[To be assigned] - Close the EPIC | To be drafted | TODO | Last. Manual verification of the whole on the release image, the notes of the contract ADR, `docs/issues/` bookkeeping. |

## Delivery Strategy

The sub-issues are done one at a time, in the order of the table: each needs the previous one
merged. Nothing runs in parallel.

Each sub-issue's specification is written when its turn comes, after its predecessor is merged, so
that it is written against the code as it is then. Each goes through the usual steps: a draft, the
maintainer's review, the GitHub issue, a spec-only pull request, then the implementation.

For each subissue implementation in this EPIC, the default completion policy is:

1. Run automatic checks (`linter all`, relevant tests, pre-push checks when applicable).
2. Run manual verification scenarios and record evidence.
3. Re-review acceptance criteria after implementation and update verification evidence.
4. Complete an evidence-based implementation review. Create or update an
   issue-local retrospective for reusable lessons, material design changes, or
   meaningful deviations from the plan; otherwise record why one was unnecessary
   in the issue progress log.

### Phase 1 - The logic, tested without the image (sub-issue 1)

- Outcome: the ADR is accepted; the policy and the records exist as Rust code with unit tests. The
  image is unchanged.
- Exit criteria: the unit tests cover each decision of D1, D3 and D9 and the hostile values of
  `prototype-evidence.md` section E4.

### Phase 2 - The safety net (sub-issue 2)

- Outcome: CI runs the release image per scenario and fails on a wrong exit code, on any output on
  standard output and on any line of standard error that is not a JSON object.
- Exit criteria: the tests are green on the image with the shell script, for the scenarios that
  hold with it.

### Phase 3 - The switch (sub-issue 3)

- Outcome: the image starts through the Rust entry point. Every failed start gives one
  `startup_failure` record and the exit code of D9.
- Exit criteria: the tests of phase 2 are still green; the new scenarios were red on the image
  before the switch and are green after it; the docs describe the new behavior.

### Phase 4 - Close (sub-issue 4)

- Outcome: the scenarios below are run by hand on the release image and recorded; the EPIC is
  closed.

## Scenarios the EPIC must cover

Each sub-issue takes the scenarios it implements into its own verification plan, as automatic tests
where it can and as manual scenarios always. The close-out runs all of them by hand.

| ID  | Scenario | Steps | Expected result |
| --- | -------- | ----- | --------------- |
| M1  | Normal start, no mounted configuration | `docker run -e USER_ID=$(id -u) <image>`, stop after the tracker is up | stdout empty; every stderr line JSON; the three `ENTRYPOINT` state lines first, naming the no-persistence default configuration |
| M2  | Normal start with a driver | The same with `-e TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER=sqlite3` | The configuration line names the SQLite default |
| M3  | A mounted configuration is kept | Mount a folder that holds a `tracker.toml` | A line says the existing configuration was kept; the file, its owner and its mode are unchanged |
| M4  | Unsupported driver | `-e TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER=oracle` | Exit `2`; stdout empty; one `startup_failure` record that names the variable, the value and the supported drivers |
| M5  | Unknown mode | `-e RUNTIME=foo` | The same, naming `RUNTIME` |
| M6  | Wrong user id | `-e USER_ID=abc`, `-e USER_ID=` and `-e USER_ID=500` | The same, naming `USER_ID` |
| M7  | A step fails | `--read-only` (the user cannot be created) | Exit `1`; one `startup_failure` record that names the step; no raw line |
| M8  | Hostile values | The driver variable set to a value with a quote and a backslash, then to one with a line feed and a tab | Every line valid JSON; the value readable in `error` |
| M9  | The documented queries | On the logs of M1 and M4: `jq -c 'select(.target == "ENTRYPOINT")'` and `jq -c 'select(.kind == "startup_failure")'` | The first returns only the entry point's records; the second returns the failure of M4 |
| M10 | Debugging the entry point | The command `docs/containers.md` gives | It works as documented |
| M11 | A configuration mounted read-only | `-v <file>:/etc/torrust/tracker/tracker.toml:ro` | The tracker starts with that configuration; the file's owner and mode are unchanged; no record about ownership and no raw line |
| M12 | A restarted container | `docker run --name <n> <image>`, then `docker start -a <n>` | Every stderr line of the second start is JSON; the user line says the user was kept |

## Progress Tracking

### Workflow Checkpoints

- [x] Epic spec drafted in `docs/issues/drafts/`
- [x] Epic spec reviewed and approved by user/maintainer
- [x] GitHub epic issue created and issue number added to this spec
- [ ] Subissues created and linked in this spec
- [ ] Subissue statuses kept up to date in the `Subissues` table
- [ ] For each implemented subissue: automatic checks completed and recorded
- [ ] For each implemented subissue: manual verification completed and recorded
- [ ] For each implemented subissue: acceptance criteria reviewed post-implementation
- [ ] For each implemented subissue: implementation completion review recorded
- [ ] Epic acceptance criteria reviewed and checked off
- [ ] Epic issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-28 18:40 UTC - Claude Code (Claude Fable 5.2) - Drafted a specification of one issue with
  nine open decisions (D1 to D9), after measuring the script, the BusyBox tools, four escapers, two
  ways to capture raw errors and a prototype of the whole script on the release image
  (`prototype-evidence.md`).
- 2026-12-29 - Claude Code (Claude Fable 5.2) - Added what the implementation of #3125 found: the
  restart line, which #3125 fixes, and the read-only configuration, which is left to this work.
  Reproduced both (evidence E7 and E8).
- 2026-12-30 17:33 UTC - Claude Code (Claude Fable 5.2) - The maintainer decided the ten points on 2026-12-30,
  one at a time, in the drafting session: D6 (a Rust entry point), D5 (every failed step is fatal;
  a mounted configuration is left untouched), D1 (three state lines), D2 (the target
  `ENTRYPOINT`), D3 (`startup_failure`), D9 (exit `2` and `1`), D7 (standalone) and D10 (an
  EPIC); D4 and D8 follow from D6. Rewrote the draft as this EPIC and moved the alternatives and
  the reasons to `decision-record.md`.
- 2026-12-30 17:43 UTC - Claude Code (Claude Fable 5.2) - Before approving, the maintainer raised where the
  entry point's code lives, given the planned split of the Cargo workspace (D11, open). Recorded
  the options and the facts found; asked for the state of the split, which EPIC #2003 owns.
- 2026-12-30 17:44 UTC - Claude Code (Claude Fable 5.2) - Recorded the answer about the split (still a draft,
  nothing decided, no rule for this kind of crate) and a recommendation for D11 in
  `decision-record.md`. D11 is still open.
- 2026-12-30 17:47 UTC - Claude Code (Claude Fable 5.2) - The maintainer decided D11: a package of its own in
  the tracker workspace, as a default member.
- 2026-12-30 22:50 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the EPIC draft on
  2026-12-30, in the drafting session, and asked for the GitHub issue and the spec-only pull
  request.
- 2026-12-30 22:53 UTC - Claude Code (Claude Fable 5.2) - Created the GitHub issue #3460 and moved the
  specification to `docs/issues/open/3460-rust-container-entry-point/`. GitHub did not store the
  `EPIC` label, because the account that created the issue cannot set labels; a maintainer adds
  it.
- 2026-12-30 22:55 UTC - Claude Code (Claude Fable 5.2) - Updated the branch to `develop`, where #3125 is
  merged and closed since 2026-12-30, and changed the lines that said it lands first.
- 2026-12-30 23:00 UTC - Claude Code (Claude Fable 5.2) - Opened the spec-only pull request #3461.

## Acceptance Criteria

- [ ] AC1: On a normal start of the release image, standard output is empty and every non-empty
  line of standard error is a JSON object; the lines before the tracker's first record are the
  three state lines of D1, with the target `ENTRYPOINT` and the keys `timestamp`, `level`,
  `kind`, `target`, `message` in that order.
- [ ] AC2: For each rejected value of the environment (`USER_ID`, the database driver, `RUNTIME`),
  the container exits `2`, standard output is empty, every line of standard error is a JSON
  object, and the last one is a `startup_failure` record with the target `ENTRYPOINT`, the level
  `ERROR`, an `error` that names the variable and its value, and `exit_code`.
- [ ] AC3: When a step fails after that, the same holds with exit `1` and an `error` that names
  the step; the start stops at that step.
- [ ] AC4: A value with a quote, a backslash, a line feed, a tab, another control byte or a byte
  that is not valid UTF-8, given in the database driver variable, still produces only valid JSON
  lines.
- [ ] AC5: A container with a `tracker.toml` mounted read-only starts, and the entry point does not
  change that file's owner or mode. A restarted container starts with JSON lines only.
- [ ] AC6: Maintained automatic tests fail when the entry point writes a line that is not a JSON
  object, on a normal start and on each failed start, and name the line.
- [ ] AC7: The entry point's policy and records have unit tests that run without Docker.
- [ ] AC8: The shell logic that the Rust entry point replaced is removed from the image.
- [ ] AC9: The ADR is accepted; `docs/logging.md` lists the target `ENTRYPOINT`, the kinds the
  entry point writes and the "Changes in 4.0.0" entries; `docs/containers.md` describes the
  records, the exit codes and how to debug the entry point.
- [ ] All required subissues are created and linked.
- [ ] Implementation order is explicit and justified.
- [ ] Dependencies and blockers are documented and current.
- [ ] Epic status reflects actual state of linked subissues.
- [ ] Every completed subissue includes automated verification evidence.
- [ ] Every completed subissue includes manual verification evidence.
- [ ] Every completed subissue includes post-implementation acceptance criteria review.
- [ ] Every completed subissue includes an implementation completion review.
- [ ] Documentation and governance updates are included when required.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   | M1, M2, M3, M9 |
| AC2   | TODO                   | M4, M5, M6 |
| AC3   | TODO                   | M7 |
| AC4   | TODO                   | M8, unit tests |
| AC5   | TODO                   | M11, M12 |
| AC6   | TODO                   | red and green runs of the release-image tests |
| AC7   | TODO                   | sub-issue 1 |
| AC8   | TODO                   | sub-issue 3 |
| AC9   | TODO                   | PR diffs |

## Risks and Trade-offs

- **The size is not measured.** The Rust entry point was not prototyped; the estimate is three to
  five pull requests. Mitigation: sub-issue 1 changes nothing in the image, and its ADR settles the
  open design questions before the larger rows are specified.
- **The start path of the image changes, and the new program runs as root.** A mistake means a
  container that does not start, or one that starts with the wrong owner. Mitigation: the
  release-image tests land before the switch, the existing regression
  (`contrib/dev-tools/containers/tests/test-mounted-no-persistence-configuration.sh`) and the e2e
  runners keep running, and `su-exec` stays for the privilege drop.
- **Breaking changes for operators.** A script that reads standard output for
  `Unsupported Database Type` finds nothing; the exit code of a wrong value changes from `1` to
  `2`; a setup that only worked because the script ignored a failed step stops starting.
  Mitigation: accepted for 4.0.0, and listed in "Changes in 4.0.0".
- **A mounted configuration that the runtime user cannot read** is not reported by the entry point;
  the tracker fails a moment later with its own `startup_failure` record (D5).
- **The contract gap of the container outlives EPIC #2758** (D7). Mitigation: the close-out of that
  EPIC records it with a link to this one.
- **Assumption:** #3387 is merged before sub-issue 3 starts. If it is not, the plan is checked
  again against the script as it is then.

## References

- Related issues: #2758 (EPIC; this work is related, not a sub-issue), #3125 (the trace;
  done), #3387 (the `USER_ID` check; lands first), #2766 (the daemon's JSON logs), #2107 (the
  entry script refactor plan), #3124 (a shared crate for the output contract), #2387 (the lifecycle
  logging convention; its SI-22 adds `run_id`), #2770 (the close-out of EPIC #2758)
- Related PRs: #3461 (this specification), #3383 (the specification of #3125)
- Related ADRs: `docs/adrs/20260519000000_define_global_cli_output_contract.md`,
  `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`,
  `docs/adrs/20261214173840_define_the_lifecycle_logging_convention.md`
- Decisions: [decision-record.md](decision-record.md)
- Evidence: [prototype-evidence.md](prototype-evidence.md)

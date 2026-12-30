---
schema-version: 1
doc-type: issue
issue-type: bug
status: done
priority: p1
epic: 2758
github-issue: 3125
spec-path: docs/issues/closed/3125-2758-entry-script-shell-trace-on-stderr/ISSUE.md
branch: "3125-entry-script-xtrace"
related-pr: 3421
last-updated-utc: "2026-12-30 12:08"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - share/container/entry_script_sh
    - src/console/ci/e2e/tracker_container.rs
    - src/console/ci/e2e/logs_parser.rs
    - docs/logging.md
    - docs/containers.md
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md
---

<!-- skill-link: create-issue -->

# Issue #3125 - The container entry script writes a shell trace (`set -x`) on stderr, mixed with the JSON logs

**Parent EPIC:** #2758 (row 15). Follow-up of issue 7 (#2766), whose manual scenario M3 failed
because of this trace.

## Goal

With the default configuration of the image, every line the tracker container writes on standard
error is a JSON record, as the global CLI output contract requires of the daemon.

## Background

### What happens

1. The image's entry point is `/usr/local/bin/entry.sh`, a copy of `share/container/entry_script_sh`.
   The runtime image is `gcr.io/distroless/cc-debian13:debug`, so the script runs in BusyBox `sh`
   (ash), not in bash.
2. The script's fifth line is `set -x`. From there on, the shell writes every command it runs, with
   a leading plus sign and a space, to standard error before running it: the helper functions, `adduser`, `mkdir`,
   `chown`, `chmod`, the configuration selection, the message of the day.
3. At the end the script runs `exec /bin/su-exec torrust "$@"`, which replaces the shell with the
   tracker. The tracker inherits the same standard error.
4. Since #2766 the tracker writes its logs on standard error, one JSON record per line
   (ADR `20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`).
5. So `docker logs <container>` shows the trace lines first and the JSON records after them, on
   the same stream. In a run of the release image with the default configuration, standard error
   had 120 lines: 66 trace lines and 54 JSON records (issue #2766, manual scenario M3).

### Which contract it breaks

The global CLI output contract (ADR `20260519000000_define_global_cli_output_contract.md`) classifies
`torrust-tracker` as `no-stdout-result`: nothing on standard output, NDJSON on standard error, "no plain
text on either channel, at any verbosity level". The container is how most operators run the daemon,
and the operator sees one stream: the entry script's and the tracker's together.

### Impact

- A log collector that parses every line (Loki, Fluent Bit, Vector with a JSON parser) gets one
  parse error per trace line, 66 at every start.
- `docs/logging.md` has to tell readers to filter with `jq -cR 'fromjson?'` in a container, and
  the recipes on that page fail on the first trace line when the filter is left out.
- The e2e runner still works: `RunningServices::parse_from_logs` skips lines that are not JSON.
  So nothing in CI fails today, and nothing in CI would notice if another non-JSON line appeared.

### Who reads the trace

Nobody. Searched in the tree on 2026-12-02, and checked again on 2026-12-28 on `develop` at
`bd4d189bf` (the entry script and the `Containerfile` did not change in between) (`grep -rn "entry_script\|set -x\|xtrace"`, the
workflows, `tests/`, `src/console/ci/`):

- `Docker::logs` (`src/console/ci/e2e/docker.rs`) returns the container's standard error;
  `logs_parser.rs` reads only JSON objects; `logs_hold_a_panic` in `tracker_container.rs` looks only
  for a JSON record with `"kind":"panic"`.
- `.github/workflows/container.yaml` and the `docker-e2e` job of `testing.yaml` run the e2e
  runners against the image and read nothing else from its logs.
- The qBittorrent e2e runner only points the user to `docker compose logs`.
- `docs/containers.md` shows sample output with JSON records only; `docs/logging.md` names the trace
  (issue #3125) and the `fromjson?` filter.

The trace is a debugging aid for the script itself (permissions, user creation, the configuration
picked for a fresh mount; see #2107).

## Options

| Option | What changes | For | Against |
| ------ | ------------ | --- | ------- |
| A. Remove `set -x` (chosen) | Delete the line. | Smallest change. The stream is clean on every normal start. Nothing new to document or maintain. | Getting the trace needs a longer command (below). |
| B. Opt-in trace | `set -x` only when a variable such as `TORRUST_TRACKER_DEBUG_ENTRYPOINT` is set. | Default stream is clean; easy to turn on, also in Compose. | A new public variable to document and support, for something Docker already does. |
| C. Send the trace elsewhere | `BASH_XTRACEFD` does not exist in BusyBox ash. The only POSIX way is to redirect the whole script's standard error to a file (`exec 2>>file`) and restore it before `exec su-exec`. | Trace kept always. | It also hides the real errors of `adduser`, `chown` or `install` in a file inside the container, the script must restore the stream on every path, and the file needs a home and a cleanup. |
| D. Make the trace JSON | Change the trace prefix (`PS4`) so each line starts like a JSON object. | One format on the stream. | Not possible: the shell only sets the prefix, so the command is not escaped and the object is never closed. Tried in the image: `{"target":"ENTRYPOINT","trace":"echo 'hello "world"'`. The image has no tool to filter the trace through. |

**Decision (maintainer, 2026-12-28): A.** The trace is still available on demand, without changing
the image, by running the script under `sh -x`:

```sh
docker run --entrypoint /bin/sh <image> -x /usr/local/bin/entry.sh /usr/bin/torrust-tracker
```

Tried on 2026-12-28 on the release image with the script mounted without its `set -x` line: a normal
start wrote 50 lines on standard error, all JSON; the command above wrote the same 50 records after
66 trace lines. The fix documents this command in `docs/containers.md`.

## Scope

### In Scope

- `share/container/entry_script_sh`: remove `set -x`, and add the `torrust` user only when it does
  not exist, so a restarted container writes no plain-text line (T5).
- A maintained regression check: the e2e runner fails when the tracker container's standard error
  has a line that is not a JSON object (see Regression Test Strategy).
- Docs: `docs/logging.md` (drop the container trace paragraph, keep `fromjson?` for `cargo run`),
  `docs/containers.md` (how to get the trace when debugging the script), the "Where the convention
  stops" list of `docs/logging.md`, the EPIC row 15.

### Out of Scope

- **The entry script's own events and errors as JSON records.** The trace is a debugging aid, but a
  few things the script does matter in production: which default configuration it installed, and
  above all its three error messages (`ERROR: USER_ID is not set...`, `Error: Unsupported Database
  Type...`, `ERROR: running in unknown mode...`), which today are plain text on standard output, so
  a JSON collector never sees why the container did not start. The script could write them in the
  tracker's record shape with its own `target` (tried in the image with `printf`, `date` and `sed`
  of BusyBox). That needs its own decisions (which events, the field that names the source, the
  whole-second timestamps of BusyBox `date`, the raw errors of the tools the script calls, shell or
  the refactor of #2107), so the maintainer decided on 2026-12-28 that it is a separate issue.
- The `USER_ID` guard `[ -z "$USER_ID" ] && [ "$USER_ID" -lt 1000 ]`, which looks like it can never
  be true. It is being reproduced separately and gets its own issue if confirmed.
- The structure of the script (#2107 plans a refactor).

## Architectural Decisions

- Related ADRs: `docs/adrs/20260519000000_define_global_cli_output_contract.md`,
  `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`.
- ADRs to create: none known.

## Design and Ownership Review

Not applicable: one shell line and one assertion over a string the runner already reads.

## Bug-Fix Process

Following [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md):

1. **Analysis.** Done above: `set -x` in the entry script writes the trace on the standard error
   that the tracker inherits through `exec`.
2. **Reproduction.** On a release image built from `develop`, run with the default configuration
   and split `docker logs` into its two streams. Recorded in
   [manual-verification-evidence.md](manual-verification-evidence.md) section V1.
3. **Regression test boundary.** The e2e runner's tracker container (see below).
4. **Red.** Run the e2e runner with the check against the image built before the fix; it must fail
   and name the first trace line.
5. **Fix.** Remove `set -x` from the entry script.
6. **Green and recheck.** The same e2e run against the image built after the fix passes, and the
   V1 reproduction is repeated (V2).

## Regression Test Strategy

The defect is in a shell script that only runs inside the image, so there is no unit seam in the
script. The smallest maintained test that runs the real artifact is the e2e tests runner
(`e2e_tests_runner`), which CI already runs against the release image (`docker-e2e` in
`testing.yaml`, and `container.yaml`).

- A pure function in `src/console/ci/e2e/logs_parser.rs` returns the lines of a log text that are
  not JSON objects (empty lines ignored). Unit tests cover: all JSON, a trace line, a prefixed line
  (the `docker compose logs` form, which the strict check must not accept since `Docker::logs` reads
  the raw stream), empty input.
- `TrackerContainer` (`src/console/ci/e2e/tracker_container.rs`) asserts, where it already checks
  for a panic record (`assert_there_are_no_panics_in_logs`, after the container is healthy and after
  it stops), that this list is empty, and prints the offending lines when not.
- The runner also restarts the container and checks the stream again (T5).
- Red: the runner against the image built before the fix fails on the first trace line. Green: the
  same command against the image built after the fix passes.

This also guards #2769 (next in the EPIC), which reads these logs, against any other non-JSON line
that may appear later.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T0  | DONE   | Reproduce on the release image | V1 in the evidence file: standard error has trace lines before the JSON records. |
| T1  | DONE   | Strict NDJSON check: function, unit tests, assertion in `TrackerContainer` | Unit tests pass; the e2e runner against the image built before the fix **fails** and prints the trace lines (red run recorded). |
| T2  | DONE   | Remove `set -x` from the entry script | The image built after the fix writes no trace. |
| T3  | DONE   | Green and like-for-like recheck | The e2e runner passes against the new image; V2 repeats V1: every standard error line parses as JSON, standard output is empty. |
| T4  | DONE   | Docs | `docs/logging.md`, `docs/containers.md` (the `sh -x` command), EPIC row 15 updated. |
| T5  | DONE   | Restarted container (added after task review r1) | The e2e runner restarts the container and checks the stream again (red first); the entry script adds the user only when it does not exist. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1   | `test(e2e)`: strict NDJSON check of the container logs, with the red run in the evidence | Commit after focused validation. |
| T2   | `fix(container)`: the entry script trace | Commit after focused validation. |
| T3   | `docs(issues)`: green run and recheck evidence | Commit after the recheck. |
| T4   | `docs`: logging and container pages, EPIC row | Commit after `linter all`. |
| T5   | `test(e2e)`: restart the container; `fix(container)`: add the user once | Test committed red, then the fix. |

## Progress Tracking

### Workflow Checkpoints

- [x] GitHub issue exists (#3125, filed during #2766)
- [x] Option chosen by the maintainer (A, 2026-12-28)
- [x] Spec reviewed
- [x] Spec-only PR merged into `develop` before implementation (#3383, 2026-12-29)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, pre-push checks)
- [x] Manual verification scenarios executed and recorded in `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Implementation completion review recorded
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 21:57 UTC - Claude Code (Claude Opus 5.5) - Drafted the spec: analysis, who reads
  the trace (nobody), options A/B/C with B recommended, regression test in the e2e runner;
  reproduced on the release image built from `develop` at 2071d4617 (V1: 120 stderr lines, 66 trace,
  54 JSON).
- 2026-12-28 11:37 UTC - Claude Code (Claude Fable 5.2) - The maintainer chose option A (remove
  `set -x`) after a test showed that `--entrypoint /bin/sh ... -x` gives the same trace on demand;
  the script's own JSON records become a separate issue; the `USER_ID` guard is checked separately.
  Branch updated to `develop` at `bd4d189bf`; the script is unchanged since V1.
- 2026-12-28 11:46 UTC - Claude Code (Claude Fable 5.2) - Spec-only pull request opened: #3383.
- 2026-12-28 11:55 UTC - Claude Code (Claude Fable 5.2) - Review round 1 of PR 3383: the completion review
  section now states its requirements.
- 2026-12-29 10:47 UTC - Claude Code (Claude Sonnet 5.6) - T1: the strict check is in the e2e
  runner; red against the image built before the fix (80 lines that are not JSON).
- 2026-12-29 11:02 UTC - Claude Code (Claude Sonnet 5.6) - T2 to T4: `set -x` removed; e2e runner
  green against the fixed image; V2 and V3 done; docs updated. No retrospective: the change matched
  the plan, with no design change and no reusable lesson.
- 2026-12-29 11:23 UTC - Claude Code (Claude Sonnet 5.6) - Task review round 1 failed AC1 and AC4:
  a restarted container wrote an `adduser` line that is not JSON. T5 added a restart to the e2e
  runner (red), fixed the entry script, and rechecked (V4). This replaces the earlier statement that
  no retrospective was needed. Fixing it here, not narrowing AC1, was the implementer's choice: the
  approved goal and AC1 require it.
- 2026-12-29 11:29 UTC - Claude Code (Claude Sonnet 5.6) - Task review round 2: V3 was run again on
  the final image, as the round asked.
- 2026-12-30 12:08 UTC - Claude Code (Claude Opus 5.6) - PR 3421 merged on 2026-12-30 and issue #3125
  is closed; the spec moved to `docs/issues/closed/`.

## Acceptance Criteria

- [x] AC1: With the default configuration, every non-empty line of the release container's standard
  error is a JSON object, and standard output is empty (from `docker logs`, streams split).
- [x] AC2: The e2e tests runner fails when the tracker container's standard error has a line that is
  not a JSON object, and names the line; proven red against the image built before the fix.
- [x] AC3: `docs/containers.md` gives the command that runs the entry script under `sh -x`, and that
  command writes the trace followed by the tracker's records on the image built after the fix.
- [x] AC4: `docs/logging.md` no longer describes a container trace or lists #3125 as an open
  follow-up; the `fromjson?` advice stays only where other lines can still appear (`cargo run`).
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass (unit tests of the new function; the e2e runner against the new image)
- [x] Manual verification scenarios are executed and documented in `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p torrust-tracker --lib console::ci::e2e::logs_parser` (exact filter set at T1)
- `cargo run -p torrust-tracker-e2e-tools --bin e2e_tests_runner -- --config-toml-path
  ./share/default/config/tracker.e2e.container.sqlite3.toml --tracker-image <image> --skip-build`,
  red against the image before the fix, green after
- Pre-push checks

### Manual Verification Scenarios

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | Reproduce on the release image | `docker build --target release`, `docker run -d -e USER_ID=$(id -u)`, `docker logs` with the streams split, count lines that parse as JSON | Trace lines on standard error (bug present) | DONE | V1 |
| M2  | Recheck after the fix | The same steps on the image built after the fix | Every standard error line is JSON; standard output empty | DONE | V2 |
| M3  | Trace on demand | `docker run --entrypoint /bin/sh <image> -x /usr/local/bin/entry.sh /usr/bin/torrust-tracker` on the image built after the fix | Trace lines appear, then the JSON records | DONE | V3 |
| M4  | Restarted container | `docker run`, `docker restart`, then `docker logs` with the streams split, on the image built after the fix | Every standard error line is JSON | DONE | V4 |

### Acceptance Verification

| AC ID | Status | Evidence |
| ----- | ------ | -------- |
| AC1   | DONE   | V2 (first start), V4 (restart); task review r2 on the final `after` image: first start 54 lines, after `docker restart` 164, all JSON, standard output empty |
| AC2   | DONE   | Unit tests of `console::ci::e2e` (41 passed); e2e runner exits 101 on the `before` image naming the lines, 0 on the `after` image (T1, T3, repeated in task review r1) |
| AC3   | DONE   | V3 on the final `after` image, repeated in task review r2: 67 trace lines, then 54 JSON records |
| AC4   | DONE   | Task review r2: `docs/logging.md` names no container trace and no #3125, `fromjson?` is advised only for `cargo run`; the restarted container writes only JSON |

## Risks and Trade-offs

- An operator who relied on the trace loses it. Mitigation: `docs/containers.md` gives the `sh -x`
  command; the release notes of 4.0.0 mention it with the JSON logs change.
- The strict check could fail CI for a line that is not the tracker's fault (for example a
  runtime warning of BusyBox). That is the point of the check: the contract covers the whole
  stream the operator sees. The failure message prints the line.
- The `sh -x` command bypasses the image's `ENTRYPOINT`, so it must name the script and the tracker
  binary; if those paths change in the `Containerfile`, the documented command must change too.

## Implementation Completion Review

After implementation and before the issue is closed:

- Re-review every acceptance criterion against the behavior observed on the image built after the
  fix (V2, V3 and the red and green runs), and fill in the Acceptance Verification table with that
  evidence. A criterion is not `DONE` because a test passes; it is `DONE` when its evidence row
  names what was run and seen.
- Compare the result with this specification and record invalidated assumptions, material design
  changes, unexpected validation findings and reusable lessons.
- Retrospective: [implementation-retrospective.md](implementation-retrospective.md).

## References

- Related PRs: #3383 (spec), #3421 (fix)
- Related issues: #2758 (EPIC), #2766 (daemon JSON logs, M3), #2769 (e2e runners JSON, next),
  #2107 (entry script refactor plan)
- Related ADRs: `docs/adrs/20260519000000_define_global_cli_output_contract.md`,
  `docs/adrs/20261127063102_write_the_daemon_logs_as_json_on_stderr_by_default.md`

# Decision record of the Rust container entry point EPIC

Supporting artifact of [EPIC.md](EPIC.md). It keeps, for each decision of the EPIC, the
alternatives that were considered, what speaks for and against each, the recommendation and the
reason of the final choice. [EPIC.md](EPIC.md) has the summary; the measurements the options cite
are in [prototype-evidence.md](prototype-evidence.md).

## The decisions

Each decision has its options, what each costs, the recommendation that was made and a
**Decision** paragraph that gives the choice, its date, where it was given and why. The maintainer
decided them one at a time on 2026-12-30, in the session that drafted the EPIC, in this order: D6
first, because D4, D5, D7 and D8 depend on it; then D5, D1, D2, D3, D9, D7 and D10. D11 was raised by the maintainer afterwards and
decided the same day.

The text of the options is kept as it was presented, so it still says "the script" and "this
issue" where the EPIC now says "the entry point" and "this EPIC".

### D1 - Which events are records

The failures are certain: each of the three error messages becomes a record. The question is which
events of a normal start are worth a line.

| Option | Records of a normal start | For | Against |
| ------ | ------------------------- | --- | ------- |
| a. Failures only | none | Smallest. A normal start adds nothing to the stream. | After #3125 nothing says which configuration the script installed or which uid it used; an operator must run the `sh -x` command to know. |
| b. Failures and three state lines | `Created the runtime user` (`user`, `user_id`); `Installed the default configuration` (`source`, `path`) or `Kept the existing configuration` (`path`); `Starting the command as the runtime user` (`user`, `command`) | Answers the questions the trace was read for, in three lines. The last line marks the hand-over: everything after it is the tracker's. | Three more lines at every start. |
| c. One line per step | also the ownership and mode changes, the SQLite folder, the message of the day | The full story of the script. | Lines that say nothing an operator acts on; close to bringing the trace back. |

Each state line follows rule 1 of the lifecycle convention in `docs/logging.md`: a value a tool may
read is a field, not words in the message.

Sub-choice for the hand-over line: the `command` field. The arguments are the container's command,
which the operator writes. The tracker takes only `--config-toml-path` and `--help` today, so they
hold no secret now, but the redaction rule of the contract (section 7) applies to whatever is added
later.

After #3125 a restarted container keeps its user, so the first line has two forms, as the
configuration line has: `Created the runtime user` or `Kept the existing runtime user`.

**Recommendation: b**, with `command` holding only the program path (`/usr/bin/torrust-tracker`)
and not its arguments. The level is `INFO` ("a state change, at most once for each component and
transition"). The exact messages and field names are fixed in the specification after this decision.

**Decision (maintainer, 2026-12-30, in the drafting session): b, the failures and three state
lines**, with the two details of the recommendation:

- The first two lines have two forms: `Created the runtime user` or `Kept the existing runtime
  user`, and `Installed the default configuration` or `Kept the existing configuration`.
- The hand-over line holds only the program path in `command`, not the arguments.

Why b: #3125 removes the trace, and after it nothing says which configuration the entry point
installed or which user id it used; the choice of the configuration is the entry point's only real
decision. Since D5, the entry point leaves a mounted configuration untouched, so the line `Kept the
existing configuration` is what tells the operator that their file was used as it is. Three lines
are few beside the records the tracker writes at a start. Option a was rejected because it leaves
those questions without an answer in the logs; option c because its extra lines are ones an
operator does not act on.

### D2 - How a reader tells the source

`docs/logging.md` says: "The `target` of a record names the component that wrote it. Lifecycle lines
use a named target in uppercase with underscores, so an operator can list and filter on a short
vocabulary instead of Rust module names." The table of targets has one row per component
(`APPLICATION`, `JOB_MANAGER`, `UDP_TRACKER` …).

| Option | Example | For | Against |
| ------ | ------- | --- | ------- |
| a. A `target` value in the existing shape | `"target":"ENTRYPOINT"` | It is what `target` is for. No new key. One more row in the table of targets. The filter is the one operators already use: `select(.target == "ENTRYPOINT")`. | The reader must know that this one target is another program. |
| b. A new key on the script's records | `"source":"entrypoint"` with the target `APPLICATION` | The program and the component are separate ideas. | The tracker's records do not have the key, so "no `source`" has to mean "the tracker", or the tracker must add the key to every record too. A second way to say what `target` already says. |
| c. Both | `"target":"ENTRYPOINT"` and a program key on every record of both programs | Complete. | A change to every record of the tracker for one small writer; belongs to the lifecycle convention (EPIC #2387), not here. |

Related points, whatever the option:

- Sub-issue SI-22 of EPIC #2387 plans a `run_id` on every record, generated by the tracker. The
  script's records are written before the tracker exists, so they cannot carry it. SI-22 must say so
  (its check must not require `run_id` on the script's records). This issue only records the
  interaction.
- The name: `ENTRYPOINT` or `CONTAINER_ENTRYPOINT`. The shorter one is enough, because the records
  only exist in a container.

**Recommendation: a**, with the target `ENTRYPOINT`, and a new row in the table of targets of
`docs/logging.md`.

**Decision (maintainer, 2026-12-30, in the drafting session): a, the target `ENTRYPOINT`.**

Why a: `target` already names the component that wrote a record, and the entry point is one more
component of a start; the filter is the one operators already use, and the table of targets is
where they look for the vocabulary. Option b was rejected because the tracker's records would not
have the new key, so a missing key would silently mean "the tracker". Option c was rejected because
it changes every record of the tracker for one small writer; a program key on every record would be
a decision about the tracker's format, for EPIC #2387. The name is `ENTRYPOINT` and not
`CONTAINER_ENTRYPOINT`, because the records only exist in a container.

### D3 - The failure records: stream, level and kind

The stream and the level are not really open: the errors move from standard output to standard
error (the contract leaves standard output empty) with the level `ERROR` ("something failed and the
outcome is wrong: the process exits with a non-zero code").

The kind is open. The tracker reports a failed start with one record that is always written,
whatever the log filter:

```text
{"timestamp":"…","level":"ERROR","kind":"startup_failure","target":"torrust_tracker","message":"Tracker startup failed","error":"address in use","exit_code":1}
```

| Option | The script's failure record | For | Against |
| ------ | --------------------------- | --- | ------- |
| a. Reuse `startup_failure` | `kind` `startup_failure`, target `ENTRYPOINT`, with `error` and `exit_code` | The documented question "why did the tracker not start?" has one query, `select(.kind == "startup_failure")`, and it now also answers for the container. The target says which program failed. | Two programs write the same kind, so its keys must stay the same in both. In shell nothing enforces that; with shared Rust code it is one function (D6). |
| b. `log` at `ERROR` | `kind` `log` | Nothing new in the table of kinds. | The reason of an exit is an ordinary log line: the documented query misses it, and a supervisor must also match messages. |
| c. A new kind | `kind` `entrypoint_failure` | Exact. | Two kinds for "the container did not start", so two queries. One more row for readers to know. |

**Recommendation: a.** The `Kinds` table of `docs/logging.md` then says that the entry script also
writes `startup_failure`, with the same extra keys.

**Decision (maintainer, 2026-12-30, in the drafting session): a, reuse `startup_failure`**, on
standard error, with the level `ERROR`, the target `ENTRYPOINT` (D2) and the keys `error` and
`exit_code`.

Why a: from outside, a container that did not start is one event, so the question "why did it not
start?" keeps one query, and the operator does not need to know that two programs exist. The risk
of option a, two writers of one kind whose keys drift apart, is covered by D6: the entry point
builds the record with the same code as the tracker. Option b was rejected because the reason of an
exit would be an ordinary log line that the documented query misses. Option c was rejected because
it gives two kinds, and two queries, for one event, and repeats what the target already says.

### D4 - Timestamps

The tracker's `timestamp` is UTC, RFC 3339, with microseconds. BusyBox `date` in the image has no
sub-second value (evidence E2).

| Option | Value | For | Against |
| ------ | ----- | --- | ------- |
| a. Whole seconds padded with zeros | `2026-12-28T18:25:34.000000Z` | Same shape as the tracker's. One `date` call. | The six digits are false. Records of the same second are ordered only by their position in the stream. |
| b. Whole seconds without a fraction | `2026-12-28T18:25:34Z` | Honest, still RFC 3339. | Not the documented shape; a reader that expects a fixed width fails. |
| c. The modification time of a file the script just wrote | `2026-12-28T18:27:14.059107Z` | Same shape, a real value. Works in the image. | A trick: one file write and two processes for each record, and it needs a writable `/tmp`. The real precision is about a millisecond (evidence E2). |
| d. The clock of a Rust program | microseconds | The same code as the tracker. | Only exists with the Rust options of D6. |

**Recommendation: d if D6 chooses Rust; in shell, c.** A false value in a field named `timestamp`
(option a) is worse than a small trick, and the records of the script and of the tracker then sort
correctly by time.

**Decision: d, the clock of the Rust program.** It follows from D6 (2026-12-30): with the Rust
entry point no shell record exists, so options a, b and c have nothing to apply to.

### D5 - The raw errors of the tools and of the shell

When a tool fails, it writes its own plain-text line on standard error, and today the script
continues: a wrong `USER_ID` gives four lines from four tools and an exit code that comes from the
last `cd` (evidence E3). The shell itself can also write a line (`sh: out of range`).

| Option | What happens | For | Against |
| ------ | ------------ | --- | ------- |
| a. Leave them and document it | The script's own messages are records; a tool's error stays plain text. | No code. | The stream is not JSON exactly when a container fails in a way nobody planned, which is when the collector matters. The strict check of #3125 does not see it: it reads the logs of containers that started. |
| b. Wrap each tool call | The tool's output is captured; on failure it becomes the `error` of one `startup_failure` record and the script stops (evidence E5). | One record that names the tool and carries its text. Stops at the first failure instead of continuing with a broken setup. | A behavior change: the script stops where it used to continue (with a wrong `USER_ID` the outcome was already a failed start, with exit `1`; with a read-only configuration it was a working start, see below). Every call needs the wrapper. It does not catch the shell's own lines (measured: `sh: out of range` still came out raw). |
| c. Capture the whole script's standard error | Descriptor 2 goes to a file; the file becomes records when the script exits or just before the hand-over (evidence E6). | Catches everything, the shell's lines included. Only this option can promise "every line is JSON" in shell. | More moving parts in a script that should be simple: a spare descriptor, a file, an exit trap, a restore before `exec`. Lines appear at the flush, not when written, and are lost if the shell is killed. A missed restore would hide the tracker's own logs. |
| d. Do the work in a Rust program | File operations are library calls with typed errors; a tool that must still be run has its output captured by the program. | No raw text can reach the stream by construction; each failure path has a unit test. | Only exists with the Rust entry point of D6. |

**A failed tool is not always a failed start.** With a `tracker.toml` mounted read-only, `chown -R`
and `chmod -R` fail on that file, and the tracker starts and works (evidence E7). Mounting the
configuration read-only is a reasonable setup. So "stop at the first failed step", which b and d
bring, would turn a working container into one that does not start. This needs its own choice,
whatever D6 says:

| Option | What happens with a read-only configuration | For | Against |
| ------ | ------------------------------------------- | --- | ------- |
| i. Every failed step is fatal | One `startup_failure` record; the container does not start. | One rule. | A regression for operators who mount the configuration read-only. |
| ii. Ownership and mode changes are tolerated | One `WARN` record of kind `log` for each path that could not be changed (`path`, `error`); the script continues. Every other failed step is fatal. | Keeps today's behavior and makes it visible. The level matches the convention: the service still works and an operator should look. | A list of tolerated steps to keep and to test. A real permission problem shows as a warning here and as a tracker error later. |
| iii. Do not change what cannot be changed | The script tests each path first and skips a read-only one without a record, or with an `INFO` one. | No warning for a setup that is intended. | The test is a guess about the cause; a skipped path that the tracker cannot read is silent. |

**Recommendation: ii.** The specification then lists the tolerated steps, and each has a test.

**Recommendation for the rest: d if D6 chooses the Rust entry point. In shell, b and c together**, because the
goal is that a collector can parse the whole stream, and b alone leaves the gap that was measured.
The honest cost of b and c in shell is that the script stops being simple orchestration, which is
the main argument of D6.

**Decision (maintainer, 2026-12-30, in the drafting session):**

1. **Raw errors: d.** It follows from D6: the Rust program captures every error, so no plain text
   reaches standard error. Options a, b and c applied to a shell script only.
2. **Every failed step is fatal (option i), and the entry point leaves a mounted configuration
   untouched.** The start stops at the first failed step with one `startup_failure` record. The
   entry point changes the owner and the mode only of what it installs and of the data and log
   folders; it does not change a configuration file that the operator mounted.

Why: the maintainer prefers a start that fails as soon as possible for one single reason, and is
not interested in keeping the current behavior when the new one is better; 4.0.0 is a major
version, so a breaking change is acceptable. That removes the main argument for option ii, which
was to keep today's behavior, and with it the list of tolerated steps and the `WARN` records.
Option iii was rejected because it guesses the cause and can hide a real permission problem.

Option i as first written would have made a read-only configuration impossible (a `:ro` bind
mount, and the ConfigMap and Secret volumes of Kubernetes, which are always read-only; the
Kubernetes case was not tested). The failing step is one the entry point does not need, because a
mounted configuration belongs to the operator. So the rule stays strict and the step is removed.

Accepted cost: when a mounted configuration is not readable by the runtime user, the entry point
does not report it; the tracker fails a moment later with its own `startup_failure` record. It is
still one failure with one reason.

Checked on 2026-12-30 on `torrust-tracker:release` (`sha256:e25b4c47a38d...`): with a read-only
`tracker.toml` and the default command the tracker read the file (evidence E7).

### D6 - Shell or Rust

The repository policy (`AGENTS.md`, Engineering Policies 3 and 11): "shell for simple orchestration
only; prefer Rust when logic is non-trivial, stateful, safety-critical, or worth testing
independently", and "when effort is the only argument for a smaller design, recommend the better
one, say so, and let the maintainer choose".

The refactor plan of #2107
(`docs/issues/closed/2107-1978-activate-persistence-free-v3-runtime-composition/container-regression-test-refactor-plan.md`)
also applies. It is deferred, has no issue of its own, and says: "Implement it in a dedicated
follow-up issue and pull request before making further non-trivial changes to the linked container
behavior." Its item 1 extracts the script's configuration-selection policy into something that fast
tests can run without Docker.

| Option | What is built | For | Against |
| ------ | ------------- | --- | ------- |
| S. Shell functions in the script | `record`, `fail`, `step`, the escaping, the time trick and (with D5 c) the capture, about 25 lines (evidence E5, E6) | Smallest change and the fastest to deliver. No new binary in the image. | JSON escaping, a clock trick and descriptor juggling in BusyBox `sh` are not simple orchestration. They can only be tested by running the image. The first `awk` escaper of this draft was wrong twice (evidence E4). It is a non-trivial change made before the #2107 plan, against that plan's own rule. It adds to a script that the plan wants to shrink. |
| H. A small Rust helper that the script calls | A binary in the image, for example `entry-log <level> <kind> <message> [key=value]…`, that writes one record with the tracker's formatter. The script stays shell and calls it. | The fragile parts (escaping, time, key order, the `startup_failure` keys) are Rust, unit-tested, and shared with the tracker. Small. | The raw errors of the tools and the shell are still a shell problem (D5 b and c stay in shell). The script's policy is still untested. One process start per record. |
| R. A Rust entry point | A binary that does what the script does: checks the environment, creates the user, sets ownership, selects and installs the configuration, writes the records, then runs `su-exec` (kept for the privilege drop). The script becomes one `exec` line or disappears. | Every decision of this issue gets its strongest option (D4 d, D5 d, D8). The selection policy gets fast tests without Docker, which is item 1 of the #2107 plan, done once instead of twice. The record code is the tracker's. | The largest option: it re-implements user creation and the file operations (or runs the BusyBox tools from Rust and captures their output). It changes the security-sensitive start path of the image, so it needs the release-image tests of the #2107 plan (its item 2) in the same work. Several pull requests. |
| W. Wait for the #2107 refactor | Nothing now; the records are a requirement of that refactor when it is scheduled. | No work now. | The refactor has no issue and no date. Failed starts stay invisible to collectors, and the contract stays unmet for the container, for 4.0.0. |

Said plainly: **the only arguments for S over H and R are effort and time.** It is the least code
and it can ship first. Every other property (correct escaping by construction, a real clock,
testability without the image, the #2107 plan's direction) is better in H and better again in R.
H over R: effort and a smaller risk on the start path, at the price of leaving D5 and the untested
policy in shell.

**Recommendation: R**, as its own piece of work that also completes items 1 and 2 of the #2107 plan,
split into small pull requests (policy and records with unit tests; the binary in the image behind
the same behavior; the release-image tests; removal of the shell logic). If 4.0.0 cannot wait for
it, the fallback I would choose is H, not S, because H already removes the part of S that is most
likely to be wrong.

**Decision (maintainer, 2026-12-30, in the drafting session): R, the Rust entry point.** He took
the recommendation. Why R and not the others:

- R is the only option where no raw text can reach standard error by construction. S and H reach
  "every line is JSON" only with the whole-script capture of D5 c, the most fragile part of the
  prototype.
- The logic that the records need (escaping, a clock, capturing errors, deciding which failed step
  is fatal) is non-trivial and worth testing alone, which is the repository's threshold for Rust.
- It follows the #2107 plan instead of adding to the script that the plan wants to shrink.
- S was rejected because only effort and time speak for it. H was rejected because it leaves the
  raw errors and the untested policy in shell. W was rejected because it has no date.

Accepted costs: several pull requests, an ADR, and a new program on the start path of the image
that runs as root and needs the release-image tests in the same work. R was not prototyped; its
size (estimated at three to five pull requests) is not measured.

Because R is several pull requests, the specification is rewritten as an EPIC or as one issue with
a phase per pull request before the GitHub issue is created. That choice is D10.

### D7 - Sub-issue of EPIC #2758 or standalone

| Option | For | Against |
| ------ | --- | ------- |
| a. Sub-issue of EPIC #2758 (row 16) | Same goal as the EPIC: the daemon's stream follows the contract, and #3125, about the same script, is already row 15. The close-out (#2770) can then say the container is compliant. | The EPIC's decision 4 says "Scripts: audit only … this EPIC does not rewrite them". With option R of D6 this is a refactor larger than any row of the EPIC, and it would hold its close-out. |
| b. Standalone, related to #2758 | The EPIC can close on time. Its AC1 already allows it: "or its remaining non-compliance is recorded in the ADR with a linked issue". Fits R, whose larger part is the #2107 refactor, not the contract. | The contract gap of the container outlives the EPIC, recorded as a note. |

**Recommendation: follow D6.** With S or H: a (a small change with the EPIC's goal). With R: b, and
the close-out issue #2770 records the remaining gap with a link to this issue.

**Decision (maintainer, 2026-12-30, in the drafting session): b, standalone, related to #2758.**

Why b: decision 4 of the EPIC says that it audits the scripts and does not rewrite them, and D6
made this work a rewrite in several pull requests with its own ADR. It is larger than any row of
the EPIC and would hold its close-out for a number of pull requests that is not measured. Most of
the work is the container refactor of the #2107 plan, not the contract. The EPIC's first acceptance
criterion already allows it to close with the gap recorded in the ADR and a linked issue. Option a
would have been the choice with shell functions; it was rejected because it needs the EPIC's
decision 4 reversed and delays its close-out.

Consequences: the GitHub issue says "Related to #2758" and is not linked as a sub-issue; the spec
of the close-out issue #2770 needs a line that records the entry point's gap with a link to this
issue, which is that issue's own change and is not made here.

### D8 - JSON escaping

What can reach a record:

| Value | Where it comes from | Can hold |
| ----- | ------------------- | -------- |
| `TORRUST_TRACKER_CONFIG_OVERRIDE_CORE__DATABASE__DRIVER` | environment, set by the operator | any byte (it is echoed in the "unsupported" error) |
| `RUNTIME` | environment (the image sets it; an operator can override it) | any byte (echoed in the "unknown mode" error) |
| `USER_ID` | environment | any byte (echoed in the error, and by `adduser`) |
| The command and its arguments (`"$@"`) | the container's command | any byte (only if D1 logs it) |
| The output of a tool or of the shell | BusyBox | the values above, paths, and whatever the tool prints |
| Paths of the configuration files | constants of the script | ASCII |

A JSON string must escape the quote, the backslash and every control character, and the line must
be valid UTF-8. Measured in the image (evidence E4):

| Option | Quote, backslash | Line feed, tab, other control bytes | Invalid UTF-8 | Cost |
| ------ | ---------------- | ----------------------------------- | ------------- | ---- |
| A. `sed` for backslash and quote (first prototype) | ok | **not JSON** | not tested | one `sed` |
| B. A, lines joined with `\n`, other control bytes become spaces | ok | ok (control bytes lost) | **not valid UTF-8** | two `sed`, one `tr` |
| C. `awk`, with `\t`, `\r` and `\u00XX` | ok | ok, nothing lost | **not valid UTF-8** | an `awk` program; its first version was wrong twice |
| D. B, then every byte outside printable ASCII becomes `?` | ok | ok (control bytes become `?`) | ok (the byte becomes `?`) | two `sed`, one `tr`; `ñ` becomes `??` |
| E. `serde_json` in Rust | ok | ok, nothing lost | ok (replacement character) | none: it is the tracker's formatter |

Only D and E gave a valid line for every input. D is lossy for text that is not ASCII; in this
script the values that matter (driver names, a uid, a mode name, fixed paths, BusyBox messages) are
ASCII, so the loss shows only on a hostile or mistaken value, which is still reported.

How it is tested:

- With E: unit tests of the formatter already exist (`src/bootstrap/logging/record.rs`); the new
  code adds tests for its own records.
- With D: there is no unit seam. The test is a maintained check that runs the image with the values
  of evidence E4 in `…DATABASE__DRIVER` and asserts that every line of standard error parses and
  that the `error` holds the expected text (see the Verification Plan).

**Recommendation: E with H or R (D6); D with S.**

**Decision: E, `serde_json`.** It follows from D6 (2026-12-30): the records are built in Rust with
the tracker's formatter, so no shell escaper exists. Options A to D stay here as the record of why
escaping in shell was not kept.

### D9 - Exit codes of the script's failures

Not in the original list of questions; found while measuring. All three errors exit `1` today. The
contract and `docs/logging.md` give `2` to "a usage or configuration error: the operator must
correct it" and `1` to a runtime failure, and the `startup_failure` record repeats the code.

| Option | For | Against |
| ------ | --- | ------- |
| a. Keep `1` for everything | No change for anything that looks at the code. | A wrong driver name is reported as a runtime failure, unlike the same kind of mistake in the tracker's configuration, which exits `2`. |
| b. `2` for a wrong environment value (`USER_ID`, the driver, `RUNTIME`), `1` when a tool fails | The same meaning as the tracker's codes; a supervisor can stop retrying on `2`. | A visible change of the image's behavior: it goes in "Changes in 4.0.0". |

**Recommendation: b.**

**Decision (maintainer, 2026-12-30, in the drafting session): b.** The entry point exits `2` when
it rejects a value of the environment before it does anything (`USER_ID`, the driver, `RUNTIME`),
and `1` when a step fails after that. A value that passes the check and makes a later step fail
gives `1`. The `startup_failure` record repeats the code.

Why b: a variable of the environment is configuration, and the contract gives `2` to a
configuration error, so the code of the container means the same whichever program stopped it. A
supervisor can stop restarting on `2`, where nothing changes between two starts. The cost is a
visible change of the image, accepted for 4.0.0 (see D5) and listed in its changes. Option a was
rejected because one container would give two meanings to the code `1`.

### D10 - One issue with phases or an EPIC

The Rust entry point (D6) is several pull requests: the policy and the records as tested code, the
tests that run the release image, the program in the image, the removal of the shell logic and the
documentation.

| Option | For | Against |
| ------ | --- | ------- |
| a. One issue with phases | One specification holds the decisions next to the plan that uses them. One GitHub issue to follow. The steps are sequential, so nothing runs in parallel. The least bookkeeping. | Several pull requests reference one issue and only the last closes it. If a phase grows, the specification becomes long. |
| b. An EPIC with sub-issues | Each pull request has its own issue and specification, written when its real shape is known. Fits work that grows or pauses between steps. | Several specifications and issues for one sequential chain. The decisions are in the EPIC and the plans in the sub-issues. More review rounds for specifications alone. |

**Recommendation: a**, because the work is one chain and sub-issues give no parallel work.

**Decision (maintainer, 2026-12-30, in the drafting session): b, an EPIC with sub-issues.** He did
not take the recommendation. Why b: he judges the work to be big, so the specification of one issue
would become too large; even when the phases are done one after the other, each has many artifacts
of its own (its plan, its evidence, its review records), and some phases will need tests that run
containers. The cost of b, more specifications and issues, is accepted.

### D11 - Where the entry point's code lives

Raised by the maintainer on 2026-12-30, in the drafting session, before he approved the EPIC. The
repository has one Cargo workspace today. The plan is to split it in two: the packages of the
tracker (the software that is built), and the packages needed to build it (the AI harness, the
linters, the guardrails). The draft of that split is
`docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md`. The new program belongs to
neither group: it is needed in production, but only when the tracker runs in a container. How to
handle that must be evaluated.

Facts found in the repository on 2026-12-30:

- The draft of the split knows two groups: the harness, which no tracker crate depends on, and the
  tracker's verification tools (`console/tracker-client`, `packages/e2e-tools`, the benchmarks),
  which depend on tracker crates and stay in the tracker workspace. It has no group for a part of
  the product that only one way of running it needs. Its decisions are deferred to EPIC #2003.
- A precedent of a container-only production part exists: `su-exec`. Its C source is in
  `contrib/dev-tools/su-exec/` and the `Containerfile` compiles it in a stage of its own.
- The `Containerfile` builds what ships with `cargo build --release --package torrust-tracker
  --bins`, so a binary of the main crate ships with no other change. Any other package needs its
  own build line, its own cook stage and its entry in the positive lists of the container build
  (`docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md`).
- The record code that D3 and D8 reuse is in the library of the main crate
  (`src/bootstrap/logging/record.rs`). A package of its own that uses it depends on the whole
  tracker library, unless the shared crate of #3124 exists first.

| Option | What it is | For | Against |
| ------ | ---------- | --- | ------- |
| a. A binary of the main crate | `src/bin/…` in the `torrust-tracker` package | The least work: it ships with the existing build line and uses the record code directly. | Everybody who installs the tracker without a container gets a program that only a container needs. The logic of the image lives in the published tracker crate. It is the mixing that the split wants to end. |
| b. A package of its own in the tracker workspace, not a default member | For example `packages/container-entrypoint`, built only by the `Containerfile` | Separate from the tracker binary, with its own tests and dependencies. Same lockfile and quality gates as the tracker, with no new machinery. The verification tools are already handled this way. | It is a member of the workspace that the split defines as "the tracker". To reuse the record code it depends on the whole tracker library, or waits for #3124. |
| c. A third workspace for what packages and deploys the tracker | Its own root, for example under `share/container/` or `contrib/` | The boundary is explicit: tracker, harness, packaging. | A third lockfile and a third run of every quality gate (the costs that the draft of the split lists for a second workspace), for one small crate. Sharing the record code across workspaces needs #3124 published or a path dependency that crosses the boundary. |
| d. A project of its own, outside the repository | A crate or repository, as `torrust-linting` is | The cleanest separation; reusable by other Torrust images. | It cannot share the record code without #3124 published. The image and its entry point would change in two repositories. Too early for code that does not exist yet. |

The answer also changes the Dependencies of the EPIC: with b, c or d the shared crate of #3124
becomes the natural way to reuse the record code, so it may have to land before sub-issue 1.

The state of the split was checked on 2026-12-30 with the work on EPIC #2003, which owns that
draft. What was found is input and not a decision:

- The draft of the split is still a draft, with no issue, no date and no schedule. Its five deferred
  decisions are open, because the architecture decision of EPIC #2003 has not been made.
- By the draft's boundary, a crate that depends on tracker code is not harness, so the split would
  not move the entry point.
- No rule and no recorded intention exists for a crate that ships with the product for one way of
  running it only. It is a new question for the maintainer.
- `default-members` in the root `Cargo.toml` is the list of product crates whose tests the
  container build compiles and runs (decision 4 of the positive-lists ADR). A member outside it
  needs a test step of its own, or its tests never run in the image build. The members outside it
  today are the harness crates, `console/tracker-client`, `packages/e2e-tools`, the two benchmark
  packages and `packages/hung-component-tracker`.
- Every crate of the repository must be listed in `members`, and `.dockerignore` must admit it
  (`/packages/`, `/console/`, `/src/` and `/share/` are admitted already).
- A second binary of the root package would be picked up by the release build (`--bins`) but not by
  the debug build, which names `--bin torrust-tracker` (checked in the `Containerfile`).

With that answer, option b has two forms: **b1**, a default member, whose tests run in the
container build with the other product crates; and **b2**, not a default member, as the
verification tools, which needs a test step of its own.

**Recommendation: b1**, a package of its own in the tracker workspace and a default member.

- It is product code: it ships in the image and runs as root on the start path, so it belongs in
  the set that the container build tests. That excludes b2.
- It keeps the tracker binary and the published tracker crate free of container logic, which a
  does not.
- The planned split draws its line at "does it depend on tracker code", so this crate stays on the
  tracker side whatever the split decides, and nothing has to move later.
- A third workspace (c) pays the whole cost of a workspace for one small crate, and a project of
  its own (d) is early for code that does not exist.

What b1 costs: its own cook and build lines in the debug and the release paths of the
`Containerfile`; and the record code. That code is in the root package, so the new package either
depends on the root package `torrust-tracker`, or the shared crate of #3124 lands first. The first
couples the entry point to the whole application crate; the second adds a dependency to the EPIC.
The recommendation is that #3124 lands first when it is scheduled before sub-issue 1 starts, and
otherwise that sub-issue 1 depends on the root package and the ADR records the move to the crate.

**Decision (maintainer, 2026-12-30, in the drafting session): b1, a package of its own in the
tracker workspace, as a default member.** He took the recommendation, for its reasons: the entry
point is product code that must be in the tested set; the tracker binary and its published crate
stay free of container logic; and the crate stays on the tracker side of the planned split, so
nothing moves later. Option a was rejected because it mixes container logic into the tracker
crate, b2 because the tests would not run in the image build, c because a third workspace costs
too much for one crate, and d because it is early.

The name and the folder of the package, and how it gets the record code (the shared crate of #3124
first, or a dependency on the root package until that crate exists), are settled in the ADR of
sub-issue 1, with the state of #3124 at that time.

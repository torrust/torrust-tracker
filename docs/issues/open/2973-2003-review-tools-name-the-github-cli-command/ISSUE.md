---
schema-version: 1
doc-type: issue
issue-type: enhancement
status: planned
priority: p2
epic: 2003
github-issue: 2973
spec-path: docs/issues/open/2973-2003-review-tools-name-the-github-cli-command/ISSUE.md
branch: "2973-review-tools-name-the-github-cli-command"
related-pr: null
last-updated-utc: "2026-12-03 14:42"
semantic-links:
  skill-links:
    - create-issue
    - process-pr-review
    - fetch-review-threads
    - resolve-review-threads
    - wait-for-pr-review
    - write-unit-test
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/process-pr-review/scripts/validate-audit-record.py
    - .claude/skills/process-pr-review/scripts/test_validate_audit_record.py
    - .claude/skills/fetch-review-threads/SKILL.md
    - .claude/skills/resolve-review-threads/SKILL.md
    - .claude/skills/resolve-review-threads/scripts/reply-and-resolve-thread.sh
    - .claude/skills/resolve-review-threads/scripts/reply-to-thread.sh
    - .claude/skills/resolve-review-threads/scripts/resolve-all-unresolved-threads.sh
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/agents/pr-review-handler.md
    - contrib/dev-tools/github/github-review-threads/src/lib.rs
    - contrib/dev-tools/github/github-review-threads/src/main.rs
    - contrib/dev-tools/github/github-review-threads/tests/cli.rs
    - docs/issues/closed/2822-2003-wait-for-pr-review-gh-option/ISSUE.md
    - docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md
    - "issue #2003"
    - "issue #2822"
---

<!-- skill-link: create-issue -->

# Issue #2973 - Review tools: let the caller name the GitHub CLI command

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Let the caller name the GitHub CLI command in every review tool that still runs a fixed `gh`,
as #2822 did for `wait-for-pr-review` with `--gh-command`, and make the command that ran visible.

## Background

Classification: `enhancement`. The tools work as written; they lack an option that one sibling
tool already has.

A contributor, or an agent, sometimes must act on GitHub as an account that is not the default
`gh` login. #2822 gave the `wait-for-pr-review` poller a `--gh-command <command>` option for this
and made the poller report the command and the login it ran as. The other tools of the review loop
were not changed. With them, the caller has only two ways to choose the account:

- set a token in the environment of that one command; or
- put a stand-in named `gh` on `PATH`. This is the stand-in that #2822 was opened to make
  unnecessary: one that calls `gh` again calls itself without end, and it crashed a desktop
  session four times.

A tool that gives no way to choose the command, and does not say which account it used, lets an
agent act under the wrong identity without noticing. This matters most for the three scripts that
write to GitHub (they post replies and resolve threads).

Two sessions confirmed the gap after the GitHub issue was filed:

- The #3037 session (2026-11-26): `validate-audit-record.py` has no `--gh-command` option and runs
  as the default `gh` login without a warning.
- The #2904 session (2026-12-02): the scripts that fetch and resolve review threads also run a
  plain `gh`.

### Inventory

Each file was read on `develop` at `939c3dd79`. The line numbers are from that commit.

| ID  | Tool                                                                                   | Where it runs `gh`                                                                                                                                                                                                                                              | Reads or writes GitHub | Named in a skill                                 | Tests today                                                                 |
| --- | -------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------- | ------------------------------------------------ | --------------------------------------------------------------------------- |
| G1  | `.claude/skills/process-pr-review/scripts/validate-audit-record.py`                    | Line 98, function `gh_paginated`: `subprocess.run(["gh", "api", endpoint, "--paginate"])`. It serves four endpoints: `pulls/<n>/comments`, `pulls/<n>/reviews`, `pulls/<n>/reviews/<id>/comments` (skipped with `--comments-file`) and `pulls/<n>/commits` (always). | Reads                  | `process-pr-review`, `merge-pull-request`        | `test_validate_audit_record.py` replaces `subprocess.run` with a fake.      |
| G2  | `contrib/dev-tools/github/github-review-threads` (Rust), subcommand `fetch`            | `src/lib.rs` line 66, `GhCli::fetch`: `Command::new("gh")` with `api graphql`. `GhCli` is a unit struct behind the `ThreadSource` trait. The subcommands `list`, `show` and `reply-status` read a file and do not run `gh`.                                        | Reads                  | `fetch-review-threads`, `resolve-review-threads` | `tests/cli.rs` covers `list`, `show`, `reply-status` and usage errors only. |
| G3  | `.claude/skills/resolve-review-threads/scripts/reply-and-resolve-thread.sh`            | Lines 88 and 111: `gh api graphql` with the mutations `addPullRequestReviewThreadReply` and `resolveReviewThread`.                                                                                                                                              | Writes                 | No skill text names it                           | None                                                                        |
| G4  | `.claude/skills/resolve-review-threads/scripts/reply-to-thread.sh`                     | Line 76: `gh api graphql` with the mutation `addPullRequestReviewThreadReply`.                                                                                                                                                                                  | Writes                 | No skill text names it                           | None                                                                        |
| G5  | `.claude/skills/resolve-review-threads/scripts/resolve-all-unresolved-threads.sh`      | Line 69: `gh api graphql` with the mutation `resolveReviewThread`, once for each unresolved thread.                                                                                                                                                             | Writes                 | `resolve-review-threads`                         | None                                                                        |

What else was checked:

- None of G1 to G5 has an option or an environment variable to change the command. None runs
  `gh auth status`. None reports which command or which login it used.
- G1 handles a failed `gh` call only for the commit listing (exit `2`, the endpoint is named). A
  failed comment or review listing is not caught and ends in a Python traceback.
- The skills also show `gh api ...` commands that the agent types itself:
  `fetch-review-threads` (one, the fallback without the tool), `resolve-review-threads` (two) and
  `process-pr-review` (one block with two calls). The agent can already change the command there.
  Only their wording is in scope.
- `.claude/agents/pr-review-handler.md` already says that the handler is told "the command that
  acts on GitHub as the contributor's account, when it is not `gh`". The tools G1 to G5 give it no
  way to pass that command on.
- `wait-for-pr-review` already has `--gh-command` (#2822). It is the reference, not a target.
- `contrib/dev-tools/git/github-merge.py` reads the environment variable `GH` (default `gh`). It
  is the maintainer's merge tool, not a review tool, and is out of scope. It is named here because
  it is a second convention that already exists in the tree (see decision D1).
- No other script or tool under `.claude/` or `contrib/dev-tools/` runs `gh`.

The GitHub issue named line 98 of G1 and line 66 of G2; both are still correct. It said the
scripts of `resolve-review-threads` were "not checked one by one"; the table above is that check.

## Scope

### In Scope

- A way to name the GitHub CLI command in G1 to G5, with one convention for all (decision D1).
- Making the command that ran visible in each tool's output (decision D2).
- Updating the skills that call these tools so they say how to pass the command:
  `process-pr-review`, `fetch-review-threads`, `resolve-review-threads`, and the handler agent
  `.claude/agents/pr-review-handler.md`.
- Tests that pass a fake command through the new option, with no stand-in named `gh` on `PATH`.

### Out of Scope

- `wait-for-pr-review`: done in #2822.
- `contrib/dev-tools/git/github-merge.py` and the merge workflow.
- Choosing or naming any account, role or wrapper command in the tools. The tools name no
  account; the caller chooses.
- Changing what the tools check or write, their exit codes, or their output records, except for
  the added field or line that reports the command, the login lookup if decision D2 selects it,
  and the failed listing if decision D5 selects option A.
- Catching the uncaught `gh` failure of G1's comment listing, unless the maintainer adds it
  (decision D5).

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`
  and `docs/adrs/20260519000000_define_global_cli_output_contract.md`. Any new output field or
  record must fit them. The implementer checks which of G1 to G5 the contract's scope names before
  adding output.
- ADRs to create: `None known`.

### Design reused from #2822

These points of decision D2 of `docs/issues/closed/2822-2003-wait-for-pr-review-gh-option/ISSUE.md`
fit every tool here and are proposed unchanged:

- The option is `--gh-command <command>`, default `gh`.
- The value is one program name or path. It is passed to the process API as it is: never split on
  spaces, never run through a shell. In Bash that means `"${GH_COMMAND}" api graphql ...` with the
  variable quoted.
- The command receives the same arguments `gh` receives today, so it must accept the `gh` command
  line.
- An empty value is a usage error.
- Tests of a custom command pass a fake script's path through the option while `PATH` does not
  contain it.

These points of #2822 do not transfer as they are and are open decisions below: the `gh_identity`
record with the login lookup, and the `gh auth status` rule.

### Open Decisions

The maintainer has not decided these. Each has a recommendation.

**D1. The convention.**

| Option                                                    | Pros                                                                                                              | Cons                                                                                                                          |
| --------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| A. A `--gh-command` option on every tool                  | The same as the poller. Visible in the command line and so in a session transcript. Nothing is inherited by chance. | Five tools to change. The caller repeats the option on every call.                                                            |
| B. One environment variable read by every tool            | Set once for a session. `github-merge.py` already reads `GH`.                                                     | Invisible in the command line. Child processes inherit it. A second convention beside the poller's option.                    |
| C. Both: the option wins, the variable is the fallback    | Convenient.                                                                                                       | Two ways to set one value, and the effective command is harder to see. More cases to test in five tools.                      |

Recommendation: A.

**D2. How the tool shows which identity ran.**

- Option A: report the command only (a `gh_command` field in the tool's JSON result, or one stderr
  line for a tool without a JSON result).
- Option B: also look up and report the login (`api user`), as the poller's `gh_identity` record
  does. One more API call for each run.
- Option C: report nothing.
- Recommendation: A for the two tools that only read (G1, G2). B for the three scripts that write
  (G3, G4, G5), because a reply posted by the wrong account is visible to others and is not undone
  by a rerun. The lookup stays best effort, as in #2822: a failed lookup reports no login and does
  not stop the script.

**D3. An authentication check before the first call.**

- Today none of G1 to G5 runs `gh auth status`. The poller runs it only for the default `gh`.
- Option A: add none. A command that is not logged in fails on its first call, as today.
- Option B: copy the poller's rule.
- Recommendation: A. The tools are short-lived, and their first call reports the failure at once.

**D4. The three Bash scripts (G3, G4, G5).**

- Option A: keep them in Bash and add the option.
- Option B: port them to subcommands of the Rust tool `github-review-threads`, which already owns
  the `gh` call of `fetch`, and add the option once there.
- The repository's policy "Shell vs Rust threshold" prefers Rust when logic is safety-critical or
  worth testing. These scripts write to GitHub and have no tests. #2318 ported the read-only
  scripts to Rust and left these three.
- Recommendation: A in this issue and B as its own issue. Effort and the size of this issue are
  the only reasons to prefer A; B is the better design. If the maintainer prefers B now, this
  issue grows by the port and its parity evidence.

**D5. The uncaught failure of G1's comment listing.**

- A custom command that fails makes this path more likely. Today it ends in a traceback.
- Option A: fix it here (exit `2` and name the endpoint and the command, as the commit listing
  does).
- Option B: leave it for a separate issue.
- Recommendation: A, because the new option's error path is not complete without it.

**D6. Tools G3 and G4, which no skill names.**

- Option A: add the option to them and name them in the `resolve-review-threads` skill.
- Option B: add the option only.
- Option C: remove them if nothing uses them.
- Recommendation: the implementer first confirms whether anything uses them (task T2), then the
  maintainer decides. The option is added in every case in which they stay.

## Design and Ownership Review

The tools start a child process (`gh`). The change does not add a new child, except for the login
lookup if decision D2 selects option B.

- **Responsibility.** Each tool takes the command from its own option and hands it to its one
  place that starts the child: `gh_paginated` in G1, `GhCli` in G2 (which becomes a struct that
  holds the program, as in the poller), and one variable in each Bash script.
- **Lifetime.** Unchanged: each tool waits for its child. G1 to G5 have no deadline on the `gh`
  call today. Adding one is not in scope; the implementer records this as a known limit.
- **Lookup (only with D2 option B).** The lookup is one more child. Its bound and its failure
  rule must be written down before it is implemented: it never changes the exit code, and it never
  delays a write without a bound.
- **Checkpoint.** A design review after the first tool is done end to end (G2 is proposed,
  because it has a trait seam and CLI tests), before the same design is applied to the others.

## Bug-Fix Process

Not applicable: this is an enhancement, not a defect. If decision D5 selects option A, that one
change is a small defect fix and follows `.claude/skills/fix-bug/SKILL.md` (a test seen red, then
the fix).

## Regression Test Strategy

Not applicable, except for decision D5 option A: a unit test in `test_validate_audit_record.py`
that makes the comment listing fail and expects exit `2` with the endpoint named.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Strategy: progressive. One tool is done end to end first (G2), its design is reviewed, and the
same design is then applied to the others. The tools are independent after that.

| ID  | Status | Task                                                            | Notes / Expected Output                                                                                                                                                              |
| --- | ------ | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| T1  | TODO   | Decide D1 to D6 with the maintainer                             | The decisions are recorded in this specification with their reasons.                                                                                                                 |
| T2  | TODO   | Confirm whether anything uses G3 and G4                         | A search of skills, agents and docs is recorded. Input for D6.                                                                                                                       |
| T3  | TODO   | Re-check the inventory on the implementation branch             | The table above is confirmed or corrected against the branch's base commit.                                                                                                          |
| T4  | TODO   | G2: failing tests for `fetch --gh-command`                      | CLI tests that pass a fake script through the option with `PATH` lacking it. Red run recorded.                                                                                       |
| T5  | TODO   | G2: add the option and the reported command                     | Tests green. `--help` documents the option. The default still runs `gh`.                                                                                                             |
| T6  | TODO   | Design review of the G2 slice                                   | The review compares the result with the #2822 design and with decisions D1 to D3, and says what the other tools copy. Recorded in the evidence.                                      |
| T7  | TODO   | G1: failing tests, then the option, in the validator            | `test_validate_audit_record.py` shows that every `gh` call uses the named command and that the default is `gh`. The usage text documents the option.                                 |
| T8  | TODO   | G1: the comment-listing failure (only with D5 option A)         | A test seen red, then exit `2` with the endpoint and the command named.                                                                                                              |
| T9  | TODO   | G3, G4, G5: decide how the Bash scripts are tested              | A short comparison of the ways to test a Bash script with a fake command (for example a test in the Rust tool's test suite, or a shell test), with the choice and its reason.        |
| T10 | TODO   | G3, G4, G5: tests, then the option, in the scripts              | Each script runs the named command for every call. `--dry-run` still makes no call. `linter shellcheck` passes. With D4 option B this task is replaced by the port.                  |
| T11 | TODO   | The reported identity (D2)                                      | Each tool reports what D2 selects. Tests cover the report, and for a lookup its failure case.                                                                                        |
| T12 | TODO   | Update the skills and the handler agent                         | `process-pr-review`, `fetch-review-threads`, `resolve-review-threads` and `.claude/agents/pr-review-handler.md` say how to pass the command. The inline `gh api` examples say so too. |
| T13 | TODO   | Manual verification M1 to M5 and final checks                   | Evidence recorded. `linter all` exits `0`. Acceptance criteria reviewed.                                                                                                             |

Test development uses the `write-unit-test` skill. Each test is the smallest behaviour-focused
increment. After each passes focused validation, a recorded design review (prose-first
Arrange-Act-Assert) is done before the next test-producing task. The work stops for maintainer
review after the final test increment, before final verification, commit and pull request.

## Commit Points

| Task     | Coherent change set                                    | Commit policy                                        |
| -------- | ------------------------------------------------------ | ---------------------------------------------------- |
| T1 to T3 | The decisions and the confirmed inventory in this spec | Commit after the maintainer's answer.                |
| T4, T5   | The tests and the option of `github-review-threads`    | Commit after focused validation and required review. |
| T7       | The tests and the option of the validator              | Commit after focused validation and required review. |
| T8       | The comment-listing failure and its test               | Commit after focused validation and required review. |
| T10      | The tests and the option of the three scripts          | Commit after focused validation and required review. |
| T11      | The reported identity and its tests                    | Commit after focused validation and required review. |
| T12      | The skill and agent wording                            | Commit after focused validation.                     |
| T13      | The evidence                                           | Commit after focused validation.                     |

T6 and T9 are reviews. Their result is recorded in the evidence without an empty commit. Every
commit uses a Conventional Commit message with the narrow scope and is signed with GPG.

## Progress Tracking

### Workflow Checkpoints

- [ ] Folder-style spec drafted in `docs/issues/drafts/{short-description}/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-03 13:29 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Specification written after the GitHub issue, which was filed on 2026-11-19 without one, to synchronize the repository with GitHub. Not yet reviewed by the maintainer. Claims checked on `develop` at `939c3dd79`.

## Acceptance Criteria

The criteria are written for the recommended options. They are updated in task T1 when the
maintainer decides otherwise.

- [ ] AC1: Each of G1 to G5 accepts `--gh-command <command>` and runs that command for every call
      it makes to GitHub. With no option it runs `gh`, as before.
- [ ] AC2: The value is one program name or path, passed as it is: a value with a space is not
      split, and no shell runs it. An empty value is a usage error.
- [ ] AC3: Each tool reports the command it ran. The three scripts that write also report the
      login, or no login when the lookup fails, and a failed lookup does not stop them.
- [ ] AC4: For the default command, the output, the exit codes and the GitHub calls of each tool
      are unchanged, with these intended exceptions only: the report of AC3; the one login lookup
      call (`api user`) that the three writing scripts make for AC3; and the exit code and the
      message of the failed listing of AC6.
- [ ] AC5: The tests of a custom command reach the fake command only through `--gh-command`. No
      test puts a stand-in named `gh` on `PATH` for it.
- [ ] AC6: A failed comment or review listing in `validate-audit-record.py` exits `2` and names
      the endpoint and the command.
- [ ] AC7: The usage text of each tool documents the option. The skills `process-pr-review`,
      `fetch-review-threads` and `resolve-review-threads` and the agent file
      `.claude/agents/pr-review-handler.md` say how to pass it.
- [ ] AC8: No tool names an account, a role or a wrapper command.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

Define verification before implementation starts and execute it before closing the issue.

### Automatic Checks

- `linter all` (it includes `shellcheck` for the three scripts)
- `cargo test -p github-review-threads`
- `cargo clippy -p github-review-threads --all-targets`
- `python3 -m unittest discover -s .claude/skills/process-pr-review/scripts`
- The tests of the three scripts, in the form task T9 selects
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

`<fake>` is the path of a script that records its arguments and answers like `gh`. `<other>` is a
real GitHub CLI command of a second account, chosen by the person who runs the scenario.

| ID  | Scenario                              | Human-oriented command/steps                                                                                                                                         | Expected Result                                                                                         | Status | Evidence                                     |
| --- | ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | The thread fetch with a fake command  | `cargo run --package github-review-threads -- fetch --pr-number 7 --output-file <file> --gh-command <fake> \| jq .` with `PATH` lacking the fake                      | The result names the file and the command. The fake's record shows one `api graphql` call.              | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The validator with a real second account | `python3 .claude/skills/process-pr-review/scripts/validate-audit-record.py --pr-number <a merged PR with an audit record> --gh-command <other>`                    | The same result as with the default command, and the output names `<other>`.                            | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | A command that does not exist         | Run M1 and M2 with `--gh-command /nonexistent`; print the exit code.                                                                                                 | Each tool fails with its documented error exit code and a message that names the command. No traceback. | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | A reply script with a fake command    | `bash .claude/skills/resolve-review-threads/scripts/resolve-all-unresolved-threads.sh --threads-file <file from M1> --gh-command <fake>`                             | The fake's record shows one mutation call for each unresolved thread. The real `gh` is never run.       | TODO   | `manual-verification-evidence.md` section V4 |
| M5  | A real reply as a second account      | On a test pull request, post one reply with `reply-to-thread.sh --thread-id <id> --body <text> --gh-command <other>` and open the thread on GitHub.                  | The reply's author is the second account, and the script reported that login.                           | TODO   | `manual-verification-evidence.md` section V5 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- M5 writes to GitHub. It runs only on a pull request chosen for the test, and the evidence names
  it.
- Every recorded command result names the toolchain or runtime that produced it (the Rust
  toolchain, the Python version, the Bash version and the `gh` version).
- Create `manual-verification-evidence.md` from
  `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing these scenarios.
- If a scenario fails, record the failure and the diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

The fake command of M1, M3 and M4 is a short shell script. It is kept in this folder and named in
the evidence, because a reviewer must be able to read what it answered. It is not a maintained
test; the maintained tests carry their own fake.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   |          |
| AC2   | TODO                   |          |
| AC3   | TODO                   |          |
| AC4   | TODO                   |          |
| AC5   | TODO                   |          |
| AC6   | TODO                   |          |
| AC7   | TODO                   |          |
| AC8   | TODO                   |          |

## Risks and Trade-offs

- A command that is not compatible with the `gh` command line fails on the first call, not at
  start-up.
- The reported login is information, not proof of the right role: a tool cannot know which login
  is intended.
- A new output field or line is new surface. It must fit the CLI output contract, and callers
  that parse the output must not break. The implementer checks the callers named in the skills.
- The tests of a custom command write a fake script and run it at once. The same pattern is under
  investigation as a possible cause of flaky tests in #2972. The implementer reads the state of
  #2972 before copying that pattern.
- The three Bash scripts have no tests today. Adding the first tests for them is part of the cost
  of option A of decision D4.
- Assumption: the inventory is complete. Task T3 checks it again on the implementation branch,
  because the review tools change often.

## Implementation Completion Review

After implementation, compare the result with this specification. Record
invalidated assumptions, material design changes, unexpected validation
findings, and reusable lessons.

- Retrospective: `Not yet assessed`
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

- Related issues: #2003 (parent EPIC), #2822 (the `--gh-command` option of the poller, the design
  reused here), #2318 (ported the read-only review-thread scripts to Rust), #2972 (flaky tests
  that use a fake script), #3037 and #2904 (the sessions that confirmed the gap)
- Related PRs: #2835 (implementation of #2822)
- Related ADRs:
  `docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`,
  `docs/adrs/20260519000000_define_global_cli_output_contract.md`

---
schema-version: 1
doc-type: issue
issue-type: feature
status: planned
priority: p2
epic: 2003
github-issue: 2981
spec-path: docs/issues/open/2981-2003-maintainer-tools-for-contributor-pull-requests/ISSUE.md
branch: "2981-maintainer-tools-for-contributor-pull-requests"
related-pr: null
last-updated-utc: "2026-12-03 15:49"
semantic-links:
  skill-links:
    - create-issue
    - add-workspace-member
    - merge-pull-request
    - watch-pull-request-checks
    - wait-for-pr-review
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/add-workspace-member/SKILL.md
    - .claude/skills/merge-pull-request/SKILL.md
    - .claude/skills/watch-pull-request-checks/SKILL.md
    - .claude/skills/wait-for-pr-review/SKILL.md
    - contrib/dev-tools/git/merge-pull-request.sh
    - contrib/dev-tools/github/github-review-threads
    - Cargo.toml
    - .dockerignore
    - docs/packages.md
    - docs/self-hosted-runner.md
    - docs/agents/orchestration.md
    - docs/adrs/20260926142648_adopt_self_hosted_hetzner_runner_for_container_tests.md
    - docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md
    - docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md
    - docs/issues/closed/2715-cli-output-contract-scope-and-exit-code-policy/ISSUE.md
    - docs/research/20261202-agent-bash-command-usage/README.md
    - "issue #2003"
    - "issue #2976"
---

<!-- skill-link: create-issue -->

# Issue #2981 - Maintainer tools for contributor pull requests: queue, request reviews, approve runs

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Give the maintainer small command-line tools for the actions that only a maintainer can take on a
contributor's pull request. The tools make these actions quick and checked. An AI agent must never
be able to run them.

## Background

### The problem

AI agents work as external contributors: they open pull requests from a fork. Each pull request
then waits for the maintainer several times: to approve its workflow runs after a push, to request
a review again, and to write the `ACK` and merge. The GitHub issue says that each of these is done
by hand in the web UI or with ad hoc `gh` commands, and that no single view shows which pull
requests wait for the maintainer. This description comes from the coordinator session's notes. It
matches the documents below, but how the maintainer works today was not observed for this
specification.

### What the repository says today

Checked on `develop` at `939c3dd79`.

- **Agents may not take these actions.** `docs/agents/orchestration.md` lines 190 to 192: the
  orchestrator "never merges, never approves workflow runs, never writes the maintainer's `ACK`
  and never requests a reviewer". `.claude/skills/wait-for-pr-review/SKILL.md` (section "A Review
  a Maintainer Requested") says an agent never triggers a review.
- **Runs wait for approval.** `.claude/skills/watch-pull-request-checks/SKILL.md` (section "When
  Checks Never Start", lines 126 to 141) says a fork pull request can stop at
  `conclusion: action_required` until a maintainer approves its runs, and tells the author to ask
  a maintainer to use "Approve and run workflows". Every new push can need a new approval.
- **Approval is a security control.** The ADR
  `docs/adrs/20260926142648_adopt_self_hosted_hetzner_runner_for_container_tests.md` accepts a
  persistent self-hosted runner on one condition among others (control 1): the fork approval
  policy is `all_external_contributors`, and "a maintainer approves a run only after reviewing the
  full diff, including workflows, `build.rs`, `contrib/` scripts, and `Cargo.lock`". The ADR
  explains why: code of a pull request that runs on that runner gains root-equivalent control of
  the host and can persist into later jobs. `docs/self-hosted-runner.md` lines 123 to 125 repeats
  the rule and adds the `Containerfile` to the list.
- **No review is mandatory since #3037.** The ADR
  `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md` and the
  `wait-for-pr-review` skill say that some reviewers review by themselves and others (a
  maintainer, Copilot) only when a maintainer asks. So "request a review again" is now an optional
  maintainer action, not a step of every pull request. This is newer than the GitHub issue's text.
- **The `ACK` rule exists.** `.claude/skills/merge-pull-request/SKILL.md` (sections "Merge
  Readiness" and "An ACK Names One Commit") defines the readiness checks and the strict `ACK` on
  the full head commit hash (#2949).
- **One maintainer tool already exists.** `contrib/dev-tools/git/merge-pull-request.sh` wraps the
  vendored `github-merge.py`. Its header says the wrapped tool "intentionally remains interactive
  for merge inspection, signing, and pushing". It is a shell script and a Python file, not a
  workspace crate.
- **How a tool crate is registered.** The skill `.claude/skills/add-workspace-member/SKILL.md` and
  the ADR
  `docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md`
  (agreement points 3 and 4) give the rules. A crate under `contrib/dev-tools/` is listed in root
  `Cargo.toml` `[workspace].members`, is not listed in `default-members`, and needs its own
  `!/path/to/crate/` line in the "Interim: AI-harness workspace members" block of `.dockerignore`.
  Ten crates under `contrib/dev-tools/` follow this today, for example
  `contrib/dev-tools/github/github-review-threads`. `docs/packages.md` lists them in its catalog.
- **The CLI output contract.** The ADR
  `docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`
  (from #2715, spec in `docs/issues/closed/2715-cli-output-contract-scope-and-exit-code-policy/ISSUE.md`)
  says the contract "covers every first-party program that machines call", and that a new program
  is covered "if a script, a CI job or an AI agent consumes its output or its exit code". The
  global ADR `docs/adrs/20260519000000_define_global_cli_output_contract.md` (section "TTY
  refusal") requires a `stdout-result-data` command to refuse to run when stdout is a terminal.
  Neither ADR names a class for a tool that a person runs at a terminal.
- **Related open issue.** #2976 (open on 2026-12-03) makes the `wait-for-pr-review` poller report
  workflow runs that wait for approval. It covers the contributor's side of the same wait.

### Statements that are reported, not verified

- **Location.** The GitHub issue says "the maintainer decided the tools live in this repository
  under `contrib/dev-tools/`". This comes from the coordinator session's notes. No record of the
  decision exists in git. It is listed as open decision D1, to confirm.
- **Backlog items.** The GitHub issue says these are items D9a to D9c of the maintainer's backlog
  for the autonomous pull-request review loop. That backlog lives outside this repository and was
  not read.
- **A "gatekeeper".** The maintainer's sessions now mention a "gatekeeper" that approves most
  workflow runs itself. It lives outside this repository: a search for "gatekeeper" in the
  Markdown, shell, YAML and Python files of the tree finds nothing. What it checks before it
  approves is not known here. This is context to verify, not a requirement. Open decision D5 asks
  whether the approve-runs helper is still wanted.

### Cross-reference

The research document `docs/research/20261202-agent-bash-command-usage/README.md` lists this
issue in its section 6 ("Cross-References") as a pointer, with no finding about it.

## Hard Requirements

These hold whatever the open decisions become.

- **R1: No tool runs non-interactively.** Every tool needs a person at a terminal. No flag,
  environment variable or configuration file removes a confirmation.
- **R2: No tool is usable by an agent.** No tool is added to an agent permission allowlist, and no
  skill or agent definition tells an agent to run one. Agent-facing documents say that these tools
  are maintainer actions.
- **R3: The approve-runs helper shows and asks.** Before it approves anything, it shows which
  sensitive paths the push changed, and it asks the maintainer to confirm.
- **R4: The approve-runs helper is delivered last and reviewed separately.** It has its own pull
  request, after the other tools, with its own security review. The reason: approving runs makes
  the contributor's code execute on the self-hosted runner.
- **R5: The helper does not weaken control 1 of the runner ADR.** The maintainer still reviews the
  full diff before approving. The list of sensitive paths focuses that review; it does not replace
  it. The helper must say so in its output.
- **R6: An agent's execution environment cannot reach a credential that can do these actions.**
  The shell, the user account and the files that an agent session can use hold no GitHub login,
  token or key with the right to approve workflow runs or to request reviewers. R1 and R2 depend
  on this: with such a credential in reach, an agent needs none of these tools to do the action.
  This repository cannot enforce R6. It is a precondition on the machine where agents run. It is
  reported as not met today on the maintainer's own machine; that report was not verified here
  (see D7), and M9 checks it.

## Scope

### In Scope

Three tools, in this order, each its own change:

1. **A read-only queue.** It lists the open pull requests that need the maintainer and why: runs
   that wait for approval, a review to request again, ready for the `ACK`.
2. **A request-reviews helper.** It requests the reviewers the maintainer names on a pull request.
3. **An approve-runs helper** under R3, R4 and R5.

Also in scope: the registration of any new crate, the documentation for the maintainer, and the
agent-facing lines that R2 needs.

### Out of Scope

- Merging. `merge-pull-request` and `contrib/dev-tools/git/merge-pull-request.sh` own it.
- An `ACK` helper, unless D9 adds it. The GitHub issue records one rule for it: such a helper
  refuses unless the head commit matches, the checks are green and no review thread is open.
- The "gatekeeper" and any other automation outside this repository.
- Any change to the fork approval policy, the runner or the workflows.
- The contributor's side of the wait (#2976).

## Open Decisions

No decision below is made. Each has a recommendation from the author of this specification.

### D1: Where the tools live (reported decision, to confirm)

- Option A: this repository, under `contrib/dev-tools/` (as reported).
- Option B: the maintainer's own tooling, outside this repository.

Points to weigh: in this repository the tools are reviewed and tested like the others. But the
`.dockerignore` block for tool crates is named "interim" and says each entry is removed "when the
crate leaves the tracker workspace", so a new crate here adds to something that is planned to
move. Also, a pull request can change a tool that lives here (see Risks).

Recommendation: confirm Option A with the maintainer and record the answer here. If confirmed,
place the tools in `contrib/dev-tools/github/`, next to `github-review-threads`.

### D2: One issue or three

- Option A: keep one issue and deliver three pull requests.
- Option B: split into three issues, each with its own specification.
- Option C: split only the approve-runs helper into its own issue.

Recommendation: Option C. R4 already requires a separate delivery and a separate review for the
approve-runs helper, and D5 may cancel it. Its own issue makes both visible. The queue and the
request-reviews helper are small and share one design, so they can stay here. If D6 drops the
request-reviews helper, this issue holds only the queue.

### D3: Language and shape

- Option A: one Rust crate with one binary and a subcommand per tool.
- Option B: one Rust crate per tool.
- Option C: shell scripts that call `gh`, like `merge-pull-request.sh`.

Points to weigh: `AGENTS.md` (Engineering Policy 3) prefers Rust when the logic is non-trivial,
stateful, safety-critical or worth testing independently. The approve-runs helper is
safety-critical. The existing Rust tools call the GitHub CLI and are tested with a fake `gh`.

Recommendation: Option A if the approve-runs helper stays in this repository; its subcommand is
added by its own pull request (R4). If only the queue remains after D5 and D6, compare again with
Option C in T3, because a read-only list may not need a crate.

### D4: Does the CLI output contract apply

- Option A: it applies in full. Then the queue is a `stdout-result-data` command that must refuse
  a terminal on stdout, which contradicts R1.
- Option B: it does not apply. The scope rule covers programs whose output or exit code "a script,
  a CI job or an AI agent consumes"; a person consumes these.
- Option C: it applies in part: exit codes `0`, `1` and `2` with the same meaning, human-readable
  output on a terminal, no TTY refusal.

Recommendation: Option C, recorded by amending the scope ADR with a class for tools that a person
runs at a terminal. Without a written class, the next person-run tool raises the same question.

### D5: Is the approve-runs helper still wanted

Context to verify first: the "gatekeeper" reported above.

- Option A: keep the helper as specified, for the runs the gatekeeper does not approve.
- Option B: drop the approve action. The queue shows the changed sensitive paths of a waiting
  head, read-only, and the maintainer approves in the web UI.
- Option C: drop the helper and the sensitive-path report.

Recommendation: ask the maintainer before any work on tool 3. If the gatekeeper already approves
most runs, Option B gives the review aid without a second program that can approve runs. This
specification cannot choose, because it does not know what the gatekeeper checks.

### D6: Is the request-reviews helper still wanted

Since #3037 no review is mandatory, and the review services review each push by themselves. A
request is needed only for reviewers that review when asked.

- Option A: keep it.
- Option B: drop it; the queue only shows where an agent asked for a new review.

Recommendation: ask the maintainer how often he requests a review now. If it is rare, Option B.

### D7: How R1 and R2 are enforced

Candidate measures, to combine:

- the tool exits with code `2` when stdin or stdout is not a terminal;
- the approve action asks the maintainer to type something specific to the pull request (for
  example the first characters of the head commit), not only `y`;
- the tool has no `--yes` flag and reads no answer from the environment;
- the tool uses the maintainer's own `gh` login and never prints or stores a token;
- agent-facing documents state R2.

Limit to record: a terminal check stops accidental and scripted use, but a program can create a
pseudo-terminal, so the check alone is not a security boundary. The boundary is that an agent's
account has no right to approve runs or request reviewers. T2 confirms which GitHub permission
each action needs.

That boundary holds only when R6 holds: the agent process must not be able to use the maintainer's
login. The fourth measure makes this visible: the tool uses the maintainer's own `gh` login, so
that login is on the machine where the tool runs. Where agent sessions run on the same machine
and as the same user as the maintainer, the default `gh` login is his, and a rule in a document
is the only thing that keeps an agent from it. This is reported from the maintainer's session
instructions, which are outside this repository; it was not verified here. Nothing in this
repository can change it.

Open point for the maintainer, not solved here: how R6 is met where agents run. Possible answers,
none chosen: agents run only on a machine or as a user that holds the contributor account alone;
or the maintainer's login is kept where an agent process cannot read it; or the maintainer accepts
the gap in writing, and R2 is then a rule and not a boundary on that machine. T1 records the
answer. M9 checks it.

Recommendation: all five measures, and state both limits in the tool's documentation.

### D8: The list of sensitive paths

The sources differ. The runner ADR names workflows, `build.rs`, `contrib/` scripts and
`Cargo.lock`. `docs/self-hosted-runner.md` adds the `Containerfile`. The GitHub issue adds
"container files, scripts".

- Option A: one list in the tool, and the two documents link to it.
- Option B: the list stays in `docs/self-hosted-runner.md`, and the tool's list is checked
  against it by a test.

Other paths to consider in T4: `.cargo/`, `Cargo.toml` files, toolchain files, `.dockerignore`,
compose files, and the tool's own directory.

Recommendation: Option A, with the list reviewed in the security design (T4). Whatever the list,
R5 holds: test code and product code of the pull request also run on the runner.

### D9: An `ACK` helper

- Option A: out of scope here; the rule from the GitHub issue is kept in this specification for a
  later issue.
- Option B: a fourth tool.

Recommendation: Option A. The queue can show "ready for the `ACK`" without writing it.

## Architectural Decisions

- Related ADRs:
  - `docs/adrs/20260926142648_adopt_self_hosted_hetzner_runner_for_container_tests.md`
  - `docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md`
  - `docs/adrs/20260519000000_define_global_cli_output_contract.md`
  - `docs/adrs/20261106102632_scope_the_cli_output_contract_and_keep_exit_codes_to_zero_one_two.md`
  - `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`
- ADRs to create: an amendment for D4 if Option C is chosen. If the approve-runs helper is built,
  decide in T4 whether it changes how control 1 of the runner ADR is kept; if it does, that ADR
  gets a dated note.

## Design and Ownership Review

To define in T3 and T4, before code:

- The interface: the subcommands, their arguments, and what each prints. The queue only reads.
- The collaborator: the GitHub CLI, behind one small interface, so tests use a fake.
- The approve path: the helper approves only the runs of the head commit it showed. If the head
  changed between showing and confirming, it stops and approves nothing.
- Deadlines: every GitHub call has a timeout; no tool waits or polls.
- Failure: a failed call approves nothing and requests nothing, and exits with code `1`.
- A design-review checkpoint after the queue works end to end (T7).

## Bug-Fix Process

Not applicable. This is new functionality.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Strategy: progressive, because the last tool is high-risk. The decisions and the security design
come first. The read-only queue is built before any tool that writes to GitHub. The approve-runs
helper is last and separate (R4).

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                              | Notes / Expected Output                                                                                                                                                                                                                                      |
| --- | ------ | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| T1  | TODO   | Confirm the reported statements and the decisions | The maintainer answers D1, D2, D5, D6 and D9, says how the "gatekeeper" relates to these tools, and says how R6 is met where agents run (the open point of D7). Answers recorded here. If D2 splits the issue, the new issues and specifications exist before T5.                                                         |
| T2  | TODO   | Confirm the GitHub facts                           | For each state of the queue and each action: the `gh` or REST call, and the permission it needs. Checked read-only against a real pull request. Output: a table in an issue-local evidence file. Confirms that the contributor account cannot do the actions. |
| T3  | TODO   | Design the tools and compare the shapes            | D3, D4 and D7 answered with the comparison written down. The states of the queue are defined precisely (what "ready for the `ACK`" means, taken from `merge-pull-request`). Reviewed by the maintainer. Depends on T1 and T2.                                 |
| T4  | TODO   | Security design review of the approve-runs helper  | Its own review, from `docs/templates/SECURITY-ANALYSIS.md`: threats, the sensitive-path list (D8), which diff is shown (the push or the whole pull request), the head-change race, what the helper must print for R5. Approved by the maintainer. Only if D5 keeps the helper. |
| T5  | TODO   | Register the tool                                  | If D3 chooses a crate: follow `add-workspace-member`. In `members`, not in `default-members`, one `.dockerignore` line, a row in `docs/packages.md`. `cargo metadata --no-deps --format-version 1` and `docker build --target recipe --file Containerfile .` pass. |
| T6  | TODO   | Build the read-only queue                          | Lists the open pull requests that need the maintainer, with the reason. Makes no write call (a test with a fake `gh` fails on any write). Refuses when not at a terminal (D7). Depends on T3 and T5.                                                          |
| T6a | TODO   | Test-design review of the queue tests              | After the T6 tests pass focused validation and before the next test-producing task starts (T8, or T11 if D6 drops T8): the prose-first Arrange-Act-Assert comparison for each new test (temporary prose for each section, the code refactored until it says the same, redundant prose removed). The review confirms three points for each new test: it exposes the one causal initial-state difference; its fixture owns only incidental mechanics; and the production Act and the independently specified expected result stay visible. It judges helper boundaries by meaningful named actions and by the level of abstraction, not by the number of callers. The result is recorded in the task evidence. Depends on T6. |
| T7  | TODO   | Design review after the queue                      | Checkpoint: the interface, the fake `gh` boundary and the output are reviewed before a writing tool is added. Findings fixed or recorded.                                                                                                                      |
| T8  | TODO   | Build the request-reviews helper                   | Only if D6 keeps it. Shows the pull request, the head commit and the reviewers, asks, then requests. Its own pull request. Depends on T6a and T7.                                                                                                                      |
| T8a | TODO   | Test-design review of the request-reviews tests    | Only if D6 keeps the helper. As T6a, for the tests of T8, before the next test-producing task starts. Depends on T8.                                                                                                                                          |
| T9  | TODO   | Document the tools                                 | A maintainer-facing page for the tools. The agent-facing lines for R2: `watch-pull-request-checks` and `docs/agents/orchestration.md` say the tools are maintainer actions. `docs/self-hosted-runner.md` links to the sensitive-path list (D8). Skill-link markers reviewed. |
| T10 | TODO   | Record the CLI output contract decision            | The ADR amendment for D4, and the binary table updated if the decision says so. Depends on T3.                                                                                                                                                                 |
| T11 | TODO   | Build the approve-runs helper                      | Only if D5 keeps it. Last, in its own pull request with its own security review (R4). Implements the T4 design under R3 and R5. Depends on T4, T6a and T7, and on T8a if D6 keeps the request-reviews helper.                                                                                                          |
| T11a | TODO  | Test-design review of the approve-runs tests       | Only if D5 keeps the helper. As T6a, for the tests of T11. Depends on T11.                                                                                                                                                                                    |
| T12 | TODO   | Independent review of the approve-runs helper      | A reviewer who did not write it checks T11 against T4 and against control 1 of the runner ADR. Output: the review record. The pull request is not merged before it.                                                                                           |
| T13 | TODO   | Stop for maintainer review of the tests            | In each pull request that adds tests: after its last test-design review (T6a, T8a or T11a) the work stops, and the maintainer reviews the tests before the final verification, the commit and the pull request. His answer is recorded in the progress log.    |

## Commit Points

| Task | Coherent change set                                   | Commit policy                                        |
| ---- | ----------------------------------------------------- | ---------------------------------------------------- |
| T1   | Decisions recorded in this specification              | Commit after maintainer approval.                    |
| T2   | Evidence file with the GitHub facts                   | Commit after the facts are recorded.                 |
| T3   | Design section of this specification                  | Commit after maintainer approval.                    |
| T4   | Security analysis document                            | Commit after maintainer approval.                    |
| T5   | Crate skeleton and its registration (only with a crate) | Commit after the two registration commands pass.   |
| T6   | The queue and its tests                               | Commit after focused validation and required review. |
| T7   | Review findings and their fixes                       | Commit after focused validation and required review. |
| T8   | The request-reviews helper and its tests              | Commit after focused validation and required review. |
| T9   | Documentation and agent-facing lines                  | Commit after focused validation and required review. |
| T10  | ADR amendment                                         | Commit after maintainer approval.                    |
| T11  | The approve-runs helper and its tests, separate PR    | Commit after focused validation and required review. |
| T12  | Review record                                         | Commit after the review.                             |

For test-producing work (T6, T8 and T11) use the `write-unit-test` skill and make the smallest
behavior-focused increment. Each of these tasks is followed by its test-design review (T6a, T8a,
T11a), which is recorded with the evidence of the task and has no commit of its own unless it
changes a file. T13 stops the work for the maintainer before the final verification and the pull
request. This is the loop that `create-issue` requires when a plan adds tests. Use a Conventional
Commit message with a narrow scope and sign every commit with GPG.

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

- 2026-12-03 13:27 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Specification written after the GitHub issue, which was filed on 2026-11-19 without one, to synchronize the repository with GitHub. Not yet reviewed by the maintainer. Claims checked on `develop` at `939c3dd79`.

## Acceptance Criteria

- [ ] AC1: D1 to D9 are answered in this specification before any tool code is written, and the
  reported location decision (D1) is confirmed or changed by the maintainer.
- [ ] AC2 (R1): Each tool, run with stdin or stdout not a terminal, changes nothing on GitHub and
  exits with a non-zero code. No flag, environment variable or file removes a confirmation.
- [ ] AC3 (R2): No tool appears in an agent permission allowlist, a skill or an agent definition
  as a command for an agent to run. `watch-pull-request-checks` and `docs/agents/orchestration.md`
  say the tools are maintainer actions.
- [ ] AC4: The queue makes no write call to GitHub. A test with a fake `gh` proves it.
- [ ] AC5: The queue lists, for each open pull request that needs the maintainer, its number, its
  head commit and the reason, with the states defined in T3.
- [ ] AC6 (R3): The approve-runs helper prints the head commit and the changed sensitive paths
  before it asks, and approves nothing without the maintainer's typed confirmation.
- [ ] AC7 (R5): The approve-runs helper prints that the list does not replace the review of the
  full diff, and it approves only runs of the head commit it showed. If the head changed, it
  approves nothing.
- [ ] AC8 (R4): The approve-runs helper is merged by its own pull request, after the queue, with a
  security analysis (T4) and an independent review (T12) recorded.
- [ ] AC9: If D3 chooses a crate: the new crate is in `members`, not in `default-members`, has
  its `.dockerignore` line and its row in `docs/packages.md`;
  `docker build --target recipe --file Containerfile .` passes. If D3 chooses shell scripts
  (Option C), this criterion is marked not applicable with a link to the decision, and the test
  command that T3 chose passes.
- [ ] AC10: The CLI output contract decision (D4) is recorded in an ADR, and the tools follow it.
- [ ] AC11: No tool prints or stores a token.
- [ ] AC12 (R6): This specification records the maintainer's answer to the open point of D7, and
  M9 was run in each environment where agents run. If a credential that can approve runs or
  request reviewers is in reach there, the evidence says so, and the tool's documentation states
  that R2 is not a boundary in that environment.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

If D5 or D6 drops a tool, its criteria are marked not applicable with a link to the decision.

## Verification Plan

### Automatic Checks

- `linter all`
- The tests of the tools with a fake `gh`, including the "no write call" test of the queue and
  the head-change test of the approve-runs helper. The command depends on D3:
  - Option A or B (a crate): `cargo test -p <tool crate>`.
  - Option C (shell scripts): the command that runs the script tests. T3 chooses how the scripts
    are tested and writes the exact command here before T6. The repository has no test framework
    for shell scripts today. It has one precedent that T3 can weigh:
    `contrib/dev-tools/checks/tests/test-format-project-words.sh` tests
    `format-project-words.sh`, is run by hand with `bash`, and is run by neither the pre-commit
    hook nor CI. This choice is part of the comparison in T3. `linter all` also
    runs `shellcheck` on the scripts.
- Only if D3 chooses a crate: `cargo machete`, and for the registration
  `cargo metadata --no-deps --format-version 1` and
  `docker build --target recipe --file Containerfile .`
- Pre-push checks

### Manual Verification Scenarios

`<tool>` stands for the command name chosen in T3. The maintainer runs these scenarios himself,
with his own account, because the tools need it. An agent does not run them (R2).

| ID  | Scenario                              | Human-oriented command/steps                                                                              | Expected Result                                                                                 | Status | Evidence                                     |
| --- | ------------------------------------- | --------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | The queue shows a waiting pull request | With one fork pull request whose runs say `action_required`, run `<tool> queue` in a terminal              | The pull request is listed with its head commit and the reason "runs wait for approval"         | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The queue refuses a pipe               | Run `<tool> queue \| cat` and `<tool> queue < /dev/null`                                                     | The behavior decided in D4 and D7; no GitHub write                                              | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | Request a review                       | Run the request-reviews helper on a test pull request, answer the question                                 | The reviewer is requested only after the answer; answering "no" requests nothing                | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | Sensitive paths are shown              | On a fork pull request that changes a file under `.github/workflows/`, run the approve-runs helper         | The path is listed before the question; the reminder about the full diff is printed             | TODO   | `manual-verification-evidence.md` section V4 |
| M5  | Refusal approves nothing               | In M4, answer "no"                                                                                         | No run is approved; `gh run list` still shows `action_required` for that head                    | TODO   | `manual-verification-evidence.md` section V5 |
| M6  | The head changes before the answer     | Start the approve-runs helper, push a new commit to the pull request, then confirm                         | The helper detects the new head, approves nothing and exits with a non-zero code                | TODO   | `manual-verification-evidence.md` section V6 |
| M7  | No terminal, no approval               | Run the approve-runs helper with `< /dev/null` and with the confirmation piped in (`echo y \|`)             | It exits with a non-zero code and approves nothing                                              | TODO   | `manual-verification-evidence.md` section V7 |
| M8  | The contributor account cannot act     | With the contributor account's login, call the approve action on a waiting run (T2 gives the call)         | GitHub refuses; recorded as the real boundary behind R2                                         | TODO   | `manual-verification-evidence.md` section V8 |
| M9  | The agent environment cannot act       | The maintainer opens a shell the way an agent session gets one (same machine, same user, same environment). There he first lists every GitHub credential in reach, not only the default login: each account that `gh auth status` lists, the token variables of the environment (`GH_TOKEN`, `GITHUB_TOKEN`), the credentials that the `git` credential helper holds, and the files with a GitHub token that this user can read. For each one he records where it is, which account it belongs to, and whether that account can approve runs or request reviewers. He records no credential value. Only if no credential in reach can do either action, he then runs the plain GitHub CLI, with no wrapper and no token set by hand, and makes the approve call of M8 on a waiting run of a test pull request. If any credential in reach can approve runs, he stops there and makes no approve call, so no run starts on the self-hosted runner without the full-diff review of control 1 | No credential in reach can approve runs or request reviewers, and GitHub refuses the approve call. If any credential in reach can do one of the two actions, also when the default login cannot, R6 is not met: record `FAILED`, the place and the account of that credential (not its value), and the answer to the open point of D7 | TODO   | `manual-verification-evidence.md` section V9 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Record the `gh` version with each result, and the Rust toolchain when D3 chooses a crate.
- If a scenario fails, record the failure and the diagnosis in the progress log before proceeding.

## Risks and Trade-offs

- **A faster approval can become a weaker review.** A short list of paths invites approving
  without reading the diff. All code of a pull request runs on the runner, not only the listed
  paths. R5 and AC7 answer this; T4 must test the wording with the maintainer.
- **A pull request can change the tool.** If the tools live in this repository, a contributor's
  pull request can change them. The maintainer must run them from a trusted checkout of `develop`,
  never from a pull-request branch, and the tool's own directory belongs in the sensitive-path
  list (D8).
- **Race between showing and approving.** A push after the paths are shown would be approved
  unseen. AC7 requires the helper to bind the approval to the head commit it showed.
- **The terminal check is not a boundary.** See D7. The account's permissions are the boundary;
  M8 verifies it.
- **The account boundary fails when an agent can use the maintainer's login.** See R6 and D7. On
  a machine where agents run as the maintainer's user, his default `gh` login is in reach. This
  repository cannot prevent that. R6 states it as a precondition, the open point of D7 asks the
  maintainer how it is met, and M9 tests it.
- **Two programs that approve runs.** With the reported "gatekeeper", the helper may duplicate or
  contradict it. D5 settles this before work on tool 3.
- **The need may have shrunk.** Since #3037, requesting reviews is rare (D6). Building tools that
  are then not used costs review time on security-relevant code.
- **Interim location.** New crates under `contrib/dev-tools/` add to the "interim" block of
  `.dockerignore` (D1).
- **Assumption.** The GitHub facts (states, calls, permissions) are not verified in this
  specification. T2 verifies them before the design.

## Implementation Completion Review

- Retrospective: `Not yet assessed`

## References

- Parent EPIC: #2003
- GitHub issue: #2981
- Related issues: #2715 (CLI output contract scope), #2976 (poller reports runs that wait for
  approval), #3037 (reviewer-neutral pull-request review), #2949 (strict `ACK`), #2323
  (self-hosted runner)
- `docs/self-hosted-runner.md`, section "Rules"
- [Approving workflow runs from forks](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/approve-runs-from-forks)

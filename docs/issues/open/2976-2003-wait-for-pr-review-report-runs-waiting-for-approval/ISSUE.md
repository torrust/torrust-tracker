---
schema-version: 1
doc-type: issue
issue-type: enhancement
status: planned
priority: p2
epic: 2003
github-issue: 2976
spec-path: docs/issues/open/2976-2003-wait-for-pr-review-report-runs-waiting-for-approval/ISSUE.md
branch: "2976-wait-for-pr-review-report-runs-waiting-for-approval"
related-pr: null
last-updated-utc: "2026-12-22 21:07"
semantic-links:
  skill-links:
    - create-issue
    - wait-for-pr-review
    - watch-pull-request-checks
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/wait-for-pr-review/tool/Cargo.toml
    - .claude/skills/wait-for-pr-review/tool/src/event.rs
    - .claude/skills/wait-for-pr-review/tool/src/snapshot.rs
    - .claude/skills/wait-for-pr-review/tool/src/wait.rs
    - .claude/skills/watch-pull-request-checks/SKILL.md
    - docs/issues/closed/3137-do-not-block-on-workflow-run-approval/ISSUE.md
    - docs/issues/closed/3037-2003-reviewer-neutral-pr-review/ISSUE.md
    - docs/issues/closed/2581-2003-pr-review-wait-poller/ISSUE.md
    - docs/adrs/20260926142648_adopt_self_hosted_hetzner_runner_for_container_tests.md
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/research/20261202-agent-bash-command-usage/README.md
    - "issue #2003"
    - "issue #3137"
---

<!-- skill-link: create-issue -->

# Issue #2976 - `wait-for-pr-review`: report workflow runs that wait for a maintainer's approval

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

The `wait-for-pr-review` poller reports when the workflow runs of a pull request's head commit wait for a maintainer's approval. A waiting session can then tell the contributor once per head commit, and it is woken when the runs start.

## Background

The GitHub issue was filed on 2026-11-19 from session notes, without a specification. This specification was written later. Every claim below was checked on `develop` at `939c3dd79`, unless the text says it was not.

### What the repository does today

- **Approval is deliberate.** `docs/adrs/20260926142648_adopt_self_hosted_hetzner_runner_for_container_tests.md` records that the fork pull-request approval policy is `all_external_contributors`. The runs of a fork pull request then stop at `conclusion: action_required` until a maintainer approves them (`.claude/skills/watch-pull-request-checks/SKILL.md`, section "When Checks Never Start").
- **The poller does not report this state.** No file under `.claude/skills/wait-for-pr-review/tool/src/` or `tool/tests/` contains `action_required`. The `Event` enum in `tool/src/event.rs` has six kinds: `review`, `comment`, `head_changed`, `pr_closed`, `pr_merged` and `timeout`. The poller reads the pull request, its reviews and its comments; it reads no workflow run.
- **A shell loop already reports it.** This is new since the GitHub issue was filed. Issue #3037 added a test to the wait loop of `watch-pull-request-checks` (section "Review-Service Check Runs"). The loop asks `gh run list --commit "$head" --json conclusion` on every pass and ends with the line `workflow runs of <sha> wait for a maintainer's approval` when a run says `action_required`. So the sentence in the GitHub issue, "A session that waits for checks sees nothing happen", is no longer true for a session that runs that loop.
- **Nothing reports that the runs started.** The text after the loop says "ask for it as "When Checks Never Start" says and run the loop again once they start". The loop has no way to tell the agent that they started.
- **`wait-for-pr-review` points to that skill.** Section "Watching the Checks", item 2: "If no check starts and the runs say `action_required`, a maintainer has to approve them (see "When Checks Never Start" in that skill). Ask for it and wait; this is not a failure and does not count toward the check limit."

### Issue #3137 changes the same behavior

Issue #3137 is done: pull request #3298 implemented it and was merged on 2026-12-22. When this specification was written, the issue was open and planned. Its specification is `docs/issues/closed/3137-do-not-block-on-workflow-run-approval/ISSUE.md`. It changed the shell loop and the text of both skills:

- The loop waits a grace time (variable `grace`), then ends once per head commit so the agent can tell the contributor.
- Started again with that head commit in the variable `noted`, the loop no longer ends for the approval of that commit. It waits until the workflow checks finish.
- The agent states which commit waits. It does not ask and does not stop.

Issue #3137 puts the poller out of its scope: "The `wait-for-pr-review` poller (Rust). It reports reviewer events and does not watch checks." Its risk section says that the loop now keeps state in shell, and that "a Rust tool that waits for checks would be its own issue".

So after #3137 the need behind this issue is smaller than on 2026-11-19. What is left for this issue is to decide whether the approval state moves from the shell loop into the tested Rust poller, and to do it if the maintainer says yes (decision D1).

### Items of the GitHub issue that are dropped

- **"Coordinate with any open defect of the poller."** The two defects are #2712 (the poller waited without limit for a `gh` call that had already exited) and #2713 (a panic on a too-large `--timeout-seconds`). Both are closed: rows 17 and 18 of the Subissues table in `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`, fixed by pull requests #2750, #2756 and #2802. There is nothing to coordinate. The implementation only has to keep their guarantees (see Design and Ownership Review).

### Items that could not be verified

- The GitHub issue calls this "item A2 of the maintainer's backlog for the autonomous PR review loop, which lives outside this repository". That backlog is not in the repository. A1 is named as #2822, which is closed (row 20 of the same table).
- Whether a background poller that exits wakes the waiting session in the agent harness. The repository does not record a test of it. It is task T2.
- The exact fields the GitHub REST API returns for the runs of a head commit that wait for approval. The shell loop uses `gh run list`, and the poller uses `gh api` only. It is task T1.

### Cross-reference: research on agent waiting

`docs/research/20261202-agent-bash-command-usage/README.md` measured how agent sessions wait. Its findings that touch this specification, as facts only:

- Section 4.2: the poller was launched 1,918 times from 107 sessions, 91% of the launches in the background. "The skill describes no mode for "pull request merged or closed", "checks finished" or "branch reached a commit"."
- Section 4.3: 84 hand-rolled loops waited for CI state, and `gh-bot pr checks --watch` appears in 47 of 773 `pr checks` calls.
- Section 7: the data does not show why an agent chose a loop over the poller.

## Scope

### In Scope

- The maintainer's decisions D1 to D6 below.
- If D1 selects the poller: new result kinds of the poller for "the runs of the head commit wait for approval" and, if D4 keeps it, "the runs started"; the options they need; their tests.
- The text of `wait-for-pr-review` (the Result table, The Review Loop, Watching the Checks) and of `watch-pull-request-checks` that describes the new behavior, with a new skill version.

### Out of Scope

- Approving runs, or any way around the approval. An agent never approves workflow runs, never pushes an empty commit and never re-runs jobs for it.
- Workflows, repository settings and the approval policy.
- The rule "state, do not ask" and the once-per-head note. Issue #3137 owns them. This issue keeps them.
- A general "checks finished" mode of the poller. It is a larger change (see D1, option C).
- A comment on the pull request that asks for the approval.
- A shared runner, cache or policy engine. This issue selects none.

## Open Decisions

None of these is decided. Each has a recommendation for the maintainer.

### D1: Where the approval wait lives

- **Option A: the poller reports the approval state.** This is the issue as filed. One tested Rust tool watches reviews and the approval state. The shell loop keeps only its "checks finished" exit, and its approval test, with `grace` and `noted`, is removed after this issue. Cost: the poller starts to read workflow runs, which the skills say it does not do today, and it makes one more request per look.
- **Option B: keep the shell loop as #3137 leaves it and close this issue.** No Rust change. The stateful logic stays in a shell snippet that has no maintained test.
- **Option C: a mode or a tool that waits for the checks too** ("checks finished", approval, failures). It would replace the shell loop. It is a new issue, not this one.

Recommendation: Option A, implemented after #3137 so that only one issue changes the same text at a time. Reason: `AGENTS.md`, Engineering Policy 3, prefers Rust when logic is stateful or worth testing on its own, and #3137 names that risk for its own loop. If the maintainer prefers Option B, this issue is closed as not planned and the tasks from T4 on are dropped.

### D2: Names and fields of the new results

The GitHub issue proposes `checks_waiting_approval` (carries the head commit) and `checks_unblocked`. The code makes no name obvious: the existing kinds are `snake_case` values of the `Event` enum, and every one carries `head_sha`.

Recommendation: keep the two names. Each carries `head_sha`. `checks_waiting_approval` also carries the number of waiting runs. Neither carries `cursor`, because no review or comment is reported, so the caller keeps the `cursor` it already has.

### D3: How the poller reports the state only once per head commit

The poller keeps no state between two runs. If it reported the state on every run, a caller that starts it again would get the same result at once, without end.

- **Option A: a new option that names the head commit the caller already knows about**, for example `--approval-noted-head <sha>`. It mirrors the variable `noted` of #3137. With it, the poller does not report `checks_waiting_approval` for that commit.
- **Option B: report only a change seen during one run** (not waiting at the start, waiting later). A state that already exists when the poller starts is never reported.

Recommendation: Option A. The exact option name is part of this decision.

### D4: Whether `checks_unblocked` exists, and what it means

- **Option A: keep it.** With the option of D3 set to the current head, the poller returns `checks_unblocked` when no run of that head says `action_required` any more and at least one run exists.
- **Option B: drop it.** The agent learns that the runs started from the check wait, which then ends with "workflow checks finished".

Recommendation: Option A if D1 removes the approval test from the shell loop; otherwise Option B, because the event would repeat what the loop already tells.

A requirement for Option A, whatever the design: `checks_unblocked` is reported at most once per head commit. As Option A is written, it is not. The caller starts the poller again with the option of D3 still set to the same head, the runs still exist and none waits, so the poller returns `checks_unblocked` again at once, without end. The poller keeps no state (D3), so the caller must be able to tell it that it already read the result. How it does that is part of D3 and D4 and is not chosen here. Examples: a second option that names the head whose `checks_unblocked` was read, or a rule that the caller drops the option of D3 after `checks_unblocked` together with a rule that stops a new `checks_waiting_approval` for runs that already started.

### D5: Grace time before the first report

Issue #3137, decision 3, gives a maintainer's own automation "a few minutes" before the agent tells the contributor, and names no number in the prose.

Recommendation: an option of the poller, counted in seconds, that the caller sets. Whether it has a default, and which, is part of this decision.

### D6: Order when several things happened at once

Today the poller reports a closed or merged pull request first, then the earliest new review or comment, then a head change (`wait-for-pr-review`, section "Result").

Recommendation: the approval results come last, after `head_changed`, because they are about the current head and a new head makes them stale.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260926142648_adopt_self_hosted_hetzner_runner_for_container_tests.md` (why runs wait for approval; not changed), `docs/adrs/20260519000000_define_global_cli_output_contract.md` (the poller's output contract; new results follow it).
- ADRs to create: None known. The decisions above are recorded in this specification.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand.

## Design and Ownership Review

The poller starts `gh` as a child process, so this section applies.

- **Interface and responsibility.** The new request goes through the `Gh` trait in `tool/src/gh.rs`, which its module comment calls "the only place the poller talks to GitHub". `tool/src/snapshot.rs` reads the runs of the head commit into the snapshot. `tool/src/event.rs` decides the result. `tool/src/wait.rs` does not change its loop.
- **Lifetime invariants.** No new process, thread or file. The request is one more `gh` call per look, owned and killed like the others.
- **Deadline.** The `--timeout-seconds` budget stays a hard bound that also covers the new request: no request starts once it is spent, and a call still running then is killed (the guarantee fixed by #2712). A signal still ends the run with `interrupted`.
- **Failure path.** A failed runs request is a `gh_api_error` like any other request; it is not reported as "not waiting".
- **Checkpoint.** A design review after the first passing vertical slice (task T6).

## Bug-Fix Process

Not applicable. The poller works as specified; this issue adds a result it does not have.

## Regression Test Strategy

Not applicable. The new behavior gets unit tests against the `FakeGh` double in `tool/src/snapshot.rs` and command-line tests in `tool/tests/cli.rs`.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Classification: `enhancement`, because it extends an existing tool with a result it does not report today.

Strategy: progressive. T1 to T3 come first and can stop the work (D1, Option B). T4 to T7 are one vertical slice in the tool, then the skill text.

| ID  | Status | Task                                             | Notes / Expected Output                                                                                                                                                                                              |
| --- | ------ | ------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | TODO   | Confirm the GitHub data                          | On a real fork pull request whose runs wait: the `gh api` request the poller will use and the response fields that say "waits for approval" and "started". Recorded in `manual-verification-evidence.md`. No code. |
| T2  | TODO   | Confirm the wake-up in the harness               | A background poller is started and exits; the evidence file records the harness, its version and whether the session was told without asking. If it is not told, record what the agent must do instead.              |
| T3  | TODO   | Record the maintainer's decisions D1 to D6       | This specification states each decision. If D1 is Option B, the issue is closed and the tasks below are dropped. Depends on T1 and T2, and on #3137 being implemented.                                                |
| T4  | TODO   | Read the runs of the head commit in the snapshot | The snapshot carries the approval state of the head commit, read through the `Gh` trait. Unit tests with `FakeGh`, including a failed request. Depends on T3.                                                         |
| T5  | TODO   | Report the new results                           | New `Event` kinds and the options of D3 and D5, with unit tests in `event.rs` and `wait.rs` for each branch and for the order of D6. Depends on T4.                                                                   |
| T6  | TODO   | Design review of the first vertical slice        | T4 and T5 compared with the Design and Ownership Review above; the result is one progress-log line, or changes made before T7.                                                                                        |
| T7  | TODO   | Command-line tests and the start record          | `tool/tests/cli.rs` covers the new options and their usage errors; the `wait_started` record on stderr names the new options. Depends on T5.                                                                          |
| T8  | TODO   | Update the two skills                            | `wait-for-pr-review`: options table, Result table, loop branch for each new kind, item 2 of "Watching the Checks", new version. `watch-pull-request-checks`: aligned with D1. Depends on T7.                          |
| T9  | TODO   | Record the verification                          | M1 to M4 in `manual-verification-evidence.md`; acceptance criteria reviewed; completion review recorded. Depends on T8.                                                                                               |

## Commit Points

| Task | Coherent change set                                   | Commit policy                                                  |
| ---- | ----------------------------------------------------- | -------------------------------------------------------------- |
| T1   | Evidence of the GitHub data                           | Commit with T2, after the evidence is written.                 |
| T2   | Evidence of the wake-up                               | Commit with T1.                                                |
| T3   | The decisions in this specification                   | Commit after the maintainer's answer.                          |
| T4   | The snapshot change and its tests                     | Commit after focused validation and the test-design review.    |
| T5   | The new results, the options and their tests          | Commit after focused validation and the test-design review.    |
| T6   | Changes the design review asks for, if any            | No commit when the review asks for nothing; log the result.    |
| T7   | The command-line tests and the start record           | Commit after focused validation.                               |
| T8   | One commit per skill                                  | Commit after `linter all`.                                     |
| T9   | The evidence file and the state of this specification | Commit after the acceptance criteria review.                   |

For the tasks that add tests, use the `write-unit-test` skill and do the design review of each test increment before the commit, as `docs/templates/ISSUE.md` describes. Use a Conventional Commit message with a narrow scope, for example `feat(wait-for-pr-review): [#2976] ...`, and sign every commit with GPG.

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

- 2026-12-03 13:32 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Specification written after the GitHub issue, which was filed on 2026-11-19 without one, to synchronize the repository with GitHub. Not yet reviewed by the maintainer. Claims checked on `develop` at `939c3dd79`.

## Acceptance Criteria

The criteria AC2 to AC6 and AC8 apply when D1 selects the poller (Option A). The manual scenarios M1 to M4 apply only then too, and so do the two checklist items below about the relevant tests and about the manual verification scenarios. If D1 selects Option B, the poller does not change. These criteria, scenarios and checklist items are then dropped with the tasks from T4 on and marked not applicable with a link to the decision. This specification records the decision to close the issue as not planned (AC1) in their place.

- [ ] AC1: This specification records the maintainer's decision for each of D1 to D6.
- [ ] AC2: When a run of the head commit waits for approval, and the caller has not named that commit as known, the poller exits `0` with one JSON object of the kind decided in D2 that carries the head commit.
- [ ] AC3: Started again with that commit named as known, the poller does not report the same state again for it.
- [ ] AC4: The grace time of D5 is respected: no approval result is reported before it ends.
- [ ] AC5: A review, a comment, a closed or merged pull request and a head change are still reported as before, in the order decided in D6. The `cursor` rules do not change.
- [ ] AC6: The `--timeout-seconds` budget and the signal handling hold for the new request, and a failed runs request is a failure (exit `1`), not a "not waiting" result.
- [ ] AC7: Both skills describe the behavior the code has: no sentence tells an agent to ask for the approval or to stop for it, and the note stays once per head commit.
- [ ] AC8: When D4 keeps `checks_unblocked`: after the caller read it for a head commit and starts the poller again as the skill says, the poller reports neither `checks_unblocked` nor `checks_waiting_approval` again for that commit. The skill states what the caller passes to record that it read the result.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p wait-for-pr-review` (record the Rust toolchain that ran it)
- `cargo machete`
- The pre-commit and pre-push hooks of the repository

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

The option names below are placeholders until D3 and D5 are decided.

M1 to M4 are run only when D1 selects Option A. With Option B there is no new poller result to show, so they are not run (see Acceptance Criteria).

| ID  | Scenario                          | Human-oriented command/steps                                                                                                                                                                                             | Expected Result                                                                                         | Status | Evidence                                     |
| --- | --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Runs wait for approval            | Push to the implementation pull request of this issue, which comes from a fork. Run `cargo run -q -p wait-for-pr-review -- --pr-number <PR> --since-head-sha "$(git rev-parse HEAD)" --gh-command gh-bot` with the grace option, stdout and stderr redirected to files. | One JSON object of the "waits for approval" kind with the pushed head commit; exit `0`.                 | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The state is reported once        | Run the same command again with the option of D3 set to that head commit, with `--timeout-seconds 300`.                                                                                                                  | No approval result for that commit; `timeout` if nothing else happens.                                  | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | The runs start                    | With the poller of M2 running, the maintainer approves the runs.                                                                                                                                                         | The result decided in D4: `checks_unblocked`, or no result when D4 drops it. When D4 keeps it: started once more as the skill says, the poller does not return `checks_unblocked` again for that commit. | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | A session is woken                | In the agent harness, start the poller in the background as the skill says and wait for M1's result without asking the session anything.                                                                                 | The session reads the result and writes one plain statement that names the head commit, with no question. | TODO   | `manual-verification-evidence.md` section V4 |

Notes:

- M1 and M3 depend on when the maintainer approves the runs. If they are approved before the grace time ends, record that M1 showed only the normal path; the unit tests are then the evidence for the approval path.
- Record the `gh` version and the Rust toolchain with each command result.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing these scenarios.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

None planned.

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

- **The need may be gone after #3137.** The shell loop then waits through the approval by itself. Mitigation: D1 is decided after #3137 is implemented, and Option B closes this issue at no cost.
- **Two tools report the same state.** If the poller and the shell loop both report it, the agent tells the contributor twice. Mitigation: D1, Option A, removes the test from the loop in the same pull request as the skill text.
- **The poller's purpose widens.** Today it reports reviewer events only, and two skills and issue #3137 say so. Mitigation: the scope stays at the approval state; a general check wait is Option C and its own issue.
- **More API calls.** One more request per look, every 120 seconds by default. The rate-limit headroom was not measured (the research document says the same about the hand-rolled loops).
- **Assumption:** the REST API reports a run that waits for approval in a way the poller can read with `gh api`. T1 confirms it before any code is written.
- **Assumption:** the harness tells the session when a background command exits. T2 confirms it.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a JSON reply file in the `agent-replies/` folder of the specification, named `<agent>-<subject>-r<round>.json` and validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Parent EPIC: #2003
- Related issues: #3137 (the shell loop and the "state, do not ask" rule), #3037 (added the approval test to the loop), #2581 (the poller), #2712 and #2713 (closed poller defects), #2822 (`--gh-command`), #2977 (deadline and hand-over report in the same skill)
- Related ADRs: `docs/adrs/20260926142648_adopt_self_hosted_hetzner_runner_for_container_tests.md`, `docs/adrs/20260519000000_define_global_cli_output_contract.md`
- Research: `docs/research/20261202-agent-bash-command-usage/README.md` (sections 4.2, 4.3 and 7)

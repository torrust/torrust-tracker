---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p1
epic: 2003
github-issue: 3374
spec-path: docs/issues/open/3374-2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md
branch: "3374-check-acceptance-criteria-before-archiving-a-spec-spec"
related-pr: 3379
last-updated-utc: "2026-12-28 17:50"
semantic-links:
  skill-links:
    - create-issue
    - cleanup-completed-issues
    - implement-task
    - open-pull-request
    - review-task
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/cleanup-completed-issues/SKILL.md
    - .claude/skills/implement-task/SKILL.md
    - .claude/skills/open-pull-request/SKILL.md
    - .claude/skills/review-task/SKILL.md
    - .claude/agents/task-reviewer.md
    - .github/workflows/docs-lint.yaml
    - contrib/dev-tools/checks/frontmatter-validator
    - contrib/dev-tools/git/hooks/pre-commit.sh
    - docs/issues/closed/3175-align-ip-adr-with-rejecting-code/ISSUE.md
    - docs/issues/open/1774-automate-cleanup-completed-issues-skill-script/ISSUE.md
    - docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md
    - docs/templates/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3374 - Check the Acceptance Criteria Before a Specification Is Archived

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails. The maintainer asked
on 2026-12-14 for a guard for this gap and approved drafting this specification as a subissue
of #2003. Both were given in working sessions with AI assistants, not in a GitHub comment: the
request in the session that worked on #3175, the approval in the session that wrote this draft.

## Goal

A specification cannot reach `docs/issues/closed/` with unticked acceptance criteria without anyone
noticing: a deterministic check fails, and the skills name the step that ticks them and who does
it.

## Background

The specification of #3175 was archived on 2026-12-14 (commit `acfbd7d72`) with every acceptance
criterion unticked. The work was done and merged in PR #3232 and PR #3248. Measured on `develop` at
`3cdbe509a`, the archived
[`ISSUE.md`](../../closed/3175-align-ip-adr-with-rejecting-code/ISSUE.md) has 15 unticked boxes:

- 12 in `Acceptance Criteria` (AC1 to AC7 and the five standard criteria);
- 3 in `Workflow Checkpoints`: "Acceptance criteria reviewed after implementation", "Evidence-based
  implementation completion review recorded" and "Reviewer validated acceptance criteria and
  updated checkboxes".

At that commit the archived folder has no `agent-replies/` folder and no
`agent-review-reports.md`, so no task review is recorded for the issue. The repair landed later:
PR #3271 (merge commit `7a97efbe8`) recorded the task review in
`agent-replies/task-reviewer-pr3248-r1.json` and ticked the criteria and checkpoints.

The maintainer's words of 2026-12-14, said in a working session with the AI assistant that
worked on #3175, not in a GitHub comment: "We should avoid that to
happen in the future. For example, before opening a PR we should check if acceptance criteria has
been ticked."

It is not a single case. On the same commit, 193 of the 347 primary specifications (`ISSUE.md` or
`EPIC.md`) under `docs/issues/closed/` contain at least one unticked box. This number is a rough
upper bound of the problem: it counts every unticked box in the file, also outside the two
sections above, and it includes specifications closed as obsolete.

### Why Nothing Caught It

Each step leaves the ticking to another step, and no step checks the result:

| Step                                         | What it says today                                                                                            | The gap                                                           |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| `implement-task` (Boundaries)                | The implementer does not verify its own acceptance criteria and does not tick them: the task reviewer does.   | Correct, but nothing makes the task review happen.                |
| `review-task`                                | Reviews a finished task on a local branch before its PR, and updates only the verified checklist items.       | Two documents name it: `create-issue` says to use the Task Reviewer for the final pre-PR review, and the `orchestrator` agent opens the pull request only when the tasks are verified and leaves ticking to the `task-reviewer`. A session that follows neither is not stopped by anything. |
| `open-pull-request`                          | Chooses `Closes #N` for the PR that resolves the issue.                                                       | It does not mention acceptance criteria or the task review.       |
| `merge-pull-request`                         | Merges.                                                                                                       | It does not mention acceptance criteria.                          |
| `cleanup-completed-issues` (Step 3)          | The archiver ticks the `Workflow Checkpoints` that reflect completed work, "based on the actual content".     | It says nothing about `Acceptance Criteria`, and it checks nothing. |
| `frontmatter-validator`, `Docs Lint`, hooks  | Validate the frontmatter, the skill layout and the reply files.                                               | None reads the checkboxes of a specification.                     |

This is the pattern the EPIC exists for: a rule that lives only in skill text and depends on an
agent remembering it. The EPIC's first design principle is to maximize determinism.

## Scope

### In Scope

- A deterministic check that fails when a change archives a specification whose acceptance criteria
  or workflow checkpoints are not settled (see the decisions below for the exact rule).
- The check wired into the pre-commit gate and into CI.
- A documented way to mark a criterion or checkpoint that does not apply.
- Skill text that names the step which ticks the boxes, who does it, who starts the task review
  when no `orchestrator` agent runs, and what the archiver does when it finds them unticked: `open-pull-request`, `cleanup-completed-issues`, `review-task`,
  `implement-task`, and the issue template if the marker of D3 needs it.

### Out of Scope

- Repairing the specification of #3175: PR #3271 did that.
- Cleaning the specifications already in `docs/issues/closed/` (decision D5).
- Checking that the evidence behind a ticked box is true. That stays the task reviewer's
  judgement; the check only refuses the unreviewed state.
- Automating the archive itself: #1774 owns that and is blocked.
- Refactor plans and their lifecycle folders.
- Finding out why the `task-reviewer` agent type is not offered in some sessions. T4 only says what
  a session does when it is missing.

## Decisions for the Maintainer

**Answered.** On 2026-12-25 the maintainer accepted the recommended option (a) of all eight
decisions, D1 to D8, in a working session with the AI assistant that wrote this specification, not
in a GitHub comment. The options below are kept as they were presented to him:

| Decision | Answer                                                                                                   |
| -------- | -------------------------------------------------------------------------------------------------------- |
| D1       | (a) The check applies at the archive only; skill text covers the closing pull request.                   |
| D2       | (a) `Acceptance Criteria` and `Workflow Checkpoints`, plus the `Acceptance Verification` table.          |
| D3       | (a) The box stays unticked and its list item ends with `(not applicable: <reason>)`.                     |
| D4       | (a) A new mode of `frontmatter-validator`; T1 confirms it after reading the tool.                        |
| D5       | (a) The specifications already archived stay as they are.                                                |
| D6       | (a) The check reads the boxes only and does not require a recorded task review.                          |
| D7       | (a) Every archived specification is checked; the unmet criteria of one closed without being done are marked. The rule for legacy copies, in the paragraph after the options, is not part of option (a). The maintainer accepted it separately on 2026-12-28, in a working session with the AI assistant that wrote this specification, not in a GitHub comment: each box of a legacy copy stays unticked and ends with `(not verified: <reason>)`. |
| D8       | (a) The work goes ahead of the EPIC's architecture decision as an approved exception, for the pre-commit step and for the CI step. |

**Added on 2026-12-28.** The maintainer approved one more rule for T4, in a working session with
the AI assistant that wrote this specification, not in a GitHub comment: a session that implements
a task without the `orchestrator` agent starts the task review itself, as a subagent of the same
session, and no new session is needed for it. The rule and its fallback, for a session where the
`task-reviewer` agent type is not available, are in the T4 row of the Implementation Plan.

Each decision had a recommendation. D8 asked whether the work may start at all before the EPIC's
architecture decision.

### D1: Where the Hard Check Applies

- **(a) At the archive only (recommended).** The check reads a primary specification that the
  change adds to `docs/issues/closed/` or renames into it. A specification has open boxes while
  the work is in progress, so a check on every pull request would fail all the time. The archive is
  the first point where every box must be settled.
- **(b) Also on the closing pull request.** A CI step reads the PR body, and when it holds a
  closing keyword it checks the specification of that issue. It catches the problem one PR earlier,
  but it needs the PR body, so it cannot run in the hooks, and it must allow the criteria that can
  only be true after the merge.

With (a), the closing pull request is covered by skill text only (T4). The cost of (a): the gap is
found in the close-out PR, after the implementation is merged. The work is then still repaired
before the specification is archived.

### D2: Which Boxes Are Checked

- **(a) `Acceptance Criteria` and `Workflow Checkpoints` (recommended).** #3175 had unticked boxes
  in both, and the three unticked checkpoints are exactly the ones that record the review.
- **(b) `Acceptance Criteria` only.**
- **(c) Every box in the file.** Too wide: specifications use boxes in other sections for other
  purposes.

The check also verifies the `Acceptance Verification` table when the specification has one: the
status of every row is exactly `DONE`, except a row whose Evidence cell carries a valid marker
(the one of D3, or the legacy marker of D7 in a legacy copy). A marked row keeps `TODO`, so `DONE`
always means "verified", like a tick. Any other word in the status cell is refused, also one that
sounds settled: closed specifications show `PASS`, `Met`, `DROPPED`, `NOT PLANNED` and others,
because the `review-task` skill classifies criteria as `PASS`, `FAIL` or `PENDING` and authors
copy those words into the table. T4 tells the task reviewer to write `DONE` there. This is part of the recommendation, because the table and the boxes say
the same thing in two places.

### D3: How a Criterion That Does Not Apply Is Marked

A box can be left open on purpose: the spec-only PR checkpoint when the maintainer agreed that the
task is really simple, a manual scenario when the
specification says manual verification does not apply, or a criterion the maintainer dropped.

- **(a) The box stays unticked and its list item ends with `(not applicable: <reason>)`
  (recommended).** The check accepts an unticked box only with this marker and a non-empty reason.
  A ticked box then always means "verified", never "skipped". A criterion often wraps over
  several lines, so the marker ends the list item, whatever line that is, not the line with the
  box.
- **(b) The box is ticked and the line says why it does not apply.** Simpler, but a ticked box no
  longer means the criterion was verified.

### D4: Where the Check Lives

- **(a) A new mode of `frontmatter-validator` (recommended, to be confirmed by T1).** That tool
  already reads specifications, knows `doc-type` and `status`, has a `--staged` mode in the
  pre-commit hook and runs in `Docs Lint`. The cost is a tool whose name says less than it does.
- **(b) A new small crate under `contrib/dev-tools/checks/`**, like `shipped-features-check`. A
  clear name, a second parser of the same files.

Either way it is Rust with unit tests, as engineering policy 3 asks for logic worth testing.

### D5: The Specifications Already Archived

- **(a) Leave them as they are (recommended).** The check reads only a specification the change
  moves into `docs/issues/closed/` or adds there, not one that is only modified there, so a link
  repair in an old closed specification does not fail. The 193 specifications record what was done
  at the time; many are legacy or obsolete, and nobody can verify their criteria now.
- **(b) A cleanup issue** that marks or ticks them. If chosen, it is a separate issue.

### D6: Whether the Check Also Requires a Recorded Task Review

- **(a) No, the boxes only (recommended).** A legacy issue that was already done, and a
  specification closed as obsolete, have no task review to record. T4 makes the review a required
  step in the skills.
- **(b) Yes:** the archive also fails without a `task-reviewer` reply file with the verdict
  `REVIEW_PASSED` in `agent-replies/`, with a documented exemption for the cases above.

### D7: A Specification Closed Without Being Done

A specification can be archived as obsolete, duplicate or not planned. Its criteria were never
met. No frontmatter field says so today: the validator accepts six `status` values
(`draft`, `planned`, `in-progress`, `blocked`, `in-review`, `done`) and reports any closed
specification that is not `done`, and `cleanup-completed-issues` sets `done` on every archive. A
specification closed as not planned, such as #2846, says so only in words (a note, its open
boxes, its table rows) and is `done` with its criteria left open. So the
rule cannot rest on `status`.

- **(a) Check every archived specification, and mark the criteria (recommended).** The check
  applies whatever the `status` is, so a specification archived with a forgotten `in-progress`
  is noticed too. In a specification closed without being done, each criterion and checkpoint
  that was not met stays unticked and carries the marker of D3 with the reason, for example
  `(not applicable: closed as not planned)`. It needs no schema change. The archiver writes the
  markers from the maintainer's closing decision; no task review is required.
- **(b) A new frontmatter field or value** that records how the specification was closed (for
  example `resolution: not-planned`), which exempts it from the check. It is shorter to write, but
  it changes the frontmatter schema and its validator, and it must be coordinated with #2264.

A legacy issue that is already done is a second case (`create-issue`, "Legacy Issues"): its
specification is added to `docs/issues/closed/` with `status: done` in a spec-only pull request
that says `Closes #N`, and no task review exists for it. The rule the maintainer accepted on 2026-12-28: the
check reads it like any other archived specification, because whoever writes it states that the
work is done. But the copy is not reviewed against the code, so its author ticks nothing: a tick
keeps the meaning "verified" (D3 (a)). Each box stays unticked and its list item ends with a second
marker, `(not verified: <reason>)`, for example `(not verified: legacy issue, closed as done
before this specification was written)`. The check accepts that marker like the one of D3, and
only in a specification that says it is a legacy copy; T1 fixes how the check recognizes one. A
row of its `Acceptance Verification` table is treated the same way: it keeps `TODO` and its
Evidence cell carries the marker (D2). No
task review is required for it (D6 (a), and the exemption of D6 (b)).

### D8: Whether the Work May Go Ahead of the EPIC's Architecture Decision

The EPIC keeps new checks out of scope until its design decision is approved, and its
`Gates (2026-10-03)` entry gives that decision the questions of where a check runs and how one is
added. D1 and D4 ask those same questions for this check. This work is not a Scope exception: it
implements a new check and changes hook and CI invocations.

- **(a) Go ahead as an approved exception (recommended).** The gap repeats on every closed issue,
  and with D4 (a) the check is a new mode of an existing tool, so it selects no architecture.
  The exception has two halves, and the answer must cover both: the pre-commit step, which is the
  tier the EPIC's Scope already allows the frontmatter validator, and the step in
  `docs-lint.yaml` (T3), which that Scope item forbids ("must not introduce CI integration")
  although two modes of the validator already run in that job. The EPIC entry then records the
  exception, CI step included, with its date.
- **(b) Wait for the architecture decision.** T2 and T3 stay `BLOCKED` on it, like T1 of the
  sibling draft `2003-separate-ai-harness-cargo-workspace`. T4 (skill text) can still go first.

No task after T1 starts before this decision is answered.

## Architectural Decisions

- Related ADRs:
  [`docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`](../../../adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md)
  (workflows must be reproducible from tracked scripts and checks, not from an agent's memory).
- ADRs to create: none known. D1 to D8 are process decisions recorded in this specification and in
  the skills.

During implementation, stop and create an ADR when a decision affects project architecture or
design patterns, selects an approach among meaningful alternatives, or has consequences future
contributors need to understand.

### Coordination

- **#1774** (automate the cleanup of completed issue specs, blocked) will run the archive move.
  This check is independent of it and stays valid when #1774 lands; #1774 then calls or relies on
  it.
- **#2978** adds to `AGENTS.md` a sentence that says when an issue is closed out. T4 uses the same
  wording for the same step and does not edit `AGENTS.md`.
- **#2375** adds a name-consistency check at the `frontmatter-validator` tier. If D4 is (a), the
  two changes touch the same crate; the later one rebases.

## Design and Ownership Review

Not applicable. The check reads files and prints diagnostics. It adds no child processes,
asynchronous I/O, network readiness, resource cleanup, or reusable test fixtures.

## Bug-Fix Process

Not applicable. This is a missing guard in the process, not a defect in shipped behavior. The
manual scenario M1 still reproduces the #3175 case against the finished check.

## Regression Test Strategy

Not applicable as a bug. The unit tests of T2 pin the rule, and one of them uses the shape of the
specification of #3175 as archived (unticked criteria, `status: done`).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                             | Notes / Expected Output                                                                                                                                                                                                                                                          |
| --- | ------ | ------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | TODO   | Record the decisions and fix the rule            | D1 to D8 and the rule for legacy copies of D7 answered by the maintainer and recorded here; with D8 (b), T2 and T3 become `BLOCKED`. The exact rule written as a table of cases (ticked, unticked, marked not applicable, a marker at the end of a list item that wraps over several lines, a criterion with a nested list, where the item ends after the list, `Acceptance Verification` row, an `Acceptance Verification` section without a table, closed without being done, how a legacy copy is recognized and its marker, the headings the check accepts, a specification with no `Acceptance Criteria` section, an archived `EPIC.md`). The home of D4 confirmed after reading `frontmatter-validator`. No code yet.          |
| T2  | TODO   | Implement the check with unit tests              | The check as a library function plus its command-line mode. It reports every unsettled line with file, line number and the fix. Unit tests cover each case of the T1 table. Uses the `write-unit-test` skill. Depends on T1.                                                    |
| T3  | TODO   | Wire the check into the pre-commit gate and CI   | A step in `contrib/dev-tools/git/hooks/pre-commit.sh` (staged changes) and a step in `.github/workflows/docs-lint.yaml`. The CI step runs on `pull_request` only and compares the head with the merge base, which needs history (the job's checkout fetches a single commit today). It is skipped on `push`: a first push has no previous commit, a forced push after a rebase would compare against a commit that is not an ancestor and include specifications others archived, and `develop` changes only through pull requests, so nothing is missed. It does not fall back to `develop` as the base, which the EPIC records as breaking on fork pushes. Both select only specifications added to or renamed into `docs/issues/closed/`. Depends on T2.                          |
| T4  | TODO   | Update the skills and the template               | `open-pull-request`: before a PR with a closing keyword, the task review is recorded and the reviewer has ticked the criteria. Exception, kept from the current skill: the spec-only `Closes #N` PR of a legacy issue that is already done has no task review; its rule is D7. `cleanup-completed-issues`: the archiver does not tick acceptance criteria; on unsettled ones it stops and runs the task review. A specification closed without being done follows the rule of D7 instead: the archiver settles its boxes as D7 says, and no task review is needed. A box with a valid marker (D3, or the legacy marker of D7) is settled: the archiver leaves it as it is. `review-task`: the task reviewer writes `DONE`, and no other word, in the status cell of a verified row of the `Acceptance Verification` table. `review-task` and `implement-task`: name where the review sits in the sequence, in step with what `create-issue` and the `orchestrator` agent already say about the final pre-PR review. `implement-task` also says who starts it: a session that implements without the `orchestrator` agent starts the `task-reviewer` agent itself, as a subagent of the same session, before the pull request that closes the issue; it handles the findings and commits the reply file, and it neither ticks the criteria itself nor leaves the step to the contributor. When the `task-reviewer` agent type is not available in the session, it starts a general-purpose subagent that follows `.claude/agents/task-reviewer.md` and the `review-task` skill, and then validates the reply file with `agent-reply-validator`, because that subagent runs without the agent's stop hook. The `orchestrator` agent and `docs/agents/orchestration.md` already describe the review step: `implement-task` links to them and does not copy it. `create-issue` ("Legacy Issues"): the author of a legacy copy ends each open box with the legacy marker of D7 and puts the same marker in the Evidence cell of each row of the `Acceptance Verification` table, which keeps `TODO`. `docs/templates/ISSUE.md`: the marker of D3. Who ticks the criteria of an EPIC before it is archived, and what the archiver does on unsettled ones there: the task review covers one task and not an EPIC, so the rule for an issue does not fit. Depends on T1. |
| T5  | TODO   | Manual verification                              | M1 to M3 executed against the finished check and recorded in `manual-verification-evidence.md`. Depends on T3.                                                                                                                                                                 |
| T6  | TODO   | Completion review                                | Result compared with this specification; retrospective or progress-log entry.                                                                                                                                                                                                    |

## Commit Points

| Task | Coherent change set                                         | Commit policy                                        |
| ---- | ----------------------------------------------------------- | ---------------------------------------------------- |
| T1   | The decisions and the rule table in this specification      | Commit after the maintainer's answers are recorded.  |
| T2   | The check and its unit tests                                | Commit after focused validation and required review. |
| T3   | The hook step and the workflow step                         | Commit after focused validation and required review. |
| T4   | The skill and template text, one commit per skill           | Commit after focused validation and required review. |
| T5   | `manual-verification-evidence.md`                           | Commit after the scenarios are executed.             |
| T6   | The completion review                                       | Commit with the last evidence.                       |

For the test-producing work of T2, use the `write-unit-test` skill and complete the explicit
design review after each passing test increment, as the issue template describes. Use a
Conventional Commit message with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation, or the progress log records that the maintainer agreed that the task is really simple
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

- 2026-12-14 18:48 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Drafted this specification at the maintainer's request, after the #3175 session reported that its specification was archived with unticked acceptance criteria. The numbers in Background were measured on `develop` at `3cdbe509a`.
- 2026-12-22 19:03 UTC - AI assistant (Claude Code, Claude Fable 5.2) - Changed the draft after two reviews by da2ce7 on PR #3277 (reviews 6388631927 and 6466380341): added D8 (may the work go ahead of the EPIC's architecture decision, hook and CI step); D7 no longer rests on `status` and recommends checking every archived specification; a table row passes only as `DONE` or with a marker; the marker ends the list item; the CI step runs on pull requests only; M1 uses a copy of the #3175 folder; T1 lists more cases and T4 covers who ticks an EPIC's criteria. No decision is answered yet.
- 2026-12-25 20:10 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The maintainer accepted the recommended option (a) of D1 to D8 on 2026-12-25, in a working session, not in a GitHub comment. Recorded the answers, created issue #3374 and moved this specification from `docs/issues/drafts/` to `docs/issues/open/`. T1 stays `TODO`: its rule table and the confirmation of D4 are still to be written. No implementation is scheduled yet.
- 2026-12-28 10:41 UTC - AI assistant (Claude Code, Claude Fable 5.2) - The table of answers no longer says that the rule for legacy copies of D7 was accepted. The maintainer accepted option (a) of each decision on 2026-12-25; that rule stands outside the options and was not asked separately, so T1 confirms it with him. Changed after da2ce7's review 6514330034 of PR #3379.
- 2026-12-28 10:49 UTC - AI assistant (Claude Code, Claude Fable 5.2) - Round 1 of PR #3379 (da2ce7's review 6514330034): added manual scenario M4 for the CI step, gave the legacy marker a place in T4 and AC7, removed the condition on D5, and the spec-only pull request is no longer called optional. `last-updated-utc` was not updated on 2026-12-25 when the pull request number was added; it is current again.
- 2026-12-28 11:00 UTC - AI assistant (Claude Code, Claude Fable 5.2) - M4 now says how its failing commit is made: the pre-commit gate refuses it, so the maintainer approves the way beforehand and the evidence records it. Changed after Greptile's review 6529353637 of PR #3379.
- 2026-12-28 11:05 UTC - AI assistant (Claude Code, Claude Fable 5.2) - The pull request of M4 now targets a disposable base branch that holds the M1 baseline, so the CI step is tested on a rename into `docs/issues/closed/` and not on an added file. Changed after CodeRabbit's review 6529437090 of PR #3379.
- 2026-12-28 12:07 UTC - AI assistant (Claude Code, Claude Fable 5.2) - The maintainer accepted the rule for legacy copies of D7 on 2026-12-28, in a working session, not in a GitHub comment. The table of answers, T1, T4 and AC7 no longer leave it to be confirmed. How the check recognizes a legacy copy is still for T1.
- 2026-12-28 12:17 UTC - AI assistant (Claude Code, Claude Fable 5.2) - T4 and AC7 now say that the author of a legacy copy also marks the rows of the `Acceptance Verification` table, as D7 requires. Changed after CodeRabbit's review 6530204421 of PR #3379.
- 2026-12-28 17:50 UTC - AI assistant (Claude Code, Claude Fable 5.2) - The maintainer approved on 2026-12-28, in a working session, not in a GitHub comment, that T4 also says who starts the task review: the implementing session, as a subagent, with a fallback when the `task-reviewer` agent type is not available. Scope, T4, AC6 and Out of Scope changed; why the agent type is missing in some sessions is out of scope.

## Acceptance Criteria

- [ ] AC1: The decisions D1 to D8 are answered by the maintainer and recorded in this
      specification before any code is written.
- [ ] AC2: A change that adds to `docs/issues/closed/`, or renames into it, a specification
      with an unsettled box in a checked section, or a row of its `Acceptance
      Verification` table that is neither `DONE` nor marked (D2), fails the check, and the output names the file, the line and how to
      settle it.
- [ ] AC3: The same change passes when every box in the checked sections is ticked or carries a
      valid marker with a reason (the not-applicable marker of D3, or the legacy marker of D7), and
      every row of the `Acceptance Verification` table is exactly `DONE` or carries a valid marker in its
      Evidence cell.
- [ ] AC4: A change that only modifies a specification already under `docs/issues/closed/` is not
      checked (D5 (a)).
- [ ] AC5: The check runs in the pre-commit gate and, on pull requests, in the `Docs Lint` job, which runs on every
      pull request, and a failure there fails the gate or the job. No ruleset change is part of
      this issue: by the decision of #2525 recorded in `docs/github-rulesets.md` no status check is
      required, and a failing job is seen by the maintainer before the ACK.
- [ ] AC6: `open-pull-request` and `cleanup-completed-issues` say who ticks the acceptance
      criteria, at which step, and what to do when they are found unticked; `implement-task` and
      `review-task` agree with them. `implement-task` says who starts the task review when no
      `orchestrator` agent runs, and what to do when the `task-reviewer` agent type is not
      available.
- [ ] AC7: Each marker is documented where its author finds it: the not-applicable marker in the
      issue template or the `create-issue` skill, and the legacy marker, for
      boxes and for rows of the `Acceptance Verification` table, under "Legacy Issues" in the
      `create-issue` skill.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- The unit tests of the check (T2)
- The pre-commit gate and the pre-push checks
- The validation script of each changed skill, when it has one

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                    | Human-oriented command/steps                                                                                                                                                              | Expected Result                                                       | Status | Evidence                                     |
| --- | ------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | The #3175 case is refused                   | On a scratch branch cut from the implementation branch, add a copy of the #3175 folder as it was at `6fc66f364` (the parent of the archive commit `acfbd7d72`, where the specification is still open) under another name, `docs/issues/open/3175-copy-for-the-archive-check/`, with `spec-path` and the `related-artifacts` entry for its own `manual-verification-evidence.md` pointed at the copy (the frontmatter validator refuses a missing artifact of an open specification), and commit it as the baseline. The real closed folder stays, so every link to it still resolves. Then move the copy to `docs/issues/closed/` with `git mv`, confirm that `git status` shows renames into `docs/issues/closed/3175-copy-for-the-archive-check/` and no nested folder, make the frontmatter changes the archive commit made (`status`, `spec-path`), stage the result and run the pre-commit gate. | The gate fails and lists the unticked criteria with their line numbers. | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | A settled specification is accepted         | In the same scratch branch, tick the verified boxes, mark one as not applicable with a reason, and settle every row of the `Acceptance Verification` table (`DONE` with its evidence, or the marker in the Evidence cell of the marked criterion); stage the changes with `git add` and run the gate again.                                                                     | The gate passes.                                                      | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | An old closed specification is left alone   | On a second scratch branch cut from the implementation branch, without the changes of M1 and M2, change one link in a specification already under `docs/issues/closed/` that has unticked boxes, stage the change with `git add`, and run the gate.                                                                             | The gate passes (D5 (a)).                                             | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | The CI step refuses and accepts             | Commit the M1 change on the scratch branch. The pre-commit gate refuses that commit, as M1 expects, and this repository requires the gate before every commit, so the maintainer approves beforehand how this one commit is made (for example with the hook skipped, on the scratch branch only), and the evidence records his approval and the command. Push two branches to a fork that runs the workflows: a disposable base branch that holds only the M1 baseline (the open copy), and the scratch branch. Open a draft pull request in the fork from the scratch branch against that base branch, so that the comparison with the merge base sees the move as a rename into `docs/issues/closed/`; against `develop` it would see an added file. When no fork can run the workflows, the maintainer decides where the scenario runs. Wait for the `Docs Lint` job. Then commit the M2 change, which the gate accepts, push it as a second commit and wait again. Close the pull request without merging it and delete both branches. | The job fails at the step of the check and its log names the unsettled lines; after the second push the job passes. | TODO   | `manual-verification-evidence.md` section V4, with the URLs of both runs |

The scratch branches of M1 to M3 are not pushed; M4 pushes one, because only the provider can show the workflow step and its comparison with the merge base. Record the commands, the output and the toolchain in
`manual-verification-evidence.md`, created from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.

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

## Risks and Trade-offs

- **The CI job is advisory.** No status check is required in this repository (#2525), so a red
  `Docs Lint` does not block a merge by itself. Mitigation: the pre-commit gate fails first on the
  author's machine, and the maintainer's ACK follows the checks.
- **Boxes ticked only to pass the check.** A check on boxes cannot see whether the evidence is
  real. Mitigation: T4 keeps the ticking with the task reviewer, not the implementer or the
  archiver, and D6 (b) is available if this happens.
- **Found late.** With D1 (a) the gap shows in the close-out PR, after the implementation is
  merged. Mitigation: the `open-pull-request` step of T4; D1 (b) if that proves too weak.
- **Section names differ between specifications.** Older templates use other headings. Mitigation:
  the check reads only newly archived specifications, T1 lists the headings it accepts, and a
  specification with no `Acceptance Criteria` section is a case the T1 table must decide.
- **A specification this issue's own rule would refuse.** The specification of this issue is the
  first one archived under the check; its close-out is the real-world test.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions,
material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why.
- An independent reviewer that receives this folder-style specification writes its result as a
  JSON reply file in `agent-replies/`, validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #2003 (parent EPIC), #3175 (the case), #1774 (automated archive), #2978, #2375
- Related PRs: #3232, #3248 (the implementation of #3175)
- Related ADRs:
  [`docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`](../../../adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md)

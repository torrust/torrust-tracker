---
schema-version: 1
doc-type: issue
issue-type: <task|bug|feature|enhancement>
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/{short-description}/ISSUE.md
branch: "{issue-number}-{short-description}"
related-pr: null
last-updated-utc: "YYYY-MM-DD HH:MM"
semantic-links:
  skill-links:
    - create-issue
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
---

<!-- skill-link: create-issue -->

# Issue #[To be assigned] - {Title}

## Goal

Describe the expected outcome in one or two sentences.

## Background

Describe the context, problem statement, and why this issue matters.

## Scope

### In Scope

- Item 1
- Item 2

### Out of Scope

- Item 1
- Item 2

## Architectural Decisions

Record architectural decisions that are already known when this specification is
drafted. Link existing ADRs and identify ADRs this issue is expected to create.

- Related ADRs: `docs/adrs/...`
- ADRs to create: {decision title, or `None known`}

During implementation, stop and create an ADR when a decision affects project
architecture or design patterns, selects an approach among meaningful
alternatives, or has consequences future contributors need to understand. Do not
create ADRs for routine implementation details or style choices already governed
by project conventions.

## Design and Ownership Review

For work involving child processes, asynchronous I/O, network readiness,
resource cleanup, or reusable test fixtures, define before implementation:

- the narrow public interface and each collaborator's responsibility;
- normal, failure, and drop-path ownership/lifetime invariants;
- the absolute deadline that bounds every awaited readiness operation; and
- a post-vertical-slice design-review checkpoint.

Write `Not applicable` when these concerns do not apply. Do not prescribe
private types without evidence; the objective is clear responsibility and
ownership boundaries, not speculative abstraction.

## Bug-Fix Process

For bug work, including work whose metadata or labels do not say `bug`, use
`.claude/skills/fix-bug/SKILL.md` and summarize the planned or
completed sequence:

- analysis of the defect and local hypothesis;
- real-artifact reproduction, or infeasibility with attempted commands and a `BLOCKED` scenario that
  needs a maintainer's acceptance (see "Accepted Limitations" in the skill);
- regression-test boundary selection;
- red regression-test evidence when feasible;
- production fix;
- green test evidence and final like-for-like recheck.

Write `Not applicable` only when the work is not substantively a bug.

## Regression Test Strategy

For bug work, identify the smallest deterministic maintained test boundary that
can fail for the defect and pass for the fix. Prefer a unit test at the causal
seam. If using an integration, end-to-end, or manual-only boundary, record why
that boundary is clearer or the only practical option. Link the red/green output
and final recheck to issue-local `manual-verification-evidence.md`.

Write `Not applicable` only when the work is not substantively a bug.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task         | Notes / Expected Output           |
| --- | ------ | ------------ | --------------------------------- |
| T1  | TODO   | {Task title} | {What "done" means for this task} |
| T2  | TODO   | {Task title} | {What "done" means for this task} |

## Commit Points

Map implementation-plan tasks that change code, tests, configuration, or documentation to small,
coherent commit opportunities. A commit point completes one independently reviewable behavior,
refactor, or evidence increment; do not group unrelated changes merely to reduce commit count.

| Task | Coherent change set                       | Commit policy                                        |
| ---- | ----------------------------------------- | ---------------------------------------------------- |
| T1   | {Narrow, independently reviewable change} | Commit after focused validation and required review. |
| T2   | {Narrow, independently reviewable change} | Commit after focused validation and required review. |

Record a justified no-change decision in the task's evidence without creating an empty commit. For
test-producing work, use the `write-unit-test` skill and complete an explicit design review after
each passing test increment, before maintainer review and commit. Confirm that the test exposes the
one causal initial-state difference; its fixture owns only incidental mechanics; and the production
Act plus independently specified expected result remain visible. The review must use the mandatory
prose-first Arrange-Act-Assert comparison: write temporary prose for each section, refactor until
the code expresses it, remove redundant prose, and retain only irreducible context. Record this
review in task evidence or a file-local test plan. Assess helper boundaries by meaningful named
actions and abstraction-level alignment, not caller count: a single-use helper is valid when it
keeps the test readable and hides only incidental mechanics. Commit each reviewed test-design
increment before starting the next planned file or behavior area. Keep final verification and
completion evidence separate when it improves reviewability. Use a Conventional Commit message
with the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [ ] Folder-style spec drafted in `docs/issues/drafts/{short-description}/ISSUE.md`
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation, or the progress log records the exception of `create-issue` that applies
- [ ] Implementation completed
- [ ] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [ ] Applicable manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md` (for a bug, each reproduction and recheck row is `DONE`, or `BLOCKED` with a recorded accepted limitation)
- [ ] (Only when a non-applicability record exists) Each record approved by the maintainer and confirmed by the independent reviewer
- [ ] Acceptance criteria reviewed after implementation and updated with evidence
- [ ] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification (the independent reviewers are
      named in [Agents and Artifacts](../agents/orchestration.md#agents-and-artifacts))
- [ ] Spec progress is up to date before each commit
- [ ] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

Append one line per meaningful update. When an AI agent did the work, name its model after the
agent, for example `GitHub Copilot (Claude Opus 5.5)`, so later reviews can relate outcomes to
the model that produced them.

The log is append-only: never change or delete an entry. Correct a wrong entry with a new dated entry
that names the one it corrects.

Spec progress logs follow the rules in "Statements in Your Own Records" of
`.claude/skills/process-pr-review/SKILL.md`, including when to write an entry about a push, reply
or resolution and where its time comes from.

Take `last-updated-utc` and the time of an entry from the clock (`date -u`), read right before the
edit. An entry about an event whose time Git, the command output or GitHub gives takes that time
instead. A decision given in a session takes `date -u` when it is recorded, and the entry also names
the date of the decision when that is another day. No time is later than the commit that records it.

- YYYY-MM-DD HH:MM UTC - {Role/Agent (model)} - {Update summary} - {Links to evidence}

## Acceptance Criteria

A reviewer ticks a criterion once it is verified, for example the task reviewer of the
`review-task` skill; the author of the work leaves the criteria unticked.

- [ ] AC1: {Behavior/outcome that must be true}
- [ ] AC2: {Behavior/outcome that must be true}
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] MV: Every scope has passing scenario evidence (for a bug, each reproduction and recheck row is `DONE`, or `BLOCKED` with a recorded accepted limitation) or approved, independently reviewed non-applicability
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

Define verification before implementation starts and execute it before closing the issue.

### Automatic Checks

- `linter all`
- Relevant tests for changed components
- Pre-push checks (when applicable)

### Manual Verification Applicability

Assess each scope separately. For every scope with no runtime-observable change, copy and fill
in this record. Leave outstanding results, approval and review pending until supplied.

- Exact scope: {files or work covered}
- Reason: {why runtime-observable behavior is unchanged}
- Substitute evidence: {named checks or reviews and links to results}
- Maintainer approval: {name and reference to the explicit decision: a link, or a progress-log entry with its date and where it was given}
- Independent task review: {reviewer and conclusion against the final diff}

The full rule, including what does not justify exclusion and what invalidates an approval, is in the
"Manual Verification Applicability" section of `.claude/skills/create-issue/SKILL.md`.

### Manual Verification Scenarios

Omit placeholder rows if proposals cover the entire issue. For mixed work, keep rows with steps
and expected results for every runtime change alongside the separate records above.

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario          | Human-oriented command/steps                      | Expected Result     | Status | Evidence                                     |
| --- | ----------------- | ------------------------------------------------- | ------------------- | ------ | -------------------------------------------- |
| M1  | {Manual scenario} | {Exact command or interaction actually performed} | {Expected behavior} | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | {Manual scenario} | {Exact command or interaction actually performed} | {Expected behavior} | TODO   | `manual-verification-evidence.md` section V2 |

Notes:

- Every runtime change requires manual verification even when automated tests pass. It is a
  real human-oriented use of the feature or reproduction of the bug fix, not a
  simulated result and not merely running automated tests.
- Every recorded validation command result must identify the toolchain or
  runtime that produced it when one can affect behavior. For example, record
  `cargo +nightly fmt --all -- --check` as `nightly Rust toolchain`, rather than
  the ambiguous `cargo fmt --all -- --check`.
- Create `manual-verification-evidence.md` from
  `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing these
  scenarios. Record actual prerequisites, actions, commands, program output,
  relevant tracker logs, and outcomes there.
- If execution is impossible, mark the scenario `BLOCKED` until it can run.
- For a bug, keep at least one row for the initial reproduction and one for the final recheck, also when a step
  cannot be run. Their statuses, and the acceptance that a `BLOCKED` one needs, are in the
  "Accepted Limitations" section of `.claude/skills/fix-bug/SKILL.md`.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

Temporary scripts may automate an issue-local verification scenario, but they
are neither maintained automatic tests nor manual-verification evidence. Before
creating one, record in the issue specification:

- why temporary automation is better for this concrete scenario than a
  maintained Rust automatic test;
- the script's issue-local path, what it verifies, and its intended removal or
  retention owner; and
- when using Python instead of Rust, why Rust is not suitable for that specific
  script.

Keep the script in the issue-specification folder so later reviewers can inspect
the verification performed. Promote durable product-behavior checks into Rust
automatic tests when practical, then remove the disposable script.

### Acceptance Verification

Record the manual verification (MV) outcome by scope in the evidence cell. Include both
outcomes for mixed work. Keep MV `TODO` while any scenario is blocked, failed or outstanding,
or any substitute results, explicit approval or independent confirmation are missing.
An infeasible bug reproduction or recheck still follows
`.claude/skills/fix-bug/SKILL.md`.

| AC ID | Status (`TODO`/`DONE`) | Evidence                                                                                       |
| ----- | ---------------------- | ---------------------------------------------------------------------------------------------- |
| AC1   | TODO                   | {test/log/PR link}                                                                             |
| AC2   | TODO                   | {test/log/PR link}                                                                             |
| MV    | TODO                   | {scope}: `Executed` {scenario evidence} or `Approved non-applicability` {reviewed record link} |

## Risks and Trade-offs

- Risk 1 and mitigation
- Risk 2 and mitigation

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
  `docs/schemas/agent-reply-v1.schema.json`. A review made on a branch that does
  not have the reviewer agent yet is recorded in `agent-review-reports.md`,
  created from `docs/templates/AGENT-REVIEW-REPORTS.md`. Do not create either
  artifact for a legacy standalone specification or when no folder-style
  specification was supplied.

## References

- Related issues: #{number}
- Related PRs: #{number}
- Related ADRs: `docs/adrs/...`

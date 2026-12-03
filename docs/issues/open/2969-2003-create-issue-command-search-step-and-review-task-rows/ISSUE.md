---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2003
github-issue: 2969
spec-path: docs/issues/open/2969-2003-create-issue-command-search-step-and-review-task-rows/ISSUE.md
branch: "2969-create-issue-command-search-step-and-review-task-rows"
related-pr: null
last-updated-utc: "2026-12-03 13:31"
semantic-links:
  skill-links:
    - create-issue
    - write-unit-test
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/templates/ISSUE.md
    - docs/issues/closed/2765-2758-remove-deprecated-tracker-clients/implementation-retrospective.md
    - docs/issues/closed/2768-2758-tracker-client-json-only/implementation-retrospective.md
    - docs/pr-reviews/pr-2956-review/PR-REVIEW.md
    - docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md
    - "issue #2003"
---

<!-- skill-link: create-issue -->

# Issue #2969 - `create-issue`: add the command-instruction search step and task rows for review steps to issue specs

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Add two steps to the `create-issue` skill and to `docs/templates/ISSUE.md`. Two implementation retrospectives asked for each of them, and neither reached the skill or the template.

## Background

Two lessons were each written in two implementation retrospectives. Both retrospectives were read again for this specification, and every quote below is checked on `develop` at `939c3dd79`.

### Lesson 1: no search for the places that tell people to run a command

A specification that removes a command, or changes how it is run, names the code to change. It does not name the search that finds every instruction to run that command (skills, READMEs, documentation, examples in doc comments, other open specifications). The sweep is then done by hand, late, or in review.

- `docs/issues/closed/2765-2758-remove-deprecated-tracker-clients/implementation-retrospective.md`, Root Cause: "The spec named the files this issue may touch but no search that finds instructions elsewhere (other specs, examples in doc comments), so the sweep for stale references was done once, by hand, and without a recorded command." Improvement 1: "A spec that removes a command lists the search command that proves no instruction to run it remains, written so that it does not match its own text, and records its output."
- `docs/issues/closed/2768-2758-tracker-client-json-only/implementation-retrospective.md`, Improvement 1: "A spec that changes how a command is run lists the search command that finds every instruction to run it (skills, READMEs, docs) and records its output; the PR updates them in the same change." It names the owner as "the `create-issue` skill and `docs/templates/ISSUE.md`" and says that the same improvement "was written in the #2765 retrospective and did not reach them".
- The cost in #2768: the audit of pull request #2956, `docs/pr-reviews/pr-2956-review/PR-REVIEW.md`, finding F5 (`review-finding:pr-2956-f5`). The concern is "Live skills run `tracker_client` with stdout on the terminal", and the solution says "Piped every invocation to `jq` in the six skills". The GitHub issue calls this "finding F3"; F3 is the reviewer's own ID, and the audit's ID is F5.

### Lesson 2: review steps that are not task rows

When a specification asks for a design-review checkpoint, or a skill asks for a comparison, nothing in the task list makes it a step. It is then skipped until review.

- #2765 retrospective, Root Cause: "The spec asked for a design-review checkpoint and the test skill for a prose-first comparison, but nothing in the task list made them a step, so they were skipped until review." Improvement 3: "When a spec asks for a design-review checkpoint or the skill asks for a comparison, add each as a task row so it is done and recorded in the commit that introduces the code."
- #2768 retrospective, Root Cause: "The spec's task rows did not include the design-review step of the test skill (comparison before each commit), so nothing made it a recorded step." The same file calls the missing prose-first comparison "the same miss as in #2765".

### What the skill and the template say today

Checked on `develop` at `939c3dd79`:

- `.claude/skills/create-issue/SKILL.md` has no step that asks for a search command. Its only search rule is in "Migrating Legacy Specifications" and is about the former path of a moved specification.
- The skill requires the review steps as content of the draft. It asks for "a design-review checkpoint after the first passing vertical slice", and for test work to "perform and record an explicit design review" with "the mandatory prose-first Arrange-Act-Assert comparison". It does not say that each one is a row of the `Implementation Plan`.
- The section "Plan The Work", which #2904 added, asks for tasks that are "small, independent and verifiable". It does not name the search step or the review rows.
- `docs/templates/ISSUE.md` carries the same review requirements as prose under "Design and Ownership Review" and "Commit Points". Its `Implementation Plan` table has two placeholder rows and no note about either step.

So both lessons are still open. No later change fixed them.

### Overlap with #3073

`docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md` edits both files (its tasks T7 and T8). None of its rows adds either step. Its row `create-issue-move-skips-old-path-search` is about the former draft path of a specification, not about commands. Its row `create-issue-init-list-omits-conditional-sections` edits the initialization list of Step 1, which is one of the places this issue may edit. This issue therefore plans no edit that #3073 plans, but both touch the same passages. Whichever lands second re-reads the text first (task T1).

Its row `implementation-retrospective-lesson-scope-unprompted` makes the retrospective template ask for the document that owns each improvement. That is a part of the general route named under Out of Scope, and it stays with #3073.

## Scope

### In Scope

- `create-issue` and `docs/templates/ISSUE.md`: a specification that removes a command, or changes how it is run, lists the search command that finds every instruction to run it. The command is written so that it does not match its own text. The implementation records its output and updates those places in the same pull request.
- `create-issue` and `docs/templates/ISSUE.md`: each design-review checkpoint or comparison that the specification or a skill requires is a row of the `Implementation Plan`.
- A decision on a third, general checklist item (decision D2).

### Out of Scope

- A general route that carries an improvement written in a retrospective to the skill or template that owns it. This issue fixes two instances of that gap, not the gap.
- Checking existing specifications against the new steps.
- `docs/templates/EPIC.md`. An EPIC tracks delivery through `Subissues` and has no task rows of this kind.
- The other improvements of the two retrospectives (the verbatim record of a throwaway harness, and regenerating counts in a pull-request description).

## Open Decisions

The maintainer has not made these decisions. Each has options and a recommendation.

### D1: where each rule lives

- Option A: the rule is in the skill only, and the template links to it.
- Option B: the rule is in the skill, and the template carries one short reminder line next to the `Implementation Plan` table.
- Option C: the full rule is in both files.

Recommendation: Option B. The skill owns the rule (Engineering Policy 6, single source of truth). The person who fills in the template sees the reminder at the place where the rows are written. In both retrospectives the template was the file open at the time.

### D2: the general "every producer" checklist item

The #2768 retrospective, Improvement 2, says: "A spec for a 'no plain text on stderr' rule lists every writer (panic hook, tracing, child processes) as a checklist item, each with a test." The GitHub issue asks whether to generalize it: "a spec that states a rule about every X lists each producer of X, each with a test".

- Option A: add the general item now.
- Option B: do not add it. Record that it was seen once, and add it when a second case appears.

Recommendation: Option B. The evidence is one case. The retrospective itself warns against overcorrection.

### D3: what triggers the search step

- Option A: only a specification that removes a command or changes how it is run (the two cases that happened).
- Option B: also a specification that renames or moves a command, a flag, a file path or a skill.

Recommendation: Option A, with the wording "removes a command, or changes how it is run or what it prints". A renamed flag or a changed output format is already "how it is run". Paths and skills have their own rules (the former-path search and the `skill-link` rule of `AGENTS.md`).

## Architectural Decisions

- Related ADRs: `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md` (repository-owned skills are the workflow authority).
- ADRs to create: `None known`.

## Design and Ownership Review

Not applicable. The work changes prose in one skill and one template.

## Bug-Fix Process

Not applicable. No program, hook or check behaves in a wrong way. The work adds two missing steps to a process document.

## Regression Test Strategy

Not applicable, for the same reason.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO   | Re-read the current text | The passages of `.claude/skills/create-issue/SKILL.md` and `docs/templates/ISSUE.md` named in Background are read again at the head of the implementation branch. The progress log says whether #3073 has merged and whether either step is now present. No dependency. |
| T2  | TODO   | Get the maintainer's decisions | D1, D2 and D3 are answered by the maintainer and recorded in this specification. Depends on T1. |
| T3  | TODO   | Add the command-instruction search step to `create-issue` | The skill says: a specification that removes a command or changes how it is run lists the search command, the command does not match its own text, the implementation records the output and updates the places found in the same pull request. Verified by `linter all` and M1. Depends on T2. |
| T4  | TODO   | Add the review-row rule to `create-issue` | The skill says: each design-review checkpoint or comparison that the specification or a skill requires is its own row of the `Implementation Plan`, with its expected output. Verified by `linter all` and M2. Depends on T2. |
| T5  | TODO   | Update `docs/templates/ISSUE.md` | The template carries what D1 decides for both steps. The `skill-link: create-issue` marker rule of `AGENTS.md` is followed: the skill and the template agree. Verified by `linter all` and the frontmatter validator. Depends on T3 and T4. |
| T6  | TODO   | Apply D2 | If the maintainer chooses Option A, the general item is added to the skill. If Option B, the progress log records the decision and nothing changes. Depends on T2. |
| T7  | TODO   | Comparison review of the new text | The new passages are read next to the four quoted retrospective sentences. The review confirms that each lesson is stated once, that nothing goes beyond the lessons, and that the skill and the template do not contradict each other. Result recorded in `manual-verification-evidence.md`. Depends on T3 to T6. |
| T8  | TODO   | Verification and evidence | M1 to M3 are recorded, the acceptance criteria are reviewed, and the completion review is written. Depends on T7. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T2   | This specification, with the decisions recorded | One `docs(issues)` commit after the maintainer answers. |
| T3   | The search step in `create-issue` | One commit after the pre-commit hook passes. |
| T4   | The review-row rule in `create-issue` | One commit after the pre-commit hook passes. |
| T5   | `docs/templates/ISSUE.md` | One commit after the pre-commit hook passes. |
| T6   | The general item, only under D2 Option A | One commit, or a progress-log entry and no commit. |
| T8   | `manual-verification-evidence.md` and this specification's tracking sections | One `docs(issues)` commit. |

No task adds or changes tests, so the progressive test-development loop of `create-issue` does not apply. Each commit uses a Conventional Commit message and is signed with GPG.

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

- 2026-12-03 13:31 UTC - AI assistant (Claude Code, Claude Fable 5.2, EPIC #2003 coordinator session) - Specification written after the GitHub issue, which was filed on 2026-11-19 without one, to synchronize the repository with GitHub. Not yet reviewed by the maintainer. Claims checked on `develop` at `939c3dd79`.

## Acceptance Criteria

- [ ] AC1: `create-issue` states the command-instruction search step: when it applies (as D3 decides), that the command must not match its own text, that its output is recorded, and that the places found are updated in the same pull request.
- [ ] AC2: `create-issue` states that each design-review checkpoint or comparison required by the specification or by a skill is its own `Implementation Plan` row.
- [ ] AC3: `docs/templates/ISSUE.md` carries both steps in the form D1 decides, and does not contradict the skill.
- [ ] AC4: D1, D2 and D3 are recorded in this specification with the maintainer's answer.
- [ ] AC5: The pull request changes only `.claude/skills/create-issue/SKILL.md`, `docs/templates/ISSUE.md` and this issue's folder.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh` before each commit. It runs `linter all` and the frontmatter validator on the staged files.
- `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- docs/templates/ISSUE.md docs/issues/open/2969-2003-create-issue-command-search-step-and-review-task-rows/ISSUE.md`
- Pre-push checks before each push.

Record the version of the `linter` binary and the Rust toolchain of the `cargo` commands with each result.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | The search step would have found the #2768 places | Follow the new step for the #2768 case: write the search command for instructions to run `tracker_client`, so that it does not match its own text, and run it with `git grep` on the parent of the merge commit `1829126a0` | The output lists the six skills that the solution of finding F5 of the pull request #2956 audit says were changed | TODO | `manual-verification-evidence.md` section V1 |
| M2  | The review-row rule would have added the #2765 rows | Read `docs/issues/closed/2765-2758-remove-deprecated-tracker-clients/ISSUE.md` with the new rule and list the rows it would add | A row for the design-review checkpoint and a row for the prose-first comparison, the two steps its retrospective reports as skipped | TODO | `manual-verification-evidence.md` section V2 |
| M3  | The skill and the template agree | Read the changed passages of both files side by side on the pushed branch on GitHub | The template says no more and no less than D1 allows, and every link opens the passage it names | TODO | `manual-verification-evidence.md` section V3 |

No disposable verification script is planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   | The T3 commit; M1 |
| AC2   | TODO                   | The T4 commit; M2 |
| AC3   | TODO                   | The T5 commit; M3 |
| AC4   | TODO                   | The Open Decisions section and the progress log |
| AC5   | TODO                   | `git diff --stat develop...HEAD` |

## Risks and Trade-offs

- **The skill gets longer.** `create-issue` is already long, and each added rule costs attention. Mitigation: each step is a few sentences, placed where the tasks are planned.
- **The same passages change in #3073.** Mitigation: T1 re-reads the text at the branch head, and the later pull request rebases onto the earlier one.
- **A search command gives false confidence.** A pattern that is too narrow finds nothing and looks like proof. Mitigation: the step asks for the recorded output, and M1 tests the wording on a real case.
- **Assumption.** The two retrospectives describe the steps well enough to write them without new research. T7 checks the new text against them.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a JSON reply file in the `agent-replies/` folder of the specification, validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Parent EPIC: #2003
- Related issues: #2765 and #2768 (the two retrospectives), #2904 (added "Plan The Work"), #3073 (edits the same two files)
- Related PRs: #2901 (implementation of #2765), #2956 (implementation of #2768)

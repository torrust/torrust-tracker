---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2003
github-issue: 2980
spec-path: docs/issues/open/2980-2003-skill-wording-fixes-from-seven-pr-retrospectives/ISSUE.md
branch: "2980-skill-wording-fixes-from-seven-pr-retrospectives"
related-pr: null
last-updated-utc: "2026-12-03 15:48"
semantic-links:
  skill-links:
    - create-issue
    - commit-changes
    - fix-bug
    - open-pull-request
    - process-pr-review
    - write-unit-test
  related-artifacts:
    - .claude/skills/commit-changes/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/open-pull-request/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/skills/semantic-skill-link-convention.md
    - docs/templates/ISSUE.md
    - docs/templates/PR-REVIEW-TEMPLATE.md
    - docs/pr-reviews/pr-2805-review/review-retrospective.md
    - docs/pr-reviews/pr-2809-review/review-retrospective.md
    - docs/pr-reviews/pr-2810-review/review-retrospective.md
    - docs/pr-reviews/pr-2811-review/review-retrospective.md
    - docs/pr-reviews/pr-2812-review/review-retrospective.md
    - docs/pr-reviews/pr-2813-review/review-retrospective.md
    - docs/pr-reviews/pr-2815-review/review-retrospective.md
    - docs/issues/open/2362-2278-reconcile-residual-audit-contract-rules/ISSUE.md
    - docs/issues/open/2503-2278-author-self-audit-gate/ISSUE.md
    - docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md
    - "issue #2003"
---

<!-- skill-link: create-issue -->

# Issue #2980 - Skill wording fixes from the retrospectives of seven reviewed pull requests

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Apply a small batch of wording fixes to skills and to the review-audit template. The fixes come from the review retrospectives of seven pull requests. Each fix that a later change already made is dropped.

## Background

### Where the list comes from

The GitHub issue says that a retrospective of the reviews of pull requests #2805, #2809, #2810, #2811, #2812, #2813 and #2815 ranked the causes of the findings, and that ranks 7 to 9 were grouped into this issue. The ranked list was a working file and was never committed.

Checked on `develop` at `939c3dd79`:

- All seven audit folders exist: `docs/pr-reviews/pr-2805-review/` to `docs/pr-reviews/pr-2815-review/`. Each has a `PR-REVIEW.md` and a `review-retrospective.md`.
- The seven audits have 173 finding rows in total (24, 31, 26, 14, 20, 37 and 21), of which 161 are `ORIGINAL`. The GitHub issue says "about 146 findings". That figure could not be rebuilt.
- The ranking, the rank numbers and the statement that "the maintainer approved the triage" have no record in git. They are reported by the coordinator session, to confirm (task T1).
- The retrospectives name skills by old paths such as `.github/skills/dev/pr-reviews/process-pr-review/SKILL.md`. The skills are now at `.claude/skills/<name>/SKILL.md`.

The items below were rebuilt from the seven retrospectives, and each was checked against the current skill text.

### Items rebuilt and checked

| ID  | Item in the GitHub issue | Source in the retrospectives | Current text (`939c3dd79`) | Result |
| --- | ------------------------ | ---------------------------- | -------------------------- | ------ |
| W1  | Extend the commit-id check to thread replies | #2809: findings F10, F15 and F26 (a reply cites a branch commit by id), and improvement 2: "Extend the commit-id check of `open-pull-request` to review replies, which it does not scan today". #2815: findings F11 and F15. | `open-pull-request` now names review replies as durable references that must not cite a branch commit by id. Its check "covers only the worktree; the PR body and review replies are a manual read." | The rule is fixed. The check still does not cover replies. Kept, see D1. |
| W2  | Inspect the index after a hook rejects a commit | #2811: finding F6 ("A pre-commit hook rejected the red doctest; the staged spec files rode into the next commit") and improvement 4. | `open-pull-request` has no commit steps. `commit-changes`, "One Signed Commit per Step", covers a failed signature only: "if the signature fails, its changes stay staged and the next commit sweeps them in". A hook rejection is not named. | Open. Kept, see D2. |
| W3  | `fix-bug`: record raw output with the command and the toolchain | #2805: finding F3. #2813: finding F11 ("Red output paraphrased, no commands or toolchain, green run not recorded"). #2815: findings F2, F8 and F16 ("I summarized results instead of pasting them with the toolchain and the commit"). | `fix-bug` step 2 asks for "the exact command, toolchain/runtime, relevant output, and logs". Its Evidence list asks for "actual output" of the reproduction and for red and green "output". It does not say that output is pasted unedited, and it does not ask for the command and toolchain of the red and green runs. | Mostly fixed. A narrow rest is kept. |
| W4  | `fix-bug`: run each new test against the old code | #2815: findings F3 and F7 ("Run each new test against the old code and check that exactly the intended ones fail, for the reason named"). | `fix-bug` step 4 and its Evidence list ask for a red run "for every maintained regression test". `write-unit-test` asks to "Record which tests failed for which mutation". Neither says to check that the test fails for the stated reason. | Mostly fixed. A narrow rest is kept. |
| W5  | `fix-bug`: name one wrong behaviour that would still pass | #2813, What We Learnt 4: "For each new test, name one wrong behaviour that still passes it." | Not in `fix-bug` and not in `write-unit-test`. The nearest text is "Try the nearest plausible bug variants" in `fix-bug` step 4. | Open. Kept, see D3. |
| W6  | The `related-pr` convention in specification frontmatter | #2809: finding F19 (`related-pr: null` although the pull request adds the specification), finding F27 (a stated convention was "Generalized from two specs without searching all of them"), and improvement 4. | `docs/skills/semantic-skill-link-convention.md` gives only the type: `related-pr: <number\|null>`. `create-issue` and `docs/templates/ISSUE.md` do not say which pull request the field names. | Open. It is a choice, not a correction. Kept, see D4. |
| W7  | The reply form for a thread that needs no change | #2809: findings F14 and F22, and improvement 5: "State the reply form for a no-change thread that no earlier finding covers (F22 had to name the audit template instead of a finding ID)". | `process-pr-review` step 7 and the template's Completion Rules say: "For a duplicate, superseded, or no-change thread, reply exactly `Superseded by <FindingId>: <reason>.`" A thread that is declined, and that no earlier finding covers, has no finding ID to name. | Open. Kept, see D5. |
| W8  | Start an audit record from the template, not from an earlier audit | #2811: finding F14 and improvement 3. | `process-pr-review`, Workflow: "create the audit record `PR-REVIEW.md` from `docs/templates/PR-REVIEW-TEMPLATE.md` (not from an earlier audit)". | Already fixed. Dropped. |

### Extra input: the review-audit template

The #2904 session reported on 2026-12-02 a wording conflict in `docs/templates/PR-REVIEW-TEMPLATE.md` between "Status Values" and "Completion Rules". The report itself is not in git, so it does not say which sentences were meant. Reading the two sections on `develop` at `939c3dd79` gives one real disagreement (W9a) and one wording gap (W9b). Task T1 confirms which one was reported. Both are listed as item W9.

**W9a: a `SUPERSEDED` disposition that no rule assigns.**

- Status Values: "Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`", and "For in-PR feedback, use `NO_ACTION`/`SUPERSEDED` only for a duplicate, superseded, or no-change concern."
- Completion Rules: "For a duplicate, superseded, or no-change in-PR thread, reply exactly `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and `Thread state=SUPERSEDED`, then resolve it."

Status Values lists `SUPERSEDED` as a disposition, and its pair `NO_ACTION`/`SUPERSEDED` can be read as two dispositions. Completion Rules use `SUPERSEDED` only as a thread state. No rule says when the disposition `SUPERSEDED` applies. In the audits on this tree (the Findings rows of the 490 `PR-REVIEW.md` files under `docs/pr-reviews/`), 271 rows are `NO_ACTION` with thread state `SUPERSEDED`, and 1 row has the disposition `SUPERSEDED`.

**W9b: a thread may stay `OPEN`, and the completion rule does not say whether it counts.**

- Status Values: "When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR author resolves it".
- Completion Rules, last rule: "Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains."

These two sentences do not contradict each other. A thread can stay open without being actionable: the author replied, the concern is settled on the current tree, and only the permission to resolve is missing. Read that way, the last rule still passes. But the template does not say what "actionable" covers, and `process-pr-review` uses the same word in its close-the-loop step and in its checklist without defining it. So W9b is a wording gap, not a conflict: an author who cannot resolve threads has to guess whether a replied `OPEN` thread counts as "unresolved actionable". A fix would be one sentence that says it does not count. In the audits on this tree, 91 rows have the thread state `OPEN`.

The same sentences are in `process-pr-review` (steps 5, 7 and 9), so a fix changes the skill and the template together.

### Overlap with other open specifications

- **#3073** (`docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md`). Its T3 rewrites the commit-id snippet of `open-pull-request` and the paragraph after it, which is where W1 would add text. Its T1 adds a checklist item for the commit-id check to `process-pr-review` and edits other lines of the template. Its T13 row `fix-bug-plan-vs-mutate-then-restore` edits the plan rule and the self-check of `fix-bug`. Its T4 and T5 edit other sections of `commit-changes`. None of its rows makes the edits W1 to W7 or W9. This issue leaves all of those rows to #3073 and re-reads each passage after #3073 lands (task T2).
- **#2362** (`docs/issues/open/2362-2278-reconcile-residual-audit-contract-rules/ISSUE.md`). It decides the order of the `FIXED`/`RESOLVED` rule and the `NO_ACTION`/`SUPERSEDED` rule for a duplicate thread whose concern was fixed, and it rewrites the "For a duplicate," sentence of step 7. W7 and W9a touch the same sentence. See D5.
- **#2503** (`docs/issues/open/2503-2278-author-self-audit-gate/ISSUE.md`). The #2809 retrospective names it as the owner of an author self-audit script that would also check replies. Its specification does not plan a commit-id check on replies today.

## Scope

### In Scope

- W1 to W7 and W9, each in the form its decision gives it.
- One commit per skill, as the GitHub issue asks. The template rides with the commit of the skill that owns it.
- A record, for each item, of the retrospective sentence and the current passage it rests on.

### Out of Scope

- W8, which is already fixed.
- Every edit that #3073 plans.
- Tooling: new checks in `validate-audit-record.py`, a pre-push check, a resolve helper or a poller change. The seven retrospectives propose several; they are not wording fixes.
- Other proposals of the seven retrospectives that the GitHub issue does not list, for example a decision-change sweep in `fix-bug` (#2811) and "state the expected behaviour of code you remove" (#2813). Their rank in the lost list is unknown.
- Changing existing audit records. Historical records stay as they are.

## Open Decisions

The maintainer has not made these decisions. Each has options and a recommendation.

### D1: W1, replies and the commit-id check

The GitHub issue words W1 as "a reply that cites a commit must cite one that exists on the branch". That is no longer the rule: a reply must not cite a branch commit by id at all, and names the commit by its subject.

- Option A: add to `open-pull-request` a short command that lists the author's own review replies on the pull request and passes them through the same token filter, tested in M1.
- Option B: add no command. Leave a mechanical check of replies to tooling under EPIC #2278, and close W1 as "rule already fixed".
- Option C: add one sentence that says when the manual read of replies is done (after the last reply edit, as #2809 F26 shows), and no command.

Recommendation: Option C now, and Option B for the mechanical part. The same snippet needed three corrections in #3073, so a second untested snippet is a risk, and a command that calls GitHub is more than a wording fix.

### D2: W2, which skill owns the hook-rejection note

- Option A: `commit-changes`, in "One Signed Commit per Step": a commit that a hook rejects also leaves its changes staged; run `git status --short` and `git diff --cached --stat` before the next commit.
- Option B: `open-pull-request`, as the retrospective and the GitHub issue name it.

Recommendation: Option A. `open-pull-request` has no commit steps, and `commit-changes` already states the same rule for a failed signature.

### D3: W5, where "name one wrong behaviour that still passes" lives

- Option A: `fix-bug`, in step 4 or in the Evidence list, as the GitHub issue says.
- Option B: `write-unit-test`, in "Prove a Regression Test Guards the Bug", with a link from `fix-bug`. The narrow rests of W3 and W4 that concern tests go to the same place.

Recommendation: Option B. The lesson is about any new test, not only a regression test for a bug, and `fix-bug` already sends test authors to `write-unit-test`.

### D4: W6, what `related-pr` names

On this tree, the `ISSUE.md` specifications in `docs/issues/open/` and `docs/issues/closed/` have `related-pr: null` in 131 files and a number in 206 files. Finding F27 of the #2809 audit warns against stating the convention from a few examples.

- Option A: the implementation pull request, or the last one when there are several; `null` until it is open.
- Option B: the most recent pull request that changes the specification, including a spec-only one.
- Option C: state only that the field is optional history and has no fixed meaning.

No recommendation before the survey of task T3. The survey lists, for each specification with a number, whether that pull request is spec-only, implementation or close-out.

### D5: W7 and W9, the reply and the status values for a declined thread

- Option A: one fix in this issue. A declined thread that no earlier finding covers replies with a stated form without a finding ID, and the template and the skill say which disposition and thread state it gets. Status Values and Completion Rules are aligned for W9a and W9b in the same commit.
- Option B: move W7 and W9 into #2362, which already rewrites the same sentence and owns the audit-contract rules, and keep this issue to W1 to W6.

Recommendation: Option B. The fix chooses between status values that 310 audit rows already use in two ways (271 rows `NO_ACTION` with `SUPERSEDED`, 39 rows `NO_ACTION` with `RESOLVED`), which is a contract decision, and two issues that edit one sentence will conflict.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md` (repository-owned skills are the workflow authority).
- ADRs to create: `None known`.

## Design and Ownership Review

Not applicable. The work changes prose in skills and one template.

## Bug-Fix Process

Not applicable for W1 to W7: they add missing guidance.

W9 is bug work when D5 selects Option A. It corrects text that contradicts itself (W9a) or misleads (W9b), and `create-issue` and the [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill treat misleading text as a bug. T9 then follows the sequence of that skill. The artifact is the text of the template and of the skill, because no program, hook or check behaves differently:

1. Analysis: the passages quoted in Background under W9a and W9b.
2. Reproduction, the "before" evidence: on the branch before the edit, the commands that print the passages from `docs/templates/PR-REVIEW-TEMPLATE.md` and from `process-pr-review`, and the command that counts the audit rows for each reading. Commands and unedited output go into `manual-verification-evidence.md`. The reproduction was not attempted for this specification beyond the quotes and counts in Background.
3. Regression-test boundary: see the next section.
4. The fix, in both files with the same words.
5. The like-for-like recheck, the "after" evidence: the same commands on the fixed tree, with their output in the same file (scenario M5).

Under D5 Option B, #2362 owns the fix and its bug-fix process, and nothing of this applies here.

## Regression Test Strategy

Not applicable for W1 to W7, for the same reason.

For W9 under D5 Option A, the [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill asks for the smallest maintained test that fails for the defect, or a recorded reason why none is practical. The only candidate boundary is `contrib/dev-tools/checks/agent-review-report-contract`, which reads `process-pr-review` and the audit template. T9 first finds out whether that checker reads the changed sentences and whether a check that the two files agree fits there. If it does, the check is added and seen red before the text is fixed. If it does not, T9 records manual-only evidence with the reason, as the skill's boundary rules require, and the "before" and "after" output of the Bug-Fix Process is the evidence. The checker is run after the edit in both cases (Automatic Checks).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO   | Confirm the unrecorded claims | The maintainer or the coordinator session confirms: that the triage was approved, that W1 to W8 are the full content of ranks 7 to 9, and which of W9a and W9b the #2904 session reported. Recorded in the progress log. No dependency. |
| T2  | TODO   | Re-read every passage at the branch head | Each "Current text" cell of the table in Background is checked again after #3073 lands, or against its branch if it has not. An item that is now fixed is marked dropped in this specification. Depends on T1. |
| T3  | TODO   | Survey `related-pr` | A table in `manual-verification-evidence.md`: every specification with a `related-pr` number, and the kind of that pull request (spec-only, implementation, close-out). Command recorded. Depends on T1. |
| T4  | TODO   | Get the maintainer's decisions | D1 to D5 are answered and recorded in this specification. Depends on T2 and T3. |
| T5  | TODO   | `open-pull-request` | W1 applied as D1 decides. Verified by `linter all`; M1 if D1 is Option A. Depends on T4. |
| T6  | TODO   | `commit-changes` (or `open-pull-request`, as D2 decides) | W2 applied: the hook-rejection note with the two commands. Under D2 Option B the note goes into `open-pull-request`; T5 and T6 are then done together and share one commit, so that skill still has one commit (AC6). Verified by `linter all` and M2. Depends on T4. |
| T7  | TODO   | `fix-bug` and, under D3 Option B, `write-unit-test` | W3, W4 and W5 applied: output is pasted unedited with command and toolchain, also for the red and green runs; a new test fails against the old code for the stated reason; one wrong behaviour that still passes is named. Verified by `linter all` and M3. Depends on T4. |
| T8  | TODO   | `create-issue`, `docs/templates/ISSUE.md` and the frontmatter convention | W6 applied as D4 decides, stated once and linked from the other places. Verified by `linter all` and the frontmatter validator. Depends on T4. |
| T9  | TODO   | `process-pr-review` and `docs/templates/PR-REVIEW-TEMPLATE.md` | Under D5 Option A: W7 and W9 applied in both files with the same words; for W9 the "before" evidence is recorded before the edit and the "after" evidence after it (Bug-Fix Process, M5), and the regression-test boundary is decided and recorded (Regression Test Strategy). Under Option B: a comment on #2362 hands both items over, with the quoted passages, and nothing changes here. Verified by `linter all` and the report-contract check. Depends on T4. |
| T10 | TODO   | Comparison review of each changed passage | Each changed passage is read next to the retrospective sentence it rests on and next to the other skills that state the same rule. The review confirms that no fix goes beyond its source and that no two skills now disagree. One row per item in `manual-verification-evidence.md`. Depends on T5 to T9. |
| T11 | TODO   | Verification and evidence | M1 to M5 recorded, acceptance criteria reviewed, completion review written. Depends on T10. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T4   | This specification, with the decisions and the dropped items | One `docs(issues)` commit after the maintainer answers. |
| T5   | `.claude/skills/open-pull-request/SKILL.md` (W1; also W2 under D2 Option B) | One commit after the pre-commit hook passes. No commit when D1 is Option B and D2 is Option A, because the skill then does not change. |
| T6   | `.claude/skills/commit-changes/SKILL.md`, only under D2 Option A | One commit after the pre-commit hook passes. Under D2 Option B, no own commit: W2 is in the T5 commit. |
| T7   | `.claude/skills/fix-bug/SKILL.md`; `.claude/skills/write-unit-test/SKILL.md` in its own commit if D3 is Option B | One commit per skill. |
| T8   | `.claude/skills/create-issue/SKILL.md`, `docs/templates/ISSUE.md` and `docs/skills/semantic-skill-link-convention.md` | One commit: the three files state one convention. |
| T9   | `.claude/skills/process-pr-review/SKILL.md` and `docs/templates/PR-REVIEW-TEMPLATE.md`, only under D5 Option A. If T9 adds a check to `contrib/dev-tools/checks/agent-review-report-contract` (Regression Test Strategy), the changed files of that checker belong to this change set | One commit: the two files must agree. If T9 adds the check, the check is in the same commit as the text it guards. Its red run happens before the text is fixed and is recorded in the evidence, and the commit comes after the test-design review and the maintainer review of the check. |
| T11  | `manual-verification-evidence.md` and this specification's tracking sections | One `docs(issues)` commit. |

Each commit body names the items it closes and, for each, the retrospective sentence it rests on. No task adds or changes tests, so the progressive test-development loop of `create-issue` does not apply. The one exception is T9 under D5 Option A, if it adds a check to the report-contract checker (Regression Test Strategy): that check then follows the loop, with the `write-unit-test` skill, the recorded test-design review and the stop for maintainer review. The test-design review confirms three points for the new check: it exposes the one causal initial-state difference; its fixture owns only incidental mechanics; and the production Act and the independently specified expected result stay visible. It judges helper boundaries by meaningful named actions and by the level of abstraction, not by the number of callers. The prose-first Arrange-Act-Assert comparison makes the review enforceable: temporary prose for each section, the code refactored until it says the same, redundant prose removed, and the result recorded in the task evidence. These checks apply only on this path. Each commit uses a Conventional Commit message and is signed with GPG.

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

- [ ] AC1: Each of W1 to W7 and W9 is either applied in the form its decision gives, or marked dropped or handed over in this specification with the reason.
- [ ] AC2: No change states more than its source: each commit body names, for every item, the retrospective sentence or the quoted passage it rests on.
- [ ] AC3: Where two files state the same rule (`process-pr-review` and the audit template; `create-issue`, the issue template and the frontmatter convention), they agree after the change.
- [ ] AC4: No edit that #3073 plans is made by this issue's pull request.
- [ ] AC5: The answers to T1 and to D1 to D5 are recorded in this specification.
- [ ] AC6: One commit per skill, with a template in the commit of the skill that owns it.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh` before each commit. It runs `linter all` and the frontmatter validator on the staged files.
- `cargo run --quiet --package agent-review-report-contract` after T9, because that checker reads `process-pr-review` and the audit template.
- Pre-push checks before each push.

Record the version of the `linter` binary and the Rust toolchain of the `cargo` commands with each result.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | The reply check finds a branch commit id (only under D1 Option A) | Run the new command on this issue's own pull request after posting a test reply that cites a branch commit id, then edit the reply | The id is reported before the edit and not after it | TODO | `manual-verification-evidence.md` section V1 |
| M2  | The hook-rejection note matches what Git does | In a scratch clone, stage a file, make the pre-commit hook fail, and run `git status --short` and `git diff --cached --stat` | The rejected change is still staged, as the note says | TODO | `manual-verification-evidence.md` section V2 |
| M3  | The test lessons read correctly on a real case | Read the changed `fix-bug` and `write-unit-test` passages next to findings F3 and F7 of `docs/pr-reviews/pr-2815-review/PR-REVIEW.md` | Following the new text would have asked for the check those findings report as missing | TODO | `manual-verification-evidence.md` section V3 |
| M4  | New links lead where they say | Open each changed file on the pushed branch on GitHub and follow every link the pull request adds | Each opens the heading or passage its sentence names | TODO | `manual-verification-evidence.md` section V4 |
| M5  | W9 before and after (only under D5 Option A) | Before the T9 edit, print the Status Values and Completion Rules passages of the template and steps 5, 7 and 9 of `process-pr-review`, and count the audit rows for each reading. Repeat the same commands after the edit | Before: the output shows the disagreement of W9a and the gap of W9b. After: the same commands show one rule for the `SUPERSEDED` disposition and a stated meaning of "actionable" | TODO | `manual-verification-evidence.md` section V5 |

No disposable verification script is planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   | The table in Background, updated; the commit list |
| AC2   | TODO                   | Commit bodies; the T10 rows |
| AC3   | TODO                   | The T10 rows; the report-contract check |
| AC4   | TODO                   | `git diff develop...HEAD` read against the rows of #3073 |
| AC5   | TODO                   | The Open Decisions section and the progress log |
| AC6   | TODO                   | `git log --stat develop..HEAD` |

## Risks and Trade-offs

- **The source list is lost.** The items were rebuilt from the retrospectives, and the lost list may have held something else. Mitigation: T1 asks for confirmation, and the Out of Scope section names the proposals that were seen and left out.
- **The same passages change in #3073 and #2362.** Mitigation: T2 re-reads every passage after #3073, D5 recommends giving the shared sentence to #2362, and AC4 checks the result.
- **Several items are choices, not corrections** (W6, W7, W9). A wording fix that picks a side would decide a convention by accident. Mitigation: D4 and D5 put the choice to the maintainer first.
- **Small rests may not be worth a change.** W3 and W4 are mostly fixed already. Mitigation: T2 and T4 may drop them, and AC1 accepts a recorded drop.
- **Assumption.** The retrospectives of the seven pull requests are a fair record of the lost ranking's causes. They were written by the sessions that owned those pull requests.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a JSON reply file in the `agent-replies/` folder of the specification, validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Parent EPIC: #2003
- Related issues: #2278 (EPIC of the review-audit work), #2362 and #2503 (its sub-issues named above), #2904 (reported the template conflict), #3073 (edits the same files)
- Related PRs: #2805, #2809, #2810, #2811, #2812, #2813, #2815 (the seven reviewed pull requests)

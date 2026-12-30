---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: 2003
github-issue: 3312
spec-path: docs/issues/closed/3312-2003-record-working-rules-in-guidance/ISSUE.md
branch: "3312-working-rules-review-process"
related-pr: 3373
last-updated-utc: "2026-12-29 09:32"
semantic-links:
  skill-links:
    - create-issue
    - open-pull-request
    - process-pr-review
    - catalog-security-vulnerabilities
    - triage-github-security-findings
    - cleanup-completed-issues
    - reopen-issue
    - create-feature-branch
    - review-pr
    - implement-task
  related-artifacts:
    - AGENTS.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/open-pull-request/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/catalog-security-vulnerabilities/SKILL.md
    - .claude/skills/triage-github-security-findings/SKILL.md
    - .claude/skills/cleanup-completed-issues/SKILL.md
    - .claude/skills/reopen-issue/SKILL.md
    - .claude/skills/create-feature-branch/SKILL.md
    - .claude/skills/review-pr/SKILL.md
    - .claude/skills/implement-task/SKILL.md
    - docs/templates/ISSUE.md
    - docs/templates/EPIC.md
    - docs/issues/open/3374-2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md
    - docs/issues/drafts/2003-mine-ai-agent-memories/ISSUE.md
    - docs/issues/open/2362-2278-reconcile-residual-audit-contract-rules/ISSUE.md
    - docs/issues/open/2503-2278-author-self-audit-gate/ISSUE.md
    - docs/issues/open/2969-2003-create-issue-command-search-step-and-review-task-rows/ISSUE.md
    - docs/issues/open/2978-2003-agents-md-read-the-skill-before-key-steps/ISSUE.md
    - docs/issues/open/2980-2003-skill-wording-fixes-from-seven-pr-retrospectives/ISSUE.md
    - docs/issues/open/2982-2278-review-round-tool/ISSUE.md
    - docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md
    - docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3312 - Record working rules that only agent notes hold in the repository guidance

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Write 14 working rules into the document that owns each of them, so that every contributor and every agent finds them in the repository.

## Background

AI agents keep notes outside Git about how to work on this repository. `AGENTS.md` policy 7 says that such state is not a source of truth. On 2026-12-16 the notes of one agent product (Claude Code) on one workstation were compared with `develop` at `80e90485c`. Most of them repeated guidance that the repository already has, or were out of date. The 14 rules below are still valid, and the repository does not state them, states them only in part, or says something different.

The maintainer approved the list of 14 rules and their target documents on 2026-12-16, in the session chat. He approved this specification, with the proposed wording, later that day (12:28 UTC) in the same session. That approval does not cover the changes made after it, which answer review findings on #3313: the branch form and the pull request body in B2, and the changes that the progress log lists from 2026-12-22 on. He approved those later changes in the session chat on 2026-12-23, in four steps:

- 07:04 UTC, recorded at 07:05 UTC: the changes to B1, B2 (with the text of 2026-12-16 12:44 UTC), B3, B4, B6 and C4.
- 08:08 UTC, recorded at 08:11 UTC: the move of the body check of C3 to step 6, the date of a decision in B6, the present wording of AC1, AC2, M1 and M2, and the `ci` commit for the label file.
- 10:27 UTC, recorded at 10:28 UTC: a new wording of A1, A2 and A3, which answers three findings of da2ce7's review of #3343.
- 16:46 UTC, recorded at 16:46 UTC: the present wording of A1, A2 and A3, which replaces that of 10:27 UTC. It answers da2ce7's second review of #3343, after #3300 added a principle on the same subject.

On 2026-12-25 (12:04 UTC, recorded at 12:06 UTC) he approved in the session chat, after da2ce7's review of #3349, that the label file leaves this issue for a bug specification of its own, which replaces that part of B3 and the `ci` commit, and that `implement-task` joins B1.

On 2026-12-28 (about 10:34 UTC, recorded at 10:39 UTC) he approved in the session chat, after da2ce7's post-merge review of #3349, two more exceptions to B1: an urgent security patch that records what is left to do, and the confidential vulnerability process, whose specification is not public before the fix.

The times of approval come from the log of the session, which is not in the repository. The remaining changes made after review correct facts and references, and add #3263, #2969 and #2978 to Out of Scope.

The draft `2003-mine-ai-agent-memories` does the same work for two other stores of notes (GitHub Copilot Memory and VS Code Copilot Chat) and leaves other agent products to a follow-up. This issue is that follow-up for one store. It does not change that draft.

## Scope

### In Scope

The wording is a proposal. The implementation reads each passage again and may adapt the text to it, but not the rule.

#### Group A: project policy, in `AGENTS.md` (Engineering Policies)

| ID | Rule | Today | Proposed text |
| -- | ---- | ----- | ------------- |
| A1 | Bugs and security fixes first | Not in `AGENTS.md`. The first sentence is already a decision of the maintainer "for all scheduling" (2026-11-23), recorded in EPIC #2003 under "No order of work is fixed ahead, and bugs go first". The second sentence is new. | "**Bugs and security fixes first**: when you order work, including the sub-issues of an EPIC, a bug or a security fix goes before features and refactors. Other implementation that would touch the same files waits until the fix is merged. When a known bug concerns those files and no fix is in progress, or the overlap is unclear, ask the maintainer." |
| A2 | Effort alone does not decide a design | Stated in part: #3300 (merged on 2026-12-23) added "Choose the right option before the fast one" to the Collaboration Principles. It does not say how to measure a design, or to split a large one. | "**The right design over the quick one**: the Collaboration Principles above say to choose the right option before the fast one. For a design, the right option is the one that leaves the repository in the best state by the Development Principles below. When effort is the only argument for a smaller design, recommend the better one, say so, and let the maintainer choose. Split a large design into an EPIC with small pull requests instead of shrinking it." |
| A3 | The proper way over a fast merge | Stated since #3300: the same principle says that another CI run or another `ACK` is not a reason to defer work, and what an urgent change must record. | The principle holds the rule and is not repeated. Added to A2: "Tell the maintainer when a push makes an `ACK` stale." |

#### Group B: issues and specifications

| ID | Rule | Today | Change |
| -- | ---- | ----- | ------ |
| B1 | A spec-only pull request is merged before the implementation starts, except for a really simple task, an urgent security patch, and a vulnerability that is not public yet. The same holds for a new phase or a changed decision in a merged specification. | `create-issue` calls it "recommended" for "complex or high-impact issues" and "Optional Step 6". `docs/templates/ISSUE.md` repeats "Optional". | In `create-issue`, make it the default in the Workflow Overview, in "Decide the Spec-Only PR and Name the Branch", in Step 6 and in the template checkpoint. Name the exception and who decides it: the maintainer agrees that the task is really simple, in the step where `create-issue` already decides the spec-only pull request with the maintainer, and the progress log records it. In `implement-task`, say that the merged specification comes before the implementation, and that a merged draft without an issue is not enough. The `orchestrator` and `implementer` agents, `docs/agents/orchestration.md` and `create-feature-branch` agree with it. For a merged specification, say in "Plan The Work" and in the paragraph about ADRs that emerge during implementation which changes need a spec-only pull request first: a new phase, and a change to the scope, to an acceptance criterion or to a recorded decision. A clarification that changes none of these, a link to a new ADR, progress and evidence may go in the implementation pull request. |
| B2 | A merged draft specification may stay in `docs/issues/drafts/` without a GitHub issue. | `create-issue` goes from the approved draft to "Create GitHub issue". | In `create-issue`, say that the issue is created, and the specification moved to `open/`, only when the maintainer decides to schedule the work. Say how its pull request is made without an issue: the branch uses a form that `AGENTS.md` gives for work without an issue, with the `-spec` suffix: `chore/{epic-issue-number}-{short-description}-spec` when the draft has a parent EPIC, and otherwise `chore/{short-description}-spec`. A leading number stays reserved for the number of the issue itself, so the branch rules do not change; the body says that no GitHub issue exists yet, and says `Related to #N` only for the parent EPIC or another related issue. `create-feature-branch`, `open-pull-request` and `review-pr` allow such a branch and such a pull request. |
| B3 | Classify an issue with the GitHub issue type, not with a label. | `create-issue` has a "Label" column, and its command passes `--label`. | Replace the column and the option with the issue type. Say what to do when the account cannot set it (task T2). `catalog-security-vulnerabilities` ("Open a GitHub issue with the `security` and `bug` labels") and `triage-github-security-findings` ("Apply `Security` and the appropriate issue-type and priority labels") follow the same rule: the type `Bug` or `Task` replaces the type label. The `Security` label and the priority labels stay, because no issue type replaces them. The `EPIC` label stays too, because the organization offers only the types `Task`, `Bug` and `Feature`. `.github/labels.json` does not list it, nor 20 other labels that GitHub has, and the label workflow applies that file with `delete-other-labels: true`. The file and the workflow are not changed here: a bug specification of its own covers them. |
| B4 | The last implementation pull request of an issue carries `Closes #N`. A known gap that is recorded as a follow-up does not hold the keyword back. | `open-pull-request` says "only use `Closes`/`Fixes`/`Resolves` when the PR fully resolves the issue" and does not cover a gap that moved to a follow-up. | Amend that sentence, and the one that refers to it after the diff check, so that a pull request also resolves the issue when each known gap is recorded as a follow-up. Say where: in a specification that is updated, in a new draft, or in an issue created with its open specification, and not only in a GitHub comment or issue body (EPIC #2003, "The specifications in git are the source of truth", 2026-12-02). |
| B5 | A progress log is append-only. A wrong entry is corrected by a new dated entry. | Stated for the Processing Log of a review audit only. | Add the rule to the Progress Log section of `docs/templates/ISSUE.md` and `docs/templates/EPIC.md`. |
| B6 | `last-updated-utc` and log times come from the clock (`date -u`), read right before the edit. A log entry about an event whose time Git, the command output or GitHub gives (a push, a reply, a resolution) takes that time instead. A decision given in a session has no such source, so it takes `date -u` when it is recorded, and the entry also names the date of the decision when that is another day. No time is later than the commit that records it. | "Statements in Your Own Records" in `process-pr-review` covers the entries about events, also in specification progress logs, and `docs/templates/ISSUE.md` points to it. For `last-updated-utc`, `cleanup-completed-issues` asks for the "current date" and `reopen-issue` for the "current time"; no general rule covers the field or the other entries. | Add one sentence to the same two sections, next to the pointer of `docs/templates/ISSUE.md`, and add that pointer to `docs/templates/EPIC.md`. Align `cleanup-completed-issues` and `reopen-issue`: the field takes the date and the time. This agrees with "Reviews Submitted After Merge" in `process-pr-review`, which takes the time of an approval from `date -u`. |

#### Group C: pull-request reviews, in `process-pr-review`

| ID | Rule | Today | Change |
| -- | ---- | ----- | ------ |
| C1 | Read every comment in full. One inline comment can hold several findings, and each gets its own row. | Step 2 says to split "each review body". It does not name inline comments. | Extend step 2 to inline comments. Say not to shorten comment bodies when listing them. |
| C2 | Do not prove that text is gone with a search that the audit record itself matches. | Not stated | Add to "Statements in Your Own Records": check the file that had the text, or exclude the audit folder from the search and say so. |
| C3 | Check text that a script wrote before it is committed or posted. | In part. Step 6 says to recheck the pull request body against the diff and the history after each push. The other two checks are not stated. | Add to "Statements in Your Own Records": search for unfilled placeholders, and read the changed lines in `git diff`. Extend the sentence of step 6, so that the body is also read back after an edit without a push. |
| C4 | Before a push to a pull request under review, look for an `ACK` on the current head, and tell the maintainer when the push makes it stale. | Step 9 says to tell the maintainer, but not to look first. | Add the check to step 6, before the push of the fixes, with a command that lists the `ACK`s from the comments and from the review bodies, because the merge tool reads both. Step 9 refers to it for the push of the audit record. The push is not held back, as step 9 already says. |
| C5 | Commit and push the audit record with its reply URLs right after the replies of a round, also when that push holds nothing else. | Step 9 says to commit the audit separately. It does not say when to push it. | Add the rule to step 9. Record it as the answer to decision D6 of #2982 (Option B, two pushes). |

### Out of Scope

- Every edit that #2980, #2362, #2503, #3263, #2969 and #2978 plan. The passages are close; see Coordination.
- New checks or tools. C2 to C4 could be automated later, under EPIC #2278.
- Changes to existing audit records, specifications or progress logs, except the record of D6 in #2982.
- The notes themselves, and the notes of other agent products, clones or contributors.

### Coordination

The implementation of each group reads its passages again on the latest `develop`. Where another issue below lands second, it does the same.

- **#3073** is implemented: PR #3130 was merged on 2026-12-22. It edited `create-issue`, `open-pull-request`, `process-pr-review`, both templates and `AGENTS.md`, and added no new rule. The "Today" cells of B4, B6 and C3 were corrected after that merge.
- **#2982** holds decision D6. C5 answers it, so its specification gets a progress-log entry and an updated D6 in the pull request of group C.
- **#2503** adds sentences to steps 5, 7 and 9 of `process-pr-review`; C4 and C5 edit step 9. It also plans that the audit record is committed, with each reply URL, before the first resolution. Today the threads are resolved before the audit commit, and C5 says so in step 9, because the record then holds the thread states that GitHub shows. #2503 changes that sentence if it keeps its order. Its "Derive log events from Git and GitHub timestamps" rule agrees with B6.
- **#2980** edits steps 5, 7 and 9 of `process-pr-review` (W9) and the reply sentence of step 7 (W7). C4 and C5 edit step 9.
- **#2362** rewrites passages of steps 7 and 8, the Detail-Entry Fields and the Completion Checklist of `process-pr-review`. C1 adds a paragraph to step 7 and widens another item of that checklist; it does not edit the passages that #2362 quotes.
- **#3263** changes the description and steps 1 and 2 of `process-pr-review`. C1 extends step 2.
- **#2969** changes `create-issue` and `docs/templates/ISSUE.md`, which B1, B2, B3, B5 and B6 also edit.
- **#2978** adds sentences to `AGENTS.md`, which group A also edits.
- **#3374** changes the closing keyword rules of `open-pull-request` in its task T4: the reviewer has ticked the criteria first. B4 allows the keyword while a known gap is a follow-up, and such a gap can leave a criterion unticked, so the two rules are read together. T4 also edits `docs/templates/ISSUE.md`, as B1, B5 and B6 do.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`
- ADRs to create: None known. The changes record existing practice; they do not change the portability policy.

## Design and Ownership Review

Not applicable. Documentation only.

## Bug-Fix Process

Not applicable. Missing guidance, not a defect.

## Regression Test Strategy

Not applicable. Documentation only.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID | Status | Task | Notes / Expected Output |
| -- | ------ | ---- | ----------------------- |
| T1 | DONE | Group A | A1 to A3 in `AGENTS.md`, as two policies. First pull request. |
| T2 | DONE | Find out how an issue type is set | Which types the organization offers, the `gh` command or REST field that sets one, and whether an account without triage access can set it. Recorded in the evidence file. |
| T3 | DONE | Group B | B1 to B6. Second pull request. B3 uses the result of T2. |
| T4 | DONE | Group C | C1 to C5, and D6 in the specification of #2982. Third pull request. |
| T5 | DONE | Verification and evidence | M1 and M2 recorded; the row of this issue in EPIC #2003 updated. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | `AGENTS.md` | One `docs(agents)` commit. |
| T3 | One commit for `create-issue` (B1 to B3) with the template checkpoint, one for the two security skills (B3), one for `open-pull-request` (B4), one for the two templates (B5, B6), one for `cleanup-completed-issues` and `reopen-issue` (B6) | `docs(skills)` and `docs(templates)` commits. |
| T4 | One commit for `process-pr-review` (C1 to C5), one for the specification of #2982 | `docs(skills)` and `docs(issues)` commits. |
| T2, T5 | Evidence and tracking | `docs(issues)` commits. |

The first two pull requests say `Related to #3312`. Only the last one carries the closing keyword.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2003-record-working-rules-in-guidance/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [ ] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-16 12:08 UTC - AI assistant (Claude Code, Claude Opus 5.5) - Drafted the specification. The maintainer approved the 14 rules, their target documents, the split into three pull requests and the answer to D6 of #2982 (two pushes: the fixes first, then the audit commit) on 2026-12-16, in the session chat. Each "Today" cell was checked on `develop` at `80e90485c`.
- 2026-12-16 12:28 UTC - AI assistant (Claude Code, Claude Opus 5.5) - The maintainer approved the specification in the session chat. Created issue #3312 and moved the specification from `docs/issues/drafts/` to `docs/issues/open/`. First result for T2: the issue was created through the REST API with `"type": "Task"` by an account without triage access; GitHub answered without an error and left the type empty.
- 2026-12-16 12:32 UTC - AI assistant (Claude Code, Claude Opus 5.5) - Opened the spec-only pull request #3313. Second result for T2: the maintainer set the type `Task` on #3312 with `PATCH repos/torrust/torrust-tracker/issues/3312` and `type=Task`, so the same field works for an account with maintainer rights. He also linked #3312 to #2003 as a sub-issue.
- 2026-12-16 12:44 UTC - AI assistant (Claude Code, Claude Opus 5.5) - B2 now defines the branch name and the issue reference of a pull request for a draft without an issue, after a review finding on #3313. The form follows recent pull requests of that kind (#3148, #3277, #3305, #3306).
- 2026-12-22 20:15 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Rebased on `develop` at `c746546b4` and changed the specification after da2ce7's review of #3313. B1: who decides the exception, and which later changes need a spec-only pull request. B2: the branch form is now `chore/{epic-issue-number}-{short-description}-spec`, which replaces the form of the entry above. B3: two security skills added; the security, priority and `EPIC` labels stay. B4: the present sentence is amended, and the place of a follow-up is named. B6: an entry about an event takes the time of the event. C4: the check moves to step 6, before the push. A1: cites the decision of 2026-11-23. AC2, M2 and Coordination are wider. Third result for T2: the organization offers the types `Task`, `Bug` and `Feature`, read with the GraphQL field `issueTypes`.
- 2026-12-23 07:05 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The maintainer approved the changes made after 2026-12-16 to B1, B2, B3, B4, B6 and C4 in the session chat, by choosing "Approve all" for a list of them. The list included the changes that follow da2ce7's second review of #3313: B3 adds the `EPIC` label to `.github/labels.json`; B6 gives a decision taken in a session the time of `date -u`, and an event the time that Git, the command output or GitHub gives. Also after that review: the "Today" cells of B6 and C3 corrected, a draft added to Coordination, and AC1 and M1 reworded.
- 2026-12-23 07:20 UTC - AI assistant (Claude Code, Claude Opus 5.6) - AC1 and M1 reworded again after CodeRabbit's review of #3313: B1 is stated in several passages of `create-issue`, and a supporting file does not state a rule. No rule changed.
- 2026-12-23 08:11 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Correction of the entry of 07:05 UTC: the list that the maintainer approved at 07:04 UTC on 2026-12-23 covered every change to B1, B2, B3, B4, B6 and C4 since his approval of 2026-12-16 12:28 UTC, also the branch form and the pull request body that B2 got at 12:44 UTC that day. It did not name C3, AC1, AC2, M1 or M2. After da2ce7's third review of #3313, the maintainer approved those in the session chat, by choosing "Approve and fix" for a list of them, with two new changes: B6 names the date of a decision that is recorded on another day, and the label file gets a `ci` commit.
- 2026-12-23 09:03 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Correction of the entry of 08:11 UTC: the list approved at 08:08 UTC held three changes that were new in that push, not two: also the wording of AC1 without a count. Background names the source of both approval times and the change to Out of Scope, and B2 names the document it changes. These answer the four nits of da2ce7's last review of #3313; no rule changed.
- 2026-12-23 09:05 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The spec-only pull request #3313 was merged on 2026-12-23 at 09:00 UTC. Implemented T1: policies 10 (A1) and 11 (A2, A3) in `AGENTS.md`, with the proposed wording. M1 is done for group A, and `manual-verification-evidence.md` records it.
- 2026-12-23 09:11 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Opened pull request #3343 for group A, the first of the three implementation pull requests.
- 2026-12-23 10:28 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The maintainer approved in the session chat (2026-12-23 10:27 UTC, after da2ce7's review 6476853628 of #3343) a new wording of A1 (what overlaps, and when to ask), A2 (what the best state is measured by) and A3 (tell the maintainer about a stale `ACK`, and what an urgent pull request may do). He chose to change it in #3343 and not in a later pull request.
- 2026-12-23 16:46 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Pull request #3300 added "Choose the right option before the fast one" to the Collaboration Principles of `AGENTS.md` on 2026-12-23 at 10:39 UTC. The maintainer decided in the session chat (16:46 UTC, after da2ce7's review 6478149223 of #3343) that this principle stays as it is, and that policy 11 points to it and keeps only what it adds. He also approved that A1 asks the maintainer only when a known bug concerns the files. Rebased the branch onto `develop` at `e0535df38`.
- 2026-12-23 18:20 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Correction of the entry of 16:46 UTC: the rebase put the branch on `develop` at `a6c2f4374` (the merge of #3338), not at `e0535df38` (the merge of #3300). The evidence file named the same wrong commit and is corrected. `git diff --quiet e0535df38 a6c2f4374` on `AGENTS.md`, `.claude/skills`, `.claude/agents`, `docs/templates` and `docs/agents` exits 0, so the recorded searches still hold.
- 2026-12-23 21:11 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Pull request #3343 (group A) was merged on 2026-12-23 at 21:03 UTC. T2: only an account with push access can set the type or the labels of an issue, and GitHub drops them without an error otherwise; the evidence file has the details. T3: implemented B1 to B6. `docs/issues/drafts/README.md` also names the case of B2, which no row lists. M1 is done for group B.
- 2026-12-23 21:14 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Opened pull request #3349 for group B, the second of the three implementation pull requests.
- 2026-12-23 21:27 UTC - AI assistant (Claude Code, Claude Opus 5.6) - After CodeRabbit's review of #3349: `open-pull-request` allows the pull request of a draft without an issue link, which B2 needs, and `create-issue` says that such a draft is not implemented before its issue exists. The searches of group B ran again on the present text.
- 2026-12-25 12:06 UTC - AI assistant (Claude Code, Claude Opus 5.6) - The maintainer decided in the session chat (2026-12-25 12:04 UTC, after da2ce7's review 6487577531 of #3349) to hold the merge of #3349 and to take the `EPIC` entry of `.github/labels.json` out of it. A run of the label workflow deletes every label that the file does not list, and the merge would change the file that its push trigger names. The label file and the workflow go to a bug specification of its own. He also approved one sentence in `implement-task` for B1. B2 now names `create-feature-branch`, `open-pull-request` and `review-pr`, which have to agree with it.
- 2026-12-25 12:06 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Correction of the entry of 2026-12-23 21:11 UTC: what the GitHub documentation says about push access, the type and the labels is about a new issue. This session did not check who can set them on an existing issue.
- 2026-12-25 12:10 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Fixed the findings of da2ce7's review 6487577531 of #3349: `create-feature-branch`, `open-pull-request` and `review-pr` agree with B2, `create-issue` counts the spec-only pull request among the steps of a scheduled draft, and `implement-task` asks for the merged specification. The searches of group B ran again on the present text.
- 2026-12-25 20:04 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Pull request #3349 (group B) was merged on 2026-12-25 at 19:54 UTC. T4: implemented C1 to C5 in `process-pr-review`, and recorded D6 in the specification of #2982. T5: M1 is done for group C, and M2 is done. The label file and its workflow, which left this issue, are now issue #3358. No retrospective is needed: that was the only material discovery, and it has its own issue.
- 2026-12-25 20:09 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Opened pull request #3373 for group C, the last of the three implementation pull requests. The pre-push checks passed on its first push.
- 2026-12-28 10:26 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Fixed the findings of da2ce7's review 6514332254 of #3373. `process-pr-review`: step 7 says how to answer a thread that holds several findings, step 9 puts the audit commit after the resolution of the threads, and the `ACK` command accepts an empty body. The specification of #2982 follows D6 in every passage. The acceptance criteria are unticked again, because only a reviewer ticks them; the evidence table stays. Coordination says how C1 and C5 meet #2362 and #2503.
- 2026-12-28 10:39 UTC - AI assistant (Claude Code, Claude Opus 5.6) - Fixed the four findings of da2ce7's post-merge review 6514393413 of #3349 in #3373, as the maintainer approved in the session chat on 2026-12-28. B1 has two more exceptions, an urgent security patch and a vulnerability that is not public yet. `implement-task` does not accept a merged draft without an issue. The `orchestrator` and `implementer` agents and `docs/agents/orchestration.md` ask for a merged specification. `create-feature-branch` does not ask a spec-only branch for a specification in `open/`. The searches of group B ran again, now also in `docs/security/`.
- 2026-12-29 09:32 UTC - AI assistant (Claude Code, Claude Sonnet 5.6) - Pull request #3373 (group C) was merged on 2026-12-29 at 09:31 UTC, which closed issue #3312. Archived the specification to `docs/issues/closed/`. The acceptance criteria and the checkpoint of the reviewer stay unticked, because only a reviewer ticks them.

## Acceptance Criteria

- [ ] AC1: Each of A1 to A3, B1 to B6 and C1 to C5 is stated in the passages that its row or its group heading says to change.
- [ ] AC2: No passage in `AGENTS.md`, in any skill under `.claude/skills/` or in the two templates contradicts one of the 14 rules. The evidence file records the search that found the skills to read.
- [ ] AC3: The specification of #2982 records the answer to D6, with its date and where it was given.
- [ ] AC4: The text names no person, account, machine or private document as the reason for a rule.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo run --quiet --package agent-review-report-contract` after T4, which edits a file whose sentences it pins
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| -- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | Find each rule from its document | For each ID, open the target document and read the passage and the passages around it | The rule is stated as AC1 says, and nothing near it says the opposite | DONE | `manual-verification-evidence.md` section V1 |
| M2 | Run the `ACK` check of C4 | Run the documented command on a merged pull request that has an `ACK` in a comment, and on one that has an `ACK` in a review body | It lists each `ACK` with its author and commit, from both places | DONE | `manual-verification-evidence.md` section V2 |

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | DONE | V1 in the evidence file: the result of each group |
| AC2 | DONE | V1 in the evidence file: the searches and the result of each group |
| AC3 | DONE | D6 in the specification of #2982, and its progress log |
| AC4 | DONE | The diffs of the three implementation pull requests were read for it |

## Risks and Trade-offs

- **Every session loads `AGENTS.md`**, so each line there has a cost. Group A is limited to two short policies.
- **B1 adds a pull request to more issues.** A specification is cheaper to review than its implementation, and the exception for a really simple task stays.
- **C5 makes an `ACK` stale more often.** The "An ACK Names One Commit" section of `merge-pull-request` already accepts that cost and gives a command that keeps the second review short.

## Implementation Completion Review

- Retrospective: `Not needed`. The one material discovery, that a run of the label workflow would delete labels in use, is in the progress log and has its own issue, #3358.

## References

- Related issues: #2003, #2278, #2362, #2503, #2969, #2978, #2980, #2982, #3073, #3263, #3358
- Related ADRs: `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`

---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2003
github-issue: 2978
spec-path: docs/issues/open/2978-2003-agents-md-read-the-skill-before-key-steps/ISSUE.md
branch: "2978-agents-md-read-the-skill-before-key-steps"
related-pr: null
last-updated-utc: "2026-12-03 15:47"
semantic-links:
  skill-links:
    - create-issue
    - open-pull-request
    - wait-for-pr-review
    - cleanup-completed-issues
  related-artifacts:
    - AGENTS.md
    - .claude/skills/README.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/open-pull-request/SKILL.md
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/cleanup-completed-issues/SKILL.md
    - docs/templates/ISSUE.md
    - docs/issues/closed/2691-reduce-agents-md-token-footprint/ISSUE.md
    - docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md
    - "issue #2003"
---

<!-- skill-link: create-issue -->

# Issue #2978 - `AGENTS.md`: tell agents to read the matching skill before four key steps, and say when an issue is closed out

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Add two short sentences to `AGENTS.md`. The first tells an agent to read and follow the matching skill before four steps where acting from memory has gone wrong. The second says when an issue is closed out.

## Background

The GitHub issue reports that sessions have created issues, opened pull requests, waited for reviews and closed out issues from memory, without opening the skill that governs the step. It says the maintainer found this when he reviewed agent sessions on 2026-11-10.

Two claims of the GitHub issue have no record in git:

- The observation of 2026-11-10 itself. No file in the repository records it. Task T1 asks the maintainer to confirm it, or to name one example.
- The approval. The issue says the maintainer "approved both sentences then". This is reported by the coordinator session, to confirm. The sentences below are proposals for the maintainer to approve, not decided text.

### What `AGENTS.md` says today

Checked on `develop` at `939c3dd79`. The file has 244 lines and 13,969 bytes. It changed twice since the GitHub issue was filed: #3037 rewrote the review-loop paragraph, and #2904 added `implement-task` to a skill list and changed the custom-agents pointer.

The section "Auto-Invoke Skills" says where the skills are and ends with: "Skills supplement (not replace) the rules in this file: rules apply always, skills activate when their workflows are needed." It names no step and no skill. Engineering Policy 8 says to follow the repository's skills over third-party skills, but it does not say when to open one.

The four steps, one by one:

| Step | Skill | What `AGENTS.md` says today | Covered? |
| ---- | ----- | --------------------------- | -------- |
| Creating an issue | `create-issue` | Nothing. The skill is not named in the file. (`docs/AGENTS.md` lists it under "Key Skills" for drafting specifications.) | No |
| Opening a pull request | `open-pull-request` | Git Workflow: "PR titles, bodies, issue-linking keywords, rebasing and history-rewrite rules are in the `open-pull-request` skill". This says where the rules are. It does not tell the agent to read the skill before opening the pull request. | In part |
| Waiting for reviews | `wait-for-pr-review` | Git Workflow: "**After opening a PR**, an agent does not stop. It runs the review loop in the `wait-for-pr-review` skill: watch the CI checks and fix failures, wait with the poller, run `process-pr-review` on every review it receives". | Yes |
| Closing out an issue | `cleanup-completed-issues` | Nothing. The skill is not named in the file, and the file does not say when an issue is closed out. | No |

So the first sentence is still needed for two steps, adds an instruction for a third, and repeats the fourth.

### What "closed out" means today

Checked on `develop` at `939c3dd79`:

- `docs/templates/ISSUE.md` ends its Workflow Checkpoints with "Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`".
- `.claude/skills/cleanup-completed-issues/SKILL.md` says: "When an issue is closed, move its spec file from `docs/issues/open/` to `docs/issues/closed/`." Its Step 0 creates a working branch, and `AGENTS.md` allows changes to `develop` only through a pull request.
- No skill asks for other close-out work. A search of all `SKILL.md` files for deleting or pruning a branch finds only the working branch of `cleanup-completed-issues` itself. That skill names ADRs only as documents whose links are repaired after the move. The close-out sentence must therefore not claim that ADRs are updated or branches are cleaned up.

### Size

Issue #2691 reduced `AGENTS.md` from 523 lines and 36 KB (the figures in its specification) because the file costs tokens in every session. The addition must stay small.

### Overlap with #3073

`docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md` edits `AGENTS.md` in two places: the commit-message lines of Git Workflow (its T4) and the configuration and Code Style lines (its T6). It does not edit "Auto-Invoke Skills" or the review-loop paragraphs, and none of its rows adds either sentence. There is no overlap in content.

## Scope

### In Scope

- One sentence in `AGENTS.md` that names the four steps and their skills (proposal P1, decision D1).
- One close-out sentence in `AGENTS.md`, kept to what a skill covers today (proposal P2, decision D2).
- Wording for every contributor. The text names no account.
- The line and byte count of `AGENTS.md` before and after, recorded in the evidence.

### Out of Scope

- Changing any skill.
- A check or hook that enforces reading a skill. This issue changes text only.
- New close-out duties (ADR updates, branch cleanup, freeing build resources). Issue #2979 covers build and worktree resources.
- Other steps and other skills. The list stays at four unless the maintainer extends it under D1.

## Proposed Text

Both sentences are proposals. The maintainer approves or changes them in T2.

- **P1**, as the GitHub issue gives it: "Before creating an issue, opening a pull request, waiting for reviews, or closing out an issue, read and follow the matching skill in `.claude/skills/` (`create-issue`, `open-pull-request`, `wait-for-pr-review`, `cleanup-completed-issues`). Do not act from memory."
- **P2**, drafted for this specification from the GitHub issue's description ("an issue is done when its specification is archived through a pull request"): "An issue is closed out when a pull request has moved its specification to `docs/issues/closed/` (the `cleanup-completed-issues` skill)."

## Open Decisions

### D1: the text and place of the first sentence

- Option A: P1 as written, at the end of "Auto-Invoke Skills". It repeats the pointer to `wait-for-pr-review` that Git Workflow already has.
- Option B: P1 without the review step (three steps), because Git Workflow already covers it.
- Option C: no new sentence. Instead, strengthen the existing lines in Git Workflow and add the two missing skills there.

Recommendation: Option A. The failure was the same at all four steps, and one list in one place is easier to find and to cite than three edits. The repeated part is one skill name, not a procedure, so it does not break Engineering Policy 6.

### D2: the text and place of the close-out sentence

- Option A: P2, in Git Workflow, after the two review-loop paragraphs. That is where the life of a pull request is described.
- Option B: P2, in "Auto-Invoke Skills", right after P1.

Recommendation: Option A. The reader who has just merged a pull request finds the next step there.

### D3: whether the approval of 2026-11-10 stands

The reported approval was given before #3037 and #2904 changed the file. The maintainer confirms that it stands for the current file, or gives new text. No recommendation: this is his statement to make.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md` (repository-owned skills are the workflow authority).
- ADRs to create: `None known`.

## Design and Ownership Review

Not applicable. The work changes prose in one file.

## Bug-Fix Process

Not applicable. The work adds guidance. No program, hook or check behaves in a wrong way.

## Regression Test Strategy

Not applicable, for the same reason.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO   | Confirm the two unrecorded claims | The maintainer confirms the observation of 2026-11-10 (or names one example session) and answers D3. The answer is recorded in the progress log. No dependency. |
| T2  | TODO   | Get the maintainer's decisions on the text | D1 and D2 are answered. The approved text is written into this specification: P1 (Option A or B of D1) or the changed Git Workflow lines (Option C of D1), and P2. Depends on T1. |
| T3  | TODO   | Re-read `AGENTS.md` at the branch head | The coverage table in Background is checked again, because #3073 and other work may have changed the file. A changed row is corrected in this specification before any edit. Depends on T2. |
| T4  | TODO   | Apply D1 | With Option A or B of D1: the approved P1 is in `AGENTS.md` at the place D1 decides. With Option C: no sentence is added; the existing Git Workflow lines are changed to the approved text, and they name the two missing skills. Every skill the text names exists at `.claude/skills/<name>/SKILL.md`. Verified by `linter all` and M1. Depends on T3. |
| T5  | TODO   | Add the close-out sentence | The approved P2 is in `AGENTS.md` at the place D2 decides. It claims nothing that `cleanup-completed-issues` does not say. Verified by `linter all` and M2. Depends on T3. |
| T6  | TODO   | Comparison review of the new text | The new and changed text is read next to the four skills and next to the rest of `AGENTS.md`. The review confirms that no sentence contradicts a skill, that no account is named, and that nothing is said twice in a different way. Result recorded in `manual-verification-evidence.md`. Depends on T4 and T5. |
| T7  | TODO   | Verification and evidence | M1 to M3 are recorded with the size before and after, the acceptance criteria are reviewed, and the completion review is written. Depends on T6. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T2   | This specification, with the approved text | One `docs(issues)` commit after the maintainer answers. |
| T4   | The first sentence in `AGENTS.md`, or with Option C of D1 the changed Git Workflow lines | One `docs(agents)` commit after the pre-commit hook passes. |
| T5   | The close-out sentence in `AGENTS.md` | One `docs(agents)` commit after the pre-commit hook passes. |
| T7   | `manual-verification-evidence.md` and this specification's tracking sections | One `docs(issues)` commit. |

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

- [ ] AC1: `AGENTS.md` tells an agent to read and follow the matching skill before each step that D1 keeps, and names each skill.
- [ ] AC2: `AGENTS.md` says when an issue is closed out, in the text the maintainer approved, and the sentence claims nothing beyond the `cleanup-completed-issues` skill.
- [ ] AC3: The new text names no account and no agent product.
- [ ] AC4: `AGENTS.md` changes only by the text the maintainer approved in T2 (the two sentences; or, with Option C of D1, the changed Git Workflow lines and the close-out sentence), and its line and byte counts before and after are recorded.
- [ ] AC5: The maintainer's answers to T1, D1, D2 and D3 are recorded in this specification.
- [ ] AC6: The pull request changes only `AGENTS.md` and this issue's folder.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh` before each commit. It runs `linter all`, which checks the links and the spelling of `AGENTS.md`.
- `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-layout`, which checks that every skill of the index is at `.claude/skills/<name>/SKILL.md`.
- Pre-push checks before each push.

Record the version of the `linter` binary and the Rust toolchain of the `cargo` command with each result.

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1  | Every named skill exists | For each skill the new or changed text names, run `ls .claude/skills/<name>/SKILL.md` | Each file exists | TODO | `manual-verification-evidence.md` section V1 |
| M2  | The close-out sentence matches the skill | Read the new sentence next to the Lifecycle and "When to Archive" sections of `.claude/skills/cleanup-completed-issues/SKILL.md` | The sentence says nothing the skill does not say | TODO | `manual-verification-evidence.md` section V2 |
| M3  | Only the approved text changes, and the size stays small | Run `git diff develop...HEAD -- AGENTS.md` and compare every added and every removed line with the text approved in T2. Then measure the size at the merge base and at the branch head: find the base with `git merge-base develop HEAD`, record its hash, and run `git show <base commit hash>:AGENTS.md \| wc -l -c` and `wc -l -c AGENTS.md`. The moving `develop` is not used, because other work (#3073) may edit `AGENTS.md` there | Every changed line of the diff is part of the text approved in T2, and the diff has no other change. The diff output, the result of the comparison and both size results are recorded. The size is supporting evidence: it cannot show which text changed | TODO | `manual-verification-evidence.md` section V3 |

No disposable verification script is planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   | The T4 commit; M1 |
| AC2   | TODO                   | The T5 commit; M2 |
| AC3   | TODO                   | The diff of `AGENTS.md` |
| AC4   | TODO                   | M3 |
| AC5   | TODO                   | The Open Decisions section and the progress log |
| AC6   | TODO                   | `git diff --stat develop...HEAD` |

## Risks and Trade-offs

- **A sentence does not make an agent read a skill.** The failure may continue. Mitigation: none in this issue. It is the cheapest step, and a check is out of scope.
- **Every added line costs tokens in every session.** Mitigation: AC4 limits the change to the approved text, and M3 compares the diff with that text and records the size.
- **A list of four skills goes stale** when a skill is renamed. Mitigation: `linter all` checks links, and the `--skill-layout` check covers the skill index. Plain skill names in backticks are not checked, which M1 covers once.
- **The close-out sentence may be read as the full definition of "done".** The specification template has more checkpoints before the move. Mitigation: the sentence says "closed out", not "done", and T6 reads it against the template.
- **Assumption.** The four steps are the right ones. They come from the coordinator session's notes, which T1 asks the maintainer to confirm.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a JSON reply file in the `agent-replies/` folder of the specification, validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Parent EPIC: #2003
- Related issues: #2691 (reduced the size of `AGENTS.md`), #2904 and #3037 (changed `AGENTS.md` after this issue was filed), #2979 (resources at the end of their use), #3073 (edits other lines of `AGENTS.md`)

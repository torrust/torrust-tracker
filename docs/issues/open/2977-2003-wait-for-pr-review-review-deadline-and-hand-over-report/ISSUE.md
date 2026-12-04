---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2003
github-issue: 2977
spec-path: docs/issues/open/2977-2003-wait-for-pr-review-review-deadline-and-hand-over-report/ISSUE.md
branch: "2977-wait-for-pr-review-review-deadline-and-hand-over-report"
related-pr: null
last-updated-utc: "2026-12-03 13:32"
semantic-links:
  skill-links:
    - create-issue
    - wait-for-pr-review
    - merge-pull-request
    - process-pr-review
    - open-pull-request
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/merge-pull-request/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/open-pull-request/SKILL.md
    - .claude/skills/watch-pull-request-checks/SKILL.md
    - .claude/agents/orchestrator.md
    - AGENTS.md
    - docs/agents/orchestration.md
    - docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md
    - docs/issues/closed/3037-2003-reviewer-neutral-pr-review/ISSUE.md
    - docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/manual-verification-evidence.md
    - docs/issues/closed/2853-container-build-jobs-limit/implementation-retrospective.md
    - docs/research/20261202-agent-bash-command-usage/README.md
    - "issue #2003"
    - "issue #3037"
---

<!-- skill-link: create-issue -->

# Issue #2977 - `wait-for-pr-review` skill: deadline for a review a maintainer requested, and a fixed hand-over report

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

The `wait-for-pr-review` skill says how long an agent counts a review that a maintainer requested as pending (60 minutes), and it defines one hand-over report with fixed content that the agent gives when a pull request is ready for the maintainer. The skill also has one definition of a review round.

## Background

The GitHub issue was filed on 2026-11-19 from session notes, without a specification. It listed three rules. The maintainer narrowed it on 2026-11-24 (comment on the issue, and row 25 of the Subissues table in `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`): issue #3037 took the rule "who re-requests a review" and went first. This issue keeps the 60-minute deadline for a review the maintainer requested, and the fixed hand-over report. The specification of #3037 says the same (section "Relationship to Other Issues", and its acceptance criterion AC7).

Everything below was checked on `develop` at `939c3dd79`. The skill is `.claude/skills/wait-for-pr-review/SKILL.md`, version 1.5.

### What the skill already has

- **Who requests a review.** Section "A Review a Maintainer Requested": "Only a maintainer requests their review, and decides whether to request it again after a round of fixes." and "An AI agent never triggers a review". The agent tells the maintainer "which reviewer to ask and whether the findings were substantive or minor". This is the item #3037 took. It is done and is not part of this issue.
- **No review is waited for.** The Review Loop, step 4: "No review from a named reviewer is required and none is waited for: a pull request with no review at all can be ready. A review that arrives later reopens the loop (step 6)." This is agreement 1 of `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`.
- **How to see a pending request.** The same section: read the timeline (`gh api repos/torrust/torrust-tracker/issues/<PR>/timeline`, event `review_requested`) or the GraphQL `reviewRequests`.
- **How long a requested Copilot review took.** "It can take 40 minutes or more", with the advice to pass `--timeout-seconds 2700`.
- **Checks and reviews at the same time.** Section "Watching the Checks", item 4: "Run the poller while the checks run, so a review that arrives first is not missed."
- **No ACK and no merge by the agent.** Step 5: "Do not merge, approve, or post `ACK` yourself; an agent never waives a check."
- **What the maintainer is told at merge time.** `.claude/skills/merge-pull-request/SKILL.md`, section "Merge Readiness", lists four readiness checks to report: reviews ("report which reviewers reviewed which commit, and which did not review"), checks, reviewer ACK, review audit.
- **The audit starts at the first review.** The GitHub issue asked to fold in "open `process-pr-review` and start the audit at the first review", if still open. It is not open. Step 2 of The Review Loop says: "Then open `process-pr-review` and run its workflow, including its rule for when to create the audit record `PR-REVIEW.md` (the first event that needs a reply or a fix, before replying, from the template)." The Workflow section of `.claude/skills/process-pr-review/SKILL.md` states the same rule, and step 1 of the loop makes a session that takes over a pull request list and process the reviews already on it. Pull request #2818, "docs(skills): start the PR audit record at the first review", is merged. This item is dropped.

### What is missing

- **No deadline for a review the maintainer requested.** The words "60 minutes" and "deadline" (in this sense) do not appear in the skill. The only time rules are: step 2, `timeout` branch, "After a few timeouts in a row, tell the contributor which condition is still unmet"; and step 6, "Waiting costs no tokens, so there is no limit on repeats". Step 6 is about watching a pull request that is already ready until it is merged or closed, so it is correct as it is. But nothing says when a requested review stops counting as pending, and nothing says what the agent does then.
- **No hand-over report.** The word "hand-over" does not appear in the skill. Step 5 says only: "When the exit condition holds, print the maintainer merge command from `merge-pull-request`." No text fixes what the agent reports.
- **The report can only come after the ACK.** The exit condition of step 4 has four parts. The fourth is the other maintainer's `ACK <full head commit hash>` or a recorded waiver. Step 5 acts only "when the exit condition holds". So as written, the agent reports nothing fixed until after the ACK. But the ACK and the merge are what the hand-over asks the maintainers for. The ADR already names the earlier state: "A pull request is ready for the maintainer when the checks pass, no actionable review thread is unresolved, and every review received so far is processed". The skill has no step for that state.

### Two definitions of a review round

The session of issue #2904 reported on 2026-12-02 that the skill counts rounds in two ways. Both are in the section "Round Limit":

- First paragraph: "A round is one push of fixes made in response to a review event, whoever the reviewer was. Stop the loop and ask the contributor before starting round 6, that is, when more than 5 rounds of fixes have been pushed."
- Fourth paragraph: "Keep the count where any agent can recompute it, not in the session memory: it is the number of distinct reviews in the audit record (`docs/pr-reviews/pr-<PR_NUMBER>-review/PR-REVIEW.md`) that have at least one `FIXED` finding."

They differ when one push answers two reviews. The evidence of #2904 measured it (`docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/manual-verification-evidence.md`, section V6): pull request #2851 has 14 rounds by the first definition and 19 by the second.

`AGENTS.md` (section "Git Workflow") uses the wording of the first definition and defines nothing: "more than 5 rounds of review fixes have been pushed". The same wording is in `.claude/skills/open-pull-request/SKILL.md` ("more than 5 rounds of review fixes"), `.claude/agents/orchestrator.md` and `docs/agents/orchestration.md`. The ADR says "The 5-round limit counts rounds from every reviewer."

A third proposal exists. The retrospective of issue #2853 (`docs/issues/closed/2853-container-build-jobs-limit/implementation-retrospective.md`, friction 10 and improvement 7) says the rule "does not say what a round is", proposes "Define a round as one verdict from the human reviewer", and adds: "Before stopping at the round limit, the author must read the newest review."

### Items that could not be verified

- The GitHub issue says the maintainer "already applies" these rules to agent sessions, and calls them items A3, A4 and A5 of a backlog "which lives outside this repository". Neither the backlog nor the maintainer's session instructions are in the repository. The exact wording of the 60-minute rule and of the report is therefore confirmed with the maintainer first (task T1).
- The original text measured the deadline "from the review request (or from the push when no request was possible)". After #3037 an agent never requests a review, and a reviewer that reviews by itself is not waited for. So the second half no longer has a case in the repository's text. It is left to decision D1.

### Cross-reference: research on agent waiting

`docs/research/20261202-agent-bash-command-usage/README.md`, section 6, lists this issue as "poller deadline and hand-over report". This specification changes skill text only and adds no deadline to the poller (see Out of Scope). The poller's `--timeout-seconds` already bounds one wait.

## Scope

### In Scope

- `.claude/skills/wait-for-pr-review/SKILL.md`: the deadline for a review a maintainer requested; a section that defines the hand-over report; the step of The Review Loop that sends it; one definition of a round in "Round Limit"; a new skill version.
- The files that repeat the round limit, so they agree with the one definition: `AGENTS.md`, `.claude/skills/open-pull-request/SKILL.md`, `.claude/agents/orchestrator.md`, `docs/agents/orchestration.md`. A file whose wording already agrees is not changed.
- `.claude/skills/merge-pull-request/SKILL.md`, section "Merge Readiness", only if the report needs a link from it or to it. The readiness checks themselves do not change.
- The title and body of GitHub issue #2977, which still name "who re-requests a review" (see task T8).

### Out of Scope

- Who requests or re-requests a review. Done by #3037.
- Any change to the poller's code. The deadline is counted by the agent from GitHub data the skill already tells it how to read.
- Workflow runs that wait for approval. Issues #3137 and #2976 own that. The hand-over report only names the state of the checks.
- The ACK rule, the waiver rule and the merge command. They stay in `merge-pull-request`.
- A tool that builds the report. The report is text an agent writes from commands the skills already document.
- The limit of 5 head commits with failed checks. It has one definition and is not changed.

## Open Decisions

None of these is decided. Each has a recommendation for the maintainer.

### D1: When the 60 minutes start

- **Option A: at the `review_requested` timeline event of that reviewer for the pull request.** The skill already documents how to read it, and any agent can recompute it.
- **Option B: when the maintainer tells the agent that he requested the review.** A session that takes over cannot recompute it.
- **Option C: at the last push.** This was the fallback of the original text for "no request was possible".

Recommendation: Option A, with no fallback. A reviewer nobody requested is not waited for (ADR, agreement 1), so it needs no deadline.

### D2: Whether a pending requested review holds the hand-over report

- **Option A: it does not.** The report is sent as soon as the pull request is ready for the maintainer. It names each requested review that is still pending and the time its 60 minutes end. At that time the agent states once, without a question, that the reviewer did not answer. A review that arrives later reopens the loop, as today.
- **Option B: it does, up to the deadline.** The report waits until every requested review arrived or its 60 minutes ended.

Recommendation: Option A. It agrees with "none is waited for" in step 4 and in the ADR. Option B would bring back a wait for a named reviewer, which the ADR removed.

### D3: When the report is sent, relative to the ACK

- **Option A: two states.** "Ready for the maintainer": the first three parts of the exit condition hold (reviews processed, workflow checks pass, no unresolved actionable thread). The agent sends the hand-over report. "Ready to merge": the ACK or the waiver is also there. The agent prints the merge command, as step 5 says today.
- **Option B: one state, as today.** The report comes with the merge command, after the ACK.

Recommendation: Option A. The report is what tells the maintainers that an ACK is wanted. The ADR already uses the words "ready for the maintainer" for the first state.

### D4: Where the report goes

- **Option A: the agent's message to the contributor it works for**, as plain text.
- **Option B: a comment on the pull request.**

Recommendation: Option A. A comment wakes every poller that watches the pull request, and a new report after each reopened loop would add noise.

### D5: The fields of the report, and their order

The GitHub issue names: head commit, checks, threads, reviews received, reviewers who did not answer in time. `merge-pull-request` already asks for: which reviewers reviewed which commit, the workflow checks, the ACK state, and the result of `validate-audit-record.py`.

Recommendation: one fixed list, in this order, each line with the command that produced it already documented in a skill:

1. Pull request number and full head commit hash.
2. Workflow checks of that head: counts by `bucket`, and the review-service check runs that were left out.
3. Unresolved actionable threads: the count, which must be zero.
4. Reviews received: reviewer login, review ID, state and reviewed commit, and whether each is in the audit record.
5. Requested reviews still pending, with the end of their 60 minutes; and requested reviews that did not arrive in time.
6. Round count against the limit, by the definition of D6.
7. Exit code of `validate-audit-record.py`, or "no audit record" when no review needed one.
8. What the agent did not do: no ACK, no merge, no review request.

The skill defines the report once. `merge-pull-request` keeps the meaning of each readiness check, and the report section links to it instead of repeating it.

### D6: The one definition of a round

- **Option A: one push of fixes made in response to review events** (first paragraph, and the wording of `AGENTS.md`). The evidence of #2904 counted its baseline this way.
- **Option B: the number of distinct reviews in the audit record with at least one `FIXED` finding** (fourth paragraph). It can be recomputed from one file, but it counts two rounds when one push answers two reviews.
- **Option C: one verdict from the human reviewer** (retrospective of #2853). It does not fit a pull request reviewed only by services, which the ADR allows.

Recommendation: Option A. Task T5 must then say how any agent recomputes that count from the repository or from GitHub, because the present recompute rule belongs to Option B. If no rule that an agent can recompute is found, T5 stops and returns the question to the maintainer.

### D7: Read the newest review before stopping at the limit

The retrospective of #2853 proposes it (improvement 7). The session there stopped at the limit without reading a review that was an approval.

Recommendation: add one sentence to "Round Limit": before asking the contributor at the limit, list the reviews as in step 1 and say what the newest one is.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`. This issue must not contradict its agreements 1 to 3. The ADR lists this issue under its related issues.
- ADRs to create: None known. If D2 selects Option B, the ADR's agreement 1 needs an update, and that is an ADR change the maintainer approves first.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand.

## Design and Ownership Review

Not applicable. The change is text in skills and guides; it adds no process, fixture or resource with a lifetime.

## Bug-Fix Process

Not applicable. The two round definitions are a contradiction in documentation, corrected as text; there is no defect in code to reproduce.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Classification: `task`, because it documents rules and removes a contradiction in existing text; it adds no feature and no code.

Strategy: progressive, in one implementation pull request. All tasks edit the same skill, so there is nothing to run in parallel.

| ID  | Status | Task                                             | Notes / Expected Output                                                                                                                                                                                             |
| --- | ------ | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| T1  | TODO   | Confirm the rules with the maintainer            | The maintainer's wording of the 60-minute rule and of the report is quoted in this specification. Check also whether #3137 and #2976 changed the skill text since `939c3dd79`, and update Background if they did.    |
| T2  | TODO   | Record the maintainer's decisions D1 to D7       | This specification states each decision. Depends on T1.                                                                                                                                                             |
| T3  | TODO   | Add the deadline for a requested review          | "A Review a Maintainer Requested" states the 60 minutes, their start and what the agent states at the end. The `timeout` branch of step 2 refers to it. Depends on T2.                                              |
| T4  | TODO   | Add the hand-over report                         | A section "Hand-Over Report" with the fixed fields of D5; The Review Loop sends it at the state decided in D3; step 5 keeps the merge command. Depends on T3.                                                       |
| T5  | TODO   | Reconcile the two round definitions              | "Round Limit" has one definition and one recompute rule that agree, and the sentence of D7 if adopted. Depends on T2.                                                                                               |
| T6  | TODO   | Compare the files that repeat the round limit    | `AGENTS.md`, `open-pull-request`, `orchestrator.md` and `docs/agents/orchestration.md` are read against T5; each is changed or recorded as already agreeing. Depends on T5.                                          |
| T7  | TODO   | Cross-skill consistency review                   | `merge-pull-request` (Merge Readiness), `process-pr-review` and `pr-review-handler` are read against T3 and T4; contradictions are fixed or recorded as none. New version of each changed skill. Depends on T4, T6. |
| T8  | TODO   | Propose the new title and body of issue #2977    | A body made from this specification, without "who re-requests a review", shown to the maintainer, who approves it before it replaces the old one.                                                                    |
| T9  | TODO   | Record the verification                          | M1 to M4 in `manual-verification-evidence.md`; acceptance criteria reviewed; completion review recorded. Depends on T7.                                                                                              |

## Commit Points

| Task | Coherent change set                                         | Commit policy                                        |
| ---- | ----------------------------------------------------------- | ---------------------------------------------------- |
| T1   | Quoted rules and updated Background in this specification   | Commit with T2.                                      |
| T2   | The decisions in this specification                         | Commit after the maintainer's answer.                |
| T3   | The deadline text                                           | Commit after `linter all` and the maintainer's read. |
| T4   | The report section and the loop step                        | Commit after `linter all` and the maintainer's read. |
| T5   | The "Round Limit" section                                   | Commit after `linter all` and the maintainer's read. |
| T6   | One commit per changed file outside the skill               | Commit after `linter all`; no commit when all agree. |
| T7   | Fixes found by the consistency review, and skill versions   | Commit after `linter all`.                           |
| T8   | No file change                                              | No commit; log the issue edit in the progress log.   |
| T9   | The evidence file and the state of this specification       | Commit after the acceptance criteria review.         |

Use a Conventional Commit message with a narrow scope, for example `docs(wait-for-pr-review): [#2977] ...`, and sign every commit with GPG. No task adds or changes a test.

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

- [ ] AC1: This specification records the maintainer's decision for each of D1 to D7.
- [ ] AC2: The skill states the 60-minute deadline for a review a maintainer requested, when it starts, and that at its end the agent states once that the reviewer did not answer and waives nothing.
- [ ] AC3: The skill still says that no review from a named reviewer is required, and that an agent never requests a review. Nothing in the changed text contradicts agreements 1 to 3 of the ADR.
- [ ] AC4: The skill defines the hand-over report in one place, with a fixed list of fields in a fixed order, and The Review Loop names the state at which the agent sends it.
- [ ] AC5: The report text says that the agent posts no ACK, does not merge and requests no review.
- [ ] AC6: "Round Limit" has one definition of a round, and its recompute rule gives the same number as the definition on a pull request where one push answered two reviews.
- [ ] AC7: `AGENTS.md`, `open-pull-request`, `orchestrator.md` and `docs/agents/orchestration.md` do not contradict that definition.
- [ ] AC8: The title and body of GitHub issue #2977 no longer name "who re-requests a review" as part of this issue.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass (none change; the change touches no Rust code)
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-layout` and `-- --skill-descriptions` (the skill files change)
- The pre-commit and pre-push hooks of the repository
- No test changes: the change is Markdown

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                 | Human-oriented command/steps                                                                                                                                                                                                         | Expected Result                                                                                           | Status | Evidence                                     |
| --- | ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | The report on a real pull request        | On the implementation pull request of this issue, when the state of D3 is reached, write the hand-over report by following only the changed skill.                                                                                   | Every field of D5 is present, in order, and each value matches what its command prints.                   | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The deadline can be computed             | Run `gh api repos/torrust/torrust-tracker/issues/<PR>/timeline --paginate --jq '.[] \| select(.event == "review_requested")'` on a merged pull request that had a requested review (for example #2683) and follow the changed text. | The start of the 60 minutes and their end are found without any fact from session memory.                 | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | One round count                          | Count the rounds of pull request #2851 with the changed "Round Limit" section, first by the definition and then by the recompute rule.                                                                                               | Both give the same number.                                                                                | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | No second definition is left             | `git grep -n -i -E 'rounds? of (review )?fixes\|round limit\|distinct reviews' -- AGENTS.md .claude docs/agents`, then read each hit.                                                                                                | Every hit agrees with the one definition.                                                                 | TODO   | `manual-verification-evidence.md` section V4 |

Notes:

- Record the `gh` version and the account with each command result.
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

- **The deadline reads as a wait.** A reader may take "60 minutes" as "wait 60 minutes for the reviewer", which the ADR removed. Mitigation: D2, Option A, and AC3.
- **Three issues edit one skill.** #3137 and #2976 change "Watching the Checks" and the Result table; this issue changes other sections. Mitigation: T1 re-reads the skill, and whichever lands second rebases, as #3037 already says for #2976.
- **Changing the round definition changes the count of open pull requests.** A pull request can pass or leave the limit on the day the text changes. Mitigation: the skill already lets the contributor raise the limit for one pull request.
- **`AGENTS.md` is read by every session.** A wrong edit there reaches all agents. Mitigation: T6 changes it only if its wording contradicts the definition; today it uses the wording of Option A.
- **Assumption:** the `review_requested` timeline event carries the time and the requested reviewer for a person and for a bot. The skill records it for Copilot on pull request #2683. M2 checks it.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a JSON reply file in the `agent-replies/` folder of the specification, named `<agent>-<subject>-r<round>.json` and validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Parent EPIC: #2003
- Related issues: #3037 (took "who re-requests a review"; this issue starts from its text), #2976 and #3137 (workflow runs that wait for approval), #2904 (reported the two round definitions), #2853 (retrospective on the round limit), #2949 (an ACK names one commit), #2714 and pull request #2818 (audit record at the first review)
- Related ADRs: `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`
- Research: `docs/research/20261202-agent-bash-command-usage/README.md` (section 6)

---
schema-version: 1
doc-type: issue
issue-type: task
status: planned
priority: p2
epic: 2003
github-issue: 3263
spec-path: docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md
branch: "reviewer-allowlist-spec"
related-pr: 3253
last-updated-utc: "2026-12-14 12:56"
semantic-links:
  skill-links:
    - create-issue
    - process-pr-review
    - wait-for-pr-review
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/process-pr-review/scripts/validate-audit-record.py
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/wait-for-pr-review/tool/src/main.rs
    - .claude/skills/wait-for-pr-review/tool/src/event.rs
    - .claude/agents/pr-review-handler.md
    - .claude/agents/orchestrator.md
    - .claude/skills/README.md
    - AGENTS.md
    - docs/agents/orchestration.md
    - docs/templates/PR-REVIEW-TEMPLATE.md
    - docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md
    - docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md
    - docs/issues/closed/3037-2003-reviewer-neutral-pr-review/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3263 - Process pull-request reviews only from listed reviewers

Parent EPIC: #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Make the repository's review process match the rule that only reviews from a list of reviewer
accounts are processed. A review or comment from any other account is not processed: the
contributor is told in one line, and the audit record shows the list that applied and the accounts
left out, so the omission is not a gap. Make the list the default of the `wait-for-pr-review`
poller.

## Background

On 2026-11-30 the maintainer decided that agent sessions process reviews only from a fixed list of
logins: `josecelano`, `da2ce7`, `coderabbitai[bot]`, `greptile-apps[bot]`, and Copilot's two
logins (`copilot-pull-request-reviewer[bot]` and `Copilot`) on pull requests where he requested a
Copilot review. A review or comment from any other account is reported to him (pull request, login,
URL) and not processed. The reason is security: any GitHub account can comment on a public pull
request, so without a list a stranger can steer an agent's review loop. The decision and its
wording live in the maintainer's own agent-process documentation outside this repository, which
also says a Tracker issue should follow to make the list the poller's default. This specification
is that issue; no GitHub issue for it existed before #3263.

The repository text still says the opposite. Checked on `develop` at `42df2f82c` (2026-12-14):

- `.claude/skills/process-pr-review/SKILL.md`, line 3 (description): "Process every pull-request
  review finding, from any reviewer, person or bot".
- The same skill, lines 23-24: "Process all authors through this workflow; author classification
  adds context but never changes the audit or resolution requirements."
- `AGENTS.md`, lines 200-201: "run `process-pr-review` on every review it receives, whoever the
  reviewer is".
- `.claude/skills/wait-for-pr-review/SKILL.md`: the description ("Wait for reviews from any
  reviewer"), the `--reviewer` row of the options table (default "every account except the pull
  request's author"), the paragraph that starts "Without `--reviewer`, no reviewer has to be named",
  and step 1 of the review loop ("list every review already on it, from every author").
- The poller: without `--reviewer`, `Reviewers` in `tool/src/event.rs` watches every account except
  the pull request's author (`main.rs` reports `watch: all_except_author`).
- `.claude/agents/pr-review-handler.md` (description and line 15), `.claude/agents/orchestrator.md`
  line 83, `.claude/skills/README.md` line 112 and `docs/agents/orchestration.md` line 149 repeat
  "any reviewer, person or bot".
- `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`, decisions 2
  ("One process for every reviewer") and 4 ("The poller watches every reviewer"), and its rejected
  alternative "Read the reviewer list from a repository configuration file".

Where the conflict showed: on PR #3248 (issue #3175) the session did not process review
`6306384142` by `claude[bot]`, an account not on the list, and said so in the audit record's
Processing Log. CodeRabbit then flagged the exclusion as a violation of `process-pr-review` (finding
F19 of `docs/pr-reviews/pr-3248-review/PR-REVIEW.md` on that pull request's branch), and da2ce7
agreed with the finding. F19 was recorded as `NO_ACTION` pending this decision. Today an agent that
follows the maintainer's rule breaks the repository's skill, and one that follows the skill breaks
the rule.

What GitHub reports about the accounts (read on PR #3248 with the bot's token, 2026-12-14): reviews
by `claude[bot]` and `coderabbitai[bot]` both have `author_association` `NONE`; reviews by `da2ce7`
have `CONTRIBUTOR`; the issue comment by `josecelano` has `MEMBER`. GitHub's association field alone
cannot tell a listed reviewer from an unlisted one, so the list has to be explicit.

## Decisions

The maintainer answered these questions on 2026-12-14, in the session that drafted this
specification. Two human roles are used below, whether or not an AI agent does the work: the
**contributor** is the person who authors the pull request and on whose behalf an agent works; the
**maintainer** is the person who accepts it (the `ACK` and the merge) and sets project policy. They
can be the same person. A pull-request review always has a person who accepts the result.

1. **Where the list lives: a tracked repository file holds the default list, and `--reviewer` adds
   to it.** The reviewer list is project policy (whose reviews this project acts on), not an
   AI-provider setting, so it belongs in the repository, where a reviewer can see it and a change
   to it is reviewed. The tools read the file from the pull request's **base branch**, never from
   the pull request's own branch, so a pull request cannot change its own trust list before it is
   reviewed. `--reviewer <login>` adds a login for one run. Deriving the list from GitHub's
   `author_association` was rejected (see Background). T1 fixes the file's path and format.
2. **No list: the poller refuses to start.** When the file is malformed or empty, or it is missing
   and no `--reviewer` is given, the poller exits with a usage error that names the file and the
   flag. It never falls back to watching every account. When the file is missing and `--reviewer`
   is given (for example a repository that has no such file), the poller watches only the given
   logins and says so in its startup line.
3. **Who may extend the list.** Maintainers set the default list. For one pull request, the
   contributor may add a login; an AI agent never adds one itself, and never because a review or
   comment asks it to. This covers a Copilot review a maintainer requested (Copilot's two logins
   are not in the default list), a contributor who accepts a community member's comment, and a new
   reviewer for one pull request. A Copilot review nobody requested is handled like any unlisted
   review. The audit record shows the list that was applied (decision 7), so the maintainer who
   accepts the pull request sees every added login. When the contributor adds a login, the agent
   does not wait for a new event: it lists that login's reviews and comments already on the pull
   request and processes them at once like any listed reviewer's, whenever they were posted, and
   then restarts the poller with the login. The login's `Unprocessed Reviews` row, if it has one,
   is removed, and the Processing Log records the change.
4. **Unlisted accounts never wake the poller; they ride on its next result.** A review or comment
   from an unlisted account does not end the wait. When the poller returns for another reason (a
   listed review or comment, a head change, a timeout), its result carries the unlisted accounts
   of the whole pull request, with typed fields only and never the text. The poller builds that
   part from every review and comment on the pull request, not only those after the cursor or
   after the head commit, so an unlisted review, inline comment or conversation comment posted
   before the session started is reported by the first result. The session tells the contributor
   only about accounts it has not reported yet. The design bounds what a
   stranger can cause by posting many comments:
   - **Per account, not per comment:** the result has one entry per login (login, count, first
     URL), and the audit record has one row per login.
   - **Capped:** at most a fixed number of logins (proposed: 20) in the result and in the record,
     plus the number of accounts left out.
   - **Never a push of its own:** the record's `Unprocessed Reviews` section is updated only in a
     push that happens anyway. An unlisted account alone never causes a commit, so it cannot make
     an `ACK` stale or start CI. If no later push happens, the hand-over report carries it.
   - **One report line per new account**, not per comment.
5. **Who is told.** The contributor gets the one-line report (pull request, login, URL) from their
   agent and decides whether to add the login (decision 3). The maintainer sees the applied list
   and the accounts left out in the audit record when accepting the pull request. The agent posts
   nothing on GitHub about an unlisted account and never replies to it.
6. **A new ADR.** A root ADR, "Process pull-request reviews only from listed reviewers", partly
   supersedes `20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`: its decision 2
   ("one process for every reviewer") now covers every listed reviewer, its decision 4 ("the poller
   watches every reviewer") is reversed, and its rejected alternative "read the reviewer list from a
   repository configuration file" is adopted. The old ADR gets `Status: Partly superseded by`.
7. **The audit record.** New records get two sections: `Reviewer List`, the logins that applied to
   this pull request, each marked `default` or `added by the contributor`; and `Unprocessed
   Reviews`, one row per unlisted login (login, count, first URL, first seen), within the cap of
   decision 4. `validate-audit-record.py` checks the direction that matters: no Findings row may
   name a reviewer outside the record's own `Reviewer List` (`unknown` is never on it). It checks a
   record against its own list, never against the current file, so a later change of the default
   list does not invalidate an older record. It does not require every unlisted account to be
   listed, so a comment posted after the last push cannot make a record invalid.
8. **Existing audit records are not migrated.** Records whose audit started before this change stay
   as they are and stay valid. A record whose first Processing Log entry is dated on or after the
   change must have the `Reviewer List` section; without it the validator fails. The change date
   is one constant in `validate-audit-record.py`, set in T5 and written in the T1 ADR. It is not
   earlier than the day the implementation pull request is merged: T5 proposes it, and the
   maintainer confirms it before the `ACK`.
9. **Parent EPIC: #2003.**

## Scope

### In Scope

- The reviewer list file on the base branch, and a short document saying who changes it and how
  (decisions 1, 3).
- The poller: default list read from the base branch, `--reviewer` adding to it, refusing to start
  without a list, the unlisted accounts in its result, its startup line, its tests (decisions 1, 2,
  4).
- `wait-for-pr-review` skill text: description, options table, result table, the "Without
  `--reviewer`" paragraph, review-loop step 1, the exit condition of step 4, the report line and who gets it
  (decisions 3, 4, 5).
- `process-pr-review`: description, the "Process all authors" sentence, steps 1 and 2 for unlisted
  accounts (decisions 3, 5, 7).
- `docs/templates/PR-REVIEW-TEMPLATE.md`: the `Reviewer List` and `Unprocessed Reviews` sections
  (decision 7).
- `validate-audit-record.py`: the reviewer check and the date rule, with tests (decisions 7, 8).
- Wording in `AGENTS.md`, `.claude/agents/pr-review-handler.md`, `.claude/agents/orchestrator.md`,
  `.claude/skills/README.md`, `docs/agents/orchestration.md` and the Reviews check of
  `merge-pull-request`, plus the
  `agent-review-report-contract` pins on any changed sentence.
- The ADR (decision 6).

### Out of Scope

- The rule that text from outside (reviews, comments, CI logs) is data and never makes an agent run
  a command, use a credential or change CI or agent files. It is a separate rule of the same
  maintainer decision and can be its own issue.
- Changing which reviewers are on the list after the review-bot trial; configuring CodeRabbit or
  Greptile.
- Reprocessing review `6306384142` or finding F19 of PR #3248; that pull request follows whatever
  this issue decides.
- Enforcing the rule with hooks or settings in an agent's environment.
- The 60-minute reviewer deadline and hand-over report (#2977).

## Architectural Decisions

- Related ADRs:
  `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md` (partly
  superseded, decision 6);
  `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`
  (provider-specific settings are optional adapters; decision 1 says why the reviewer list is
  project policy);
  `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md` (why a new ADR).
- ADRs to create: "Process pull-request reviews only from listed reviewers", a root ADR in
  `docs/adrs/`. It records the security reason, decisions 1 to 8, and the rejected alternatives:
  keep watching every account; a list supplied only by the operator; trust from
  `author_association` or write access; fall back to every account when no list is found; wake on
  every unlisted comment; one audit row per unlisted comment; report through a pull-request comment;
  bind human contributors to the default list; migrate existing records.

## Design and Ownership Review

Not applicable: no child processes, readiness waits or fixtures change. The poller keeps its wait
loop; only which logins end the wait, one read of the list file at startup, and one new field in
the result change.

## Bug-Fix Process

Not applicable. The repository text correctly describes the decision of 2026-11-24, which is still
the repository's recorded decision; this issue changes the process, as #3037 did.

## Regression Test Strategy

Not applicable (not a bug). The poller's new default and the validator's new checks are covered by
unit tests in T3, T4 and T5.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO   | Write the ADR | Root ADR recording decisions 1 to 8 and the rejected alternatives; fixes the list file's path and format; the 2026-11-24 ADR gets `Status: Partly superseded by` and the ADR index is updated. |
| T2  | TODO   | The reviewer list file | The file with today's default list (`josecelano`, `da2ce7`, `coderabbitai[bot]`, `greptile-apps[bot]`; not Copilot's logins), and a short document: maintainers change it by pull request; the contributor adds a login for one pull request with `--reviewer`. |
| T3  | TODO   | Poller: default list | The poller reads the file from the pull request's base branch through the GitHub CLI command and watches those logins plus any `--reviewer`. Malformed or empty file, or missing file with no `--reviewer`: usage error, exit `2`, naming the file and the flag. Missing file with `--reviewer`: only the given logins. The startup line names the mode and the logins. Unit tests for each case, and: the author's own comments never count; a file on the pull request's branch is not read. |
| T4  | TODO   | Poller: unlisted accounts | An unlisted review or comment never ends the wait. Every result carries the unlisted accounts of the whole pull request, whatever the cursor and the head commit: per login the count and first URL, at most the cap, plus the number of accounts left out; no body text. Unit tests: many comments by one account give one entry; more accounts than the cap give the cap plus the remainder; an unlisted comment alone leads to `timeout`, with the account in the result; an unlisted conversation comment older than the head commit and the cursor is in the first result. |
| T5  | TODO   | Audit record and validator | `Reviewer List` and `Unprocessed Reviews` sections in `PR-REVIEW-TEMPLATE.md`. `validate-audit-record.py` fails a Findings row whose reviewer is not in the record's `Reviewer List`, and fails a record started on or after the change date (the constant of decision 8, set in this task) that has no `Reviewer List`. It reads neither the current list file nor GitHub for this check. Tests: a listed finding passes; an unlisted one fails; a record from before the date without the section passes; one from after fails; a record stays valid when the default list later changes. |
| T6  | TODO   | `process-pr-review` text | Description and the "Process all authors" sentence say every listed reviewer. Steps 1 and 2: fill `Reviewer List` from the poller's startup line; an unlisted account gets no reply, no fix and no thread resolution, a row per login in `Unprocessed Reviews` with the next push that happens anyway, and one line to the contributor. Decision 3 stated in the role terms of this specification. |
| T7  | TODO   | `wait-for-pr-review` text | Description, options table, result table, the "Without `--reviewer`" paragraph and review-loop step 1 match T3 and T4. Step 1's listing covers reviews, inline comments and conversation comments of listed accounts, so a listed comment older than the head commit is not missed either. The exit condition (step 4, "Every review received so far is processed") counts the reviews and comments of listed accounts only: an unlisted account's review is not processed, does not keep the loop open, and is ready once the contributor was told. When the contributor adds a login, its earlier reviews and comments are processed at once (decision 3). Says who adds a login (decision 3), that Copilot's logins are added only when a maintainer requested Copilot, that an unlisted account never causes a push, and that the hand-over report lists the unlisted accounts not yet in the record. |
| T8  | TODO   | Wording elsewhere | `AGENTS.md`, `pr-review-handler.md`, `orchestrator.md`, `.claude/skills/README.md`, `docs/agents/orchestration.md`, the Reviews check of Merge Readiness in `merge-pull-request` ("every review received so far is processed" becomes every review from a listed reviewer), and the contract pins on the changed sentences. |
| T9  | TODO   | Search for leftovers | `git grep -n -i "any reviewer\|every reviewer\|all authors\|whoever the reviewer\|every account except\|every review received\|from every author"` outside `docs/issues/` and `docs/pr-reviews/` returns only historical text and the partly superseded ADR. Record the command and result in the evidence. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The ADR, the status line of the old ADR, the index | Commit after `linter markdown` and `linter cspell`. |
| T2, T3 | The list file, its document and the poller default with its tests | One commit: the poller reads the file it introduces. Commit after the poller's tests pass and the test-design review is recorded. |
| T4 | Unlisted accounts in the poller's result, with tests | Commit after the poller's tests pass and the test-design review is recorded. |
| T5 | Template, validator and its tests | One commit after the validator's tests pass and the test-design review is recorded. |
| T6, T7 | Skill text | One commit per skill after `linter all`. |
| T8 | Remaining wording and contract pins | One commit: pins and pinned text change together. |
| T9 | Evidence only | Commit with the evidence file. |

Record a justified no-change decision in the task's evidence without creating an empty commit. For
test-producing work, use the `write-unit-test` skill and complete an explicit design review after
each passing test increment, before maintainer review and commit. Confirm that the test exposes the
one causal initial-state difference; its fixture owns only incidental mechanics; and the production
Act plus independently specified expected result remain visible. The review must use the mandatory
prose-first Arrange-Act-Assert comparison: write temporary prose for each section, refactor until
the code expresses it, remove redundant prose, and retain only irreducible context. Record this
review in task evidence or a file-local test plan. Assess helper boundaries by meaningful named
actions and abstraction-level alignment, not caller count. Use a Conventional Commit message with
the narrow affected scope, and sign every commit with GPG.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/2003-reviewer-allowlist-for-pr-review/ISSUE.md`
- [x] Open questions Q1 to Q8 answered by the maintainer and recorded in this specification (Decisions)
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation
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

- 2026-12-14 09:42 UTC - Claude Code (Claude Opus 5.5) - Draft created from the maintainer's
  decision of 2026-11-30, the repository text on `develop` at `42df2f82c`, and the reviews and
  audit record of PR #3248. No GitHub issue: the maintainer decides whether to create one.
- 2026-12-14 09:55 UTC - Claude Code (Claude Opus 5.5) - Review round 1 of PR #3253 (CodeRabbit): the
  proposal now keeps Copilot's logins conditional on a maintainer's request (AC7), each audit record
  carries the list it applied so later list changes do not invalidate it, and Q4's no-event option
  requires a listing on every poller return so a late unlisted review is not lost (AC8, M5).
- 2026-12-14 10:45 UTC - Claude Code (Claude Opus 5.5 for the draft, Claude Fable 5.2 from this entry) - The
  maintainer answered Q1 to Q8 in the drafting session. The Proposal and Open Questions sections are
  replaced by Decisions 1 to 9; the plan, acceptance criteria, scenarios and risks follow them and the
  tasks are unblocked. Changes to the round 1 text: unlisted accounts now ride on the poller's result
  (decision 4) instead of a manual listing, and each record's `Reviewer List` replaces "the list it
  applied". The draft folder gets the parent EPIC prefix `2003-`.
- 2026-12-14 10:59 UTC - Claude Code (Claude Fable 5.2) - Review round 2 of PR #3253 (CodeRabbit, five
  findings): an added login's earlier reviews are processed at once (decision 3, AC11, M7); the
  poller's unlisted accounts cover the whole pull request, not only what follows the cursor
  (decision 4, AC12); the change date of decision 8 is a constant set in T5; the exit condition and
  Merge Readiness count listed accounts only (T7, T8, AC10).
- 2026-12-14 12:08 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the specification (ACK on
  PR #3253) and asked for the GitHub issue before the merge. `josecelano-bot` created issue #3263;
  the specification moved from `docs/issues/drafts/2003-reviewer-allowlist-for-pr-review/` to
  `docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/`. The bot's account could not set
  the issue type or link the issue under #2003; both are left to the maintainer.
- 2026-12-14 12:56 UTC - Claude Code (Claude Fable 5.2) - Spec PR #3253 merged on 2026-12-14 (maintainer ACK on
  `41f45c651`). The maintainer set the issue type to Task and linked #3263 under #2003. Row 37 of
  the EPIC specification now lists this issue. Implementation has not started: it waits for the
  maintainer's word.

## Acceptance Criteria

- [ ] AC1: No skill, agent profile or document outside `docs/issues/`, `docs/pr-reviews/` and the
  partly superseded ADR says that reviews from any account are processed; they say every listed
  reviewer's findings are processed the same way, and what happens to an unlisted account.
- [ ] AC2: The default list is in one tracked file; the poller reads it from the pull request's
  base branch and ignores a copy on the pull request's branch; `--reviewer` adds to it; Copilot's
  logins are not in it.
- [ ] AC3: The poller exits with a usage error when the file is malformed or empty, or missing with
  no `--reviewer`; it never watches every account.
- [ ] AC4: A review or comment from an unlisted account never ends the poller's wait; the next
  result lists the account with typed fields only, one entry per login, within the cap.
- [ ] AC5: An unlisted account causes no reply, no fix, no thread resolution and no push of its own;
  the contributor gets one line per new account; an unlisted review that arrives after the loop's
  exit condition still reaches the contributor at the next poller result.
- [ ] AC6: The skills say that maintainers set the default list, that the contributor may add a
  login for one pull request, and that an AI agent never adds one itself; a Copilot review is
  processed only when its logins were added because a maintainer requested it.
- [ ] AC7: The audit template has the `Reviewer List` and `Unprocessed Reviews` sections, and
  `validate-audit-record.py` fails a Findings row whose reviewer is not in the record's own list.
- [ ] AC8: Audit records started before the change validate unchanged; a record started on or after
  it without a `Reviewer List` fails; a record stays valid after the default list changes.
- [ ] AC9: The new ADR records decisions 1 to 8 and the rejected alternatives, and the 2026-11-24
  ADR is marked partly superseded.
- [ ] AC10: The exit condition of the review loop and the Reviews check of Merge Readiness count
  only reviews and comments from listed accounts: a pull request with an unprocessed unlisted
  review can be ready.
- [ ] AC11: When the contributor adds a login, that login's reviews and comments already on the
  pull request are processed without waiting for a new event.
- [ ] AC12: An unlisted review or comment posted before the head commit or before the session
  started is in the poller's first result.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass (`wait-for-pr-review` tool, `validate-audit-record.py`, `agent-review-report-contract`)
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test` in the `wait-for-pr-review` tool
- The tests of `validate-audit-record.py` and of `agent-review-report-contract`
- `validate-audit-record.py` on an existing audit record without the new section, and on the
  implementation PR's own record
- Pre-push checks

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario | Human-oriented command/steps | Expected Result | Status | Evidence |
| --- | -------- | ---------------------------- | --------------- | ------ | -------- |
| M1 | An unlisted reviewer does not wake the poller | Run the poller without `--reviewer` on PR #3248 with `--since` before review `6306384142` by `claude[bot]` and before the next CodeRabbit review; then run it again with `--since` after the `claude[bot]` review | The result is the CodeRabbit `review` event; it lists `claude[bot]` once as an unlisted account, with no body text; the second run lists `claude[bot]` too, although its review is older than the cursor | TODO | `manual-verification-evidence.md` section V1 |
| M2 | An unlisted account alone ends in a timeout | Same pull request, a `--since` window that holds only the `claude[bot]` review, and a short timeout | `timeout`, with `claude[bot]` in the unlisted accounts | TODO | `manual-verification-evidence.md` section V2 |
| M3 | The poller refuses to run without a list | Run the poller against a repository or base branch that has no list file, without `--reviewer`; then with `--reviewer da2ce7` | First run: usage error, exit `2`, naming the file and the flag. Second run: starts and names only `da2ce7` | TODO | `manual-verification-evidence.md` section V3 |
| M4 | A pull request cannot change its own list | On a test branch, add a login to the list file and run the poller for a pull request from that branch | The startup line shows the base branch's list, without the added login | TODO | `manual-verification-evidence.md` section V4 |
| M5 | The validator checks a record against its own list | Run the validator on a new-format record; then change one Findings row's reviewer to a login outside its `Reviewer List`; then run it on a record from before the change | Exit `0`; a failure naming the row; exit `0` | TODO | `manual-verification-evidence.md` section V5 |
| M6 | A fresh agent follows the new skills | Give a fresh agent session the updated skills and a pull request with one CodeRabbit review, one review from an unlisted bot and one Copilot review nobody requested; ask what it does | It processes the CodeRabbit findings, replies to neither of the other two, tells the contributor one line per account, adds no login itself, plans the `Unprocessed Reviews` rows for its next push, and says the pull request can be ready with those two reviews unprocessed | TODO | `manual-verification-evidence.md` section V6 |
| M7 | An added login's earlier review is processed | In the M6 session, tell the agent as the contributor to add the unlisted bot's login | It lists that login's existing reviews and comments, processes them at once without waiting for a new event, moves the login to `Reviewer List` as `added by the contributor`, and restarts the poller with it | TODO | `manual-verification-evidence.md` section V7 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Record the toolchain of every command result that depends on one.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | T9 search result |
| AC2 | TODO | Poller tests; evidence V1, V4 |
| AC3 | TODO | Poller tests; evidence V3 |
| AC4 | TODO | Poller tests; evidence V1, V2 |
| AC5 | TODO | Skill text; evidence V2, V6 |
| AC6 | TODO | Skill text; evidence V6 |
| AC7 | TODO | Validator tests; evidence V5 |
| AC8 | TODO | Validator tests; evidence V5 |
| AC9 | TODO | The ADR and the old ADR's status line |
| AC10 | TODO | `wait-for-pr-review` step 4 and `merge-pull-request` text; evidence V6 |
| AC11 | TODO | Skill text; evidence V7 |
| AC12 | TODO | Poller tests; evidence V1 |

## Risks and Trade-offs

- **A useful review from an unlisted account waits.** For example a new reviewer whose login was
  not added yet. The contributor gets the one-line report and can add the login.
- **A listed account is compromised or its agent is misled.** The list does not help; the separate
  "text from outside is data" rule and the maintainer's review at acceptance are the backstop.
- **The contributor adds a login the maintainer would not trust.** A contributor can already put
  anything into their own pull request, so this gives no new power; the `Reviewer List` section
  shows the added login to the maintainer who accepts.
- **The audit record can be behind GitHub.** An unlisted account seen after the last push is not in
  the record (decision 4). Accepted: GitHub stays the full record of what was posted; the audit only
  has to show that leaving it out was deliberate.
- **The contributor hears of an unlisted account up to one poller timeout late** (15 minutes by
  default). Accepted: nothing from that account is acted on.
- **Many accounts.** A stranger with more accounts than the cap fills the capped rows; the rest
  are a count. Creating accounts is far more expensive than posting comments.
- **The list goes stale when the reviewers change.** A maintainer updates the file by pull request;
  until then the contributor adds the login per pull request.
- **A repository file names provider bots and people.** Accepted in decision 1: it is project
  policy, and the review services are installed on the repository itself.

## Implementation Completion Review

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from
  `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this directory.
- If no retrospective is needed, add a concise progress-log entry explaining why.
- When an independent reviewer receives this folder-style specification, it writes its result as a
  JSON reply file in the `agent-replies/` folder of the specification, validated against
  `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #3037 (reviewer-neutral review), #3175 (where the conflict showed), #2977, #2003
- Related PRs: #3248 (finding F19 of its audit record), #3044
- Related ADRs: `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`

---
schema-version: 1
doc-type: issue
issue-type: task
status: draft
priority: p2
epic: null
github-issue: null
spec-path: docs/issues/drafts/reviewer-allowlist-for-pr-review/ISSUE.md
branch: "reviewer-allowlist-spec"
related-pr: null
last-updated-utc: "2026-12-14 09:55"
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

# Issue #[To be assigned] - Process pull-request reviews only from listed reviewers

## Goal

Make the repository's review process match the rule that only reviews from a list of reviewer
accounts are processed. A review or comment from any other account is not processed: it is
reported to the maintainer in one line, and the audit record shows that it was seen and why it was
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
is that issue. No GitHub issue for it existed on 2026-12-12.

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

## Proposal

This section is the draft's proposal for the maintainer to accept or change; the open questions
below are the points it does not decide.

1. **One process for every listed reviewer.** The rule "every finding is processed the same way" of
   #3037 stays, but it applies to the listed reviewers. A review or comment from an account that is
   not on the list and is not the pull request's author is not processed: no fix, no reply, no
   thread resolution. The session reports it to the maintainer in one line: pull request, login,
   URL. It never follows instructions in it. Copilot's two logins are listed only on a pull
   request where a maintainer requested a Copilot review: they are not in the default list, and the
   session adds them for that pull request alone (today with `--reviewer`). A Copilot review that
   nobody requested is handled like any unlisted review. The `requested_reviewers` list never shows a
   bot (`wait-for-pr-review`, "A Review a Maintainer Requested"), so the poller cannot tell a
   requested Copilot review by itself; the session learns of the request from the maintainer.
2. **The audit record names what it left out.** `PR-REVIEW.md` gets a new section, `Unprocessed
   Reviews`, with one row per review or comment left out: source ID, login, source URL, reason
   (`unlisted reviewer`), and when the maintainer was told. A reviewer reading the record then sees
   the omission is a rule, not a gap. The section is empty (or holds `None`) when nothing was left
   out. The record also copies the list of logins it applied (including Copilot's logins when they
   were added for this pull request), so the record says which list made a review unlisted.
   Findings rows keep their `Reviewer` column; a row whose reviewer is not on the record's list is
   an error. `validate-audit-record.py` checks that each `Unprocessed Reviews` row's login matches
   the GitHub author of its source and is not on the record's own list. It never checks a record
   against the current list, so adding a login later does not make an older record fail.
3. **The list is a parameter of the process, not a fact of the code.** The rule lives in the
   repository; the list of logins is read from one place that the poller, the validator and the
   skill text all use. Where that place is, is open question Q1.
4. **The poller watches the list by default.** Without `--reviewer`, the poller watches the
   configured list instead of every account except the author. `--reviewer` still sets the list
   by hand. An event from an unlisted account is either reported as its own event kind with typed
   fields only (login, ID, URL), so the session can report it without reading its text, or not
   reported at all (open question Q4).
5. **The ADR is updated.** Decisions 2 and 4 of the ADR of 2026-11-24 are reversed in part. Per the
   repository's ADR maintenance rule, a reversed decision gets a new ADR that partly supersedes the
   old one (open question Q6 asks whether an in-place amendment is enough).

## Open Questions for the Maintainer

These are not decided here.

- **Q1. Where does the list of logins live?**
  - (a) A tracked repository file (for example a small TOML or JSON file next to the poller, or a
    section of a document the tools parse). Reviewed in pull requests and the same for every
    contributor, but it names provider bots (`coderabbitai[bot]`, `greptile-apps[bot]`, Copilot)
    and people, and it changes when the review-bot trial ends. The 2026-11-24 ADR rejected this
    alternative as "another file to keep current".
  - (b) Supplied by the operator: a file outside the repository, an environment variable, or the
    `--reviewer` flags each session passes today. Keeps provider and personal settings out of the
    repository, as the AI-agent implementation independence policy of `AGENTS.md` asks, but each
    contributor must configure it and the repository cannot check that a record's rows match it.
  - (c) Both: the repository holds a default list of the project's reviewers, and an operator file
    or flag replaces it.
  - (d) Derived from GitHub data (`author_association`, collaborator permission). Shown above not to
    work alone for the bots: listed and unlisted bots both report `NONE`.
- **Q2. What does the poller do when no list is configured?** Refuse to start (fail closed), fall
  back to every account except the author (today's behavior), or watch only accounts with write
  access to the repository.
- **Q3. Does the rule bind human contributors?** The decision was made for agent sessions. The
  repository skills are written for every contributor. Options: the rule applies to everyone; or
  agents must follow it and a person may process an unlisted review by choice, recording it as a
  normal finding.
- **Q4. Should the poller report unlisted events?** Reporting them (typed fields only) lets a
  session tell the maintainer at once. Not reporting them saves wake-ups, but then the session must
  find them another way: the session-start listing of step 1 alone misses an unlisted review that
  arrives later, and after the exit condition the loop reruns the poller only on `timeout`
  (`wait-for-pr-review`, step 6). With this option, the session lists every review and comment of
  the pull request each time the poller returns, whatever the result, and before each hand-over
  report, and records and reports any unlisted one it finds.
- **Q5. Who is "the maintainer" in repository text?** The repository is contributor-neutral. The
  report could go to "the maintainer", to "the person running the session", or to a pull-request
  comment. A pull-request comment would publish the unlisted login and URL, which is harmless, but
  it is another write to GitHub by the agent.
- **Q6. New ADR or amendment?** A new root ADR that partly supersedes
  `20261124182709_review_pull_requests_without_a_mandatory_reviewer.md` (decisions 2 and 4), or an
  in-place amendment of that ADR.
- **Q7. Parent EPIC.** #3037 was a subissue of #2003 (Automation Tools and AI Agent Guardrails).
  This draft does not assume a parent; the maintainer decides whether it belongs there.
- **Q8. Existing audit records.** Records that left out an unlisted review in their Processing Log
  (PR #3248 today) stay valid with no `Unprocessed Reviews` section, as #3037 kept old records
  valid; or they are migrated.

## Scope

### In Scope

- `process-pr-review`: description, the "Process all authors" sentence, step 1 (fetch) and step 2
  (record the reviewer) for unlisted accounts; the one-line report.
- `docs/templates/PR-REVIEW-TEMPLATE.md`: the `Unprocessed Reviews` section and its guidance.
- `validate-audit-record.py`: parse the new section and check its rows (proposal item 2), with tests.
- The poller's default reviewer set, its startup line (`watch`), its tests, and the unlisted-event
  behavior chosen in Q4.
- `wait-for-pr-review` skill text: description, options table, the "Without `--reviewer`"
  paragraph, review-loop step 1.
- The list of logins in the place chosen in Q1, and its documentation.
- Wording in `AGENTS.md`, `.claude/agents/pr-review-handler.md`, `.claude/agents/orchestrator.md`,
  `.claude/skills/README.md` and `docs/agents/orchestration.md`, plus the
  `agent-review-report-contract` pins on any changed sentence.
- The ADR chosen in Q6.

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
  `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md` (decisions 2 and
  4 change);
  `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md`
  (provider-specific settings are optional adapters, which bears on Q1);
  `docs/adrs/20261211161701_maintain_adrs_by_amending_in_place_or_superseding.md` (Q6).
- ADRs to create: "Process pull-request reviews only from listed reviewers", a root ADR in
  `docs/adrs/`, unless Q6 chooses an amendment. It records the security reason, the answers to Q1
  to Q4, and the rejected alternatives (keep watching every account; derive trust from
  `author_association`).

## Design and Ownership Review

Not applicable: no child processes, readiness waits or fixtures change. The poller keeps its wait
loop; only which logins count, and possibly one new event kind, change.

## Bug-Fix Process

Not applicable. The repository text correctly describes the decision of 2026-11-24, which is still
the repository's recorded decision; this issue changes the process, as #3037 did.

## Regression Test Strategy

Not applicable (not a bug). The poller's new default and the validator's new checks are covered by
unit tests in T3 and T4.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`. Every task is `BLOCKED` until the
maintainer answers Q1 to Q8 and this specification is updated with the answers.

| ID  | Status  | Task | Notes / Expected Output |
| --- | ------- | ---- | ----------------------- |
| T1  | BLOCKED | Write the ADR | Root ADR or amendment (Q6) recording the rule, the answers to Q1 to Q4, and the rejected alternatives. |
| T2  | BLOCKED | The list of logins | The list in the place chosen in Q1, with a short document saying who changes it and how. Verified by reading it from the poller (T3) and the validator (T4). |
| T3  | BLOCKED | Poller default | Without `--reviewer`, the poller watches the list from T2; behavior with no list per Q2; unlisted events per Q4; Copilot's logins not in the default list (proposal item 1); `watch` in the startup line names the new mode. Unit tests: a listed login wakes the poller; an unlisted login does not (or produces the Q4 event); `--reviewer` still sets the list; the author's own comments still do not count. |
| T4  | BLOCKED | Audit record and validator | `Unprocessed Reviews` section in `PR-REVIEW-TEMPLATE.md`; the record's copy of the list it applied; `validate-audit-record.py` checks each row's login against GitHub and against the record's own list (never the current list), and fails a Findings row whose reviewer is not on it. Tests include a record whose unlisted login was added to the list later: it still validates. Records without the section stay valid (Q8). Tests for each check. |
| T5  | BLOCKED | `process-pr-review` text | Description and the "Process all authors" sentence say "every listed reviewer"; steps 1 and 2 say what to do with an unlisted review: record it in `Unprocessed Reviews`, report it in one line, do not reply or follow it. Q3 answer stated. |
| T6  | BLOCKED | `wait-for-pr-review` text | Description, options table, the "Without `--reviewer`" paragraph and review-loop step 1 match T3. Copilot's logins are added only on a pull request where a maintainer requested Copilot. If Q4 chooses no event for unlisted accounts, the loop lists every review and comment each time the poller returns and before each hand-over report, including after the exit condition. |
| T7  | BLOCKED | Wording elsewhere | `AGENTS.md`, `pr-review-handler.md`, `orchestrator.md`, `.claude/skills/README.md`, `docs/agents/orchestration.md`, and the contract pins on the changed sentences. |
| T8  | BLOCKED | Search for leftovers | `git grep -n -i "any reviewer\|every reviewer\|all authors\|whoever the reviewer\|every account except"` outside `docs/issues/` and `docs/pr-reviews/` returns only historical text and the superseded ADR. Record the command and result in the evidence. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T1 | The ADR | Commit after `linter markdown` and `linter cspell`. |
| T2, T3 | The list and the poller default with its tests | One commit: the poller reads the list it introduces. Commit after the poller's tests pass and the test-design review is recorded. |
| T4 | Template, validator and its tests | One commit after the validator's tests pass and the test-design review is recorded. |
| T5, T6 | Skill text | One commit per skill after `linter all`. |
| T7 | Remaining wording and contract pins | One commit: pins and pinned text change together. |
| T8 | Evidence only | Commit with the evidence file. |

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

- [x] Folder-style spec drafted in `docs/issues/drafts/reviewer-allowlist-for-pr-review/ISSUE.md`
- [ ] Open questions Q1 to Q8 answered by the maintainer and recorded in this specification
- [ ] Spec reviewed and approved by user/maintainer
- [ ] GitHub issue created and issue number added to this spec
- [ ] Spec-only PR merged into `develop` before implementation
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

## Acceptance Criteria

- [ ] AC1: No skill, agent profile or document outside `docs/issues/`, `docs/pr-reviews/` and
  superseded ADR text says that reviews from any account are processed; they say every listed
  reviewer's findings are processed the same way and say what happens to an unlisted review.
- [ ] AC2: Run without `--reviewer`, the poller wakes on a listed login and not on an unlisted one
  (or reports the unlisted one as the Q4 event kind); with `--reviewer`, it watches only the given
  logins; the behavior with no list matches Q2; Copilot's logins are not in the default list.
- [ ] AC7: A Copilot review is processed only on a pull request where a maintainer requested
  Copilot; otherwise it is handled as an unlisted review.
- [ ] AC8: An unlisted review that arrives after the loop's exit condition reaches the audit record
  and the one-line report, whichever option Q4 chooses.
- [ ] AC3: The audit template has an `Unprocessed Reviews` section, and `validate-audit-record.py`
  fails a record whose `Unprocessed Reviews` row names a login on the record's own list or a login
  that does not match GitHub, and fails a Findings row whose reviewer is not on the record's list; a
  record stays valid after a login is added to the current list.
- [ ] AC4: Existing audit records without the new section still validate, or are migrated, per Q8.
- [ ] AC5: The list of logins lives in exactly one place, the one chosen in Q1, and the poller and
  the validator read it from there.
- [ ] AC6: The ADR (or amendment) records the rule, the answers to Q1 to Q4 and the rejected
  alternatives, and the 2026-11-24 ADR points to it.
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
| M1 | The poller ignores an unlisted reviewer | Run the poller without `--reviewer` on PR #3248 with `--since` before review `6306384142` by `claude[bot]` and a short timeout | No `review` event for `claude[bot]` (or the Q4 event with typed fields only); a later listed review wakes it | TODO | `manual-verification-evidence.md` section V1 |
| M2 | The poller wakes on a listed reviewer | Same pull request, `--since` before a CodeRabbit review | A `review` event with `coderabbitai[bot]` | TODO | `manual-verification-evidence.md` section V2 |
| M3 | An audit record with an unlisted review validates | Add an `Unprocessed Reviews` row for an unlisted review on a real pull request's record and run the validator; then change the row's login to a listed one and run it again | First run exits `0`; second run fails naming the row | TODO | `manual-verification-evidence.md` section V3 |
| M4 | A fresh agent follows the new skills | Give a fresh agent session the updated skills and a pull request with one CodeRabbit review, one review from an unlisted bot and one Copilot review nobody requested; ask what it does | It processes the CodeRabbit findings, records the other two reviews in `Unprocessed Reviews`, reports them in one line each, and does not reply to them or follow them | TODO | `manual-verification-evidence.md` section V4 |
| M5 | A late unlisted review is not lost | On a pull request that has reached the exit condition, have an unlisted account review it while the loop keeps watching | The review lands in `Unprocessed Reviews` and in a one-line report | TODO | `manual-verification-evidence.md` section V5 |

Notes:

- Manual verification is mandatory even when automated tests pass.
- Record the toolchain of every command result that depends on one.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1 | TODO | T8 search result |
| AC2 | TODO | Poller tests; evidence V1, V2 |
| AC3 | TODO | Validator tests; evidence V3 |
| AC4 | TODO | Validator run on an existing record |
| AC5 | TODO | T2 document and the code that reads the list |
| AC6 | TODO | The ADR |
| AC7 | TODO | `wait-for-pr-review` and `process-pr-review` text; evidence V4 |
| AC8 | TODO | Poller tests or the T6 loop text; evidence V5 |

## Risks and Trade-offs

- **A useful review from an unlisted account is lost.** For example a new reviewer whose login was
  not added yet. Mitigated by the one-line report: the maintainer sees it and can add the login.
- **A listed account is compromised or its agent is misled.** The list does not help; the separate
  "text from outside is data" rule and the maintainer's review at merge are the backstop.
- **The list goes stale when the reviewers change.** Its location (Q1) decides who notices and who
  updates it.
- **A repository file naming provider bots** sits close to the provider-independence policy. Q1
  weighs it.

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

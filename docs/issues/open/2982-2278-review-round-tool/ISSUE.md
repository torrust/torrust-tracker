---
schema-version: 1
doc-type: issue
issue-type: feature
status: planned
priority: p2
epic: 2278
github-issue: 2982
spec-path: docs/issues/open/2982-2278-review-round-tool/ISSUE.md
branch: "2982-review-round-tool"
related-pr: null
last-updated-utc: "2026-12-28 10:25"
semantic-links:
  skill-links:
    - create-issue
    - process-pr-review
    - wait-for-pr-review
    - fetch-review-threads
    - resolve-review-threads
    - open-pull-request
    - add-workspace-member
  related-artifacts:
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/process-pr-review/scripts/validate-audit-record.py
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/fetch-review-threads/SKILL.md
    - .claude/skills/resolve-review-threads/SKILL.md
    - .claude/skills/resolve-review-threads/scripts/reply-and-resolve-thread.sh
    - .claude/skills/open-pull-request/SKILL.md
    - .claude/skills/merge-pull-request/SKILL.md
    - .claude/skills/add-workspace-member/SKILL.md
    - .claude/agents/pr-review-handler.md
    - contrib/dev-tools/github/github-review-threads/Cargo.toml
    - docs/issues/open/2278-2003-strengthen-pr-review-author-self-audit/EPIC.md
    - docs/issues/open/2503-2278-author-self-audit-gate/ISSUE.md
    - docs/issues/closed/2853-container-build-jobs-limit/implementation-retrospective.md
    - docs/issues/closed/2904-2003-migrate-custom-agents-to-claude-code/ISSUE.md
    - docs/issues/closed/2949-2003-keep-reviewer-ack-after-audit-only-commits/ISSUE.md
    - docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md
    - docs/adrs/20260519000000_define_global_cli_output_contract.md
    - docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md
    - "issue #2278"
    - "issue #2003"
---

<!-- skill-link: create-issue -->

# Issue #2982 - A review-round tool that runs start, check and publish in a fixed order

**Parent EPIC:** #2278 - Strengthen PR review author self-audit and evidence generation

EPIC #2278 is itself a child of EPIC #2003 - Overhaul: Automation Tools and AI Agent Guardrails.

## Goal

One tool runs the mechanical steps of a review round in a fixed order: list every open thread, check the work before the push, then push the fixes, reply, resolve, push the audit record (D6) and confirm that no thread is left open. A wrong order then fails with a message, and the facts in the replies come from `git` and GitHub, not from typing.

## Background

The GitHub issue was filed on 2026-11-19 from session notes, without a specification. This specification was written later. Every claim below was checked on `develop` at `939c3dd79`, unless the text says it was not.

### Where the idea comes from

The retrospective of issue #2853 is `docs/issues/closed/2853-container-build-jobs-limit/implementation-retrospective.md`. It reviews pull request #2854. Its counts, taken at 13:21 UTC on 2026-11-13: 61 changed lines in the shipped change, nine reviews, eight pushes after the pull request was opened, and 31 findings. It adds that "The review continued after that time". The GitHub issue gives other numbers ("11 reviews, 32 findings and 10 pushes"). They are not in the retrospective and were not verified here; this specification uses the retrospective's numbers.

The frictions of that retrospective that this tool is about:

- Friction 2: "Acting on one event instead of the whole review." The session fixed and pushed one finding while the same review held six more, and "no step listed all open threads".
- Friction 3: "Too many pushes." Each push needs a maintainer to approve the workflow runs and moves the head under a reviewer.
- Friction 4: "Order of operations: reply before commit, log before event." Replies were posted for a commit that did not exist yet and could not cite its subject.
- Friction 6: ""FIXED" recorded without running the check." The commit-id check of `open-pull-request` was not run until the sixth round.

Its root cause section says: "What was missing is a fixed sequence of commands that makes the wrong order impossible and takes the facts from their source." Its improvement 1 proposes a `review-round` tool with `start`, `check` and `publish`. That proposal is the source of this issue.

### What exists today

- **Listing threads.** `contrib/dev-tools/github/github-review-threads` is a Rust workspace crate with a library (`src/lib.rs`) and four subcommands: `fetch`, `list`, `show` and `reply-status`. It only reads. It was delivered by orders 3 and 4 of EPIC #2278 (#2318 and #2333).
- **Replying and resolving.** Three Bash scripts in `.claude/skills/resolve-review-threads/scripts/`: `reply-to-thread.sh`, `reply-and-resolve-thread.sh` (replies, then resolves one thread, with `--dry-run`) and `resolve-all-unresolved-threads.sh`. None shows the thread before it resolves it, and none takes the reply text from `git log`.
- **The audit validator.** `.claude/skills/process-pr-review/scripts/validate-audit-record.py`, in Python.
- **The commit-id check.** A shell snippet in `.claude/skills/open-pull-request/SKILL.md`. It is text in a skill, not a command of the repository.
- **The linter.** `linter all`.
- **The workflow.** `.claude/skills/process-pr-review/SKILL.md` defines the nine steps of processing a review, including "Reply before resolving" and "Verify completion". It also says: "A row's reply URL exists only after replying: create the record, reply, then fill in the reply URLs."
- **Who runs a round, since #2904.** `.claude/agents/pr-review-handler.md` is a Claude Code agent that processes one round with `process-pr-review` and returns a report. It has the `Bash` tool, so it can run a command of the repository. The session that owns the pull request keeps the poller, the checks and the round count (`wait-for-pr-review`, section "The Review Loop").
- **The strict ACK, since #2949.** `.claude/skills/merge-pull-request/SKILL.md`, section "An ACK Names One Commit": every later commit makes an `ACK <hash>` stale, "including a commit that changes only the pull request's own audit record". So each extra push in a round costs a new ACK.
- **Reviewer-neutral review, since #3037.** No review from a named reviewer is required, "none is waited for", and an agent never requests one (`docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`). The retrospective was written before this.

### Overlap with the existing orders of EPIC #2278

The Subissues table of `docs/issues/open/2278-2003-strengthen-pr-review-author-self-audit/EPIC.md` has 12 orders, including this issue as order 12. This tool touches these:

| Order | Issue | What it owns | How this tool relates |
| ----- | ----- | ------------ | --------------------- |
| 3, 4 (DONE) | #2318, #2333 | The Rust thread tool and "all threads by default" | `start` uses that tool's data. It adds no second way to read threads. |
| 5 (TODO) | #2503 | The author self-audit gate in `process-pr-review`: what the author checks before each audit commit, reply and resolution | The gate is judgment, written as skill text. This tool only fixes the order of the mechanical steps around it. It does not replace the gate and must not contradict it. |
| 7 (TODO, no issue yet) | Port the audit validator to Rust | The validator's language and output contract | `check` calls the validator. Until order 7 lands, that is the Python script. `check` does not re-implement any validator rule. |
| 8 (TODO, no issue yet) | Extend the audit validator | New invariants | Not this tool. |
| 9 (TODO, no issue yet) | Generate finding-detail skeletons from source comments | Generated parts of the audit record | Not this tool. Improvement 2 of the retrospective ("Generate the audit record; do not write it") is closest to this order and is out of scope here. |

The GitHub issue says two related ideas "belong to #2278's existing orders": finding ids taken from the GitHub comment id (retrospective improvement 3) and no hand-typed times (improvement 4). No order in the table names either idea. The closest are order 9 and the matrix row "Generate mechanical audit fields from a source comment identifier" in `retrospective-improvement-matrix.md` of that EPIC. Which order owns each idea is therefore not verified; it is task T1. Both stay out of this issue either way.

The EPIC also sets two limits this tool must respect:

- Out of Scope: "Making an audit helper a prerequisite for the manual self-audit gate. The workflow must remain usable with direct Git and GitHub evidence while automation is unavailable." So the tool cannot be the only way to run a round (see D8).
- Out of Scope: "Building a shared guardrail runner, cache, policy engine, or CI integration". This tool is a local command an author runs. It selects none of those.

### Items that could not be verified

- The GitHub issue says "The planned reply-and-resolve helper that shows a thread before resolving it is merged into this tool." A `reply-and-resolve-thread.sh` script exists, and `github-review-threads show` prints one thread. No plan for a helper that shows a thread before resolving it was found in `docs/issues/` or in the skills. T1 asks the coordinator where that plan is recorded.
- The numbers of the GitHub issue for pull request #2854 (see above).

## Scope

### In Scope

- A command with three steps, in this order:
  - **start**: list every unresolved thread and every review-body finding of the pull request, and write a work list. Report a review of the head commit that is still pending (see D3).
  - **check**: run the linter, the commit-id check and the audit validator, and fail when a work-list item has no commit and no recorded decision.
  - **publish**: push the fixes, post one reply per thread from a template that takes the commit subject from `git log` (or, for an item decided with no fix commit, the no-fix reply form of D5), resolve the threads, push the audit commit that the author makes with the reply URLs (D6), and confirm that no actionable thread is left unresolved.
- Replying and resolving a thread in the tool, with the thread shown first, in place of the Bash scripts (see D2).
- The skill text that tells an author and the `pr-review-handler` agent to use the tool.
- Tests of each step against fixtures, with no call to GitHub.

### Out of Scope

- Writing commits. The author commits, signed with GPG, as `AGENTS.md` requires. The tool never commits and never amends.
- Deciding a disposition, writing a fix or writing the reason of a reply. Those stay with the author and the self-audit gate (order 5).
- Generating the audit record (retrospective improvement 2; closest to order 9).
- Finding ids taken from the GitHub comment id, and removing hand-typed times from specifications (retrospective improvements 3 and 4).
- Porting or extending the audit validator (orders 7 and 8).
- Waiting for reviews or checks. `wait-for-pr-review` and `watch-pull-request-checks` own that.
- Requesting a review, posting an ACK, merging, approving workflow runs.
- Reporting whether a failed check also fails on the base branch (retrospective improvement 10). See D9.
- Editing the Subissues table of EPIC #2278. The EPIC coordinator adds the row for this issue.

## Open Decisions

D6 is decided (Option B), and the EPIC settles D1. The others are open, each with a recommendation for the maintainer.

### D1: Language

The EPIC records a language decision (2026-09-23): "developer tools this EPIC creates or touches are Rust workspace crates under `contrib/dev-tools/`, invoked with `cargo run --package`". `AGENTS.md`, Engineering Policy 3, prefers Rust when logic is "non-trivial, stateful, safety-critical, or worth testing independently".

This is not a decision for the maintainer: the EPIC decision settles the language. The tool is a Rust workspace crate under `contrib/dev-tools/`, and order 12 of the EPIC table says so. The tool changes GitHub state and keeps a work list, so it also meets the threshold of Policy 3. Only the shape and the placement of the crate (D2) are open. T2 records D1 as already decided.

### D2: Shape and crate placement

- **Option A: new subcommands in `github-review-threads`** (`start`, `check`, `publish`, or `round start` and so on). One crate, no new workspace member. The crate then stops being read-only.
- **Option B: a new crate `review-round` under `contrib/dev-tools/github/`** that uses `github-review-threads` as a library. The read-only tool stays read-only; the tool that writes is separate.
- **Option C: a tool inside a skill folder**, like `.claude/skills/wait-for-pr-review/tool`.

Recommendation: Option B. A reader can then tell from the command name whether it can change GitHub.

Whatever the choice, a new crate follows the rules for a new workspace member. They are recorded in `.claude/skills/add-workspace-member/SKILL.md` (section "Required Review") and decided in `docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md`:

- The crate path is added to `[workspace].members` in the root `Cargo.toml`.
- "AI-harness tools are members but **not** default members": it is not added to `default-members`.
- `.dockerignore` is a default-deny allow-list, and a crate outside `packages/`, `console/`, `src/` and `tests/` "needs its own `!/path/to/crate/` line in the interim AI-harness block".

The draft `docs/issues/drafts/2003-separate-ai-harness-cargo-workspace/ISSUE.md` plans to move the AI-harness crates to their own workspace. If it lands first, the new crate goes there and the two list entries are not needed.

### D3: What "a review of the head commit is pending" means, and what `start` does then

The retrospective says `start` "refuses to run while a requested reviewer's review is still pending for the current head". Since #3037 an agent requests no review and no review is waited for.

- **Option A: `start` reports and continues.** It lists each review a maintainer requested (the `review_requested` timeline event) that has no review of the head commit yet, as a warning in its result.
- **Option B: `start` refuses**, with an option to continue anyway.
- **Option C: no such test.**

Recommendation: Option A. A refusal would wait for a named reviewer, which the ADR removed. Issue #2977 decides how long such a review counts as pending (60 minutes); this tool uses the same rule and does not define its own.

### D4: How `check` runs the three checks

- The linter and the validator are commands; `check` runs them and reports each exit code.
- The commit-id check is a shell snippet in the `open-pull-request` skill. **Option A:** implement it in the tool and make the skill point to the tool, so there is one source. **Option B:** leave it in the skill and have `check` only remind the author.

Recommendation: Option A. `check` calls `validate-audit-record.py` as it is today and switches to the Rust validator when order 7 delivers it. This issue does not wait for order 7.

### D5: The work list and the reply template

The author must tell the tool, for each item, what was decided and which commit fixes it. The format of that file, and the template of a reply, are not designed yet.

Recommendation: decide both in a short design note in this specification's folder before any code (task T3). The fixed points: one entry per thread or review-body finding, keyed by the GitHub id; the author writes the disposition and the reason; the tool fills the commit subject from `git log` and refuses a commit that is not on the branch. An item with a recorded decision and no fix commit also gets a reply, and that reply cites no commit subject. For a duplicate, superseded or no-change thread it is the exact reply that `process-pr-review`, step 7, prescribes: `Superseded by <FindingId>: <reason>.`, with `Disposition=NO_ACTION` and `Thread state=SUPERSEDED`. The design note says which reply form each other no-fix disposition uses, and adds none that `process-pr-review` does not allow. The reply must still satisfy `process-pr-review`, step 7 ("Reply before resolving").

### D6: One push, and the reply URLs of the audit record

`process-pr-review` says a row's reply URL exists only after the reply. So today a round has a push of the fixes, then the replies, then a commit that records the reply URLs, then a second push. Since #2949 that second push makes an ACK stale.

- **Option A: `publish` pushes once, and the reply URLs go into the audit record with the next round's commit**, or with a last audit-only commit when there is no next round.
- **Option B: `publish` pushes twice** (fixes, then the audit commit with the URLs) and says so.
- **Option C: leave the order to order 9**, which generates those fields, and let `publish` only print the URLs.

Option B needs a hand-over that the other options do not need. The audit commit holds the reply URLs, the URLs exist only after `publish` posted the replies, and the tool never commits (Out of Scope). So the author must make that commit in the middle of `publish`. D6 selects Option B, so this applies. The design note (T3) defines the exact commands and messages, within these limits:

- `publish` stops after the first push and the replies. It resolves the threads before the audit commit, as step 9 of `process-pr-review` says. It prints the reply URL of each thread and says that the author must record them in the audit record and commit.
- The author records the URLs and creates the audit commit, signed. The design note says how the tool knows that this commit belongs to the round, for example by the work list of `start`.
- The second push is a push like the first: `publish` does not make it when `check` did not pass on the current `HEAD` (Design and Ownership Review). So the author runs `check` again on the `HEAD` that has the audit commit, and then lets `publish` finish.
- When the audit commit is missing, `publish` makes no second push, says that the round is not finished and names the missing commit. It posts no reply twice (AC8).

Decision: **Option B**, two pushes. The maintainer decided it on 2026-12-16 in the session chat of issue #3312. The rule is in `process-pr-review`, step 9: after the replies of a round and the resolution of its threads, the audit record is committed with the reply URLs and pushed at once, also when that push holds nothing else. T2 does not ask this question again.

### D7: How the tool is allowed to change GitHub

The tool pushes, posts replies and resolves threads. The poller, by contrast, only reads.

Recommendation: `publish` has a `--dry-run` that prints every action and changes nothing; it takes the GitHub CLI command and the push command as options, like `--gh-command` of the poller, and never puts a stand-in named `gh` on `PATH`; it reads `viewerCanResolve` before resolving, as `resolve-review-threads` requires; it stops at the first failed action and reports what was already done, so a second run does not post a reply twice.

### D8: Required or optional

The goal says the steps "cannot be skipped". The EPIC says an audit helper must not become a prerequisite of the manual gate.

Recommendation: the skills name the tool as the default way to run a round and keep the manual steps as the documented fallback. The tool makes the wrong order fail when it is used; it does not make the manual path forbidden.

### D9: A base-branch report in `start`

Retrospective improvement 10 asks `start` to say whether a failed job also fails on the base branch at the merge base.

Recommendation: not in this issue. It is about checks, not about a review round, and it belongs with the check-waiting skills.

## Architectural Decisions

- Related ADRs:
  - `docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md` (workspace members, `default-members`, `.dockerignore`).
  - `docs/adrs/20260519000000_define_global_cli_output_contract.md` (the output contract the new command follows; the existing thread tool uses `stdout-result-data`).
  - `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md` (limits D3).
- ADRs to create: None known. D6 is a change of the `process-pr-review` contract, which #3312 made in step 9 and recorded in EPIC #2003, so T2 has no ADR to decide for it.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand.

## Design and Ownership Review

The tool starts child processes (`git`, the GitHub CLI command, the linter, the validator) and changes remote state, so this section applies. The details follow D2 to D7 and are completed in the design note of T3. The fixed points:

- **Interface and responsibility.** Three steps, each one command with one JSON result. The tool owns the order and the copied facts. The author owns the commits, the dispositions and the reasons.
- **Normal and failure invariants.** `start` and `check` change nothing outside the work list and their own output files. `publish` never resolves a thread that has no reply, never replies for a commit that is not on the pushed branch, and never pushes when `check` did not pass on the current `HEAD`. After a failure it reports each action already done.
- **Deadline.** Every child process has a time bound, and a signal stops the tool and the child in flight. The bound and its default are set in T3.
- **Checkpoint.** A design review after the first passing vertical slice (task T6).

## Bug-Fix Process

Not applicable. This is a new tool.

## Regression Test Strategy

Not applicable. Each step gets unit tests against fixtures and a fake of the GitHub and `git` boundaries.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Classification: `feature`, because it adds a command that does not exist.

Strategy: progressive, with a design note first, because the open decisions change the shape of the tool. `start` is the first vertical slice; `check` and `publish` follow. The steps can be delivered in more than one pull request if the maintainer prefers; the EPIC's rule is one pull request per subissue, so splitting is decided at T2.

| ID  | Status | Task                                                | Notes / Expected Output                                                                                                                                                                                                 |
| --- | ------ | --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | TODO   | Confirm the unverified items                        | Recorded in this specification: where the "planned reply-and-resolve helper" is recorded; which #2278 order owns finding ids and hand-typed times; the final counts of pull request #2854. Re-read the state after #2503 if it merged. |
| T2  | TODO   | Record the maintainer's decisions D1 to D9          | This specification states each decision, and whether the work is one pull request or several. Depends on T1.                                                                                                            |
| T3  | TODO   | Write the design note                               | `design-note.md` in this folder: the work-list format, the reply template, each step's result and exit codes, the time bounds, the fake boundaries for tests. Reviewed by the maintainer. Depends on T2.                |
| T4  | TODO   | Add the crate or the subcommands                    | The skeleton builds; for a new crate: `members` entry, not in `default-members`, its `.dockerignore` line; the `add-workspace-member` checks pass. Depends on T3.                                                       |
| T5  | TODO   | Implement `start`                                   | Lists every unresolved thread and review-body finding, writes the work list, reports pending requested reviews as D3 decides. Unit tests with fixtures.                                                                 |
| T6  | TODO   | Design review of the first vertical slice           | T4 and T5 compared with the Design and Ownership Review and the design note; one progress-log line, or changes made before T7.                                                                                          |
| T7  | TODO   | Implement `check`                                   | Runs the linter, the commit-id check and the validator as D4 decides; fails on a work-list item with no commit and no decision; unit tests for each failure.                                                            |
| T8  | TODO   | Implement `publish`                                 | Two pushes (D6), the fixes and then the audit commit, replies from the template, resolution, final count of unresolved threads; `--dry-run`; refusal cases of the invariants above; unit tests against the fakes. |
| T9  | TODO   | Compare with the existing scripts and skills        | Each of the three Bash scripts and the commit-id snippet is either replaced by the tool and removed, or kept with a recorded reason. No rule is stated twice.                                                            |
| T10 | TODO   | Update the skills and the agent                     | `process-pr-review`, `resolve-review-threads`, `wait-for-pr-review`, `open-pull-request` and `pr-review-handler` name the tool as D8 decides; new skill versions. Depends on T9.                                        |
| T11 | TODO   | Record the verification                             | M1 to M5 in `manual-verification-evidence.md`; acceptance criteria reviewed; completion review recorded.                                                                                                                |

## Commit Points

| Task | Coherent change set                                    | Commit policy                                                 |
| ---- | ------------------------------------------------------ | ------------------------------------------------------------- |
| T1   | Confirmed facts in this specification                  | Commit with T2.                                               |
| T2   | The decisions in this specification                    | Commit after the maintainer's answer.                         |
| T3   | The design note                                        | Commit after the maintainer's review.                         |
| T4   | The skeleton, `Cargo.toml` and `.dockerignore` entries | Commit after `cargo metadata` and the member checks pass.     |
| T5   | `start` and its tests                                  | Commit after focused validation and the test-design review.   |
| T6   | Changes the design review asks for, if any             | No commit when the review asks for nothing; log the result.   |
| T7   | `check` and its tests                                  | Commit after focused validation and the test-design review.   |
| T8   | `publish` and its tests                                | Commit after focused validation and the test-design review.   |
| T9   | Removed scripts and snippet, one commit per skill      | Commit after `linter all`.                                    |
| T10  | Skill and agent text, one commit per file              | Commit after `linter all` and the skill-layout checks.        |
| T11  | The evidence file and the state of this specification  | Commit after the acceptance criteria review.                  |

For the tasks that add tests, use the `write-unit-test` skill and do the design review of each test increment before the commit, as `docs/templates/ISSUE.md` describes. Use a Conventional Commit message with a narrow scope and sign every commit with GPG.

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
- 2026-12-25 20:01 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - Recorded the maintainer's decision for D6: Option B, two pushes (2026-12-16, in the session chat of issue #3312). The other decisions stay open.
- 2026-12-28 10:25 UTC - AI assistant (Claude Code, Claude Opus 5.6, issue #3312 session) - After da2ce7's review 6514332254 of #3373, the Goal, the Scope, the ADR note, T8, AC4, AC5 and M1 follow Option B of D6, and the threads are resolved before the audit commit. The introduction of Open Decisions says that the EPIC settles D1.

## Acceptance Criteria

- [ ] AC1: This specification records the maintainer's decision for each of D1 to D9, and the design note exists and was reviewed.
- [ ] AC2: `start` lists every unresolved thread of the pull request, including threads on earlier commits, and every review-body finding of a review that the work list does not cover yet.
- [ ] AC3: `check` exits non-zero, and names the cause, when the linter fails, when a changed file cites a commit id of the branch, when the audit validator fails, or when a work-list item has neither a commit nor a recorded decision.
- [ ] AC4: `publish` refuses to act when `check` has not passed on the current `HEAD`. This also holds for the second push (D6): `check` must have passed on the `HEAD` that has the audit commit.
- [ ] AC5: `publish` pushes at most twice (D6). It makes the second push only after the author created the audit commit; when that commit is missing, it makes no second push and reports that the round is not finished. Every reply it posts for an item with a fix commit cites the subject of a commit that is on the pushed branch. Every reply it posts for an item with a recorded decision and no fix commit uses the no-fix reply form of D5 and cites no commit.
- [ ] AC6: `publish` resolves no thread without a reply, resolves no thread the identity cannot resolve, and ends with the count of unresolved actionable threads.
- [ ] AC7: `publish --dry-run` changes nothing on GitHub and on the remote branch.
- [ ] AC8: A second `publish` after a failure in the middle posts no reply twice.
- [ ] AC9: A new crate is a workspace member, is not in `default-members`, and has its `.dockerignore` line; the container build still resolves the workspace.
- [ ] AC10: The skills keep a documented manual path, and no rule about the round is stated in two places.
- [ ] `linter all` exits with code `0`
- [ ] Relevant tests pass
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- `cargo test -p <the crate decided in D2>` (record the Rust toolchain that ran it)
- `cargo machete`
- `cargo metadata --no-deps --format-version 1` and the checks of the `add-workspace-member` skill, when a crate is added
- `cargo run --quiet --package frontmatter-validator --bin frontmatter-validator -- --skill-layout` and `-- --skill-descriptions` (skill files change)
- The pre-commit and pre-push hooks of the repository

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

The command name `review-round` below is a placeholder until D2 is decided.

| ID  | Scenario                              | Human-oriented command/steps                                                                                                                                              | Expected Result                                                                                         | Status | Evidence                                     |
| --- | ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | A real round, start to publish        | On the implementation pull request of this issue, after a review with at least two threads: run `review-round start`, fix and commit, run `check`, then `publish`. When `publish` stops after the replies, record the reply URLs in the audit record, commit, run `check` again and let `publish` finish (D6). | Two pushes (D6), the second with only the audit commit; one reply per thread: a fixed thread cites a commit subject, a thread decided with no fix commit has the no-fix reply of D5; all threads resolved; final count zero. Also: `publish` stopped after the replies and printed the reply URLs, and it made the second push only after `check` passed on the `HEAD` with the audit commit. If the audit commit is missing, `publish` makes no second push and says so, and M1 is not `DONE`. | TODO   | `manual-verification-evidence.md` section V1 |
| M2  | The wrong order fails                 | Run `review-round publish` right after `start`, before any commit and before `check`.                                                                                     | A refusal that names the missing step; nothing pushed, nothing posted.                                  | TODO   | `manual-verification-evidence.md` section V2 |
| M3  | A branch commit id is caught          | Cite an abbreviated commit id of the branch in a changed Markdown file, commit, run `review-round check`.                                                                  | Non-zero exit that names the id and the file.                                                           | TODO   | `manual-verification-evidence.md` section V3 |
| M4  | Dry run                               | Run `review-round publish --dry-run` on a prepared round, then `git ls-remote` for the branch and `github-review-threads fetch` for the pull request.                      | The planned actions are printed; the remote head and the threads are unchanged.                         | TODO   | `manual-verification-evidence.md` section V4 |
| M5  | The agent uses it                     | Start `pr-review-handler` on a review event of a real pull request and read its report.                                                                                    | The report shows the three steps run in order, and its counts match GitHub.                             | TODO   | `manual-verification-evidence.md` section V5 |

Notes:

- Run the commands as the contributor account, with the GitHub CLI command and the push command that account uses; record both with each result.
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
| AC9   | TODO                   |          |
| AC10  | TODO                   |          |

## Risks and Trade-offs

- **A tool that writes to GitHub with the contributor's account.** A bug can post wrong replies or resolve threads that are not fixed. Mitigation: `--dry-run`, the refusal invariants, the `viewerCanResolve` test, and M4.
- **Overlap with order 5 (#2503).** Both change `process-pr-review`. Mitigation: T1 re-reads the gate, and this tool does not state any rule of the gate.
- **Overlap with orders 7 and 9.** The validator may move to Rust, and generated audit fields may change what `publish` has to write. Mitigation: `check` calls the validator as a command; D6 names order 9.
- **Template replies can read as empty.** A reply built from a template may say less than a reviewer needs. Mitigation: the author writes the reason; the template only adds the copied facts (D5).
- **The agent may bypass the tool.** The retrospective's own lesson is that written rules were broken. Mitigation: D8 keeps the manual path, but `pr-review-handler` is told to use the tool, and M5 checks its report.
- **Effort.** This is a large issue: a new command with three steps, fakes for two boundaries, and changes in five skills or agents.
- **A round with fixes needs two pushes** (D6): the second one holds the audit record with the reply URLs, and makes an `ACK` on the first one stale.
- **Assumption:** `github-review-threads` can be used as a library by another crate. It has a `src/lib.rs`; T3 confirms that its public interface is enough.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: `Not yet assessed`
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a JSON reply file in the `agent-replies/` folder of the specification, named `<agent>-<subject>-r<round>.json` and validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Parent EPIC: #2278 (child of #2003)
- Related issues: #2853 (the retrospective), #2503 (self-audit gate, order 5), #2318 and #2333 (the thread tool), #2904 (`pr-review-handler`), #2949 (an ACK names one commit), #3037 (reviewer-neutral review), #2977 (deadline for a requested review)
- Related PRs: #2854 (the review the retrospective is about)
- Related ADRs: `docs/adrs/20260929183441_build_container_from_positive_lists_with_external_only_dependency_cache.md`, `docs/adrs/20260519000000_define_global_cli_output_contract.md`, `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`

---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 3137
spec-path: docs/issues/closed/3137-do-not-block-on-workflow-run-approval/ISSUE.md
branch: "3137-do-not-block-on-workflow-run-approval"
related-pr: 3298
last-updated-utc: "2026-12-22 21:08"
semantic-links:
  skill-links:
    - create-issue
    - wait-for-pr-review
    - watch-pull-request-checks
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/wait-for-pr-review/SKILL.md
    - .claude/skills/watch-pull-request-checks/SKILL.md
    - docs/issues/closed/3037-2003-reviewer-neutral-pr-review/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3137 - Skills: do not block on workflow run approval for fork pull requests

## Goal

When the workflow runs of a fork pull request wait for a maintainer's approval, a contributor's agent keeps waiting for the checks and the reviews. It tells the contributor once per head commit which commit waits, and it never stops its work with a question about it.

## Background

GitHub can hold the workflow runs of a pull request from a fork at `conclusion: action_required` until a maintainer approves them. The author of the pull request cannot approve them. Two skills tell the agent what to do then, and both say to ask and wait (text at `develop` `9d584e7b1`):

- `.claude/skills/watch-pull-request-checks/SKILL.md`, section "When Checks Never Start" (lines 139-141): "Ask a maintainer to use "Approve and run workflows" on the pull request, say which head commit is waiting, and watch the checks again once they approve."
- The same skill, section "Review-Service Check Runs" (lines 107-108): "When the runs wait for approval, ask for it as "When Checks Never Start" says and run the loop again once they start."
- `.claude/skills/wait-for-pr-review/SKILL.md`, section "Watching the Checks", item 2 (lines 234-236): "Ask for it and wait; this is not a failure and does not count toward the check limit."

An agent that follows this text stops on a question to the person it works for. In an agent harness with a desktop interface the question blocks the session until someone answers it. The answer changes nothing: the agent cannot approve the runs, the maintainer sees the waiting runs on the pull request anyway, and the maintainer may approve them at any time, by hand or with automation. While the agent is stopped, it also does not process a review that arrives.

The wait loop of `watch-pull-request-checks` has the same shape as the text. Since issue #3037 the loop ends as soon as the runs of the head commit say `action_required` (lines 95-98), so that it does not wait without end and without a word. The text then tells the agent to run the loop again "once they start", but the agent has no way to learn that the runs started except by asking or by looking again. A loop that is started again while the runs still wait ends at once. So a change of the prose alone would leave the agent with a loop it cannot keep running.

No other skill, agent definition or guide tells an agent to ask for the approval. `AGENTS.md` lists the cases where an agent asks the contributor (round limit, check limit, "or the skill says to"), and `.claude/agents/orchestrator.md` says the agent never approves workflow runs; both stay true and need no change.

Issue #3137 was opened on 2026-12-02 without a specification. The maintainer decided to keep the issue and to write and review this specification for it.

## Scope

### In Scope

- `.claude/skills/watch-pull-request-checks/SKILL.md`: the last paragraph of "When Checks Never Start", the wait loop and its two paragraphs in "Review-Service Check Runs", and the skill's `metadata.version`.
- `.claude/skills/wait-for-pr-review/SKILL.md`: item 2 of "Watching the Checks", and the skill's `metadata.version`.
- The body of issue #3137, replaced with a body made from this specification after the maintainer approves the new body.

### Out of Scope

- Workflows, repository settings and the approval policy for fork pull requests.
- The `wait-for-pr-review` poller (Rust). It reports reviewer events and does not watch checks.
- A comment on the pull request that asks for the approval. The waiting runs are already visible there, and a comment per head commit is noise.
- Any way to get around the approval. An empty commit and a re-run stay forbidden, as today.
- The tools a maintainer uses to approve runs, the account an agent uses, and how long a maintainer's automation takes. The skills name the contributor and the maintainer roles only.

## Decisions

1. **The agent states, it does not ask.** The note about a waiting head commit goes to the contributor the agent works for, as a plain statement that asks for no answer and offers no choice. The skills already use "the contributor" for that person. A contributor who is not a maintainer can pass the note on.
2. **One note per head commit.** A new push can need a new approval, so a new head commit can get a new note. The same head commit never gets a second one.
3. **Time for a maintainer's automation, without a number in the prose.** The prose says "a few minutes". The loop needs a number, so it takes it from a variable the contributor sets (`grace`, counted in passes of the loop), with a comment that says what it is for. See the first resolved question below.
4. **The loop still ends to let the agent write the note, once per head commit.** In a harness that tells the agent when a background command exits, the exit is what makes the agent write the note. The agent then starts the loop again with that head commit named in a variable (`noted`), and the loop no longer ends for the approval of that commit: it waits until the workflow checks finish, a new head commit waits past the grace time, the pull request is closed or merged, or a `gh` call fails.
5. **Unchanged rules stay in the text.** Waiting for approval is not a failure, does not count toward the check limit, and is never worked around with an empty commit or a re-run. Batching fixes into one push stays recommended.
6. **Both skills get a new minor version** (`watch-pull-request-checks` 1.1 to 1.2, `wait-for-pr-review` 1.5 to 1.6), because the behavior they describe changes.

## Proposed Text

The implementation may adjust wording and wrapping to fit each file. The meaning below is what the review approves.

### `watch-pull-request-checks`, "When Checks Never Start", last paragraph

> Do not push an empty commit or re-run jobs to get around it. A maintainer approves the runs with "Approve and run workflows" on the pull request; you cannot. Do not stop for it, and do not ask a question that blocks your work: keep waiting for the checks, and for reviews when you run the review loop. Some maintainers approve runs with their own automation, so give it a few minutes first. If the runs of a head commit still wait after that, tell the contributor once for that head commit, in a plain statement that asks for no answer, which commit waits, and go on waiting. Every new push can need a new approval, so batch fixes into one push where possible.

### `watch-pull-request-checks`, the wait loop

The sentence that introduces the loop says when it ends: when at least one workflow check exists and none is pending, or when the runs of a head commit that you have not told the contributor about still wait for approval after the grace time, or when the pull request is closed or merged, or when a `gh` call fails.

The loop gets two variables before `while`, its approval test changes, and it reads the state of the pull request with the head. The rest of the loop stays as it is. (The state test was added at review, see the progress log.)

```sh
noted=""   # the head commit you already told the contributor about, if any
grace=<N>  # passes to wait before telling: time for a maintainer's own automation
seen_head=""; seen=0
```

```sh
  view=$(gh pr view <PR> --repo torrust/torrust-tracker --json headRefOid,state \
    --jq '"\(.headRefOid) \(.state)"') \
    || { echo "gh pr view failed; see its error above" >&2; break; }
  head=${view% *}; state=${view#* }
```

and, after the line that ends the loop when the checks finished:

```sh
  [ "$state" = OPEN ] || { echo "the pull request is $state"; break; }
```

```sh
  if [ "$waiting" = true ] && [ "$head" != "$noted" ]; then
    [ "$head" = "$seen_head" ] || { seen_head=$head; seen=0; }
    seen=$((seen + 1))
    [ "$seen" -gt "$grace" ] \
      && { echo "workflow runs of $head wait for a maintainer's approval"; break; }
  fi
```

The paragraph after the loop replaces "When the runs wait for approval, ask for it as "When Checks Never Start" says and run the loop again once they start." with:

> When the loop ends because the runs wait for approval, tell the contributor as "When Checks Never Start" says, set `noted` to that head commit and run the loop again at once: it then keeps waiting for that commit until its checks finish.

### `wait-for-pr-review`, "Watching the Checks", item 2

The item keeps its number, 2:

> If no check starts and the runs say `action_required`, a maintainer has to approve them; the author cannot (see "When Checks Never Start" in that skill). Do not stop the loop for it and do not ask: keep the check wait and the poller running, and tell the contributor once per head commit, after a few minutes, which commit waits. This is not a failure and does not count toward the check limit.

## Questions Resolved at Review

The maintainer approved the draft on 2026-12-02 with the recommendation of each question, so these are decisions too:

1. **The grace value in the loop is a placeholder** (`grace=<N>`), like `<PR>` and `<branch>`, and the prose says "a few". The skill names no length, because the right one depends on the maintainer's setup. The alternative, a default number in the snippet, was not taken.
2. **The loop change is in scope.** The issue body first said "documentation of the skills only; no workflow or script change". The loop is a snippet inside the skill, not a script of the repository, so it counts as documentation of the skill. Without the change the agent cannot keep waiting (see Background).
3. **The issue type is `task`.** The present text is correct for a person who contributes by hand, and the change adds what an agent does instead of asking. The bug sections below do not apply.

## Architectural Decisions

- Related ADRs: `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md` (the review loop these skills describe; not changed).
- ADRs to create: None known.

During implementation, stop and create an ADR when a decision affects project architecture or design patterns, selects an approach among meaningful alternatives, or has consequences future contributors need to understand.

## Design and Ownership Review

Not applicable. The change is skill text and a shell snippet inside a skill; it adds no process, fixture or resource with a lifetime.

## Bug-Fix Process

Not applicable. The issue is a task (see Questions Resolved at Review).

## Regression Test Strategy

Not applicable. The issue is a task (see Questions Resolved at Review).

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

Strategy: progressive, in one implementation pull request. The two skills depend on each other only through one link, and the change is small, so there is nothing to run in parallel and nothing unclear enough for a spike.

| ID  | Status | Task                                               | Notes / Expected Output                                                                                                                                        |
| --- | ------ | -------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Change the wait loop of `watch-pull-request-checks` | The loop has `noted` and `grace`, ends for approval once per head commit after the grace time, and its two paragraphs say so. Verified by M1 and M2.           |
| T2  | DONE   | Reword "When Checks Never Start"                   | The paragraph carries the proposed text; no sentence tells the agent to ask. Version 1.2. Depends on T1 (the paragraph and the loop refer to each other).      |
| T3  | DONE   | Reword item 2 of "Watching the Checks"             | `wait-for-pr-review` item 2 carries the proposed text. Version 1.6. Depends on T2 (it links the section).                                                       |
| T4  | DONE        | Record the verification                            | `manual-verification-evidence.md` holds M1 to M4 with commands and output; evidence recorded for each acceptance criterion; completion review recorded. Depends on T1 to T3.      |

## Commit Points

| Task | Coherent change set                                                  | Commit policy                                        |
| ---- | -------------------------------------------------------------------- | ---------------------------------------------------- |
| T1   | The loop and its two paragraphs in `watch-pull-request-checks`       | Commit after M2 passes on the changed loop.          |
| T2   | "When Checks Never Start" and the version of the skill               | Commit after `linter all` and the maintainer's read. |
| T3   | Item 2 of "Watching the Checks" and the version of the skill         | Commit after `linter all` and the maintainer's read. |
| T4   | The evidence file, the disposable script and the specification state | Commit after the acceptance criteria review.         |

Use a Conventional Commit message with the narrow affected scope, for example `docs(watch-pull-request-checks): [#3137] ...`, and sign every commit with GPG. No task adds or changes a test.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/drafts/do-not-block-on-workflow-run-approval/ISSUE.md`, then moved to `docs/issues/open/3137-do-not-block-on-workflow-run-approval/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer
- [x] GitHub issue created and issue number added to this spec (the issue existed before the specification)
- [x] Body of issue #3137 replaced with the body made from the approved specification
- [x] (Optional, recommended for complex issues) Spec-only PR merged into `develop` before implementation
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Manual verification scenarios executed and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for material discoveries, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [ ] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/` when reviewers received this folder-style specification
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-02 17:11 UTC - Claude Code (Claude Fable 5.2) - Drafted the specification for the existing issue #3137 from `develop` `9d584e7b1`; found that the wait loop ends on `action_required`, so the loop is in scope - this file
- 2026-12-02 17:20 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft in the session, with the recommendation of each open question; the questions are recorded as resolved - section Questions Resolved at Review
- 2026-12-02 17:39 UTC - Claude Code (Claude Fable 5.2) - The maintainer replaced the body of issue #3137 with the body made from the approved specification - https://github.com/torrust/torrust-tracker/issues/3137
- 2026-12-02 17:41 UTC - Claude Code (Claude Fable 5.2) - The maintainer chose a specification-only pull request first; branch renamed to `3137-do-not-block-on-workflow-run-approval-spec` and the specification moved to `docs/issues/open/` - this file
- 2026-12-02 18:46 UTC - Claude Code (Claude Fable 5.2) - Opened the specification-only pull request #3141. GitHub created no workflow run at all for its first head commit in 60 minutes (no run that waits for approval either), while pull requests opened later got runs; recorded as a risk - https://github.com/torrust/torrust-tracker/pull/3141
- 2026-12-02 22:04 UTC - Claude Code (Claude Fable 5.2) - Pull request #3141 was merged. Implemented T1 to T3 on the branch `3137-do-not-block-on-workflow-run-approval`; the verification script fails on the loop of `develop` and passes on the changed loop; M2 to M4 recorded, M1 waits for the implementation pull request - `manual-verification-evidence.md`
- 2026-12-15 16:53 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the implementation in the agent session on 2026-12-15 ("Approve, open PR"), after reading the report of the changes, the three additions to the proposed text and the verification. Moved the branch to the current `develop` before the first commit; neither skill had changed there, and the verification script passes again - `manual-verification-evidence.md`
- 2026-12-15 19:04 UTC - Claude Code (Claude Fable 5.2) - Opened the implementation pull request #3298 at 17:02 UTC and ran M1 on it: the changed loop ended with `workflow checks finished` after 34 minutes and never ended for approval (normal path only). The maintainer's `ACK` came three minutes after the pull request was opened, before M1 could finish, so the M1 record was first planned for the close-out pull request; on 2026-12-15 the maintainer said in the agent session that a commit and a push are fine and that the `ACK` will be given again, so it is recorded here - https://github.com/torrust/torrust-tracker/pull/3298
- 2026-12-15 19:04 UTC - Claude Code (Claude Fable 5.2) - Completion review: the result matches the specification. No assumption was invalidated and the design did not change; the three sentences added to the proposed text are listed in the pull request and were read by the maintainer before the approval. No retrospective is needed. The acceptance verification table holds the evidence for each criterion and its status stays `TODO`, because the reviewer verifies the criteria, not the author - section Acceptance Verification
- 2026-12-17 09:56 UTC - Claude Code (Claude Sonnet 5.5) - First review round of pull request #3298 (da2ce7, `CHANGES_REQUESTED`, on the head whose commit subject is `docs(issues): [#3137] record the run of the wait loop on the implementation pull request`): seven findings, all fixed in signed commits of the branch and recorded in `docs/pr-reviews/pr-3298-review/PR-REVIEW.md`. The Major one changed the design: the wait loop now also ends when the pull request is closed or merged, so decision 4, the proposed text, AC3 and the M2 row name that end, and the script has three more cases (V5 in the evidence file). Correction 1: the completion-review entry of 2026-12-15 19:04 UTC says the pull request lists three added sentences, and the "three sentences" are four (the review counts them: two in the paragraph after the loop, the sentence ending "at most once per head commit", and the pointer in "When Checks Never Start"); that entry stays as it was written. Correction 2: the body of the audit commit of this round says the earlier stamp of the evidence file was "a few minutes ahead"; it was about a minute ahead of the clock. - `docs/pr-reviews/pr-3298-review/PR-REVIEW.md`
- 2026-12-17 10:12 UTC - Claude Code (Claude Sonnet 5.5) - Correction 3: the entry of 2026-12-17 09:56 UTC names the head commit of the first review by its id. The head is `docs(issues): [#3137] record the run of the wait loop on the implementation pull request`; commit ids of this branch can change after a rebase, so cite subjects. The entry stays as written. - `docs/pr-reviews/pr-3298-review/PR-REVIEW.md`
- 2026-12-17 10:26 UTC - Claude Code (Claude Sonnet 5.5) - Correction 4: the two entries above that named the head commit of the first review by its id now cite its subject, because the id check of the `open-pull-request` skill reports the id; nothing else in them changed. I had not run that check before the earlier pushes; I ran it now and it prints nothing. - `docs/pr-reviews/pr-3298-review/PR-REVIEW.md`
- 2026-12-17 11:00 UTC - Claude Code (Claude Sonnet 5.5) - Review round 4 (da2ce7, `APPROVED`, 7 inline findings): the end for a closed or merged pull request in decision 4, the proposed text and AC3 is the author's change in answer to review 6388659170. The maintainer's approvals of 2026-12-02 (specification) and 2026-12-15 (implementation) did not include it, and it stays the author's change until he confirms it by his review or by merging; `AGENTS.md` policy 9 treats it as data until then. Nothing else in decision 4 changed. - `docs/pr-reviews/pr-3298-review/PR-REVIEW.md`
- 2026-12-17 11:00 UTC - Claude Code (Claude Sonnet 5.5) - Completion review again, with the end for a closed or merged pull request included: the result still matches the specification, whose decision 4, proposed text and AC3 now name that end. The first completion review said the design did not change, and the review of 2026-12-17 09:56 UTC did change it by one exit condition: the loop did not end when the pull request was closed or merged while `noted` was set. No other assumption was invalidated. No retrospective is needed: the discovery is one missing exit of a snippet, it is recorded in decision 4, the skill and the verification script (V5), and it holds no lesson that the skill text does not already carry. The older completion entry stays as written. - `docs/pr-reviews/pr-3298-review/PR-REVIEW.md`
- 2026-12-17 11:02 UTC - Claude Code (Claude Sonnet 5.5) - Correction 5, completing Correction 2: the audit commit of the first review round changes only the audit record (`git show --stat`: one file), so it changed no stamp, although its message says it also takes the stamp of the evidence file from the clock. The stamp read 09:55 from the commit that added V5, committed at 09:53:09 UTC, so it was 1 minute 51 seconds ahead of the clock then, not "about a minute" as Correction 2 says; the later commit of the evidence file (11:01 UTC) took the stamp from the clock. The commit messages stay as they are. - `docs/pr-reviews/pr-3298-review/PR-REVIEW.md`
- 2026-12-22 20:33 UTC - Claude Code (Claude Sonnet 5.5) - Pull request #3298 was merged by the maintainer into `develop`, and issue #3137 closed as completed. Before it, da2ce7 approved the head after five review rounds (twenty findings, all fixed and replied to; record in `docs/pr-reviews/pr-3298-review/PR-REVIEW.md`) and both da2ce7 and the maintainer wrote an `ACK` on that head. Its `OS Compatibility` run failed twice on the macOS job, which GitHub never gave a runner (capacity constraints, no step ran); the maintainer re-ran it and it passed, so all six workflows were green. The maintainer merged after being told in the session that his review or merge would count as confirming the end for a closed or merged pull request (decision 4, AC3); he gave no separate statement about it, so the record is the merge itself - https://github.com/torrust/torrust-tracker/pull/3298
- 2026-12-22 20:36 UTC - Claude Code (Claude Sonnet 5.5) - Archived the specification: moved the folder to `docs/issues/closed/`, set `status: done` and the new `spec-path`, ticked the acceptance criteria and the checkpoints the merged pull request settles (da2ce7's approval of the head is the reviewer's validation; the maintainer's merge closes the issue), and set the five rows of the acceptance table to `DONE`. The `agent-replies/` checkpoint stays unticked: the reviews of this work are GitHub pull request reviews, recorded in the audit record of #3298, not reply files. The commands in `manual-verification-evidence.md` keep the `docs/issues/open/` path they were run from, as history; the script is now at `docs/issues/closed/3137-do-not-block-on-workflow-run-approval/verify-approval-wait.sh`. Updated the links of issue #2976 to the new path.
- 2026-12-22 21:08 UTC - Claude Code (Claude Sonnet 5.5) - Correction 1, of the archive entry above: it says the ticks rest on "da2ce7's approval of the head", which credits one approval with more than it says. The ticks rest on three things. The behaviour of the final loop and script: da2ce7's approval at https://github.com/torrust/torrust-tracker/pull/3298#pullrequestreview-6389802706 (GitHub now shows it as dismissed); neither skill nor the script changed after it. The documentation commits after it: his later approval of the merged head, whose `ACK` says that those commits answer his comments and change neither skill nor the script, and that the changed decision 4 and AC3 remain for the maintainer to confirm. That end of the check wait for a closed or merged pull request: the maintainer's merge of #3298, as the entry of 2026-12-22 20:33 UTC says. The archive entry stays as written, and the later approval is in the message of the merge, not in the audit record of #3298, whose log ends before it. - https://github.com/torrust/torrust-tracker/pull/3341#discussion_r5023919092

## Acceptance Criteria

- [x] AC1: Neither skill tells an agent to ask a maintainer, or anyone, for the approval of workflow runs, or to wait for an answer before it goes on.
- [x] AC2: Both skills say that a maintainer approves the runs and the author cannot, that the agent keeps waiting for checks and reviews, and that it tells the contributor once per head commit, after a few minutes, which commit waits.
- [x] AC3: The wait loop does not end for approval before the grace time, ends for it at most once per head commit, and, started again with `noted` set to that commit, waits until the workflow checks finish or the pull request is closed or merged.
- [x] AC4: The text still says that waiting for approval is not a failure, does not count toward the check limit, and is not worked around with an empty commit or a re-run.
- [x] AC5: The changed text names only the contributor and the maintainer roles: no tool, account or length of time that belongs to one maintainer's setup.
- [x] `linter all` exits with code `0`
- [x] Relevant tests pass (none change; the change touches no Rust code)
- [x] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [x] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `linter all`
- The pre-commit and pre-push hooks of the repository
- No test changes: the change is Markdown and a shell snippet inside Markdown

### Manual Verification Scenarios

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                                    | Human-oriented command/steps                                                                                                                                                                             | Expected Result                                                                                                                                         | Status | Evidence                                     |
| --- | ------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | The loop on a real fork pull request        | Copy the loop from the changed skill and run it on the implementation pull request of this issue, which comes from a fork, right after the push; if it ends for approval, run it again with `noted` set. | It does not end for approval before the grace time; with `noted` set it ends with `workflow checks finished` after the runs are approved and finish.     | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Every branch of the approval test           | Run the disposable script below, which drives the loop copied from the skill with fixed answers in place of the `gh` calls.                                                                              | Approval before the grace time: no exit. Still waiting after it: one exit that names the head. `noted` set: no exit for it. New head: the count restarts. Checks pending and no run waiting: no exit. Pull request closed or merged: one exit that names the state. | DONE   | `manual-verification-evidence.md` sections V2 and V5 |
| M3  | No "ask and wait" is left                   | `grep -n -i -E 'ask (for it\|a maintainer)\|once they (start\|approve)' .claude/skills/watch-pull-request-checks/SKILL.md .claude/skills/wait-for-pr-review/SKILL.md`, then read both changed sections.     | No line about run approval matches; the sections read as the proposed text.                                                                             | DONE   | `manual-verification-evidence.md` section V3 |
| M4  | The wording is generic                      | Read the changed lines of the diff for a tool name, an account name or a length of time.                                                                                                                 | None is found; only "contributor", "maintainer" and "a few minutes" appear.                                                                             | DONE   | `manual-verification-evidence.md` section V4 |

Notes:

- M1 depends on when the maintainer approves the runs. If they are approved before the grace time ends, M1 shows only the normal path, and M2 is the evidence for the approval path. Record which happened.
- Record the shell and the `gh` version with each command result.
- Create `manual-verification-evidence.md` from `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` when executing these scenarios.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding.

### Disposable Verification Scripts

- Path: `verify-approval-wait.sh` in this specification's folder. It defines a shell function that answers in place of the three `gh` calls of the loop, inside the script's own shell (nothing is put on `PATH`), shortens the sleep, and runs the loop text copied from the skill through the eight cases of M2.
- Why temporary automation and not a maintained Rust test: the loop is a snippet in a skill, not code the repository builds or ships, so there is no crate to hold a test for it. Its approval path cannot be produced on demand on GitHub, because it depends on when a maintainer approves.
- Owner: the session that implements this issue keeps the script with the specification as evidence; it is archived with the folder when the issue closes.
- Language: POSIX shell, the language of the snippet under test.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | Evidence V3: the search finds no text that tells an agent to ask for the approval; the three changed passages say not to ask. |
| AC2   | DONE                   | "When Checks Never Start" of `watch-pull-request-checks` and item 2 of "Watching the Checks" of `wait-for-pr-review`, read in evidence V3 and, with the words "the author cannot" and "after a few minutes", in V5. |
| AC3   | DONE                   | Evidence V2: five cases on the loop text of the skill, and V5: eight cases, the end for a closed or merged pull request among them; V1 for the normal path on pull request #3298. |
| AC4   | DONE                   | "When Checks Never Start" keeps "It is not a failure" and the ban on an empty commit or a re-run; item 2 keeps "not a failure and does not count toward the check limit" (evidence V3). |
| AC5   | DONE                   | Evidence V4: the added lines name the contributor, a maintainer and "a few minutes"; one sentence gives the pace of the loop itself. |

## Risks and Trade-offs

- **Nobody approves and the agent waits without end.** Today the agent stops and asks; after the change it waits. The note per head commit is what tells the contributor. A harness with its own time limit still applies it. Accepted: an agent that waits costs no tokens, and an agent that asks blocks a person.
- **The note is missed.** It is a plain statement in the agent's output, so a contributor who is away can miss it. The waiting runs stay visible on the pull request, which is where a maintainer looks.
- **The loop grows.** The block grows from 19 to 30 lines in a snippet agents copy, and the loop now keeps a little state (a count per head commit). `AGENTS.md` prefers Rust when logic is stateful or worth testing on its own (Engineering Policy 3). The snippet stays shell here because the change is small; a Rust tool that waits for checks would be its own issue. Mitigation: M2 runs every branch, and the lines are plain shell arithmetic.
- **A harness without exit notifications.** There the agent reads the output file when it looks; the behavior is the same, only later.
- **A head commit with no workflow run at all.** When GitHub creates no run for a head commit, there is neither a check nor a run that says `action_required`, so the loop waits without a word, before and after this change. It happened on the first head commit of pull request #3141. Left out of this issue: it is not about approval, and what an agent may do then (wait, tell the contributor, push the next real change) is its own question.
- **Assumption:** `gh run list --commit <sha> --json conclusion` keeps reporting `action_required` for runs that wait for approval, as the loop already assumes since issue #3037.

## Implementation Completion Review

After implementation, compare the result with this specification. Record invalidated assumptions, material design changes, unexpected validation findings, and reusable lessons.

- Retrospective: not needed; see the progress-log entry of 2026-12-17 11:00 UTC, which looks at the completion again with the new end of the wait loop included (the first entry, of 2026-12-15 19:04 UTC, says the design did not change).
- If needed, create `implementation-retrospective.md` from `docs/templates/IMPLEMENTATION-RETROSPECTIVE.md` in this specification's directory.
- If no retrospective is needed, add a concise progress-log entry explaining why the work had no material discovery.
- When an independent reviewer receives this folder-style specification, it writes its result as a JSON reply file in the `agent-replies/` folder of the specification, named `<agent>-<subject>-r<round>.json` and validated against `docs/schemas/agent-reply-v1.schema.json`.

## References

- Related issues: #3137, #3037 (made the wait loop end when the runs wait for approval)
- Related PRs: #3141 (specification only), #3298 (implementation)
- Related ADRs: `docs/adrs/20261124182709_review_pull_requests_without_a_mandatory_reviewer.md`

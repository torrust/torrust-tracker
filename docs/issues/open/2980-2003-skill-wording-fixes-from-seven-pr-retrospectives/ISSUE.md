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
last-updated-utc: "2026-12-30 21:30"
semantic-links:
  skill-links:
    - create-issue
    - commit-changes
    - fix-bug
    - open-pull-request
    - process-pr-review
    - review-pr
    - review-task
    - write-unit-test
  related-artifacts:
    - .claude/skills/commit-changes/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/open-pull-request/SKILL.md
    - .claude/skills/process-pr-review/SKILL.md
    - .claude/skills/review-pr/SKILL.md
    - .claude/skills/review-task/SKILL.md
    - .claude/skills/write-unit-test/SKILL.md
    - docs/skills/semantic-skill-link-convention.md
    - docs/templates/AGENT-REVIEW-REPORTS.md
    - docs/templates/EPIC.md
    - docs/templates/ISSUE.md
    - docs/templates/PR-REVIEW-TEMPLATE.md
    - docs/pr-reviews/pr-2805-review/review-retrospective.md
    - docs/pr-reviews/pr-2809-review/review-retrospective.md
    - docs/pr-reviews/pr-2810-review/review-retrospective.md
    - docs/pr-reviews/pr-2811-review/review-retrospective.md
    - docs/pr-reviews/pr-2812-review/review-retrospective.md
    - docs/pr-reviews/pr-2813-review/review-retrospective.md
    - docs/pr-reviews/pr-2815-review/review-retrospective.md
    - docs/pr-reviews/pr-3298-review/PR-REVIEW.md
    - "issue #2003"
    - "issue #2362"
    - "issue #2503"
    - "issue #2982"
    - "issue #3073"
---

<!-- skill-link: create-issue -->

# Issue #2980 - Skill wording fixes from the retrospectives of seven reviewed pull requests

**Parent EPIC:** #2003 - Overhaul: Automation Tools and AI Agent Guardrails

## Goal

Apply a small batch of wording fixes to skills and to the review-audit template. The fixes come from the review retrospectives of seven pull requests. Each fix that a later change already made is dropped.

Also settle one conflict between two rules of the repository, which a later review found: append-only logs, and no PR-branch commit id in a durable reference (item W10).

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

- Status Values: "When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), keep the disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR author resolves it" (quoted again at `7b94e011a`; the sentence was reworded after `939c3dd79`, and the gap is still there).
- Completion Rules, last rule: "Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains."

These two sentences do not contradict each other. A thread can stay open without being actionable: the author replied, the concern is settled on the current tree, and only the permission to resolve is missing. Read that way, the last rule still passes. But the template does not say what "actionable" covers, and `process-pr-review` uses the same word in its close-the-loop step and in its checklist without defining it. So W9b is a wording gap, not a conflict: an author who cannot resolve threads has to guess whether a replied `OPEN` thread counts as "unresolved actionable". A fix would be one sentence that says it does not count. In the audits on this tree, 91 rows have the thread state `OPEN`.

The same sentences are in `process-pr-review` (steps 5, 7 and 9), so a fix changes the skill and the template together.

### Extra input: append-only logs and the commit-id rule

This is item W10. It does not come from the seven retrospectives. The maintainer decided on 2026-12-30, in a working session and not in a GitHub comment, that this issue handles it. On the same day he also chose which rule gives way for an entry that is already pushed (decision D6, part 1), and then accepted the recommendations for the other four parts. Checked on `develop` at `7b94e011a`.

**Rule 1: a log is append-only.**

- `docs/templates/PR-REVIEW-TEMPLATE.md`, the footer of the Processing Log: "Append entries only, each at the end of this section, above `## Completion Rules`. If an entry was rewritten in place, restore the prior entries, then append a correction that names the rewritten content; do not rewrite the record again."
- `process-pr-review`, step 5, asks for the same repair.
- `docs/templates/ISSUE.md` and `docs/templates/EPIC.md`, Progress Log (added by #3312, item B5): "The log is append-only: never change or delete an entry. Correct a wrong entry with a new dated entry that names the one it corrects."
- `review-pr` tells reviewers to suggest an appended entry, "not a rewording of earlier entries".
- `review-task`, for a branch without the `task-reviewer` agent, says about `agent-review-reports.md`: "Preserve every earlier entry unchanged and in order".

**Rule 2: no durable reference cites a PR-branch commit by id.**

- `open-pull-request`, "Keeping the branch up to date": "no durable reference may cite a PR-branch commit by id", and "Cite the Conventional Commit subject instead". Issue specs, evidence files and review audits are named as durable references. A shell snippet checks it, "before every push that changes an issue spec, evidence file, or review audit, and before pushing after a rebase". `process-pr-review` requires the check in its Completion Checklist.
- The same skill, "Other rewrites": after a history rewrite, "Replace every old commit id in repository artifacts and the PR body with the commit's Conventional Commit subject". An audit record and a specification are repository artifacts, so this sentence already asks for an in-place edit of a log entry.

**The conflict.** A pushed log entry cites a branch commit id. To replace the id breaks rule 1. To leave it, or to restore it as the footer asks, breaks rule 2, and the check prints it before every later push. `docs/templates/AGENT-REVIEW-REPORTS.md` sees the problem ("an earlier entry cannot be edited to follow it") but says only how to avoid it.

**Where it was found.** On PR #3298 a log entry cited a branch commit id. The author first appended a correction and left the entry as written. The check reported the id (finding F10), so the author replaced it by the commit subject in the pushed entries of the audit and of the progress log of #3137, and said that append-only was kept. Finding F15 of da2ce7 (Nit, review 6389802706, [comment](https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961040468)) answered: "The two rules cannot both hold here." The author appended an entry that admits the rewrite and leaves the choice to the maintainer. The entries were not restored, and the pull request was merged in that state.

**It is not a single case.** The Processing Logs of these audits were read (a sample from a text search, not a full count):

| What the author did | Audits |
| ------------------- | ------ |
| Replaced the id in place and appended an entry that says so | #2851, #3002, #3005, #3106, #3127, #3142, #3146, #3152, #3165, #3231, #3298 |
| Left the id and appended a correction | #2828, #3148, #3221, #3235, #3267 |

The audits of #3127, #3231 and #3298 did the second first, and then changed to the first because of the rule or its check. #3127 names the review whose head it was, not the commit subject.

The audit of #3148 left its id by a decision of the maintainer. Its finding F34 raised this same conflict, and its log of 2026-12-04 records the decision: keep the correction and do not rewrite the entry, as "an explicit, recorded exception" for that record. It set no general rule.

**What the check does.** The snippet was run unchanged in a scratch clone on 2026-12-30, on a branch with one log entry that cites a commit of that branch:

| State | Output of the check |
| ----- | ------------------- |
| The log is a new file, not committed yet | Nothing: the snippet lists the files of `develop...HEAD`, so it misses a file with no commit on the branch |
| The log is committed, before the push | The id |
| A correction is appended and the id is left | The id |
| The id is replaced in place by a marker | Nothing |
| The id is left, after a rebase, in the clone that made the commit | The id: the old commit object is still in that clone |
| The id is left, after a rebase, in a fresh clone | Nothing: the id does not resolve there, and it is dead text for every reader |

Without a rebase, the id becomes an ancestor of `develop` at the merge and is valid from then on. The id that PR #3298 removed (`76989ef84`) is on `develop` today. The check is not part of the pre-commit hook, and `validate-audit-record.py` checks neither rule: for a log it checks only that the entries are in chronological order.

### Overlap with other open specifications

- **#3073** (`docs/issues/open/3073-2003-close-text-only-friction-register-rows/ISSUE.md`) was closed on 2026-12-22 and its edits are on `develop`; only its specification is still in `docs/issues/open/`. It rewrote the commit-id snippet of `open-pull-request` and the paragraph after it, where W1 and W10 add text, added a checklist item for the check to `process-pr-review`, and edited `fix-bug`, `commit-changes` and the audit template. By its plan, none of its rows makes the edits W1 to W7, W9 or W10. Nothing blocks the re-read of task T2 any more.
- **#2362** (`docs/issues/open/2362-2278-reconcile-residual-audit-contract-rules/ISSUE.md`). It decides the order of the `FIXED`/`RESOLVED` rule and the `NO_ACTION`/`SUPERSEDED` rule for a duplicate thread whose concern was fixed, and it rewrites the "For a duplicate," sentence of step 7. W7 and W9a touch the same sentence. See D5.
- **#2503** (`docs/issues/open/2503-2278-author-self-audit-gate/ISSUE.md`). The #2809 retrospective names it as the owner of an author self-audit script that would also check replies. Its specification does not plan a commit-id check on replies today. It also adds append-only gate entries to the Processing Log and guidance beside that section of the template, next to the footer that W10 edits.
- **#2982** (`docs/issues/open/2982-2278-review-round-tool/ISSUE.md`). Its decision D4 recommends moving the commit-id check into the tool, where its AC3 makes `check` exit non-zero when a changed file cites a branch commit id. So the check becomes a hard gate. Under D6 Option A that gate would refuse every push of a record that keeps an id, unless the tool gets an exception. Options B and C need nothing from it. Running the check automatically belongs to #2982, not here.
- **#3374** (`docs/issues/open/3374-2003-check-acceptance-criteria-before-archiving-a-spec/ISSUE.md`). Its T4 edits `open-pull-request`, `review-task` and `docs/templates/ISSUE.md`, about acceptance criteria. W10 edits other passages of the same files.

## Scope

### In Scope

- W1 to W7, W9 and W10, each in the form its decision gives it.
- One commit per skill, as the GitHub issue asks. The template rides with the commit of the skill that owns it. W10 is one commit of its own, because it states one rule in several files.
- A record, for each item, of the retrospective sentence and the current passage it rests on.

### Out of Scope

- W8, which is already fixed.
- Every edit that #3073 planned and made.
- Tooling: new checks in `validate-audit-record.py`, a pre-push check, an automatic run of the commit-id check or a change of its snippet (#2982 is the home for both), a resolve helper or a poller change. The seven retrospectives propose several; they are not wording fixes.
- Other proposals of the seven retrospectives that the GitHub issue does not list, for example a decision-change sweep in `fix-bug` (#2811) and "state the expected behaviour of code you remove" (#2813). Their rank in the lost list is unknown.
- Changing existing audit records. Historical records stay as they are.

## Open Decisions

The maintainer has decided D6. He has not made decisions D1 to D5. Each has options and a recommendation.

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

### D6: W10, which rule gives way in a pushed log entry

The decision has five parts, and all are decided. The maintainer chose Option B for part 1 and accepted the recommendations of parts 2 to 5 ("Accept all four"), both on 2026-12-30, in the session chat.

**1. What happens to a branch commit id in an entry that is already pushed.** Decided: Option B. The maintainer chose it on 2026-12-30, in the session chat, with the answer "Swap id for subject".

- Option A: append-only wins. The id stays, and an appended correction gives the subject. The log is never edited. But the check prints the id before every later push, so it needs a documented exception, and authors learn to ignore its output. It would also block the gate that #2982 plans. After a rebase the id is dead text.
- Option B: the id rule wins, as a narrow exception. The id is replaced in place by the commit subject, nothing else in the entry changes, and an appended entry names the entries touched. The check stays clean and the entry stays readable. But it is an exception to a rule that every new audit carries, and the edited entry itself does not show the edit: a reader needs the appended entry or the git history.
- Option C: visible redaction. The id is replaced in place by a marker, for example "(id removed, see the correction of 2026-12-30)", and an appended correction gives the subject. The check stays clean and the edit shows where it was made. But it is also an in-place edit, the entry can only be read together with the correction, and it is a third form to document. It disagrees with the "Other rewrites" sentence, which asks for the subject.

Recommendation: Option B. It is what "Other rewrites" already asks for after a history rewrite, and what eleven of the sixteen audits read did. The objection of F15 was that the text does not allow it, and stating the exception answers that. What Option B loses against Option C, the mark at the place of the edit, is covered by the appended entry and by the branch history, which the repository does not squash.

**2. When append-only starts to bind.** At the commit, or at the push. Recommendation: at the push that publishes the entry. Until then nobody else has read it, and the author may correct it in place.

**3. When the check runs.** Before each commit, or before each push as today. Recommendation: before each push, after the commit, with no change to when it runs. A run before the commit misses a log that is a new file, as the table in Background shows. With part 2, a check that runs before every push finds the id while the entry can still be edited freely, so the conflict appears mostly when the check was skipped, as on PR #3298. The new text says this reason. The check has a limit: it skips an id that does not resolve in the clone, for example an old id in a fresh clone after a rebase. A run before every push therefore does not find every id, and the separate check of unresolved references, which `open-pull-request` already asks for after its snippet, stays required. This is prevention, and it does not replace part 1: it cannot repair an entry that is already pushed, and a later history rewrite can make old entries wrong.

**4. Which logs the rule covers.** Only the Processing Log of an audit, or every append-only log of a pull request. Recommendation: every one: Processing Logs, the progress logs of issue and EPIC specifications, and the legacy `agent-review-reports.md`. The check scans every changed file, so the same conflict exists in each.

**5. Where the rule lives, and what happens to old records.** Recommendation:

- One home: `open-pull-request`, "Keeping the branch up to date", beside the commit-id rule and its check. "Other rewrites" refers to it.
- `process-pr-review` step 5, `review-pr`, `review-task`, and the audit, issue, EPIC and `agent-review-reports.md` templates keep their append-only sentence and add a pointer to the exception. They do not restate it. Three of them also say that an entry rewritten in place is restored (the audit template, `process-pr-review` step 5 and `review-pr`). A pointer beside that sentence is not enough, because the sentence still asks to bring the id back, so it is limited there: it does not apply to an id replaced under the exception, nor to an entry that was not pushed when it was changed. The sentences that forbid any change are limited in the same way, so that they agree with part 2: "never change or delete an entry" in the issue and EPIC templates, and the two sentences of `agent-review-reports.md` that forbid to modify or edit an earlier entry, hold from the push on. So does "Preserve every earlier entry unchanged" in `review-task`. In the audit footer the pointer is a plain repository path, not a relative link, because the footer is copied into a folder at another depth.
- The audit of PR #3298 stays as it is, and so do all other existing records. Under Option B its last correction already says what the rule would ask for.

Text for the home, which follows from the five parts (T12 may adjust the words, not the rule):

> A log entry is append-only once it is pushed; until then, correct it in place. Run the check below after the commit and before the push, so an id is found while the entry can still be corrected. Commit the correction and run the check again before you push: the check reads the working tree, so it prints nothing for a correction that is not committed, while the commit still holds the id. One exception applies to a pushed entry: replace a PR-branch commit id in place by the commit's Conventional Commit subject, change nothing else in the entry, and append an entry that names the entries you touched. Do not restore the id.

## Architectural Decisions

- Related ADRs: `docs/adrs/20260821172000_establish_ai_agent_context_capability_and_portability_governance.md` (repository-owned skills are the workflow authority).
- ADRs to create: `None known`.

## Design and Ownership Review

Not applicable. The work changes prose in skills and one template.

## Bug-Fix Process

Not applicable for W1 to W7: they add missing guidance.

W10 is bug work, because it corrects two instructions that cannot both be followed. T12 follows the same sequence as W9 below, with these differences: the reproduction is the scratch-clone run in Background, which T12 repeats and records in `manual-verification-evidence.md` with its commands and unedited output; the fix is the text that D6 decides; and the recheck is scenario M6.

W9 is bug work when D5 selects Option A. It corrects text that contradicts itself (W9a) or misleads (W9b), and `create-issue` and the [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill treat misleading text as a bug. T9 then follows the sequence of that skill. The artifact is the text of the template and of the skill, because no program, hook or check behaves differently:

1. Analysis: the passages quoted in Background under W9a and W9b.
2. Reproduction, the "before" evidence: on the branch before the edit, the commands that print the passages from `docs/templates/PR-REVIEW-TEMPLATE.md` and from `process-pr-review`, and the command that counts the audit rows for each reading. Commands and unedited output go into `manual-verification-evidence.md`. The reproduction was not attempted for this specification beyond the quotes and counts in Background.
3. Regression-test boundary: see the next section.
4. The fix, in both files with the same words.
5. The like-for-like recheck, the "after" evidence: the same commands on the fixed tree, with their output in the same file (scenario M5).

Under D5 Option B, #2362 owns the fix of W9 and its bug-fix process, and only the W10 part applies here.

## Regression Test Strategy

Not applicable for W1 to W7, for the same reason.

For W9 under D5 Option A, the [fix-bug](../../../../.claude/skills/fix-bug/SKILL.md) skill asks for the smallest maintained test that fails for the defect, or a recorded reason why none is practical. The only candidate boundary is `contrib/dev-tools/checks/agent-review-report-contract`, which reads `process-pr-review` and the audit template. T9 first finds out whether that checker reads the changed sentences and whether a check that the two files agree fits there. If it does, the check is added and seen red before the text is fixed. If it does not, T9 records manual-only evidence with the reason, as the skill's boundary rules require, and the "before" and "after" output of the Bug-Fix Process is the evidence. The checker is run after the edit in both cases (Automatic Checks).

For W10 the only candidate is the same checker. At `7b94e011a` its source holds none of the sentences that W10 edits (searched for `Append entries`, `append-only`, `rewritten in place` and `Processing Log`). A check that pins the new sentence would prove that the words are there, not that two rules agree, so no maintained test is planned. T12 records this reason, and M6 is the evidence.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task | Notes / Expected Output |
| --- | ------ | ---- | ----------------------- |
| T1  | TODO   | Confirm the unrecorded claims | The maintainer or the coordinator session confirms: that the triage was approved, that W1 to W8 are the full content of ranks 7 to 9 (W9 and W10 were added later), and which of W9a and W9b the #2904 session reported. Recorded in the progress log. No dependency. |
| T2  | TODO   | Re-read every passage at the branch head | Each "Current text" cell of the table in Background and each passage quoted for W9 and W10 is checked again at the branch head. #3073 has landed, so nothing blocks this task but T1. An item that is now fixed is marked dropped in this specification. Depends on T1. |
| T3  | TODO   | Survey `related-pr` | A table in `manual-verification-evidence.md`: every specification with a `related-pr` number, and the kind of that pull request (spec-only, implementation, close-out). Command recorded. Depends on T1. |
| T4  | TODO   | Get the maintainer's decisions | D1 to D6 are answered and recorded in this specification. Depends on T2 and T3. |
| T5  | TODO   | `open-pull-request` | W1 applied as D1 decides. Verified by `linter all`; M1 if D1 is Option A. Depends on T4. |
| T6  | TODO   | `commit-changes` (or `open-pull-request`, as D2 decides) | W2 applied: the hook-rejection note with the two commands. Under D2 Option B the note goes into `open-pull-request`; T5 and T6 are then done together and share one commit, so that skill still has one commit (AC6). Verified by `linter all` and M2. Depends on T4. |
| T7  | TODO   | `fix-bug` and, under D3 Option B, `write-unit-test` | W3, W4 and W5 applied: output is pasted unedited with command and toolchain, also for the red and green runs; a new test fails against the old code for the stated reason; one wrong behaviour that still passes is named. Verified by `linter all` and M3. Depends on T4. |
| T8  | TODO   | `create-issue`, `docs/templates/ISSUE.md` and the frontmatter convention | W6 applied as D4 decides, stated once and linked from the other places. Verified by `linter all` and the frontmatter validator. Depends on T4. |
| T9  | TODO   | `process-pr-review` and `docs/templates/PR-REVIEW-TEMPLATE.md` | Under D5 Option A: W7 and W9 applied in both files with the same words; for W9 the "before" evidence is recorded before the edit and the "after" evidence after it (Bug-Fix Process, M5), and the regression-test boundary is decided and recorded (Regression Test Strategy). Under Option B: a comment on #2362 hands both items over, with the quoted passages, and nothing changes here. Verified by `linter all` and the report-contract check. Depends on T4. |
| T10 | TODO   | Comparison review of each changed passage | Each changed passage is read next to the retrospective sentence it rests on and next to the other skills that state the same rule. The review confirms that no fix goes beyond its source and that no two skills now disagree. One row per item in `manual-verification-evidence.md`. Depends on T5 to T9 and T12. |
| T11 | TODO   | Verification and evidence | M1 to M6 recorded, acceptance criteria reviewed, completion review written. Depends on T10. |
| T12 | TODO   | W10: `open-pull-request`, `process-pr-review`, `review-pr`, `review-task` and the four templates with a log | Done before T10. The "before" evidence is recorded first (Bug-Fix Process). Then the rule is written in `open-pull-request` as D6 decides, "Other rewrites" refers to it, and `process-pr-review` step 5, `review-pr`, `review-task`, `docs/templates/PR-REVIEW-TEMPLATE.md`, `docs/templates/ISSUE.md`, `docs/templates/EPIC.md` and `docs/templates/AGENT-REVIEW-REPORTS.md` point to it. The three texts that ask to restore a rewritten entry (`docs/templates/PR-REVIEW-TEMPLATE.md`, `process-pr-review` step 5 and `review-pr`) no longer ask it for an id replaced under the rule, nor for an entry that was not pushed when it was changed. `review-task` and the issue, EPIC and `agent-review-reports.md` templates say that their ban on changing an entry holds from the push on. The implementation chooses the words. Under D6 Option A, the exception for the check's output is documented there too, and a comment on #2982 names it. Verified by `linter all`, the report-contract check and M6. Depends on T4. |

## Commit Points

| Task | Coherent change set | Commit policy |
| ---- | ------------------- | ------------- |
| T4   | This specification, with the decisions and the dropped items | One `docs(issues)` commit after the maintainer answers. |
| T5   | `.claude/skills/open-pull-request/SKILL.md` (W1; also W2 under D2 Option B) | One commit after the pre-commit hook passes. No commit when D1 is Option B and D2 is Option A, because the skill then does not change. |
| T6   | `.claude/skills/commit-changes/SKILL.md`, only under D2 Option A | One commit after the pre-commit hook passes. Under D2 Option B, no own commit: W2 is in the T5 commit. |
| T7   | `.claude/skills/fix-bug/SKILL.md`; `.claude/skills/write-unit-test/SKILL.md` in its own commit if D3 is Option B | One commit per skill. |
| T8   | `.claude/skills/create-issue/SKILL.md`, `docs/templates/ISSUE.md` and `docs/skills/semantic-skill-link-convention.md` | One commit: the three files state one convention. |
| T9   | `.claude/skills/process-pr-review/SKILL.md` and `docs/templates/PR-REVIEW-TEMPLATE.md`, only under D5 Option A. If T9 adds a check to `contrib/dev-tools/checks/agent-review-report-contract` (Regression Test Strategy), the changed files of that checker belong to this change set | One commit: the two files must agree. If T9 adds the check, the check is in the same commit as the text it guards. Its red run happens before the text is fixed and is recorded in the evidence, and the commit comes after the test-design review and the maintainer review of the check. |
| T12  | `.claude/skills/open-pull-request/SKILL.md`, `.claude/skills/process-pr-review/SKILL.md`, `.claude/skills/review-pr/SKILL.md`, `.claude/skills/review-task/SKILL.md`, `docs/templates/PR-REVIEW-TEMPLATE.md`, `docs/templates/ISSUE.md`, `docs/templates/EPIC.md` and `docs/templates/AGENT-REVIEW-REPORTS.md` (W10 only) | One commit, apart from T5 and T9: a commit per file would leave the texts in disagreement between commits. |
| T11  | `manual-verification-evidence.md` and this specification's tracking sections | One `docs(issues)` commit. |

Each commit body names the items it closes and, for each, the retrospective sentence it rests on (for W10, finding F15 of PR #3298). No task adds or changes tests, so the progressive test-development loop of `create-issue` does not apply. The one exception is T9 under D5 Option A, if it adds a check to the report-contract checker (Regression Test Strategy): that check then follows the loop, with the `write-unit-test` skill, the recorded test-design review and the stop for maintainer review. The test-design review confirms three points for the new check: it exposes the one causal initial-state difference; its fixture owns only incidental mechanics; and the production Act and the independently specified expected result stay visible. It judges helper boundaries by meaningful named actions and by the level of abstraction, not by the number of callers. The prose-first Arrange-Act-Assert comparison makes the review enforceable: temporary prose for each section, the code refactored until it says the same, redundant prose removed, and the result recorded in the task evidence. These checks apply only on this path. Each commit uses a Conventional Commit message and is signed with GPG.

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
- 2026-12-30 16:58 UTC - Claude Code (Claude Opus 5.6) - Added item W10, the conflict between append-only logs and the commit-id rule, with decision D6, task T12, AC7 and scenario M6. The maintainer decided on 2026-12-30, in a working session and not in a GitHub comment, that this issue handles the conflict; the choice between the options of D6 is open, and so are D1 to D5. The passages and the behaviour of the check were verified on `develop` at `7b94e011a` and in a scratch clone.
- 2026-12-30 16:58 UTC - Claude Code (Claude Opus 5.6) - Updated two stale parts, with the maintainer's agreement in the session of 2026-12-30: #3073 is closed, so T2 no longer waits for it, and the W9b quote of the audit template follows its new wording. The full re-read of W1 to W7 stays in T2.
- 2026-12-30 17:46 UTC - Claude Code (Claude Opus 5.6) - The maintainer decided part 1 of D6 on 2026-12-30, in the session chat ("Swap id for subject"): Option B, the id in a pushed log entry is replaced in place by the commit subject and an appended entry says so. This updates the first entry of 2026-12-30, which says that the choice is open. Parts 2 to 5 of D6 and D1 to D5 are still open. The implementation has not started.
- 2026-12-30 18:00 UTC - Claude Code (Claude Opus 5.6) - Corrected this specification after the first review of pull request #3448: the audit of #3127 belongs to the ones that replaced the id, the maintainer's decision of 2026-12-04 on the audit of #3148 is named, and T12 also limits the three sentences that ask to restore a rewritten entry. The related open specifications are named by issue number in the frontmatter.
- 2026-12-30 18:53 UTC - Claude Code (Claude Opus 5.6) - The maintainer accepted the recommendations for parts 2 to 5 of D6 on 2026-12-30, in the session chat ("Accept all four"): append-only binds at the push; the check runs before each push, as today; the rule covers every append-only log of a pull request; and it lives in `open-pull-request`, with pointers from the other texts and no change to existing records. D6 is decided, which replaces what the entry of 2026-12-30 17:46 UTC says about its parts 2 to 5. D1 to D5 are still open.
- 2026-12-30 19:02 UTC - Claude Code (Claude Opus 5.6) - Second review of pull request #3448: T12 also limits the sentences that forbid any change of an entry, so that they agree with D6 part 2, and the text for the home and M6 ask to commit a correction before the check is run again.
- 2026-12-30 21:23 UTC - Claude Code (Claude Opus 5.6) - Third review of pull request #3448: D6 states what the id check cannot find; T12 also covers `review-task` and does not ask to restore an entry that was not pushed; AC6 names W10 as its exception; M6 checks the whole repair. A search of the skills, agents, templates and `AGENTS.md` for append-only sentences about these logs found no other file.
- 2026-12-30 21:30 UTC - Claude Code (Claude Opus 5.6) - Fourth review of pull request #3448: M6 compares the committed repair with the commit before it, because a plain `git diff` prints nothing once the repair is committed.

## Acceptance Criteria

- [ ] AC1: Each of W1 to W7, W9 and W10 is either applied in the form its decision gives, or marked dropped or handed over in this specification with the reason.
- [ ] AC2: No change states more than its source: each commit body names, for every item, the retrospective sentence or the quoted passage it rests on.
- [ ] AC3: Where two files state the same rule (`process-pr-review` and the audit template; `create-issue`, the issue template and the frontmatter convention), they agree after the change.
- [ ] AC4: No edit that #3073 made is undone by this issue's pull request.
- [ ] AC5: The answers to T1 and to D1 to D6 are recorded in this specification.
- [ ] AC6: One commit per skill, with a template in the commit of the skill that owns it. The exception is W10: it is one commit of its own over all the files of T12, also when T5 or T9 changes one of them in another commit.
- [ ] AC7: The rule for a branch commit id in a pushed log entry is stated in one place, as D6 decides, and says when append-only starts to bind, which logs it covers and when the check runs. Every other text that states the append-only rule points to it, and no text of the repository's skills and templates asks for the opposite.
- [ ] `linter all` exits with code `0`
- [ ] Manual verification scenarios are executed and documented in issue-local `manual-verification-evidence.md`
- [ ] Acceptance criteria are re-reviewed after implementation and reflect actual behavior
- [ ] Documentation is updated when behavior/workflow changes

## Verification Plan

### Automatic Checks

- `TORRUST_GIT_HOOKS_LOG_DIR=.tmp ./contrib/dev-tools/git/hooks/pre-commit.sh` before each commit. It runs `linter all` and the frontmatter validator on the staged files.
- `cargo run --quiet --package agent-review-report-contract` after T9 and T12, because that checker reads `process-pr-review` and the audit template.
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
| M6  | One rule for an id in a pushed log entry | In a scratch clone, commit and push to a local bare remote a log entry that cites a commit of the branch. Run the check of `open-pull-request`, note the current commit, repair the entry by following the new text only, commit the repair, run the check again, and search the committed file (`git show HEAD:<path>`) for the id. Compare the committed repair with the noted commit (`git diff <noted commit> HEAD -- <path>`; a plain `git diff` prints nothing after the commit). Repeat with an entry that is committed but not pushed. Then search the skills and templates for the append-only sentences and read each | The text gives one answer in both cases. The check prints the id before the repair; after it, the check prints nothing and the committed file does not hold the id. For the pushed entry, the diff shows only the id replaced by the commit subject and one appended entry that names the entry touched. For the entry that was not pushed, the correction is made in place and no appended entry is needed. Every append-only sentence points to the rule, and none asks to restore the id | TODO | `manual-verification-evidence.md` section V6 |

No disposable verification script is planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | TODO                   | The table in Background, updated; the commit list |
| AC2   | TODO                   | Commit bodies; the T10 rows |
| AC3   | TODO                   | The T10 rows; the report-contract check |
| AC4   | TODO                   | `git diff develop...HEAD` read against the edits of #3073 |
| AC5   | TODO                   | The Open Decisions section and the progress log |
| AC6   | TODO                   | `git log --stat develop..HEAD` |
| AC7   | TODO                   | M6; the T10 row of W10 |

## Risks and Trade-offs

- **The source list is lost.** The items were rebuilt from the retrospectives, and the lost list may have held something else. Mitigation: T1 asks for confirmation, and the Out of Scope section names the proposals that were seen and left out.
- **The same passages changed in #3073 and change in #2362.** Mitigation: T2 re-reads every passage now that #3073 has landed, D5 recommends giving the shared sentence to #2362, and AC4 checks the result.
- **Several items are choices, not corrections** (W6, W7, W9). A wording fix that picks a side would decide a convention by accident. Mitigation: D4 and D5 put the choice to the maintainer first.
- **W10 weakens a rule that protects records.** An exception to append-only can be read too widely. Mitigation: D6 Option B allows one token to change, for one reason, with an appended entry that names it; M6 tests the text on a real case.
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
- Related issues: #2278 (EPIC of the review-audit work), #2362 and #2503 (its sub-issues named above), #2904 (reported the template conflict), #2982 (plans to run the commit-id check in a tool), #3073 (edited the same files), #3312 (made spec progress logs append-only)
- Related PRs: #2805, #2809, #2810, #2811, #2812, #2813, #2815 (the seven reviewed pull requests), #3298 (where the conflict of W10 was found)

---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3349 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3349.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: recorded 2026-12-28 10:35 UTC. Given in the session chat on 2026-12-28 at about 10:34 UTC. The proposal was to fix the four findings of da2ce7's post-merge review 6514393413 in pull request #3373, the last implementation pull request of #3312, with two more exceptions to the rule that the specification is merged first: the confidential vulnerability process, and an urgent security patch that records what is left to do. The maintainer's words: "Approve the plan". Disposition: a follow-up in #3373.

## Status Values

- Relationship: `ORIGINAL`, `RE_RAISE_OF:<FindingId>`
- Disposition: `FIXED`, `NO_ACTION`, `SUPERSEDED`, `FOLLOW_UP`
- Thread state: `OPEN`, `RESOLVED`, `NON_RESOLVABLE`, `SUPERSEDED`. `OPEN` applies prospectively
  to audits created or updated for approved follow-up work; historical audits remain valid without
  bulk migration.
- Severity: `Blocker`, `Major`, `Minor`, `Nit`, `Suggestion`; append `(inferred)` when derived
  from free prose.
- Reviewer: the author's GitHub login, for example `da2ce7` or `coderabbitai[bot]`; `unknown`
  when GitHub shows no author
- Category: `link-integrity`, `formatting`, `metadata`, `testing`, `correctness`,
  `documentation`, `maintainability`, `security`, `other`
- An outdated thread whose concern was fixed is `FIXED`/`RESOLVED`, even when GitHub marks the
  original thread outdated after the push. For in-PR feedback, use `NO_ACTION`/`SUPERSEDED` only
  for a duplicate, superseded, or no-change concern. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work.
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

## Findings

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3349-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3349-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F3 | review-finding:pr-3349-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3349-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3349-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3349-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3349-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3349-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3349-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3349-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3349-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3349-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3349-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3349-f14 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3349-f15 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3349-f16 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F17 | review-finding:pr-3349-f17 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F18 | review-finding:pr-3349-f18 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F19 | review-finding:pr-3349-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

F1 to F4 come from CodeRabbit's review 6487158283 of the head `docs(issues): [#3312] record pull request 3349 for group B`. F1 is an inline comment; F2 to F4 are in the review body and have no thread. Greptile's summary, last edited on 2026-12-23 at 21:35 UTC, covers the commits up to `docs(pr-reviews): [#3312] record the review of PR 3349 by CodeRabbit` and reports no actionable issues.

F5 to F14 come from da2ce7's review 6487577531, which approved the head `docs(pr-reviews): [#3312] record the review of PR 3349 by CodeRabbit`. F5 to F8 are inline comments; F9 to F14 are in the review body and have no thread.

F15 comes from CodeRabbit's review 6507663899 of the head `docs(pr-reviews): [#3312] record da2ce7's review of PR 3349`. It is in the review body and has no thread.

F16 to F19 come from the body of da2ce7's review 6514393413, submitted on 2026-12-26 at 12:30 UTC, after the merge of this pull request on 2026-12-25 at 19:54 UTC. They have no thread. Pull request #3373 holds their fixes; it was merged on 2026-12-29 at 09:31 UTC.

## Finding Details

### F1 - Allow a pull request without an issue link for a draft

- PR number: 3349
- Source review ID: 6487158283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5038772037
- Concern: `create-issue` allows a draft with no parent EPIC and no related issue, but `open-pull-request` asked for an issue link in every pull request.
- Solution: `open-pull-request` has the exception, in the list of what the body must include and in the checklist after creation: such a body says that no GitHub issue exists yet.
- Current-tree verification: Read both passages of `.claude/skills/open-pull-request/SKILL.md`.
- Resolution reference: docs(skills): [#3312] allow a draft's pull request without an issue link
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5038845272

### F2 - Say that an unscheduled draft is not implemented yet

- PR number: 3349
- Source review ID: 6487158283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487158283
- Concern: The section on unscheduled drafts follows Step 6, which ends with the start of the implementation, so the wait for the scheduling was only implied.
- Solution: The section says that the implementation does not start when the pull request merges, but after the maintainer schedules the work and the issue exists.
- Current-tree verification: Read "Keep an Approved Draft Without an Issue" in `.claude/skills/create-issue/SKILL.md`.
- Resolution reference: docs(skills): [#3312] say that a draft is not implemented before it has an issue
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8009561708

### F3 - Record the check that supports the new dispositions in the audit of PR 3313

- PR number: 3349
- Source review ID: 6487158283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487158283
- Concern: F29 to F32 were changed to `FIXED`, but their verification fields still described the tree before the fix.
- Solution: The four fields describe the text on `develop` after #3343 was merged.
- Current-tree verification: Read the details of F29 to F32 in `docs/pr-reviews/pr-3313-review/PR-REVIEW.md`, and the passages that they name.
- Resolution reference: docs(pr-reviews): [#3312] record the check and the fix commits of the late findings of PR 3313
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8009561708

### F4 - Use commit subjects as the resolution references of F29 to F32 in the audit of PR 3313

- PR number: 3349
- Source review ID: 6487158283
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487158283
- Concern: The template asks for a unique Conventional Commit subject for `FIXED`, and the four entries had the URL of the reply.
- Solution: The entries name the commits that made each change. The review proposed the subject of the merge commit, which does not say which commit holds the fix.
- Current-tree verification: Read the four `Resolution reference` fields in `docs/pr-reviews/pr-3313-review/PR-REVIEW.md`; `git log torrust/develop` has each subject once.
- Resolution reference: docs(pr-reviews): [#3312] record the check and the fix commits of the late findings of PR 3313
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8009561708

### F5 - Give a draft without an issue its branch form

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5039127365
- Concern: `create-feature-branch` gave every spec-only branch an issue number, and the evidence said that the forms agree.
- Solution: `create-feature-branch` has a paragraph about a draft without an issue, with a link to `create-issue`. The evidence names the three skills that disagreed.
- Current-tree verification: Read "Branch Naming Convention" in `.claude/skills/create-feature-branch/SKILL.md` and the B2 result in `docs/issues/open/3312-2003-record-working-rules-in-guidance/manual-verification-evidence.md`.
- Resolution reference: docs(skills): [#3312] name the branch of a draft without an issue
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5054916250

### F6 - Include Step 6 in the steps of a scheduled draft

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5039127374
- Concern: "Steps 3 to 5" let the implementation start before the spec-only pull request.
- Solution: It says "Steps 3 to 6". The move to `open/` takes its own spec-only pull request, as #3255, #3292, #3324 and #3330 did.
- Current-tree verification: Read "Keep an Approved Draft Without an Issue" in `.claude/skills/create-issue/SKILL.md`.
- Resolution reference: docs(skills): [#3312] include the spec-only pull request in the steps of a scheduled draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5054916399

### F7 - Do not rule out other pull requests without an issue

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5039127380
- Concern: "Only the PR of a draft specification" ruled out other work without an issue, such as a trivial dependency update.
- Solution: The rule covers all work without an issue, and the draft specification is one case of it.
- Current-tree verification: Read "PR body must include" and "Issue Linking Rules" in `.claude/skills/open-pull-request/SKILL.md`.
- Resolution reference: docs(skills): [#3312] accept a pull request for work without an issue in the linking rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5054916577

### F8 - Put the exception in the linking rules and in review-pr

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5039127389
- Concern: The exception was not in "Issue Linking Rules", to which `review-pr` points, and `review-pr` still asked for the link.
- Solution: "Issue Linking Rules" holds the exception, the diff check and the checklist refer to it, and the item of `review-pr` accepts it. The evidence names `review-pr`.
- Current-tree verification: Read "Issue Linking Rules" in `.claude/skills/open-pull-request/SKILL.md`, "PR Metadata" in `.claude/skills/review-pr/SKILL.md` and the B2 result in `docs/issues/open/3312-2003-record-working-rules-in-guidance/manual-verification-evidence.md`.
- Resolution reference: docs(skills): [#3312] accept a pull request for work without an issue in the linking rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#discussion_r5054916747

### F9 - Say that the label workflow's trigger names the edited file

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487577531
- Concern: The evidence and the description did not say that the push trigger names the file that the pull request changed.
- Solution: The pull request no longer changes `.github/labels.json`; a bug specification of its own covers the file and the workflow. The maintainer approved it in the session chat on 2026-12-25, and the specification records it. The evidence and the description name the trigger and its leading slash.
- Current-tree verification: `git diff --quiet ba8c3fb34 HEAD -- .github` exits 0. Read "B3, label file" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#3312] take the label file out and add three skills; ci(labels): [#3312] take the EPIC label out of the label file again; docs(issues): [#3312] run the group B searches again after the second review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8065905740

### F10 - Correct what Greptile had reviewed

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487577531
- Concern: This record named an earlier commit than the last one that Greptile had reviewed.
- Solution: The paragraph under the table names the last commit in Greptile's summary and the time of its last edit.
- Current-tree verification: Read the paragraph under the table of this record; issue comment 8009169332 names the same commit.
- Resolution reference: docs(pr-reviews): [#3312] record da2ce7's review of PR 3349
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8065905740

### F11 - Name the audit record in the description

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487577531
- Concern: "Files" of the description did not name the audit record of this pull request.
- Solution: "Files" names it, and the sentence that `process-pr-review` asks for since #3340 is there too.
- Current-tree verification: Read the description on GitHub after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8065905740
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8065905740

### F12 - Say what to do when the create command fails

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487577531
- Concern: A command that fails also does not show what was sent, but then there may be no issue to change.
- Solution: `create-issue` separates the two cases: the output shows another type or other labels, or the command fails.
- Current-tree verification: Read "Create the Issue" in `.claude/skills/create-issue/SKILL.md`.
- Resolution reference: docs(skills): [#3312] include the spec-only pull request in the steps of a scheduled draft
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8065905740

### F13 - Limit the statement on push access to a new issue

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487577531
- Concern: The progress log said who can set the type or the labels of an issue; its source is about a new issue.
- Solution: A new log entry corrects it, because the log is append-only.
- Current-tree verification: Read the correction of the entry of 2026-12-23 21:11 UTC in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] take the label file out and add three skills
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8065905740

### F14 - Mention the merged specification in implement-task

- PR number: 3349
- Source review ID: 6487577531
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6487577531
- Concern: `implement-task` starts from an approved specification and did not mention the spec-only pull request.
- Solution: `implement-task` says that the specification is merged first, with the exception and a link. The maintainer approved it in the session chat on 2026-12-25, and the specification records it.
- Current-tree verification: Read the text before "Workflow" in `.claude/skills/implement-task/SKILL.md`.
- Resolution reference: docs(issues): [#3312] take the label file out and add three skills; docs(skills): [#3312] start an implementation from a merged specification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8065905740

### F15 - Name the commits that the evidence tested

- PR number: 3349
- Source review ID: 6507663899
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6507663899
- Concern: The steps of group B said only "the group B commits", and the evidence template asks for the subjects of the commits.
- Solution: The evidence names the commit whose tree was searched, and the first and the last group B commit in it, by their subjects.
- Current-tree verification: Read "Group B: steps performed" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/manual-verification-evidence.md`; `git log torrust/develop..HEAD` has each of the two subjects once.
- Resolution reference: docs(issues): [#3312] name the commits that the evidence of group B tested
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8066448541

### F16 - Name the confidential and the urgent case as exceptions to the spec-first rule

- PR number: 3349
- Source review ID: 6514393413
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6514393413
- Concern: "The only exception" to the rule that the specification is merged first left no room for the confidential vulnerability process, which keeps the specification unpublished until the fix exists, nor for the urgent case of `AGENTS.md`.
- Solution: In the follow-up pull request, commit `docs(skills): [#3312] add the security exceptions to the spec-first rule`: `create-issue` lists three exceptions in its Workflow Overview: a really simple task, an urgent security patch that records what is left to do, and a vulnerability that is not public yet. `implement-task` and the checkpoint of `docs/templates/ISSUE.md` point to them. The maintainer approved the two new exceptions on 2026-12-28.
- Current-tree verification: On `develop`: Read the Workflow Overview, "Plan The Work", "Decide the Spec-Only PR and Name the Branch" and Step 6 in `.claude/skills/create-issue/SKILL.md`, next to step 3 of the process in `docs/security/vulnerability-remediation.md`.
- Resolution reference: docs(skills): [#3312] add the security exceptions to the spec-first rule
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3373
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8147645349

### F17 - Do not accept a merged draft that has no issue

- PR number: 3349
- Source review ID: 6514393413
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6514393413
- Concern: `implement-task` asked only for a specification merged into `develop`, which a draft without an issue also meets.
- Solution: In the follow-up pull request, commit `docs(skills): [#3312] do not implement a merged draft that has no issue`: `implement-task` says that a merged specification in `docs/issues/drafts/` is not enough, and links the section about drafts.
- Current-tree verification: On `develop`: Read the introduction of `.claude/skills/implement-task/SKILL.md`.
- Resolution reference: docs(skills): [#3312] do not implement a merged draft that has no issue
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3373
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8147645349

### F18 - Ask for a merged specification where an implementation is handed over

- PR number: 3349
- Source review ID: 6514393413
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6514393413
- Concern: The `orchestrator` and `implementer` agents and `docs/agents/orchestration.md` asked only for an approved specification, and the orchestrator recorded an answer without the spec-only pull request that a changed scope needs.
- Solution: In the follow-up pull request, commit `docs(agents): [#3312] ask for a merged specification before an implementation starts`: The three documents ask for a specification that is approved and merged, or an exception of `create-issue`. The orchestrator sends an answer that changes the merged specification to "Plan The Work" in `create-issue`.
- Current-tree verification: On `develop`: Read "Before you start an agent" and "The loop of a task" in `.claude/agents/orchestrator.md`, the introduction of `.claude/agents/implementer.md`, and the hand-over table in `docs/agents/orchestration.md`.
- Resolution reference: docs(agents): [#3312] ask for a merged specification before an implementation starts
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3373
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8147645349

### F19 - Exempt a spec-only branch from the check for a specification in open

- PR number: 3349
- Source review ID: 6514393413
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3349#pullrequestreview-6514393413
- Concern: `create-feature-branch` asks for a matching specification in `docs/issues/open/` before a branch is created, which a spec-only branch cannot meet.
- Solution: In the follow-up pull request, commit `docs(skills): [#3312] do not ask a spec-only branch for a specification in open`: For a spec-only branch, the skill checks only the issue.
- Current-tree verification: On `develop`: Read "Branch Name Validation" in `.claude/skills/create-feature-branch/SKILL.md`.
- Resolution reference: docs(skills): [#3312] do not ask a spec-only branch for a specification in open
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3373
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3349#issuecomment-8147645349

## Processing Log

- 2026-12-23 21:30 UTC - Started audit with F1 to F4 from review 6487158283. Their fixes were pushed at 21:30 UTC.
- 2026-12-23 21:30 UTC - Replied to F1 on its thread, and to F2 to F4 in one comment.
- 2026-12-23 21:30 UTC - `validate-audit-record.py` exited 0; resolved the thread of F1.
- 2026-12-25 12:20 UTC - Pushed the fixes of F5 to F9 and F12 to F14 from review 6487577531, after the maintainer decided to hold the merge.
- 2026-12-25 12:20 UTC - Replied to F5 to F8 on their threads, and to F9 to F14 in one comment.
- 2026-12-25 12:21 UTC - `validate-audit-record.py` exited 0; resolved the threads of F5 to F8.
- 2026-12-25 12:40 UTC - Pushed the fix of F15 from review 6507663899.
- 2026-12-25 12:40 UTC - Replied to F15 in a comment.
- 2026-12-28 10:35 UTC - Recorded the maintainer's approval to fix the findings of review 6514393413 in #3373. The review was submitted on 2026-12-26 at 12:30 UTC, after the merge on 2026-12-25 at 19:54 UTC.
- 2026-12-28 10:44 UTC - Pushed the fixes of F16 to F19 to the follow-up pull request #3373.
- 2026-12-28 10:44 UTC - Recorded F16 to F19 and replied to them in a comment.
- 2026-12-29 09:32 UTC - The follow-up pull request #3373 was merged on 2026-12-29 at 09:31 UTC. Changed F16 to F19 from `FOLLOW_UP` to `FIXED`, with the commit subjects now on `develop`. No thread is unresolved.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve an
  unresolved thread (`isResolved` and `viewerCanResolve` are both `false`), still reply, keep the
  disposition established from the current tree, and record `Thread state=OPEN`; the reviewer or PR
  author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.

---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3313 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3313.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: recorded 2026-12-23 09:02 UTC. Given in the session chat on 2026-12-23 at 08:56 UTC (from the log of the session, which is not in the repository), before the merge at 09:00 UTC. The proposal was to merge as it is, fix the four nits of review 6475896249 in the first implementation pull request of #3312, and add them to this record there. The maintainer's words: "OK, I will merge". Disposition: a new follow-up branch and pull request.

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

F1 comes from CodeRabbit (`coderabbitai[bot]`) review 6371335594 (round 1, head `docs(issues): [#3312] record the spec pull request and the issue type result`). Its body only repeats the inline finding. Review 6371181416 by `claude[bot]` has no row, because it asks for nothing: it only says that automated review is disabled for a pull request from a fork.

F2 to F13 come from da2ce7's review 6389020678 (round 2, head `docs(pr-reviews): [#3312] record the reply and resolution of round 1`). F2 to F12 are its inline threads. F13 is in the review body only, so it has no thread. The other findings of the body repeat the inline ones.

F14 to F20 come from da2ce7's review 6468264569 (round 3, head `docs(pr-reviews): [#3312] record the findings and replies of round 2`). All are inline threads, and the body repeats them.

F21 to F23 come from CodeRabbit's review 6474948657 (round 4, head `docs(pr-reviews): [#3312] record the findings and replies of round 3`). F21 and F22 share one inline comment, so they share one thread and one reply. F23 is in the review body only.

F24 to F28 come from da2ce7's review 6475467218 (round 5, head `docs(pr-reviews): [#3312] record who resolved the thread of round 4`). All are inline threads, and the body repeats them.

F29 to F32 come from the body of da2ce7's review 6475896249, submitted on 2026-12-23 at 08:38 UTC, before the merge, on the head `docs(pr-reviews): [#3312] record the findings and replies of round 5`. They have no thread. The review says that none of them needs a push before the merge.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3313-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3313-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3313-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3313-f4 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3313-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3313-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3313-f7 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3313-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3313-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3313-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3313-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3313-f12 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3313-f13 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3313-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3313-f15 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3313-f16 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3313-f17 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3313-f18 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3313-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3313-f20 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3313-f21 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3313-f22 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3313-f23 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F24 | review-finding:pr-3313-f24 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3313-f25 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3313-f26 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3313-f27 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F28 | review-finding:pr-3313-f28 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3313-f29 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F30 | review-finding:pr-3313-f30 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F31 | review-finding:pr-3313-f31 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F32 | review-finding:pr-3313-f32 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - Define the pull request of a draft without an issue

- PR number: 3313
- Source review ID: 6371335594
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4945978547
- Concern: Rule B2 lets a merged draft stay without a GitHub issue, but does not say how its pull request names the branch or which issue the body references.
- Solution: B2 now gives the branch name (with and without a parent EPIC) and the text of the body. The form follows the draft pull requests #3148, #3277, #3305 and #3306, whose head branch and body were read through the API. They all end in `-spec` and link a related or parent issue; their prefixes differ, so B2 chooses one form.
- Current-tree verification: Read row B2 under "Group B: issues and specifications" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`: it names both branch forms and "the body says that no GitHub issue exists yet".
- Resolution reference: docs(issues): [#3312] define the pull request of a draft without an issue
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4946064356

### F2 - Apply the issue type rule to every skill that classifies by label

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403649
- Concern: B3 changed only `create-issue`, while `catalog-security-vulnerabilities` and `triage-github-security-findings` still classify by label, and AC2 did not read them.
- Solution: B3 names both skills and says that the `Security`, priority and `EPIC` labels stay. AC2 covers every skill under `.claude/skills/`.
- Current-tree verification: Read row B3 and AC2 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`; the two quotes match lines 77 and 61 of the two skills.
- Resolution reference: docs(issues): [#3312] apply the issue type rule to the two security skills
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023400997

### F3 - Say which source gives the time of a log entry

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403656
- Concern: B6 takes log times from `date -u`, while "Statements in Your Own Records" takes the time of an event from Git, the command output or GitHub.
- Solution: B6 says that an entry about an event takes the time of the event, and that `date -u` is for `last-updated-utc` and every other entry.
- Current-tree verification: Read row B6 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` next to "Stamp an event only after it happened" in `process-pr-review`: the two agree.
- Resolution reference: docs(issues): [#3312] say which source gives the time of a log entry
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023401405

### F4 - Keep the branch rules for a draft with a parent EPIC

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403676
- Concern: The branch form of B2 started with the EPIC number, which the branch rules read as the number of the issue itself.
- Solution: B2 uses `chore/{epic-issue-number}-{short-description}-spec`, the first of the two proposed options. This replaces the form chosen for F1.
- Current-tree verification: Read row B2 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`: "so the branch rules do not change".
- Resolution reference: docs(issues): [#3312] keep the branch rules for a draft without an issue
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023401848

### F5 - Define the exception and the later changes of B1

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403685
- Concern: "A really simple task" had no test, and the sentence about a new phase or a changed decision had no planned edit.
- Solution: The Change cell says that the maintainer decides the exception and that the progress log records it, and lists which changes of a merged specification need a spec-only pull request and which may go in the implementation pull request.
- Current-tree verification: Read row B1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`; the passages it names, "before implementation resumes" and the paragraph about ADRs, are in `create-issue`.
- Resolution reference: docs(issues): [#3312] define the exception and the later changes of the spec-first rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023402215

### F6 - Place the follow-up of B4 and amend the present sentence

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403689
- Concern: B4 did not say where a follow-up is recorded, left a second rule that disagrees, and shortened a quote.
- Solution: B4 amends the present sentence, names the three places of the decision of 2026-12-02 in EPIC #2003, and quotes the sentence in full.
- Current-tree verification: Read row B4 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`; the quote matches the "Rule" line of "Issue Linking Rules" in `open-pull-request`.
- Resolution reference: docs(issues): [#3312] amend the closing keyword rule and place the follow-up
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023402606

### F7 - Check for an ACK before the push of the fixes

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403701
- Concern: C4 put the check in step 9, after the push of the fixes, and covered only comments.
- Solution: C4 puts the check in step 6, before the push; step 9 refers to it. The command and M2 cover comments and review bodies.
- Current-tree verification: Read row C4 and M2 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`; `github-merge.py` passes the comments and the reviews to `get_acks_from_comments`.
- Resolution reference: docs(issues): [#3312] check for an ACK before the push of the fixes
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023403033

### F8 - List every open specification that edits the same passages

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403711
- Concern: Coordination understated the overlap with #2980 and #2503, and did not list #3263, #2969, #2978 and #2362.
- Solution: Coordination lists all of them with the steps or files they edit. It also says that #3073 is implemented.
- Current-tree verification: Read "Coordination" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` against the scope and tasks of the seven specifications on `develop`.
- Resolution reference: docs(issues): [#3312] list every open specification that edits the same passages
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023403421

### F9 - Cite the recorded decision that bugs go first

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403730
- Concern: The "Today" cell of A1 said "Not stated", but EPIC #2003 records the decision of 2026-11-23.
- Solution: The cell cites that decision and says that only the second sentence is new.
- Current-tree verification: Read row A1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`; the quoted title is under "Decisions Recorded on This EPIC" in the specification of EPIC #2003.
- Resolution reference: docs(issues): [#3312] cite the recorded decision that bugs go first
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023403898

### F10 - State what the recorded approval covers

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403740
- Concern: The approval at 12:28 UTC predates the text that B2 received at 12:44 UTC, and no entry recorded a decision on it.
- Solution: Background says that the approval does not cover the later changes, and that the maintainer has not decided on them separately. The second of the two proposed options. Later, F14 replaced the statement that he has not decided: his approval is now recorded.
- Current-tree verification: Read the second paragraph of "Background" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] state what the approval of the specification covers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023404276

### F11 - Correct the reason for skipping a review

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403748
- Concern: The record gave a reviewer list as the reason for skipping review 6371181416, but no such list exists in the repository at this head.
- Solution: The Findings introduction gives the reason that can be checked: the review asks for nothing.
- Current-tree verification: Read the body of review 6371181416 through the API: it only says that automated review is disabled for a fork.
- Resolution reference: docs(pr-reviews): [#3312] correct the reason for skipping a review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023404654

### F12 - Write out the date on which #2982 was filed

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r4960403763
- Concern: "The same day" in the EPIC pointed to the date of the new paragraph about row 38.
- Solution: The sentence says "was filed on 2026-11-19".
- Current-tree verification: Read the paragraph after row 38 in `docs/issues/open/2003-overhaul-guardrails-and-automation/EPIC.md`; GitHub gives 2026-11-19T19:21:40Z as the creation time of #2982.
- Resolution reference: docs(issues): [#2003] write out the date on which the review-round tool was filed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023405000

### F13 - Bring the pull request description in step with the branch

- PR number: 3313
- Source review ID: 6389020678
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#pullrequestreview-6389020678
- Concern: The description listed two files and "both commits", while the branch had three files and six commits.
- Solution: The description lists the three files and no longer counts commits. It also names the later changes that the recorded approval does not cover.
- Current-tree verification: Read the description back through the API after the edit, next to `git diff --name-only` against `develop`: both name three files.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3313#issuecomment-7966349807
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#issuecomment-7966349807

### F14 - Record the approval of the later changes

- PR number: 3313
- Source review ID: 6468264569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023767267
- Concern: Background said that the maintainer's review of the pull request covers the later changes, but no such decision was on record, and the EPIC sentence gave the approval without a limit.
- Solution: The maintainer approved the later rule changes in the session chat. Background, the progress log and the note on row 38 in the EPIC record it, with its date and where it was given.
- Current-tree verification: Read the second paragraph of "Background" and the last progress-log entry in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`, and the note on row 38 in the specification of EPIC #2003.
- Resolution reference: docs(issues): [#3312] record the approval of the changes made after review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029010223

### F15 - Add the EPIC label to the tracked label list

- PR number: 3313
- Source review ID: 6468264569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023767278
- Concern: B3 keeps the `EPIC` label, but `.github/labels.json` does not list it and the label workflow deletes labels that are not in that file.
- Solution: B3 and the commit points plan to add `EPIC` to `.github/labels.json`.
- Current-tree verification: Read row B3 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`. On `develop`, `.github/labels.json` has no `EPIC` entry and `labels.yaml` sets `delete-other-labels: true`; GitHub lists a label named `EPIC`.
- Resolution reference: docs(issues): [#3312] add the EPIC label to the tracked label list in the plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029010703

### F16 - Give a session decision its clock

- PR number: 3313
- Source review ID: 6468264569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023767287
- Concern: B6 gave no clock for an event that neither Git nor GitHub records, such as an approval in a session chat, and would contradict "Reviews Submitted After Merge".
- Solution: B6 limits the event rule to events whose time Git, the command output or GitHub gives. A decision given in a session takes `date -u` when it is recorded.
- Current-tree verification: Read row B6 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` next to step 2 of "Reviews Submitted After Merge" in `process-pr-review`: the two agree.
- Resolution reference: docs(issues): [#3312] give a session decision its clock in the log time rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029011206

### F17 - Name the two skills that set last-updated-utc

- PR number: 3313
- Source review ID: 6468264569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023767295
- Concern: The "Today" cell of B6 missed `cleanup-completed-issues` and `reopen-issue`, which set the field.
- Solution: The cell names both, and the Change cell aligns them: the field takes the date and the time.
- Current-tree verification: Read row B6 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`. `cleanup-completed-issues` says "current date" and `reopen-issue` says "current time" for the field.
- Resolution reference: docs(issues): [#3312] name the two skills that set last-updated-utc
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029011541

### F18 - Correct what process-pr-review already says about the body

- PR number: 3313
- Source review ID: 6468264569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023767312
- Concern: C3 said "Not stated", but step 6 of `process-pr-review` now rechecks the pull request body after each push.
- Solution: "Today" says "In part" and names step 6. C3 extends that sentence to an edit without a push, and adds only the other two checks to "Statements in Your Own Records".
- Current-tree verification: Read row C3 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` next to step 6 of `process-pr-review`.
- Resolution reference: docs(issues): [#3312] correct what process-pr-review already says about the body
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029011912

### F19 - List the draft that edits the closing keyword rules

- PR number: 3313
- Source review ID: 6468264569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023767324
- Concern: Coordination did not list the draft `2003-check-acceptance-criteria-before-archiving-a-spec`, whose task T4 changes the same rule as B4.
- Solution: Coordination lists it, and says why the two rules are read together.
- Current-tree verification: Read "Coordination" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` against task T4 of the draft on `develop`.
- Resolution reference: docs(issues): [#3312] list the draft that edits the closing keyword rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029012216

### F20 - Let a rule be stated in every document its row names

- PR number: 3313
- Source review ID: 6468264569
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5023767341
- Concern: AC1 and M1 asked for each rule once in one document, but four rules go into several documents.
- Solution: AC1 and M1 ask for the rule once in each document that its row or its group heading names.
- Current-tree verification: Read AC1 and M1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] let a rule be stated in every document its row names
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029012481

### F21 - Allow B1 in several passages

- PR number: 3313
- Source review ID: 6474948657
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029104781
- Concern: AC1 asked for each rule once per document, but B1 changes several passages of `create-issue`.
- Solution: AC1 makes an exception for B1, and M1 refers to AC1.
- Current-tree verification: Read AC1, M1 and row B1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] say which documents and passages the first criterion covers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029147108

### F22 - Limit the first criterion to guidance documents

- PR number: 3313
- Source review ID: 6474948657
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029104781
- Concern: AC1 also asked for the rule of B3 in `.github/labels.json`, which is a label configuration.
- Solution: AC1 covers `AGENTS.md`, skills and templates, and says that a supporting file does not state the rule.
- Current-tree verification: Read AC1 and row B3 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] say which documents and passages the first criterion covers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029147108

### F23 - Link the Solution of F10 to F14

- PR number: 3313
- Source review ID: 6474948657
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#pullrequestreview-6474948657
- Concern: The Solution of F10 says that the maintainer has not decided on the later changes, while F14 records the approval.
- Solution: The Solution of F10 keeps its text and points to F14.
- Current-tree verification: Read the Solution of F10 in this record.
- Resolution reference: docs(pr-reviews): [#3312] point F10 to the approval recorded for F14
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#issuecomment-7983740618

### F24 - Name every file the plan edits

- PR number: 3313
- Source review ID: 6475467218
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029529926
- Concern: The EPIC row, the description and the commit policy of T3 did not name `.github/labels.json`, `cleanup-completed-issues` and `reopen-issue`.
- Solution: The row and the description name the three files. The label file gets its own `ci` commit.
- Current-tree verification: Read row 38 in the specification of EPIC #2003, the T3 row of "Commit Points" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`, and the description read back through the API.
- Resolution reference: docs(issues): [#3312] name every file the plan edits and where approval was given
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029630036

### F25 - Record the decision on C3 and the criteria

- PR number: 3313
- Source review ID: 6475467218
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029529936
- Concern: The approved list left out C3 and the changed criteria AC1, AC2, M1 and M2, and called the criteria corrections.
- Solution: The maintainer approved them in the session chat on 2026-12-23. Background lists them in a second step.
- Current-tree verification: Read the list in "Background" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] record which changes each approval covered
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029630372

### F26 - Keep the date of a decision that is recorded later

- PR number: 3313
- Source review ID: 6475467218
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029529943
- Concern: B6 did not keep the date of a decision that is recorded on a later day, which policy 9 of `AGENTS.md` asks for.
- Solution: B6 says that the entry also names the date of the decision when that is another day. Background now says when the first approval was given: 2026-12-23 07:04 UTC, from the log of the session.
- Current-tree verification: Read row B6 and "Background" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] keep the date of a decision that is recorded later
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029630782

### F27 - Say what each approval covered and where it was given

- PR number: 3313
- Source review ID: 6475467218
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029529952
- Concern: The log entry on the approval covered less than Background, and the EPIC note did not say where the approval was given.
- Solution: A new log entry corrects the earlier one, in the specification and in the EPIC. The EPIC note names the session chat and the date.
- Current-tree verification: Read the last progress-log entry in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` and in the specification of EPIC #2003, and the note on row 38.
- Resolution reference: docs(issues): [#3312] record which changes each approval covered
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029631125

### F28 - Tie the first criterion to the passages each row changes

- PR number: 3313
- Source review ID: 6475467218
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029529963
- Concern: "Once in each" also failed for B4 and B6, and "names" was too wide for B2.
- Solution: AC1 uses the proposed form without a count: each rule is stated in the passages that its row or its group heading says to change. This replaces the wording of F20 to F22.
- Current-tree verification: Read AC1 and M1 in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] tie the first criterion to the passages each row changes
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#discussion_r5029631451

### F29 - Say where the times of the two approvals come from

- PR number: 3313
- Source review ID: 6475896249
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#pullrequestreview-6475896249
- Concern: Background gives the time of the first approval, but only the time at which the second was recorded, and does not say that the first comes from the log of the session.
- Solution: In the follow-up pull request: Background gives both times and says that they come from the log of the session, which is not in the repository.
- Current-tree verification: Read Background in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` on `develop` at `ba8c3fb34`: it gives each time of approval and says that the times come from the log of the session, which is not in the repository.
- Resolution reference: docs(issues): [#3312] state the approval times and what else changed after review
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3343
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#issuecomment-7985842265

### F30 - Name every change of the second approval in the log

- PR number: 3313
- Source review ID: 6475896249
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#pullrequestreview-6475896249
- Concern: The progress log counts two new changes in the second list, but AC1 was reworded in the same push.
- Solution: In the follow-up pull request: A correction entry in the progress log names the three changes that were new in that push.
- Current-tree verification: Read the progress log in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` on `develop` at `ba8c3fb34`: the entry of 2026-12-23 09:03 UTC says that the list held three new changes and names the wording of AC1.
- Resolution reference: docs(issues): [#3312] state the approval times and what else changed after review
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3343
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#issuecomment-7985842265

### F31 - Say how AC1 is read for B2 and the label file

- PR number: 3313
- Source review ID: 6475896249
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#pullrequestreview-6475896249
- Concern: The Change cell of B2 names no document to edit, and the label file of B3 changes but cannot state a rule.
- Solution: In the follow-up pull request: B2 names `create-issue`. The section "How AC1 is read" of the evidence file covers the label file.
- Current-tree verification: Read both files of the specification folder on `develop` at `ba8c3fb34`: the Change cell of B2 starts with "In `create-issue`", and "How AC1 is read" in `manual-verification-evidence.md` covers `.github/labels.json`.
- Resolution reference: docs(issues): [#3312] state the approval times and what else changed after review; docs(issues): [#3312] record the evidence of group A and start the EPIC row
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3343
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#issuecomment-7985842265

### F32 - Say that Out of Scope changed after the approval

- PR number: 3313
- Source review ID: 6475896249
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3313#pullrequestreview-6475896249
- Concern: Background calls the remaining changes facts and references, but Out of Scope also gained three specifications.
- Solution: In the follow-up pull request: Background says that #3263, #2969 and #2978 were added to Out of Scope.
- Current-tree verification: Read Background in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md` on `develop` at `ba8c3fb34`: it says that the changes add #3263, #2969 and #2978 to Out of Scope.
- Resolution reference: docs(issues): [#3312] state the approval times and what else changed after review
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3343
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3313#issuecomment-7985842265

## Processing Log

- 2026-12-16 12:45 UTC - Started audit. Recorded F1 from review 6371335594; its fix was committed at 12:44 UTC.
- 2026-12-16 12:49 UTC - The fix and this record were pushed; replied on the F1 thread.
- 2026-12-16 12:49 UTC - `validate-audit-record.py` exited 0; resolved the F1 thread.
- 2026-12-22 20:21 UTC - Rebased on `develop` to solve a conflict in the specification of EPIC #2003, and pushed the fixes of F2 to F12 from review 6389020678.
- 2026-12-22 20:22 UTC - Edited the pull request description (F13) and replied to F2 to F13.
- 2026-12-22 20:22 UTC - `validate-audit-record.py` exited 0; resolved the threads of F2 to F12.
- 2026-12-23 07:08 UTC - Pushed the fixes of F14 to F20 from review 6468264569, with the record of the maintainer's approval.
- 2026-12-23 07:09 UTC - Updated the pull request description and replied to F14 to F20.
- 2026-12-23 07:09 UTC - `validate-audit-record.py` exited 0; resolved the threads of F14 to F20.
- 2026-12-23 07:24 UTC - Pushed the fixes of F21 to F23 from review 6474948657.
- 2026-12-23 07:24 UTC - Replied to F21 to F23.
- 2026-12-23 07:25 UTC - `validate-audit-record.py` exited 0. The thread of F21 and F22 was already resolved, by `coderabbitai[bot]`; GitHub shows no unresolved thread.
- 2026-12-23 08:14 UTC - Pushed the fixes of F24 to F28 from review 6475467218, with the record of the maintainer's second approval.
- 2026-12-23 08:15 UTC - Updated the pull request description and replied to F24 to F28.
- 2026-12-23 08:15 UTC - `validate-audit-record.py` exited 0; resolved the threads of F24 to F28.
- 2026-12-23 08:40 UTC - Replied to review 6475896249: its four nits go to the implementation pull requests.
- 2026-12-23 09:02 UTC - Recorded F29 to F32 and the maintainer's approval of the follow-up, after the merge.
- 2026-12-23 09:11 UTC - Opened the follow-up pull request #3343, which holds the fixes of F29 to F32.
- 2026-12-23 10:30 UTC - Named the source of the time of the post-merge approval, after a finding on #3343.
- 2026-12-23 21:10 UTC - The follow-up pull request #3343 was merged on 2026-12-23 at 21:03 UTC, as `ba8c3fb34` on `develop`. F29 to F32 are now `FIXED`; they have no thread to resolve.
- 2026-12-23 21:26 UTC - The details of F29 to F32 name the check on `develop` after the merge and the commits with the fixes, after a review of #3349.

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

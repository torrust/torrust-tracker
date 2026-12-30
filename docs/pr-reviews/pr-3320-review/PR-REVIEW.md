---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3320 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3320.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: recorded 2026-12-25 12:53 UTC, given by the maintainer (`josecelano`) in the
  session chat with the author's agent. Disposition: `FOLLOW_UP` for the findings of review
  6475898195 (F30 to F36), on the implementation branch of issue #3318. The agent asked "Should I
  start the issue 3318 implementation here, with the spec fixes as its first commits?", with a plan
  that put this approval and the review into this audit first, then the specification fixes (the two
  table contradictions and the six smaller points), then the rule, in one pull request. His words:
  "Start it here".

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

Rows F1 to F4 come from review 6461032941 by CodeRabbit (`coderabbitai[bot]`), round 1, F5 from the body of its review 6461254255, round 2, and F6 from the body of its review 6461418195, round 3. Rows F7 to F14 are the eight inline threads of review 6461759170 by `da2ce7`, in source order, and rows F15 to F21 the seven inline threads of its review 6468261721. F22 is the inline thread of review 6474924188 by Greptile (`greptile-apps[bot]`) and F23 the inline thread of review 6474951396 by CodeRabbit; both read the commit before the audit commit of round 4. Rows F24 to F29 are the six inline threads of review 6475472364 by `da2ce7`. Its review 6475898195 was submitted before the merge and not processed when the pull request merged: F30 is its inline thread and F31 to F36 the six smaller points of its body, which have no thread. F1 and F2 are inline threads; F3 and F4 are the two "Additional comments" of the review body, which have no thread.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3320-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3320-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3320-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3320-f4 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3320-f5 | coderabbitai[bot] | Minor | maintainability | RE_RAISE_OF:F4 | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3320-f6 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3320-f7 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3320-f8 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3320-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3320-f10 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3320-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3320-f12 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3320-f13 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3320-f14 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3320-f15 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3320-f16 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3320-f17 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3320-f18 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3320-f19 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3320-f20 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3320-f21 | da2ce7 | Nit | maintainability | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3320-f22 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3320-f23 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3320-f24 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3320-f25 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F26 | review-finding:pr-3320-f26 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3320-f27 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F28 | review-finding:pr-3320-f28 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3320-f29 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3320-f30 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3320-f31 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F32 | review-finding:pr-3320-f32 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F33 | review-finding:pr-3320-f33 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | NON_RESOLVABLE |
| F34 | review-finding:pr-3320-f34 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F35 | review-finding:pr-3320-f35 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F36 | review-finding:pr-3320-f36 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - Keep the initial reproduction outcome separate from the recheck status

- PR number: 3320
- Source review ID: 6461032941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018022618
- Concern: Point 1 of the proposed rule says the reproduction outcome stays Infeasible, also when the reproduction succeeded and only the final recheck cannot run; point 8 applies the same rule to a Trigger only outcome.
- Solution: Point 1 now says the status and the reproduction outcome are separate records and that a recheck that cannot run does not change the outcome. Point 8 now says the outcome stays Trigger only, the reproduction row is `BLOCKED`, and points 2 to 6 apply.
- Current-tree verification: Read points 1 and 8 of "Proposed Rule" in `docs/issues/open/3318-accept-infeasible-bug-evidence/ISSUE.md`; `grep -c "stays \*\*Infeasible\*\*"` on that file prints 0.
- Resolution reference: docs(issues): [#3318] keep the reproduction outcome apart from the row status
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018129123

### F2 - Define the completion gate by row status so a failed scenario blocks completion

- PR number: 3320
- Source review ID: 6461032941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018022637
- Concern: Point 5, the workflow checkpoint and the acceptance criterion require each scenario to be "executed", which a scenario that ran and ended `FAILED` satisfies; the note under the scenarios table lets a failure pass once it is recorded.
- Solution: Point 5 now states the gate by row status (`DONE`, or `BLOCKED` with a recorded acceptance; `TODO`, `IN_PROGRESS` and `FAILED` block completion; a `FAILED` row cannot be accepted). The checkpoint and the criterion say "Every manual verification scenario is `DONE`", the note says a `FAILED` row blocks completion until it is `DONE`, and the scope bullet for the issue template asks for the same gate.
- Current-tree verification: Read point 5, the checkpoint, the criterion, the note and the scope bullet in the specification; `grep -n "scenarios executed\|scenarios are executed\|either executed"` on that file prints nothing.
- Resolution reference: docs(issues): [#3318] state the completion gate by scenario row status
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018129539

### F3 - Clarify the verification of T2 so it does not depend on T3 artifacts

- PR number: 3320
- Source review ID: 6461032941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6461032941
- Concern: Task T2 names scenarios M1 to M3 as its verification, but those scenarios use the finished `create-issue` skill and templates, which T3 writes after T2.
- Solution: T2 is now verified by `linter all` and a read-back of the changed sections, and says M1 to M3 run in T5. T3 and T4 named M1 and M4 in the same way and got the same change.
- Current-tree verification: Read rows T2, T3 and T4 of the Implementation Plan table in the specification: each names `linter all` and a read-back, and says its scenarios run in T5.
- Resolution reference: docs(issues): [#3318] name only checks each task can run at its own stage
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7953418732

### F4 - Replace the commit id of the pull request 3316 branch in both references

- PR number: 3320
- Source review ID: 6461032941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6461032941
- Concern: The specification names the head of pull request 3316 by a commit id of that branch in two places (the relation section and the first progress-log entry); a rebase of that branch can make the id unavailable.
- Solution: The relation section now names the state by the time it was read and the subject of that pull request's one commit. The progress log is append-only, so its first entry is kept as written and a dated correction after it gives the same replacement.
- Current-tree verification: Read the section "Relation to Issue #3216 and Pull Request #3316" (no commit id of that branch) and the progress log (the 13:20 entry unchanged, followed by the correction entry).
- Resolution reference: docs(issues): [#3318] cite the state of pull request 3316 without a branch commit id
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7953418732

### F5 - Remove the branch commit id from the first progress-log entry or record an exemption

- PR number: 3320
- Source review ID: 6461254255
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6461254255
- Concern: After F4, the first progress-log entry of the specification still shows the commit id of the pull request 3316 branch; the correction entry adds the commit subject but does not remove the id. The reviewer proposes to edit the entry as a stated exception, or to state in the log policy that such an id may remain when a correction names the subject.
- Solution: First answered with no change (round 2), because the progress log is append-only and the choice between the two rules was the maintainer's. He then decided, in the session on 2026-12-22, to rewrite the entry as an exception. The id in the 13:20 entry is replaced by "one commit" and the commit subject, and a new log entry records the edit and the decision.
- Current-tree verification: `grep -c '(open, head' docs/issues/open/3318-accept-infeasible-bug-evidence/ISSUE.md` prints 0 (it printed 1 before the edit); read the progress log: the 13:20 entry names the commit subject and a later entry records the edit.
- Resolution reference: docs(issues): [#3318] replace the branch commit id in the first progress-log entry
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7953600496; https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7966222689

### F6 - Record F4 as only partially addressed

- PR number: 3320
- Source review ID: 6461418195
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6461418195
- Concern: The audit marks F4 `FIXED` although F4 asked to replace both branch-id references and the first progress-log entry still contains one, as the F5 entry also records.
- Solution: The remaining reference was replaced after the maintainer decided to rewrite the log entry (see F5), so the `FIXED` row of F4 now matches the tree. The F4 entry is left as written; F5 and this entry record what happened after it.
- Current-tree verification: `grep -c '(open, head' docs/issues/open/3318-accept-infeasible-bug-evidence/ISSUE.md` prints 0 (it printed 1 before the edit).
- Resolution reference: docs(issues): [#3318] replace the branch commit id in the first progress-log entry
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7966222689

### F7 - Say what happens to the recheck when the reproduction never ran

- PR number: 3320
- Source review ID: 6461759170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018559828
- Concern: When the reproduction was infeasible there is nothing to rerun, and point 1 does not say what the recheck row becomes; it is also not said whether one acceptance may name both rows.
- Solution: Point 1 says the recheck is `DONE` if the original steps can be run safely on the fixed artifact and `BLOCKED` otherwise, with #2853 as the example. Point 3 says one acceptance may name both rows when it says so and the reason is the same. Maintainer decision D8.
- Current-tree verification: Read points 1 and 3 of "Proposed Rule" in the specification.
- Resolution reference: docs(issues): [#3318] say what the recheck becomes after an infeasible reproduction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023352929

### F8 - Define who may accept the limitation

- PR number: 3320
- Source review ID: 6461759170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018559853
- Concern: "A maintainer of the repository" is not defined; the one list of maintainers in the skills includes the bot account that agents use, so an agent could accept its own limitation.
- Solution: Point 3 says the acceptance is a decision by a person, that an account an agent operates only records it, that a maintainer may accept a limitation of a fix they wrote or directed, and points to policy 9 of `AGENTS.md` for a decision given in a session. AC3 names the first two. Maintainer decision D6.
- Current-tree verification: Read point 3 and AC3 in the specification.
- Resolution reference: docs(issues): [#3318] define who may accept a limitation
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023353295

### F9 - Say what applies to a BLOCKED row that is neither the reproduction nor the recheck

- PR number: 3320
- Source review ID: 6461759170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018559871
- Concern: Point 5 puts a gate on every scenario, in a template that tasks and features use too, while only a reproduction or recheck can be accepted, so any other row that cannot run has no way to finish. M2 of #2673 is such a row and the precedent does not say that M1 was reproduced.
- Solution: Point 5 limits the rule and its gate to a bug's reproduction and recheck rows and says any other row keeps what the template says today. The scope bullet says the same. The #2673 precedent and AC9 now describe M2 as a trigger that could not be reproduced after the symptom was. Maintainer decision D7.
- Current-tree verification: Read point 5, the scope bullet for `docs/templates/ISSUE.md`, the #2673 precedent and AC9 in the specification; read rows M1 and M2 of the closed #2673 specification.
- Resolution reference: docs(issues): [#3318] limit the rule to reproduction and recheck rows
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023353722

### F10 - Separate FAILED from BLOCKED by what was observed, not by whether the step ran

- PR number: 3320
- Source review ID: 6461759170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018559884
- Concern: Point 5 says a `FAILED` row cannot be accepted "because the step ran", but a Trigger only reproduction also ran and can be accepted; point 4 records "the step that was not run"; an intermittent bug whose run shows nothing has no outcome.
- Solution: Point 5 defines `FAILED` as a result that contradicts the expected one and `BLOCKED` as a result that could not be observed. Point 4 records "the result that could not be observed". Point 1 gives the outcome Infeasible to a reproduction that ran in bounded recorded attempts and showed nothing. Maintainer decision D7.
- Current-tree verification: Read points 1, 4 and 5 in the specification; `grep -c "because the step ran"` on it prints 0.
- Resolution reference: docs(issues): [#3318] tell FAILED from BLOCKED by what was observed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023354080

### F11 - The list of sentences to replace is incomplete if pull request 3316 merges first

- PR number: 3320
- Source review ID: 6461759170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018559893
- Concern: The merged-first case names two sentences, but pull request 3316 blocks completion in other words too, in `commit-changes` and in the issue and EPIC templates, and the EPIC template is out of scope.
- Solution: The case now names the sentences as that pull request stood on 2026-12-22 and asks T1 to read the merged text again. `docs/templates/EPIC.md` is in scope in that case only, for one sentence; the out-of-scope list and AC10 say so. Maintainer decision D8.
- Current-tree verification: Read the "If it is merged" bullet, the out-of-scope list and AC10 in the specification.
- Resolution reference: docs(issues): [#3318] name the sentences to replace if pull request 3316 merges first
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023354451

### F12 - Mark the rule changes made after the maintainer approved the draft

- PR number: 3320
- Source review ID: 6461759170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018559903
- Concern: Two commits changed points 1, 5 and 8 after the approval recorded at 13:31 UTC, and D2 and D5 still point to those points as approved answers.
- Solution: Added the subsection "Changes after the approval of the draft": it says D2 and D5 point to changed text, lists what the maintainer confirmed in the session (D6 to D8) and names the one change he has not confirmed (outcome kept apart from row status, points 1 and 8).
- Current-tree verification: Read the subsection in the specification.
- Resolution reference: docs(issues): [#3318] mark the rule changes made after the draft approval
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023354824

### F13 - A checkpoint uses the older template wording

- PR number: 3320
- Source review ID: 6461759170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018559913
- Concern: The completion-review checkpoint says "for material discoveries" where the template on `develop` says "for reusable lessons, material design changes, or meaningful deviations from the plan".
- Solution: The checkpoint has the template wording. The reviewer-replies checkpoint below it, which the template also changed, was updated in the same commit.
- Current-tree verification: Compared the Workflow Checkpoints of the specification with `docs/templates/ISSUE.md`: the two lines match the template.
- Resolution reference: docs(issues): [#3318] use the current template wording in two checkpoints
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023355277

### F14 - Add an acceptance criterion for point 5

- PR number: 3320
- Source review ID: 6461759170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018559924
- Concern: No acceptance criterion covers what point 5 decides: the row stays `BLOCKED` after the acceptance, the evidence cell names the limitation, and other statuses block completion.
- Solution: Added AC11 for those three statements and for the difference between `FAILED` and `BLOCKED`, with its row in the Acceptance Verification table.
- Current-tree verification: Read AC11 and the Acceptance Verification table in the specification.
- Resolution reference: docs(issues): [#3318] add an acceptance criterion for the row status after acceptance
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023355704

### F15 - A recheck that shows nothing new would be recorded as DONE

- PR number: 3320
- Source review ID: 6468261721
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023764711
- Concern: Two different reproductions have the outcome Infeasible, and the recheck sentence fits only the one that could not be run: after an intermittent bug that never appeared, the same commands run safely on the fixed artifact, show nothing again, and the recheck would be `DONE`, while point 5 makes it `BLOCKED`. The recheck after Trigger only has no sentence.
- Solution: Point 1 says that after an Infeasible or Trigger only reproduction the recheck is `DONE` only if the original commands run safely on the fixed artifact and show a result the broken artifact would not have shown, and `BLOCKED` otherwise. Scenario M5 covers an intermittent bug. Maintainer decision D9, which replaces the recheck part of D8.
- Current-tree verification: Read point 1, row M5, rows T2 and T5 and entries D8 and D9 in the specification.
- Resolution reference: docs(issues): [#3318] make the recheck DONE only when it shows a difference
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029065678

### F16 - Say which status a reproduction gets when the run shows correct behaviour

- PR number: 3320
- Source review ID: 6468261721
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023764730
- Concern: For the reproduction row the expected result is the bug, so a run that behaves correctly "contradicts the expected one" and reads as `FAILED`, which cannot be accepted, while point 1 gives the same run the outcome Infeasible.
- Solution: Point 5 says a reproduction that runs to the end without showing the bug is never `FAILED`: the row is `BLOCKED`, and only a recheck can be `FAILED`. Maintainer decision D10.
- Current-tree verification: Read point 5 and entry D10 in the specification.
- Resolution reference: docs(issues): [#3318] say that a reproduction without the bug is never FAILED
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029066056

### F17 - Name the intermittent bug among the valid reasons

- PR number: 3320
- Source review ID: 6468261721
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023764747
- Concern: Stopping after bounded attempts is a limit on effort, which point 6 says is not a valid reason, and point 2 asks for a blocking constraint that this case does not have in the usual sense.
- Solution: Point 6 adds the example and says the reason is that no known way triggers the bug, not the number of attempts, and that this sentence is the blocking constraint of point 2. Maintainer decision D10.
- Current-tree verification: Read point 6 in the specification.
- Resolution reference: docs(issues): [#3318] name the bug that never appears among the valid reasons
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029066369

### F18 - The EPIC template needs more than one sentence if pull request 3316 merges first

- PR number: 3320
- Source review ID: 6468261721
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023764758
- Concern: The list of sentences is written as complete, but pull request 3316 has more that block completion (the MV criterion and the two-outcome table in both templates, a note, and a sentence in `commit-changes`), and one allowed sentence in the EPIC template cannot satisfy AC10.
- Solution: The list is presented as examples and extended; T1 lists every such sentence from the merged text; in that case only the EPIC template may change for whatever AC10 needs, and the out-of-scope line says the same. Maintainer decision D11.
- Current-tree verification: Read the "If it is merged" bullet, the out-of-scope list and entry D11 in the specification.
- Resolution reference: docs(issues): [#3318] allow the EPIC template changes that AC10 needs
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029066698

### F19 - The pull request description still describes the approved draft

- PR number: 3320
- Source review ID: 6468261721
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023764770
- Concern: The description says the maintainer approved the draft and the five decisions, and mentions neither the later decisions nor the open point; its summary covers only a scenario that cannot be run.
- Solution: Edited the description: the summary covers a result that cannot be observed, and the Files entry names decisions D6 to D12 and the changes not put to the maintainer as questions of their own. The fix is outside the repository tree.
- Current-tree verification: Read the description returned by the GitHub API after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029067027
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029067027

### F20 - Quote the questions behind D7 and D8

- PR number: 3320
- Source review ID: 6468261721
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023764779
- Concern: The quoted answers cover less than D7 and D8 record (the narrowing to two rows, the recheck sentence), the new wording of the last item of point 4 is not listed, and a later reader has only this record of the session.
- Solution: D6 to D8 quote the question and the chosen option with its description; D9 to D12 record the four questions of 2026-12-23, including the change that was listed as not confirmed; a separate list names what was not asked as a question of its own.
- Current-tree verification: Read "Changes after the approval of the draft" in the specification and compared each quoted question and answer with the session.
- Resolution reference: docs(issues): [#3318] quote the questions behind the decisions made after the approval
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029067306

### F21 - The audit record brings the branch commit id back

- PR number: 3320
- Source review ID: 6468261721
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5023764788
- Concern: The F5 and F6 entries of this audit hold the commit id of the pull request 3316 branch inside a `grep` command, and review audits must not cite a branch commit by id.
- Solution: Both entries now verify with the pattern the reviewer proposed, which does not contain the id.
- Current-tree verification: A search of `docs/pr-reviews/pr-3320-review` and of the specification folder for the id finds nothing; `grep -c '(open, head'` on the specification prints 0.
- Resolution reference: docs(pr-reviews): [#3318] verify the log edit without a branch commit id
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029067606

### F22 - Latest review findings are missing

- PR number: 3320
- Source review ID: 6474924188
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029085106
- Concern: At the commit the review read, the audit stops at the reviews of 2026-12-22, while the specification records changes for the second review of `da2ce7` with seven findings; those findings have no audit rows. The reviewer marks it P2.
- Solution: The rows and entries F15 to F21 were added by the audit commit of round 4, which was pushed after the commit the review read. No further change.
- Current-tree verification: Read rows F15 to F21 and their detail entries in this record; `validate-audit-record.py --pr-number 3320` reported 21 rows and 0 failures on that commit.
- Resolution reference: docs(pr-reviews): [#3318] record review round 4 of pull request 3320
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029166417

### F23 - Give an observed failure precedence over BLOCKED

- PR number: 3320
- Source review ID: 6474951396
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029107037
- Concern: After an Infeasible or Trigger only reproduction, a recheck can observe that the bug is still present; the recheck sentence of point 1 classifies every recheck that shows no difference as `BLOCKED`, while point 5 requires an observed failure to be `FAILED`.
- Solution: Point 1 says that a recheck which shows the wrong outcome on the fixed artifact is `FAILED`, and that `BLOCKED` applies only when the run cannot tell the fixed artifact from the broken one. The specification lists the sentence among the changes not put to the maintainer as questions of their own.
- Current-tree verification: Read point 1 and the list under "Changes after the approval of the draft" in the specification.
- Resolution reference: docs(issues): [#3318] give an observed failure in the recheck precedence over BLOCKED
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029166635

### F24 - A bug that appears only sometimes can get a DONE recheck that proves nothing

- PR number: 3320
- Source review ID: 6475472364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029533797
- Concern: The test for the recheck applies only after an Infeasible or Trigger only reproduction, so a bug seen in two of ten attempts is Reproduced and one clean run makes the recheck `DONE`. The test is also loose where it applies: a result can differ and say nothing about the bug.
- Solution: Point 1 says the result has to bear on the bug, and applies the test to a bug that appeared in only some attempts: the evidence records how often it appeared and how many clean attempts followed, and the recheck is `DONE` when that many would be unlikely on the broken artifact, else `BLOCKED`. Scenario M6 covers it. Maintainer decision D14.
- Current-tree verification: Read point 1, scenario M6 and entry D14 in the specification.
- Resolution reference: docs(issues): [#3318] require a recheck that can tell a sometimes-appearing bug is gone
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029650405

### F25 - A bug that only a seam test shows gets two answers

- PR number: 3320
- Source review ID: 6475472364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029533805
- Concern: The sentence that makes a reproduction without the bug `BLOCKED` has no exception for a seam test, so the real-tracker row of #2345 would need an acceptance that point 7 and scenario M3 say is not asked; which run is the recheck is not said.
- Solution: Point 5 has the exception. Point 7 says the real-artifact run keeps its row as Trigger only and `DONE` without an acceptance, and that the recheck that decides is the same observation at the seam on the fixed code. Maintainer decision D13.
- Current-tree verification: Read points 5 and 7 and entry D13 in the specification, and rows M1 to M4 of the closed #2345 specification.
- Resolution reference: docs(issues): [#3318] except a bug that a seam test shows from the BLOCKED rule
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029650769

### F26 - Ask for what makes the attempts convincing

- PR number: 3320
- Source review ID: 6475472364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029533815
- Concern: The reason for a bug that never appears rests on the author's own statements, with no lower limit on attempts; the sentence that the number of attempts is not the reason was neither in the answer quoted in D10 nor listed as not asked; and it is not said whether a recorded CI failure counts as Reproduced.
- Solution: Point 6 asks where and how often the bug was seen, how many attempts were made and under which conditions, and why they could have shown it; running more often or under the same load is tried first; a linked CI failure of the same test on the broken code counts as Reproduced. The sentence about the number of attempts is removed. Maintainer decision D15.
- Current-tree verification: Read point 6 and entry D15 in the specification.
- Resolution reference: docs(issues): [#3318] ask for the evidence that makes the attempts convincing
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029651080

### F27 - Write the statuses as one table, and give the new ones a criterion

- PR number: 3320
- Source review ID: 6475472364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029533825
- Concern: Four points decide the status together, and no criterion covers that a reproduction without the bug is never `FAILED`, that a recheck is `DONE` only when it shows a difference, and that a recheck showing the bug is `FAILED`.
- Solution: Added "Status of each row" with one table for the reproduction and one for the recheck, to be carried by `fix-bug`, and AC12 for the tables and the three rules. Both are listed as not put to the maintainer as a question of their own.
- Current-tree verification: Read the two tables against points 1, 5, 7 and 8, and AC12 with its verification row, in the specification.
- Resolution reference: docs(issues): [#3318] give one table for the status of each row
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029651414

### F28 - The description counts four of these changes, and there are five

- PR number: 3320
- Source review ID: 6475472364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029533836
- Concern: The pull request description says the list has four changes not put to the maintainer, and does not name the one that changes what a status means.
- Solution: Edited the description: it names that change, gives no count any more, and adds decisions D13 to D15. The fix is outside the repository tree.
- Current-tree verification: Read the description returned by the GitHub API after the edit.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029651753
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029651753

### F29 - The commit times in the round 4 log entry are up to a minute late

- PR number: 3320
- Source review ID: 6475472364
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029533850
- Concern: The round 4 log entry gives the six fix commits as 07:07 to 07:12 UTC, while `git log --format=%cI` gives 07:06:21 to 07:11:28.
- Solution: The log is append-only, so the round 6 entry has the correction.
- Current-tree verification: Ran `git log --format=%cI` on the six commits: 07:06:21 to 07:11:28.
- Resolution reference: docs(pr-reviews): [#3318] record review round 6 of pull request 3320
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029652079

### F30 - The tables and the points disagree about the real run beside a seam test

- PR number: 3320
- Source review ID: 6475898195
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5029878985
- Concern: Point 7 says that the rerun of the real artifact beside a seam check looks the same before and after the fix, and the recheck table makes that result `BLOCKED` with an acceptance, while #2345 has such a row as `DONE` and scenario M3 expects no acceptance. Also, point 5 takes a reproduction row out of `BLOCKED` whenever a seam test observed the wrong value, while point 7 and the first table do so only when the real run reached the faulty path.
- Solution: The recheck table gets a row for that rerun: `DONE`, no acceptance, when the check at the seam in its own row shows the right value; point 7 says the same. The exception in point 5 is narrowed to a run that reached the faulty path. The change is in the commit `docs(issues): [#3318] keep the status tables in step with the points for a seam test` of the follow-up pull request.
- Current-tree verification: On `develop` after the merge of #3375, `grep -n "in a real-artifact rerun, while the seam check" .claude/skills/fix-bug/SKILL.md` prints the row with `DONE` and no acceptance.
- Resolution reference: docs(issues): [#3318] keep the status tables in step with the points for a seam test
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3375
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5030163846

### F31 - State the estimate behind "would hardly"

- PR number: 3320
- Source review ID: 6475898195
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6475898195
- Concern: Whether enough clean attempts followed the fix is left to whoever fills in the row, so the evidence should state the estimate and the reviewer of point 9 should check it.
- Solution: Point 1 asks for the estimate and gives the example of the review (ten clean attempts after two failures in ten); point 9 has the reviewer check it. The change is in the commit `docs(issues): [#3318] ask for the estimate behind enough clean attempts` of the follow-up pull request.
- Current-tree verification: On `develop` after the merge of #3375, `grep -n "the estimate that connects them" .claude/skills/fix-bug/SKILL.md` prints one line.
- Resolution reference: docs(issues): [#3318] ask for the estimate behind enough clean attempts
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3375
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-8147507204

### F32 - The table accepts any linked CI failure

- PR number: 3320
- Source review ID: 6475898195
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6475898195
- Concern: The reproduction table accepts "a linked CI failure" while point 6 asks for the same test on the broken code; the commit and the output should be recorded because a linked log can disappear, and no criterion or scenario covers it.
- Solution: The table names the same test on the broken code, point 6 asks for the commit and a copy of the output, and AC13 covers it. The change is in the commit `docs(issues): [#3318] say which CI failure counts as a reproduction` of the follow-up pull request.
- Current-tree verification: On `develop` after the merge of #3375, `grep -n "only when the same test failed on the broken code" .claude/skills/fix-bug/SKILL.md docs/issues/closed/3318-accept-infeasible-bug-evidence/ISSUE.md` prints the bullet of the skill and AC13.
- Resolution reference: docs(issues): [#3318] say which CI failure counts as a reproduction
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3375
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-8147507204

### F33 - Scenario M6 never tests the way to DONE

- PR number: 3320
- Source review ID: 6475898195
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6475898195
- Concern: M6 gives one clean run and then a failing one, so nothing tests that enough clean attempts make the recheck `DONE`.
- Solution: M6 has a third variant with enough clean attempts, whose expected result is `DONE` with the estimate recorded. The change is in the commit `docs(issues): [#3318] test the way to DONE in scenario M6` of the follow-up pull request.
- Current-tree verification: On `develop` after the merge of #3375, `grep -n "forty clean runs" docs/issues/closed/3318-accept-infeasible-bug-evidence/ISSUE.md` prints the M6 row with the third variant.
- Resolution reference: docs(issues): [#3318] test the way to DONE in scenario M6
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3375
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-8147507204

### F34 - Name the fix-bug sentence that D13 changes

- PR number: 3320
- Source review ID: 6475898195
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6475898195
- Concern: `fix-bug` says that a passing automated test does not replace the real-artifact recheck, which D13 changes for a bug that only a seam test shows; the scope does not name that sentence.
- Solution: The scope names the sentence and says what changes in it. The change is in the commit `docs(issues): [#3318] name the recheck sentence of fix-bug in the scope` of the follow-up pull request.
- Current-tree verification: On `develop` after the merge of #3375, read the item for `fix-bug` in the scope of the specification: it names the recheck sentence and what changes in it.
- Resolution reference: docs(issues): [#3318] name the recheck sentence of fix-bug in the scope
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3375
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-8147507204

### F35 - AC12 leaves out "or would hardly"

- PR number: 3320
- Source review ID: 6475898195
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6475898195
- Concern: AC12 says that the broken artifact would not have shown the result, while the table says "would not, or would hardly".
- Solution: AC12 uses the words of the table. The change is in the commit `docs(issues): [#3318] ask for the estimate behind enough clean attempts` of the follow-up pull request.
- Current-tree verification: On `develop` after the merge of #3375, read AC12 in `docs/issues/closed/3318-accept-infeasible-bug-evidence/ISSUE.md`: it has "would not, or would hardly".
- Resolution reference: docs(issues): [#3318] ask for the estimate behind enough clean attempts
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3375
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-8147507204

### F36 - The round 6 log entry names one of two stale acknowledgements

- PR number: 3320
- Source review ID: 6475898195
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6475898195
- Concern: The round 6 entry names the stale `ACK` of `da2ce7` and not the one of `josecelano` on the same head, and no later entry says that the six threads were resolved.
- Solution: The log is append-only, so the entry of this round has both corrections. The change is in the commit `docs(pr-reviews): [#3318] record the post-merge follow-up of pull request 3320` of the follow-up pull request.
- Current-tree verification: On `develop` after the merge of #3375, the round 7 entry of the log below has both corrections.
- Resolution reference: docs(pr-reviews): [#3318] record the post-merge follow-up of pull request 3320
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3375
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-8147507204

## Processing Log

- 2026-12-22 13:51 UTC - Started audit, late: the four fixes were committed (13:43 to 13:47 UTC, commit times) and pushed, and the three replies were posted (13:50 UTC, GitHub `created_at` of the two thread replies), before this record was created. The two threads are not resolved yet.
- 2026-12-22 13:52 UTC - Resolved the two inline threads (F1, F2) after their replies; a GraphQL fetch of the review threads then showed 0 unresolved. `validate-audit-record.py --pr-number 3320` reported 4 rows and 0 failures before this entry was added.
- 2026-12-22 13:56 UTC - Round 2: review 6461254255 re-raised F4 as one body finding, recorded as F5 with `NO_ACTION`. Replied in a pull-request comment (13:56 UTC, GitHub `created_at`), then edited that comment once to correct the time it gives for the correction entry (13:45, not 13:47). The review has no inline thread.
- 2026-12-22 20:19 UTC - Round 3: review 6461418195 (CodeRabbit, one body finding, F6) and review 6461759170 (`da2ce7`, eight inline findings, F7 to F14). The maintainer answered four questions in the session; nine fix commits were made (20:05 to 20:13 UTC, commit times) and pushed, then eight thread replies (20:18 UTC, GitHub `created_at`) and one pull-request comment for F5 and F6 were posted. F5 changed from `NO_ACTION` to `FIXED`: the maintainer decided to rewrite the log entry. The push makes the `ACK` comments of `da2ce7` and `josecelano` on the previous head stale. The eight threads are not resolved yet.
- 2026-12-22 20:20 UTC - Resolved the eight threads of review 6461759170 (F7 to F14) after their replies; a GraphQL fetch then showed 0 unresolved threads. `validate-audit-record.py --pr-number 3320` reported 14 rows and 0 failures before this entry was added.
- 2026-12-23 07:15 UTC - Round 4: review 6468261721 (`da2ce7`, approved, seven inline findings, F15 to F21). The maintainer answered four more questions in the session on 2026-12-23; six fix commits were made (07:07 to 07:12 UTC, commit times) and pushed, the pull request description was edited for F19, and seven thread replies were posted (07:15 UTC, GitHub `created_at`). The verification commands of F5 and F6 were changed for F21. The push makes the `ACK` comments of `josecelano` and `da2ce7` on the previous head stale. The seven threads are not resolved yet.
- 2026-12-23 07:17 UTC - Resolved the seven threads of review 6468261721 (F15 to F21) after their replies; a GraphQL fetch then showed 0 unresolved threads. `validate-audit-record.py --pr-number 3320` reported 21 rows and 0 failures before this entry was added.
- 2026-12-23 07:26 UTC - Round 5: review 6474924188 (Greptile, F22) and review 6474951396 (CodeRabbit, F23), both on the commit before the audit commit of round 4. F22 was already met by that audit commit; F23 got one fix commit (07:22 UTC, commit time), which was pushed. Each reviewer then resolved its own thread (`resolvedBy` in the GraphQL thread data) before a reply existed; a first attempt to reply failed without posting anything, and both replies were posted afterwards on the resolved threads. A GraphQL fetch shows 0 unresolved threads.
- 2026-12-23 08:17 UTC - Round 6: review 6475472364 (`da2ce7`, approved, six inline findings, F24 to F29). The maintainer answered four questions in the session: one last round of fixes before the merge, and decisions D13 to D15. Five commits to the specification were made (08:10 to 08:13 UTC, commit times) and pushed, the description was edited for F28, and six thread replies were posted (from 08:16 to 08:17 UTC, GitHub `createdAt`). The push makes the `ACK` of `da2ce7` on the previous head stale. Correction of the round 4 entry (F29): its six fix commits were made from 07:06 to 07:11 UTC, not 07:07 to 07:12. The threads are not resolved yet; they are resolved after the commit that adds this entry is pushed, because the reply on F29 cites it.
- 2026-12-25 12:53 UTC - Round 7, after the merge: review 6475898195 (`da2ce7`, approved, one inline finding and six smaller points in the body, F30 to F36) was submitted on 2026-12-23 at 08:39:08 UTC, and the pull request merged at 16:16:07 UTC (GitHub times). The maintainer acknowledged the same head at 09:02:22 UTC after the finding was reported to him, so nothing was pushed. The reply on F30, which sends the fix to the implementation, was posted at 09:04 UTC, before the explicit approval of the disposition that the Ownership section now records. Corrections of the round 6 entry (F36): the push also made the `ACK` of `josecelano` of 08:09:17 UTC on the previous head stale, and the six threads of F24 to F29 were resolved after that entry was written and pushed; a GraphQL fetch by 08:20:55 UTC showed 0 unresolved threads.
- 2026-12-28 10:40 UTC - Round 8, follow-up still open: the review of `da2ce7` on pull request #3375 (finding F5 of its audit record) noted that the `FOLLOW_UP` rows F30 to F36 had commit subjects as their `Resolution reference`, where a reply URL belongs, and that F31 to F36 had no reply. A consolidated reply for review 6475898195 was posted on this pull request at 10:38:38 UTC (GitHub `created_at`); it names the seven findings with their disposition and commit. Each row now has that URL as its reference, F30 also the URL of its thread reply, and the commit subject is in `Solution`. The rows stay `FOLLOW_UP` until #3375 merges.
- 2026-12-29 09:42 UTC - Round 9, follow-up closed: pull request #3375 merged on 2026-12-29 at 09:40:17 UTC (GitHub `mergedAt`). F30 to F36 become `FIXED`, with the commit subject as reference and the verification repeated on `develop` after the merge. The reply https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5084248586 was posted on the thread of F30 at 09:42:34 UTC (GitHub `created_at`) and the thread was resolved; a GraphQL fetch shows 0 unresolved threads.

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

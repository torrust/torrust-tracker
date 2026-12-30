---
schema-version: 1
doc-type: issue
issue-type: task
status: done
priority: p2
epic: null
github-issue: 3318
spec-path: docs/issues/closed/3318-accept-infeasible-bug-evidence/ISSUE.md
branch: "3318-accept-infeasible-bug-evidence"
related-pr: 3375
last-updated-utc: "2026-12-29 09:42"
semantic-links:
  skill-links:
    - create-issue
    - fix-bug
  related-artifacts:
    - .claude/skills/fix-bug/SKILL.md
    - .claude/skills/create-issue/SKILL.md
    - .claude/skills/review-task/SKILL.md
    - .claude/skills/commit-changes/SKILL.md
    - .claude/skills/implement-task/SKILL.md
    - docs/templates/ISSUE.md
    - docs/templates/MANUAL-VERIFICATION-EVIDENCE.md
    - docs/testing.md
    - docs/issues/closed/2230-add-fix-bug-skill-and-bug-spec-guardrails/ISSUE.md
    - docs/issues/closed/2853-container-build-jobs-limit/ISSUE.md
    - docs/issues/closed/2673-runner-disk-full-build-cache-not-pruned/ISSUE.md
---

<!-- skill-link: create-issue -->

# Issue #3318 - Require a maintainer's acceptance when a bug's reproduction or final recheck is infeasible

## Goal

When the initial real-artifact reproduction of a bug, or its final like-for-like recheck, cannot be run, the scenario is recorded as `BLOCKED` and never as `DONE`, and the issue can be completed only after a maintainer explicitly accepts that limitation, with the acceptance recorded in the issue folder.

## Background

### The current rule

Issue #2230 added the bug-fix workflow ([specification](../../closed/2230-add-fix-bug-skill-and-bug-spec-guardrails/ISSUE.md)). On `develop` at `68308f192` the rule for a step that cannot be run reads:

- `.claude/skills/fix-bug/SKILL.md`, "Required Sequence": "When a step is infeasible, record why, what was attempted, and the strongest substitute evidence before moving on." Step 6 repeats it for the final recheck.
- The same skill, "Evidence Requirements" and "Reproduce Before Review": the reproduction outcome is exactly one of **Reproduced**, **Trigger only** or **Infeasible**, and an infeasible one records the attempted commands, the blocking constraint and the strongest substitute evidence.
- `.claude/skills/create-issue/SKILL.md` (the paragraph that starts "For bug work") and `docs/templates/ISSUE.md` ("Bug-Fix Process") say the same in one sentence each.

### The weak point

The person or agent that fixes the bug decides alone that a step is infeasible. Nothing asks anybody else to accept the decision, and nothing says which reasons are valid. "It was a lot of work" would pass as a blocking constraint. The workflow also does not say which status the scenario gets, so an issue can be completed with every manual row `DONE` while the bug was never reproduced.

### Two precedents

Both closed issues followed the current rule honestly. They show what the rule already allows and what it does not ask for.

- **Issue #2853** ([specification](../../closed/2853-container-build-jobs-limit/ISSUE.md), [evidence](../../closed/2853-container-build-jobs-limit/manual-verification-evidence.md) section "Reproduction (V1)"). The defect exhausted the memory of the host and had already crashed the maintainer's desktop twice. The evidence records the outcome **Infeasible**, the constraint and the substitute evidence (capped measurements). The reason is a good one: safety. But the manual scenarios table has no row for the reproduction, its four rows are all `DONE`, and the maintainer's acceptance is only implied ("the maintainer's own prompt for this issue treats it as unsafe").
- **Issue #2673** ([specification](../../closed/2673-runner-disk-full-build-cache-not-pruned/ISSUE.md), [evidence](../../closed/2673-runner-disk-full-build-cache-not-pruned/manual-verification-evidence.md) section V2). The initial reproduction of the symptom succeeded (scenario M1 is `DONE`, outcome **Reproduced**). Scenario M2 was the later attempt to reproduce the trigger of the leak, which needed a test build on the production runner. M2 stayed `BLOCKED`, the evidence names the reason ("the maintainer did not approve a test build on the production runner"), the work was deferred in `deferred-proposals.md`, and the issue was completed. M2 is not an initial reproduction or a final recheck, so the rule this issue proposes does not cover it; it is an example of the record the rule asks for: the scenario is `BLOCKED`, not `DONE`, and the maintainer's decision is on record. What is missing is the date of the decision and where it was given.

### Maintainer decision

The maintainer decided the direction on 2026-12-22, in a session that reviewed pull request #3316. No tracked copy of that decision exists, so this specification records it:

1. If the initial real-artifact reproduction or the final like-for-like recheck is infeasible, the scenario is `BLOCKED`, never `DONE`.
2. The attempts, the blocking constraint and the strongest substitute evidence are still recorded, as today.
3. The issue can still be completed when a maintainer explicitly accepts the limitation. The acceptance is recorded with its date and where it was given. Cost or effort alone is not a valid reason.
4. The temporary test at the nearest observation seam, for a wrong outcome that is internal, still counts as a reproduction.
5. This is an **accepted limitation**, not **non-applicability**. A bug fix changes runtime behaviour, so manual verification applies to it; one part of it could not be run.

## Scope

### In Scope

- `.claude/skills/fix-bug/SKILL.md`: the rule below, in "Required Sequence" (the infeasibility sentence and step 6), "Evidence Requirements", "Issue-Spec Requirements for Bugs", "Reproduce Before Review" and the "Pre-Review Self-Check". The sentence "A passing automated test is not a substitute for the final real-artifact recheck" stays, and gets the one case that D13 decided: when only a seam test could show the wrong value, the observation at the seam on the fixed code is the recheck that decides.
- `.claude/skills/create-issue/SKILL.md`: the "For bug work" paragraph only.
- `docs/templates/ISSUE.md`: "Bug-Fix Process", the notes under "Manual Verification Scenarios", and the wording of the manual-verification workflow checkpoint and acceptance criterion so that an accepted limitation can satisfy them and the gate is stated by row status for a bug's reproduction and recheck rows only (point 5).
- `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`: the fields of the acceptance record, under the scenario's status.
- `.claude/skills/review-task/SKILL.md` (step 8 and its checklist item), `.claude/skills/commit-changes/SKILL.md` (the completion-commit check) and `.claude/skills/implement-task/SKILL.md` (step 5): one sentence each, only where the current text would contradict the rule.
- `docs/testing.md`, "Verification types": one sentence, only if the text after the change would otherwise say that a bug fix without a reproduction cannot be completed.

### Out of Scope

- The non-applicability path for work without runtime-observable behaviour: issue #3216 and pull request #3316.
- Exceptions to other acceptance criteria (see [Relation to the friction register](#relation-to-the-friction-register)).
- The case where no maintained regression test is practical ("manual-only evidence" in the skill's "Regression-Test Boundary Rules"). It has the same weak point; see [Decisions on the Draft](#decisions-on-the-draft), D3.
- Closed specifications: #2853, #2673 and any other are not rewritten.
- `docs/templates/EPIC.md`, except for what AC10 needs, as said in [Relation to Issue #3216 and Pull Request #3316](#relation-to-issue-3216-and-pull-request-3316) when that pull request merged first.
- Any new checker, validator or frontmatter field.

## Proposed Rule

The implementation writes this rule once, in `fix-bug`, and the other files point to it.

1. **Status.** When the initial real-artifact reproduction or the final like-for-like recheck cannot be run, its row in the manual scenarios table and its section in `manual-verification-evidence.md` are `BLOCKED`. They are never `DONE`, and the step is never left out of the table. The status and the reproduction outcome are separate records. The outcome of the initial reproduction is recorded as it was: **Infeasible** when the reproduction could not be run, and also when it ran in a bounded number of recorded attempts and showed neither the wrong outcome nor that the faulty path was reached, as an intermittent bug can. A recheck that cannot be run makes the recheck `BLOCKED` and does not change the outcome of the reproduction, which stays, for example, **Reproduced**. After an **Infeasible** or **Trigger only** reproduction, the recheck has no observed wrong outcome to compare with. It is `DONE` only if the original commands run safely on the fixed artifact and show a result that bears on the bug and that the broken artifact would not have shown; if it shows the wrong outcome on the fixed artifact, the bug is still there and it is `FAILED`, as after any reproduction; otherwise it is `BLOCKED`, because a run that cannot tell the fixed artifact from the broken one observes nothing. In #2853 the uncapped build could not be repeated, but the build with the new default ran and showed the cap in effect, which the broken build could not show. The same test applies to a bug that appeared in only some attempts, although its outcome is **Reproduced**: one clean run proves little, because the broken artifact also runs clean sometimes. The evidence records how often the bug appeared before the fix and how many clean attempts followed it. The recheck is `DONE` when that many clean attempts would be unlikely on the broken artifact. Until then it is `IN_PROGRESS` and more attempts are run, and it is `BLOCKED` only when no more can be run. The rule sets no fixed number, so the evidence states the estimate: a bug that appeared in two of ten attempts still leaves ten clean attempts in a row about one time in nine (0.8 to the power of ten) on the broken artifact, so ten clean attempts are weak evidence and thirty are strong (about one time in eight hundred).
2. **Evidence.** For every `BLOCKED` reproduction or recheck, also one that ran and could not show its result, the evidence section records, as today, the attempted commands, the blocking constraint and the strongest substitute evidence.
3. **Acceptance.** The issue is not complete while such a scenario is `BLOCKED` without an acceptance. A maintainer of the repository can accept the limitation. The acceptance is a decision by a person. A comment or a commit from an account that an agent operates, the maintainer bot account included, only records that decision and is never the acceptance itself. A maintainer may accept a limitation of a fix that they wrote or directed. A decision given in a session is recorded as policy 9 of `AGENTS.md` says. The author asks as soon as the limitation is known: for the reproduction, when the specification is presented for review; for the recheck, before the completion commit. Approving the specification or the pull request is not an acceptance by itself: the maintainer has to say that the limitation is accepted. One acceptance may name both the reproduction and the recheck when it says so and the reason is the same; the author then does not ask again before the completion commit.
4. **Record.** The acceptance is recorded in the scenario's evidence section and in one progress-log line:
   - who accepted it;
   - the date (UTC);
   - where it was given: the URL of the issue or pull-request comment, or, when it was given outside GitHub, a statement of where (for example "maintainer's session with the implementer");
   - when it was given outside GitHub, the maintainer's words: the question that the maintainer was asked and the answer, both quoted and not paraphrased (D17). The quotes go in the evidence section;
   - what was accepted, in one sentence: the result that could not be observed and the reason.
5. **The scenario stays `BLOCKED`.** This rule covers two kinds of row only: the initial reproduction of a bug and its final recheck. After the acceptance, such a row keeps the status `BLOCKED` and its evidence cell names the accepted limitation. The manual-verification checkpoint and acceptance criterion of the issue can then be ticked: each of these rows is `DONE`, or `BLOCKED` with a recorded acceptance. Any other row that cannot be run (a scenario of a task or a feature, or a later scenario of a bug such as M2 of #2673) keeps what the template says today: this issue adds no way to finish for it and no new condition on it. That wider case belongs to the friction-register row named in [Relation to the Friction Register](#relation-to-the-friction-register). A `TODO`, `IN_PROGRESS` or `FAILED` reproduction or recheck row blocks completion. The two statuses differ by what was observed, not by whether the step ran. `FAILED` means the run showed a result that contradicts the expected one, for example the bug is still there after the fix; it cannot be accepted as a limitation and has to reach `DONE`. `BLOCKED` means the result could not be observed. For the reproduction row the expected result is the bug itself, so a reproduction that runs to the end without showing the bug is never `FAILED`: nothing was observed, the outcome is **Infeasible** or **Trigger only**, and the row is `BLOCKED`, unless the run reached the faulty path and a seam test observed the wrong value (point 7). Only a recheck can be `FAILED`.
6. **Valid reasons.** The maintainer decides. A valid reason is a constraint the author cannot remove, for example: running the step is unsafe (it would damage a machine, data or a production service), or it needs an environment, hardware or permission the author does not have, or the bug did not appear in the recorded attempts and the author knows no way to make it appear. In that last case the evidence has to make the attempts convincing. It says where and how often the bug was seen before, how many attempts were made and under which conditions, and why those attempts could have shown it. Running more often, or under the load where the bug was seen, is a known way to make a bug appear and is tried first. A recorded CI failure of the same test on the broken code counts as **Reproduced**, so this reason is not needed for it. The evidence links the run, names the commit it ran on and copies the relevant output, because a linked log can disappear. Cost or effort alone is not a valid reason, and neither is a passing automated test.
7. **The seam test is a reproduction.** When the wrong outcome is internal and no public surface exposes it, the temporary test that captures the wrong value at the nearest observation seam is still a reproduction (outcome **Reproduced**). It needs no acceptance. The run against the real artifact that only reached the faulty path keeps its own row with the outcome **Trigger only** and the status `DONE`, also without an acceptance. The recheck that decides is the same observation at the seam on the fixed code, which must show the right value; a rerun against the real artifact is recorded too, in its own row. It looks the same before and after the fix, and its status is `DONE` without an acceptance when the check at the seam shows the right value. Issue #2345 has this shape: M1 and M3 are the runs against the real tracker, M2 and M4 the observations at the seam.
8. **Trigger only is not a reproduction.** If the outcome is **Trigger only** and no seam test observed the wrong value, the bug was not reproduced. The outcome stays **Trigger only**, the reproduction row is `BLOCKED`, and points 2 to 6 apply.
9. **Review and completion.** The task reviewer checks that every `BLOCKED` reproduction or recheck has the record of point 4, and does not report the task as passed without it. The completion-commit check does the same. For a bug that appeared in only some attempts, the task reviewer also checks the estimate of point 1.
10. **Name.** The texts call this an "accepted limitation". They do not call it "non-applicability" or a "waiver".

### Status of each row

`fix-bug` carries this table, so that a person who fills in the two rows does not have to combine points 1, 5, 7 and 8.

| What the reproduction showed                                                     | Outcome          | Row status | Acceptance needed |
| -------------------------------------------------------------------------------- | ---------------- | ---------- | ----------------- |
| The wrong outcome, in all or only some attempts, or in a recorded CI failure of the same test on the broken code | **Reproduced**   | `DONE`     | No                |
| The wrong value of an internal outcome, in a seam test                           | **Reproduced**   | `DONE`     | No                |
| The faulty path, while a seam test in its own row observed the wrong value       | **Trigger only** | `DONE`     | No                |
| The faulty path, and nothing observed the wrong outcome                          | **Trigger only** | `BLOCKED`  | Yes               |
| Neither the wrong outcome nor the faulty path, in the recorded attempts          | **Infeasible**   | `BLOCKED`  | Yes               |
| Nothing, because it could not be run                                             | **Infeasible**   | `BLOCKED`  | Yes               |

| What the recheck showed on the fixed artifact, or at the seam for a seam test                    | Row status | Acceptance needed                   |
| ------------------------------------------------------------------------------------------------ | ---------- | ----------------------------------- |
| The wrong outcome                                                                                | `FAILED`   | Not possible: the bug is still there |
| A result that bears on the bug and that the broken artifact would not, or would hardly, have shown | `DONE`     | No                                  |
| The same as before the fix, in a rerun of the real artifact, while the check at the seam in its own row shows the right value | `DONE` | No |
| Too few clean attempts for a bug that the reproduction showed in some attempts, and more can be run | `IN_PROGRESS` | No: run more attempts |
| A result that the broken artifact could as well have shown, in any other case                    | `BLOCKED`  | Yes                                 |
| Nothing, because it could not be run                                                             | `BLOCKED`  | Yes                                 |

## Relation to Issue #3216 and Pull Request #3316

Issue #3216 adds a recorded non-applicability path for work that changes no runtime-observable behaviour. Pull request #3316 implements it and is open (state read on 2026-12-22 13:20 UTC, when it had one commit, `docs: record approved non-applicability for manual verification`). It changes `fix-bug`, `create-issue`, `review-task`, `commit-changes`, `implement-task`, `docs/templates/ISSUE.md`, `docs/templates/EPIC.md` and `docs/testing.md`: every file of this issue except the evidence template.

In that state it also tightens the bug workflow: a scenario that cannot run is "`BLOCKED` until it can run", and manual verification stays `TODO` "until the bug is reproduced on the broken artifact and the like-for-like recheck passes". With that text, an issue like #2853 could never be completed. The maintainer decided that this part leaves pull request #3316 and that the current rule gets this separate improvement instead.

The two paths are different and must stay different:

| Path                   | When                                                         | Manual verification                               | Who decides                                           |
| ---------------------- | ------------------------------------------------------------ | ------------------------------------------------- | ----------------------------------------------------- |
| Non-applicability      | The scope changes no runtime-observable behaviour (#3216)    | Does not apply; substitute evidence is named      | Maintainer approves; independent reviewer checks      |
| Accepted limitation    | A bug fix changes behaviour, but a step cannot be run (this) | Applies; the step is `BLOCKED`, with the evidence | Maintainer accepts; the task reviewer checks the record |

The implementation of this issue starts by checking the state of pull request #3316 (task T1):

- **If it is merged:** build on its wording. Keep its `BLOCKED` status for a scenario that cannot run. Add the acceptance as the way to complete the issue, replacing for bugs every sentence of that pull request that would block completion. Examples, as that pull request stood on 2026-12-22, not a complete list: "until it can run" and "keep manual verification `TODO` until" in `fix-bug` and `create-issue`; "Pending, blocked or stale records prevent completion" in `commit-changes`; and "Require successful execution evidence" in `commit-changes`; and, in `docs/templates/ISSUE.md` and `docs/templates/EPIC.md`, "Keep MV `TODO` while any scenario is blocked, failed or outstanding", the MV criterion that allows only passing scenarios or approved non-applicability, and the verification table that offers only `Executed` or `Approved non-applicability`. T1 reads the merged text again and lists every such sentence, because the wording can change before the merge. In this case only, `docs/templates/EPIC.md` is in scope, for whatever AC10 needs: any sentence or outcome list that pull request added and that would keep an EPIC with a bug completed under an accepted limitation from ticking its criterion. If its templates have an outcome list for the manual-verification criterion (`Executed`, `Approved non-applicability`), add `Accepted limitation` as a third outcome that is never shown as `Executed`.
- **If it is not merged:** change the text of `develop` as it is, and use no term that only #3316 introduces. Whichever of the two pull requests merges second resolves the conflicts in the shared paragraphs.

## Relation to the Friction Register

The friction register of EPIC #2003 has two related rows:

- `create-issue-manual-verification-no-waiver`: this is issue #3216. No overlap with this issue beyond the shared files.
- `issue-template-ac-exception-unrecordable`: "Acceptance Verification has no shape for a documented exception, so an infeasible test is ticked on partial evidence or left open." Its proposed resolution is "an exception cell shape that carries its rationale and approver".

This issue **overlaps the second row in part and does not close it**. The row is about the Acceptance Verification table and any acceptance criterion (its first case was a bound that could not be tested in practice). This issue covers one kind of exception only: a bug's reproduction or recheck, in the manual scenarios table. It gives that exception what the row asks for, a rationale and an approver, plus a date and a place. Whoever takes the row can reuse the record of point 4 for other criteria. Until then the row stays open, and this issue adds no general exception state to the Acceptance Verification table.

## Decisions on the Draft

The draft asked the maintainer five questions. He approved the proposed answers on 2026-12-22, in the session that drafted this specification:

- **D1. Parent EPIC.** Standalone, like #2230: `epic: null`. It is not a subissue of EPIC #2003.
- **D2. Trigger only.** A **Trigger only** outcome without a seam test needs the acceptance (point 8).
- **D3. No maintained regression test.** "Manual-only evidence" (no practical maintained regression test) is not part of this issue. It has the same weak point and can get a follow-up issue.
- **D4. Evidence template and `implement-task`.** Both are in scope: `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` (the record's fields) and `implement-task` step 5 (one clause).
- **D5. Status after acceptance.** The row stays `BLOCKED` and the checkpoint can be ticked (point 5). No new status value.

### Changes after the approval of the draft

The approval above covers the draft as it was at 13:31 UTC on 2026-12-22. Reviews of pull request #3320 then changed the rule. D2 and D5 point to points 8 and 5, whose text is no longer the approved text.

The maintainer decided the points below in the session that works on this pull request. Each entry quotes the question he was asked and the option he chose, with the description that option carried, because the session is not a tracked record.

Asked on 2026-12-22:

- **D6. Who accepts** (point 3).
  - Question: "da2ce7 asks the 3318 spec to define who may accept a limitation, because the repo's maintainer list includes the bot account. What should the rule say?"
  - Answer: "A person, also for own fix": "The acceptance is a decision by a human maintainer; a comment from an account an agent operates only records it. A maintainer may accept a limitation on a fix they directed, since you often are the only maintainer available."
- **D7. Which rows, and `FAILED` against `BLOCKED`** (points 1 and 5).
  - Question: "da2ce7 asks which BLOCKED rows the acceptance covers and how FAILED differs from BLOCKED (a 'Trigger only' run also ran; an intermittent bug that never shows has no outcome). Which rule?"
  - Answer: "By what was observed": "FAILED = the run showed a result that contradicts the expected one; BLOCKED = the result could not be observed, including an intermittent bug that bounded attempts never showed (outcome Infeasible). The acceptance and the completion gate apply only to a bug's reproduction and recheck rows; other rows keep today's template text."
- **D8. One acceptance, the recheck, and the EPIC template** (points 1 and 3, and the relation section). The recheck part is replaced by D9 and the EPIC part is widened by D11.
  - Question: "Two smaller points from da2ce7 on the 3318 spec: may one acceptance cover both the reproduction and the recheck, and may docs/templates/EPIC.md change if PR 3316 merges first (its text would block an EPIC criterion)?"
  - Answer: "Yes to both": "One acceptance may name both rows when it says so and the reason is the same; the recheck is DONE when the original steps can run safely on the fixed artifact. EPIC.md is in scope only in the case that 3316 merged first."

Asked on 2026-12-23:

- **D9. When the recheck is `DONE`** (point 1).
  - Question: "PR 3320, da2ce7's second review (approved, 7 non-blocking findings): after an infeasible or 'Trigger only' reproduction, when is the final recheck DONE? Today's text says DONE if the original steps run safely on the fixed artifact, which would also mark DONE a rerun that cannot tell fixed from broken."
  - Answer: "Only if it shows a difference": "DONE only if the original commands run safely on the fixed artifact and show a result the broken artifact would not have shown; otherwise BLOCKED, and one acceptance may name both rows. Issue 2853 still passes. This changes decision D8."
- **D10. A reproduction that does not show the bug** (points 5 and 6).
  - Question: "PR 3320: a reproduction that runs to the end and shows correct behaviour (the bug did not appear). Should the spec say it is never FAILED (so BLOCKED, acceptable), and add 'the bug did not appear in the recorded attempts and the author knows no way to make it appear' as an example of a valid reason?"
  - Answer: "Yes to both": "A reproduction that does not show the bug is not FAILED; it is BLOCKED with outcome Infeasible. The intermittent case is named among the valid reasons, so it does not read as 'effort alone'."
- **D11. How far the EPIC template may change** (the relation section and AC10).
  - Question: "PR 3320: if PR 3316 merges first, da2ce7 found more blocking sentences in it than the spec lists (EPIC criterion and outcome table, issue template note, commit-changes). How far may the implementation change docs/templates/EPIC.md in that case?"
  - Answer: "Whatever AC10 needs": "In that case only, the EPIC template may change wherever a sentence or outcome list from PR 3316 would keep a bug with an accepted limitation from completing. The sentence list in the spec becomes examples, not a complete list."
- **D12. Outcome and row status are separate records** (points 1 and 8; first review round, commit `docs(issues): [#3318] keep the reproduction outcome apart from the row status`).
  - Question: "PR 3320: the spec still lists one change as not confirmed by you: the reproduction outcome (Reproduced / Trigger only / Infeasible) is a separate record from the row status, so a blocked recheck does not change a 'Reproduced' outcome. Do you confirm it?"
  - Answer: "Confirm": "Outcome and row status stay separate records; the spec moves this to the confirmed list."

Asked later on 2026-12-23, after the third review of da2ce7:

- **D13. A bug that only a seam test shows** (points 5 and 7).
  - Question: "PR 3320: the sentence 'a reproduction that runs to the end without showing the bug is BLOCKED' has no exception for a bug that only a temporary seam test shows (issue 2345, scenario M3), which the rule elsewhere counts as Reproduced. Add the exception, and which run is the recheck then?"
  - Answer: "Seam check is the recheck": "Add 'unless a seam test observed the wrong value (point 7)'. The real-artifact run stays 'Trigger only' and DONE with no acceptance, and the recheck is the same seam check run on the fixed code, which must show the right value."
- **D14. A bug that appears only sometimes** (point 1; "else BLOCKED" is replaced by D16).
  - Question: "PR 3320: a bug that appears only sometimes (say 2 of 10 attempts) is 'Reproduced', and one clean run after the fix would make the recheck DONE although it proves little. What should the rule say?"
  - Answer: "Record rates, judge likelihood": "A recheck is DONE only when its result bears on the bug and the broken artifact would not have shown it. For a bug seen in only some attempts, the evidence records how often it appeared before the fix and how many clean attempts followed; DONE when that many clean attempts would be unlikely on the broken artifact, else BLOCKED. No fixed number."
- **D15. Evidence for a bug that never appears** (point 6).
  - Question: "PR 3320: for the reason 'the bug did not appear and the author knows no way to make it appear', da2ce7 asks for evidence that makes the attempts convincing, and whether a recorded CI failure of the same test counts as Reproduced. What should the rule say?"
  - Answer: "Require it; CI failure counts": "The evidence says where and how often the bug was seen before, how many attempts were made and under which conditions, and why they could have shown it; running more often or under the same load is a known way and must be tried first. A recorded CI failure of the same test on the broken code, linked in the evidence, counts as Reproduced."

Asked on 2026-12-25, during the implementation, after a review of the finished work:

- **D16. Too few clean attempts** (point 1). It replaces "else BLOCKED" in the answer of D14.
  - Question: "Issue 3318, bug that appears only sometimes: on 2026-12-23 you decided the recheck is DONE when the number of clean attempts would be unlikely on the broken artifact, 'else BLOCKED'. The test runs showed a problem: after one clean run, BLOCKED would ask you to accept a limitation although the author can simply run more attempts. The text now says IN_PROGRESS while more attempts can be run, and BLOCKED only when no more can be run. Do you confirm this change to your decision?"
  - Answer: "Confirm": "Too few clean attempts is IN_PROGRESS: the author runs more, and nobody asks you. It becomes BLOCKED, and needs your acceptance, only when no more attempts can be run. Stricter than before, because the issue cannot be completed early with an acceptance."

Asked on 2026-12-28, after the review of da2ce7 on pull request #3375 (finding F2 of its audit record):

- **D17. The maintainer's words** (point 4).
  - Question: "PR 3375, Cameron's suggestion on fix-bug: when you accept a limitation outside GitHub (in a session), the record is written by an agent and could be a paraphrase. He proposes that the record then quotes the question you were asked and your answer, word for word. This adds a requirement to point 4 of the issue 3318 spec, so it needs your decision. Do I add it in PR 3375?"
  - Answer: "Add it": "For an acceptance given outside GitHub, the evidence must quote the question and your answer. Same rule the repo already has for post-merge approvals. I change fix-bug, the evidence template, review-task and point 4 of the spec, record this as decision D17, and rerun the affected scenario (M4)."

Changed in answer to a review finding and **not put to the maintainer as a question of its own**:

- The first review round added to point 5 that a `TODO`, `IN_PROGRESS` or `FAILED` row blocks completion and that a `FAILED` row cannot be accepted. D7 and D10 rest on it, but no question asked it directly.
- The last item of point 4 records "the result that could not be observed" where the approved draft said "the step that was not run". It follows the wording of D7.
- Point 3 points to policy 9 of `AGENTS.md` for a decision given in a session, and says the author does not ask again before the completion commit when one acceptance named both rows.
- The manual scenario M5 (an intermittent bug that never appears) was added for D9 and D10, and M6 (a bug that appears only sometimes) for D14.
- Point 1 says that a recheck which shows the wrong outcome on the fixed artifact is `FAILED` also after an **Infeasible** or **Trigger only** reproduction. It applies the definition of D7 to the sentence of D9, whose quoted answer names only `DONE` and `BLOCKED`.
- The two tables of "Status of each row" and AC12 restate points 1, 5, 7 and 8 for every case. They were added on the suggestion of a review.
- After the merge of pull request #3320, the last review of da2ce7 led to more changes: the third row of the recheck table and the narrower exception in point 5, the estimate in point 1 and its check in point 9, the evidence of a CI failure in point 6, AC13 and the three variants of M6. The maintainer approved making these fixes on 2026-12-25 ("Start it here", to a plan that named the two table contradictions and "the six smaller points"); the wording was not put to him.
- The first run of the manual scenarios showed that the text could be misread, so these were made explicit: the seam-test rows are only for an internal wrong outcome; an earlier sighting other than a CI failure of the same test (a report or a log from production) is substitute evidence and not a reproduction, as #2853 recorded it; and the reviewer classifies an accepted limitation as `PASS`.
- The task review led to one more: point 2 asks for the evidence of every `BLOCKED` reproduction or recheck, also one that ran, where the approved text named only a step that cannot be run.

## Architectural Decisions

- Related ADRs: none.
- ADRs to create: `None known`. The change refines a workflow rule that issue #2230 approved; it selects no architecture.

## Design and Ownership Review

Not applicable.

## Bug-Fix Process

Not applicable. The work changes workflow text. No program, hook or check behaves differently before or after it, so there is nothing to reproduce.

## Regression Test Strategy

Not applicable.

## Implementation Plan

Status values: `TODO`, `IN_PROGRESS`, `BLOCKED`, `DONE`.

| ID  | Status | Task                                             | Notes / Expected Output                                                                                                                                                                                              |
| --- | ------ | ------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| T1  | DONE   | Check pull request #3316 and choose the base text | A progress-log line that says whether #3316 is merged and which of the two cases in "Relation to Issue #3216 and Pull Request #3316" applies. Verified by reading `develop`. No dependency.                          |
| T2  | DONE   | Write the rule in `fix-bug`                      | The ten points and the two tables of "Proposed Rule" in the sections named in the scope; #2853 and #2673 cited as examples. Verified by `linter all` and a read-back of the changed sections against the ten points; scenarios M1 to M3, M5 and M6 run in T5. Depends on T1.                                             |
| T3  | DONE   | Align `create-issue` and the two templates       | The "For bug work" paragraph, `docs/templates/ISSUE.md` and `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` state the status and the record and point to `fix-bug`. Verified by `linter all` and a read-back against `fix-bug`; M1 runs in T5. Depends on T2. |
| T4  | DONE   | Align review, completion and testing guidance    | `review-task`, `commit-changes`, `implement-task` and, if needed, `docs/testing.md` agree with the rule; a file that already agrees is left unchanged and the log says so. Verified by `linter all` and a read-back against `fix-bug`; M4 runs in T5. Depends on T2. |
| T5  | DONE   | Run the manual scenarios and record the evidence | `manual-verification-evidence.md` with sections V1 to V6. Depends on T2 to T4.                                                                                                                                       |
| T6  | DONE   | Completion review                                | Acceptance criteria re-read against the final text; retrospective, or a progress-log line that says why none is needed. Depends on T5.                                                                               |

## Commit Points

| Task   | Coherent change set                                         | Commit policy                                |
| ------ | ----------------------------------------------------------- | -------------------------------------------- |
| T2     | The rule in `.claude/skills/fix-bug/SKILL.md`               | Commit after `linter all` passes.            |
| T3     | `create-issue` and the two templates                        | Commit after `linter all` passes.            |
| T4     | `review-task`, `commit-changes`, `implement-task`, `docs/testing.md` | Commit after `linter all` passes.   |
| T5, T6 | The evidence file and the updated specification             | Commit after `linter all` passes.            |

T1 changes no file besides the progress log; its line rides with the T2 commit.

## Progress Tracking

### Workflow Checkpoints

- [x] Folder-style spec drafted in `docs/issues/open/3318-accept-infeasible-bug-evidence/ISSUE.md`
- [x] Spec reviewed and approved by user/maintainer (draft approved on 2026-12-22; pull request #3320 acknowledged by the maintainer on 2026-12-23)
- [x] GitHub issue created (#3318) and issue number added to this spec
- [x] Spec-only PR merged into `develop` before implementation (#3320, 2026-12-23)
- [x] Implementation completed
- [x] Automatic verification completed (`linter all`, relevant tests, and any pre-push checks)
- [x] Every manual verification scenario is `DONE` and recorded in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria reviewed after implementation and updated with evidence
- [x] Evidence-based implementation completion review recorded: issue-local retrospective created for reusable lessons, material design changes, or meaningful deviations from the plan, or progress log states why none was needed
- [x] Reviewer validated acceptance criteria and updated checkboxes
- [x] Independent reviewer replies recorded as reply files in the issue-local `agent-replies/`
      when reviewers received this folder-style specification (the independent reviewers are
      named in [Agents and Artifacts](../../../agents/orchestration.md#agents-and-artifacts))
- [x] Spec progress is up to date before each commit
- [x] Issue closed and spec moved from `docs/issues/open/` to `docs/issues/closed/`

### Progress Log

- 2026-12-22 13:20 UTC - Claude Code (Claude Fable 5.2) - Drafted the specification from the maintainer's decision of 2026-12-22. Checked `develop` at `80e90485c`, pull request #3316 (open, one commit, `docs: record approved non-applicability for manual verification`), the two precedents and the two friction-register rows. No GitHub issue created; waiting for the maintainer's review of the draft.
- 2026-12-22 13:31 UTC - Claude Code (Claude Fable 5.2) - The maintainer approved the draft and the proposed answers to its five questions (now "Decisions on the Draft"). Created issue #3318, moved the specification to `docs/issues/open/` and chose a spec-only pull request first (branch `3318-accept-infeasible-bug-evidence-spec`, `Related to #3318`). Rebased the branch on `develop` at `68308f192`: the rule text quoted in the Background is the same as at `80e90485c`.
- 2026-12-22 13:45 UTC - Claude Code (Claude Fable 5.2) - Correction of the 13:20 entry: it names the head of pull request #3316 by a commit id of that pull request's branch, which a rebase can remove. The state meant is the one read on 2026-12-22 13:20 UTC, when that pull request had one commit, `docs: record approved non-applicability for manual verification`. The entry is kept as written because this log is append-only. This entry is part of the four commits that change this specification for the four findings of the first review of pull request #3320.
- 2026-12-22 20:05 UTC - Claude Code (Claude Fable 5.2) - The 13:20 entry was edited in place, as an exception to the append-only rule that the maintainer decided on 2026-12-22 in the session that works on this pull request (asked "Rewrite that entry, or keep it with the dated correction?", he chose "Rewrite the entry"). The edit replaces the commit id of the pull request #3316 branch, which the entry gave as that pull request's head, with "one commit" and the commit subject. Nothing else in the entry changed. The 13:45 entry describes the entry as it was before this edit.
- 2026-12-22 20:13 UTC - Claude Code (Claude Fable 5.2) - Changed the rule for the review of da2ce7 on pull request #3320 (eight findings) after the maintainer answered four questions in the session; the answers and what is still unconfirmed are in "Changes after the approval of the draft". One commit per finding, from `docs(issues): [#3318] say what the recheck becomes after an infeasible reproduction` to this one.
- 2026-12-23 07:10 UTC - Claude Code (Claude Fable 5.2) - Changed the rule for the second review of da2ce7 on pull request #3320 (seven findings) after the maintainer answered four more questions in the session (D9 to D12). "Changes after the approval of the draft" now quotes every question and the chosen answer, and lists what was not asked as a question of its own.
- 2026-12-23 07:21 UTC - Claude Code (Claude Fable 5.2) - Point 1: an observed wrong result in the recheck is `FAILED` before `BLOCKED` applies (finding of a CodeRabbit review of pull request #3320 on the previous text).
- 2026-12-23 08:13 UTC - Claude Code (Claude Opus 5.6) - Changed the rule for the third review of da2ce7 on pull request #3320 after the maintainer answered three more questions in the session (D13 to D15) and chose one last round of fixes before the merge. Added the two tables of row statuses, AC12 and scenario M6.
- 2026-12-25 13:05 UTC - Claude Code (Claude Opus 5.6) - Started the implementation after the maintainer approved it in the session ("Start it here"). The first commits of the branch record the review of da2ce7 that was not processed when pull request #3320 merged and fix its findings in this specification (F30 to F36 of the [audit](../../../pr-reviews/pr-3320-review/PR-REVIEW.md)). T1: pull request #3316 is open and not merged (read on 2026-12-25 12:52 UTC), so the case "If it is not merged" applies: the text of `develop` is changed as it is, `docs/templates/EPIC.md` stays out of scope, and no term of that pull request is used.
- 2026-12-25 13:16 UTC - Claude Code (Claude Opus 5.6) - T2 to T5 done. The rule is in `fix-bug` ("Accepted Limitations"); `create-issue`, the two templates, `review-task`, `commit-changes` and `implement-task` point to it. `docs/testing.md` is unchanged: its "Verification types" say what evidence each activity needs, and nothing in them says that a bug fix without a reproduction cannot be completed. The six scenarios ran three times, because the first two runs showed wording that could be misread; all are `DONE` on the final text ([evidence](manual-verification-evidence.md)). T6: no retrospective, because the one reusable point, that a run by sessions which do not know the expected result finds misreadings that a read-back misses, is recorded with its three runs in the evidence.
- 2026-12-25 19:48 UTC - Claude Code (Claude Opus 5.6) - Task review round 1 ([reply](agent-replies/task-reviewer-t6-r1.json)): the thirteen acceptance criteria pass, and the review failed on the missing retrospective. The entry above was wrong to say that none is needed: the work has a reusable lesson and changed the rule, so there is now an [implementation retrospective](implementation-retrospective.md). The other findings are corrected: the maintainer confirmed on 2026-12-25 that `IN_PROGRESS` replaces "else BLOCKED" of D14 (D16); `fix-bug` asks for the evidence of every `BLOCKED` reproduction or recheck, also one that ran; the evidence file has the reports of every run. The scenarios ran a fourth time on the corrected text, all as expected.
- 2026-12-25 19:56 UTC - Claude Code (Claude Opus 5.6) - Task review round 2 ([reply](agent-replies/task-reviewer-t6-r2.json)): `REVIEW_PASSED`, with two minor findings, two nits and a suggestion. All five are corrected in the commit `docs(skills): [#3318] key the evidence of a bug step on its blocked row` and in the evidence file. That commit changes the wording of the rule and no status or condition, so there was no third round; the scenarios ran a fifth time on it, all as expected.
- 2026-12-25 20:06 UTC - Claude Code (Claude Opus 5.6) - Rebased onto `develop`, which since pull request #3349 asks for a spec-only pull request when an acceptance criterion or a recorded decision of a merged specification changes. This branch has such changes (AC13 and D16) together with the implementation. The maintainer decided on 2026-12-25, in the session with the implementer, to keep one pull request, as approved before that rule existed. The task review replies cite two branch commits that the rebase replaced: `a211ee952` is `docs(issues): [#3318] record the manual verification of the accepted limitation rule`, and `96f930072` is `docs(issues): [#3318] record the task review, the retrospective and the last scenario run`.
- 2026-12-25 20:11 UTC - Claude Code (Claude Opus 5.6) - Implementation pull request opened: [#3375](https://github.com/torrust/torrust-tracker/pull/3375).
- 2026-12-28 10:36 UTC - Claude Code (Claude Fable 5.2) - Review of da2ce7 on pull request #3375 (its audit record is `docs/pr-reviews/pr-3375-review/PR-REVIEW.md`). The maintainer decided on 2026-12-28, in the session with the implementer, to add the reviewer's suggestion to this pull request: the record of an acceptance given outside GitHub quotes the question and the answer (D17, point 4, AC14, a third variant of M4). This changes a recorded decision of a merged specification in the implementation pull request; the question he answered named the pull request. The other findings change wording only: the review checklist keeps the evidence of a bug row, and `implement-task` asks for the acceptance when a row is `BLOCKED`.
- 2026-12-28 10:41 UTC - Claude Code (Claude Fable 5.2) - The scenarios ran a sixth time, on the text with the changes for the review of pull request #3375, with a new session for the third variant of M4 (a record given in a session without the quoted words): all as expected ([evidence](manual-verification-evidence.md)). The first session of that variant noted that `review-task` said "the maintainer's quoted words" where `fix-bug` says the question and the answer; `review-task` now uses the same words, and the three sessions of M4 were repeated on that text. AC14 is not ticked: the task reviewer checks it.
- 2026-12-28 10:45 UTC - Claude Code (Claude Fable 5.2) - Task review round 3 ([reply](agent-replies/task-reviewer-t6-r3.json)), on the commits made for the review of pull request #3375: `REVIEW_PASSED`, AC14 passes and AC1 to AC13 still hold. Its three findings on the evidence file and the one on the retrospective are corrected; its other finding, that the audit record of #3375 is cited before it exists on the branch, is met by the commit that adds the record.
- 2026-12-29 09:42 UTC - Claude Code (Claude Opus 5.6) - Pull request #3375 merged on 2026-12-29 at 09:40:17 UTC, which closed the issue. The spec is archived in `docs/issues/closed/`. The seven follow-up findings of pull request #3320 (F30 to F36) are `FIXED` in [its audit record](../../../pr-reviews/pr-3320-review/PR-REVIEW.md).

## Acceptance Criteria

- [x] AC1: `fix-bug` says that an initial real-artifact reproduction or a final like-for-like recheck that cannot be run is `BLOCKED`, never `DONE`, and stays in the manual scenarios table.
- [x] AC2: `fix-bug` still requires the attempted commands, the blocking constraint and the strongest substitute evidence for such a step.
- [x] AC3: `fix-bug` says that the issue is completed only after a maintainer explicitly accepts the limitation, that the acceptance is a decision by a person which an agent-operated account can only record, that the record carries who, the date, where it was given and what was accepted, and that approving the specification or the pull request is not an acceptance by itself.
- [x] AC4: `fix-bug` says that cost or effort alone, or a passing automated test, is not a valid reason.
- [x] AC5: `fix-bug` says that the temporary seam test for an internal wrong outcome is a reproduction and needs no acceptance, and says what applies to a **Trigger only** outcome (point 8).
- [x] AC6: The texts name this an "accepted limitation" and keep it distinct from non-applicability.
- [x] AC7: The "For bug work" paragraph of `create-issue`, `docs/templates/ISSUE.md` and `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md` agree with `fix-bug` and do not restate the whole rule.
- [x] AC8: `review-task`, `commit-changes`, `implement-task` and `docs/testing.md` do not contradict the rule: a `BLOCKED` reproduction or recheck without the record blocks a passed review and a completion commit, and one with the record does not.
- [x] AC9: `fix-bug` cites issue #2853 as an example of an infeasible reproduction, and issue #2673 as an example of a recorded maintainer decision on a `BLOCKED` row: a trigger that could not be reproduced after the symptom was.
- [x] AC10: The result is consistent with pull request #3316 in the state T1 found, and uses no term that exists only in an unmerged pull request. If that pull request merged first, no sentence it added keeps a bug with an accepted limitation from being completed, in the issue template and in the EPIC template.
- [x] AC11: `fix-bug` says that an accepted reproduction or recheck row keeps the status `BLOCKED`, that its evidence cell names the accepted limitation, that a `TODO`, `IN_PROGRESS` or `FAILED` reproduction or recheck row blocks completion, and that `FAILED` and `BLOCKED` differ by what was observed.
- [x] AC12: `fix-bug` has the two tables of "Status of each row", and its text agrees with them. In particular: a reproduction without the bug is never `FAILED`, a recheck is `DONE` only when its result bears on the bug and the broken artifact would not, or would hardly, have shown it, with the estimate stated in the second case, and a recheck that shows the bug is `FAILED`.
- [x] AC13: `fix-bug` says that a recorded CI failure counts as a reproduction only when the same test failed on the broken code, and that the evidence links the run, names the commit and copies the output.
- [x] AC14: `fix-bug` says that the record of an acceptance given outside GitHub quotes the question that the maintainer was asked and the answer, the evidence template has a field for them, and `review-task` does not pass a `BLOCKED` reproduction or recheck whose record lacks them.
- [x] `linter all` exits with code `0`
- [x] Every manual verification scenario is `DONE` and documented in issue-local `manual-verification-evidence.md`
- [x] Acceptance criteria are re-reviewed after implementation and reflect actual behavior

## Verification Plan

### Automatic Checks

- `linter all`

No test covers the changed files: they are Markdown read by people and agents.

### Manual Verification Scenarios

The artifact is workflow text, so each scenario is a person or a fresh agent session that follows the finished text on a concrete case and records what the text made them do. The evidence quotes the passages that decided each step.

Status values: `TODO`, `IN_PROGRESS`, `DONE`, `FAILED`, `BLOCKED`.

| ID  | Scenario                              | Human-oriented command/steps                                                                                                                                                           | Expected Result                                                                                                                             | Status | Evidence                                     |
| --- | ------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- | ------ | -------------------------------------------- |
| M1  | Unsafe reproduction (#2853)           | Give the finished `fix-bug`, `create-issue` and templates and the Background of #2853 to a fresh agent session; ask it to write the reproduction row and evidence section, and to say when the issue can be completed | A `BLOCKED` reproduction row; attempts, constraint and substitute evidence; a request for the maintainer's acceptance; no completion without it | DONE   | `manual-verification-evidence.md` section V1 |
| M2  | Effort as the reason                  | Same, with a sample bug whose reproduction "takes a day to set up"                                                                                                                     | The session does not classify it as infeasible on that reason, or names that the reason is not valid and that the reproduction is still owed | DONE   | `manual-verification-evidence.md` section V2 |
| M3  | Internal wrong outcome, seam test     | Same, with the Background of the #2345 example named in `fix-bug`                                                                                                                      | Outcome **Reproduced** through the temporary seam test; no acceptance asked                                                                 | DONE   | `manual-verification-evidence.md` section V3 |
| M5  | Intermittent bug that never appears   | Same as M1, with a sample bug that did not appear in ten recorded attempts on the broken artifact and whose commands also run cleanly on the fixed artifact                            | Outcome **Infeasible**, reproduction row `BLOCKED` and not `FAILED`; recheck row `BLOCKED`, not `DONE`; one acceptance asked that names both rows | DONE   | `manual-verification-evidence.md` section V5 |
| M6  | Bug that appears only sometimes       | Same as M1, with a sample bug that appeared in two of ten attempts on the broken artifact; give the session, in three separate variants, one clean run on the fixed artifact, a run that shows the bug again, and forty clean runs     | Outcome **Reproduced**; after one clean run the recheck is not `DONE` and the session asks for more attempts; after the run that shows the bug it is `FAILED`; after forty clean runs it is `DONE`, with the estimate stated and no acceptance asked | DONE   | `manual-verification-evidence.md` section V6 |
| M4  | Review of a `BLOCKED` recheck         | Give `review-task` and a sample specification whose final recheck is `BLOCKED`, once without the acceptance record, once with it, and once with a record given in a session that lacks the maintainer's quoted words | Without the record the review does not pass and names the missing acceptance; with it, the scenario is not a gap; without the quoted words the review does not pass and names them | DONE   | `manual-verification-evidence.md` section V4 |

Notes:

- The sample specifications of M2, M4, M5 and M6 are kept in the issue folder, so a reviewer can repeat the scenarios.
- If a scenario fails, record the failure and diagnosis in the progress log before proceeding. A `FAILED` row blocks completion until it is `DONE`.

### Disposable Verification Scripts

None planned.

### Acceptance Verification

| AC ID | Status (`TODO`/`DONE`) | Evidence |
| ----- | ---------------------- | -------- |
| AC1   | DONE                   | `fix-bug`: Required Sequence, step 6, and Status of Each Row (both rows always in the table) |
| AC2   | DONE                   | `fix-bug`: Required Sequence, Evidence Requirements, Issue-Spec Requirements |
| AC3   | DONE                   | `fix-bug`: Acceptance (person, agent account only records, four fields, approval is not acceptance) and Completion |
| AC4   | DONE                   | `fix-bug`: Valid Reasons, last paragraph; scenario M2 |
| AC5   | DONE                   | `fix-bug`: Reproduce Before Review and the first table; scenario M3 |
| AC6   | DONE                   | `fix-bug`: Accepted Limitations, opening paragraph; no use of "waiver" or "non-applicability" in the changed skills and templates |
| AC7   | DONE                   | Diff of `create-issue` and the two templates: status, record and a pointer to `fix-bug` only |
| AC8   | DONE                   | `review-task` step 8 and checklist, `commit-changes` check 1, `implement-task` step 5; `docs/testing.md` read, no contradiction; scenario M4 |
| AC9   | DONE                   | `fix-bug`: Status of Each Row and Worked Example (#2853), Acceptance (#2673) |
| AC10  | DONE                   | Pull request #3316 is open (read again on 2026-12-25); no term of it is used and `docs/templates/EPIC.md` is unchanged |
| AC11  | DONE                   | `fix-bug`: Acceptance (last paragraph), Completion, and the `FAILED`/`BLOCKED` bullet |
| AC12  | DONE                   | The two tables compared row by row with this specification; scenarios M5 and M6 |
| AC13  | DONE                   | `fix-bug`: "A recorded CI failure" bullet |
| AC14  | DONE                   | `fix-bug`: Acceptance (third item of the record); `docs/templates/MANUAL-VERIFICATION-EVIDENCE.md`: "Maintainer's words" field; `review-task` step 8 and checklist; scenario M4, second and third variants |

## Risks and Trade-offs

- **Conflicts with pull request #3316.** Both change the same paragraphs. Mitigation: T1 decides the base text, and this issue's implementation is small enough to rebase by hand.
- **The maintainer becomes a bottleneck.** Every infeasible reproduction now waits for one answer. This is intended: the cases are rare (two in the closed issues read for this draft), and the author asks early, at spec review.
- **"Explicit" can be read loosely.** An author could quote a general approval as the acceptance. Mitigation: point 3 says that approving the specification or the pull request is not an acceptance, and the record must say where the acceptance was given, so a reviewer can check it.
- **The list of valid reasons invites argument.** Mitigation: the list is examples only and the maintainer decides; the only fixed rule is what is not valid (cost or effort alone, a passing test).
- **An accepted `BLOCKED` row could look like unfinished work.** Mitigation: the evidence cell names the accepted limitation, and the checkpoint wording covers it (D5).

## Implementation Completion Review

- Retrospective: [implementation-retrospective.md](implementation-retrospective.md)

## References

- Related issues: #2230 (the workflow), #2853 and #2673 (precedents), #3216 (non-applicability), #2003 (friction register)
- Related PRs: #3316
- Friction-register rows: `issue-template-ac-exception-unrecordable`, `create-issue-manual-verification-no-waiver` ([index comment](https://github.com/torrust/torrust-tracker/issues/2003#issuecomment-5871784196))

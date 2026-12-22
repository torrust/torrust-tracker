---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md
---

<!-- skill-link: process-pr-review -->

# PR #3305 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3305>.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: N/A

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
- When the current identity cannot resolve a thread (`viewerCanResolve` is `false`), keep the
  disposition established from the current tree and record `Thread state=OPEN`. The reviewer or PR
  author resolves it; permission says nothing about whether the concern was fixed.

## Findings

F1 to F10 come from review 6388660976 by `da2ce7`, an approval of the head `docs(issues): narrow the CodeRabbit audit-record spec to the PR description sentence`. Its body repeats F8 and makes no other request. F11 to F15 come from review 6466300708 by `da2ce7`, an approval of the head `docs(pr-reviews): record the replies of review round 1 of PR 3305`; its body repeats F13, F14 and F15 and makes no other request. F16 to F19 come from review 6466581877 by `coderabbitai[bot]`: F16 and F17 are inline, F18 and F19 are in its body. F20 to F24 come from review 6467132555 by `da2ce7`, an approval of the head `docs(pr-reviews): record the replies of review round 3 of PR 3305`; its body makes no other request. Review 6358270877 by `claude[bot]` and the summary comment of `coderabbitai[bot]` hold no finding and have no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3305-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3305-f2 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3305-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3305-f4 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3305-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3305-f6 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3305-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3305-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3305-f9 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3305-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3305-f11 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3305-f12 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3305-f13 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3305-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3305-f15 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3305-f16 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3305-f17 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3305-f18 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F19 | review-finding:pr-3305-f19 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F20 | review-finding:pr-3305-f20 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3305-f21 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3305-f22 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3305-f23 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3305-f24 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The chosen option was already tried on PR 3275 and the check failed again

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115315
- Concern: The options table calls the description sentence unproven, but review 6336985729, submitted after the description edit on PR 3275, still carries the failed check. The outcome, the proposed sentence and how it differs should be in the specification, so the maintainer can confirm the option.
- Solution: The new section "The trial on PR 3275" records the outcome, the old wording and the proposed sentence, which claims the file is in scope instead of answering that no requirement covers it. The maintainer confirmed on 2026-12-22, in the session chat, that Option E stays first with the new wording.
- Current-tree verification: `grep -c '^## The trial on PR 3275$' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`; `gh-bot api repos/torrust/torrust-tracker/pulls/3275/reviews/6336985729 --jq .submitted_at` prints `2026-12-14T18:23:56Z`.
- Resolution reference: `docs(issues): record the failed trial of the description sentence and set its owner and success rule`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021655905

### F2 - `open-pull-request` runs before any audit record exists

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115348
- Concern: No pull request opens with an audit record, and `open-pull-request` forbids describing changes that are not in the diff, so the sentence cannot live there and M1 cannot be done as written.
- Solution: `process-pr-review` is the owner, at the point where it creates the record; the author edits the description before pushing the record. The scope, T1, AC1 and M1 follow that order.
- Current-tree verification: Read the In Scope list, T1, AC1 and M1 of the specification: each names `process-pr-review` or the order record, description, push.
- Resolution reference: `docs(issues): record the failed trial of the description sentence and set its owner and success rule`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021656413

### F3 - One passing run would not show that the sentence worked

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115356
- Concern: Few audit records mention the check, so "on every pull request" is not supported and a pass may happen without the sentence. The specification should say how many passes count, and the test pull request needs a linked issue.
- Solution: The Goal no longer says every pull request, and the Background gives the counts on `develop`. Success is three completed runs without a failed check; the first failure means Option A. M1 asks for a pull request with a linked issue.
- Current-tree verification: On `develop` on 2026-12-22, `git grep -l -i 'out of scope changes' torrust/develop -- 'docs/pr-reviews/*/PR-REVIEW.md'` lists the records of PRs 3041, 3061, 3078, 3245 and 3275; AC2 and M1 state the three runs.
- Resolution reference: `docs(issues): record the failed trial of the description sentence and set its owner and success rule`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021656851

### F4 - The fallback is not what the cited decision records

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115366
- Concern: The decision of 2026-12-14 says only that the audit record stays in PR 3275. It does not say to ignore the check or to answer it once per pull request.
- Solution: Option A is described as the process as it stands, where every re-raise gets its own row and detail entry, and the Background quotes the decision as recorded. No new rule is added.
- Current-tree verification: `grep -c 'once per pull request' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `0`.
- Resolution reference: `docs(issues): describe the fallback as the current process and say where decisions were given`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021657271

### F5 - The decisions do not say where they were given

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115379
- Concern: Policy 9 of `AGENTS.md` asks for the date and the place of a decision given in a session; the specification gives only the date.
- Solution: The Decisions section says that they were given in the chat of the session that drafted the specification, and the decision of 2026-12-22 says the same. The checkpoint points to that section.
- Current-tree verification: Read the first line of the Decisions section and its item 4.
- Resolution reference: `docs(issues): describe the fallback as the current process and say where decisions were given`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021657713

### F6 - Three statements in the check of the process docs are wrong

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115392
- Concern: #3263 belongs to EPIC #2003; `.github/skills/` holds only redirect stubs since #2866; the ADR names the service and a command, not the bot's login. The frontmatter points to a stub.
- Solution: The three statements are corrected and the frontmatter points to `.claude/skills/create-issue/SKILL.md`.
- Current-tree verification: `grep '^epic:' docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md` prints `epic: 2003`; `grep -c 'github/skills/dev' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `0`.
- Resolution reference: `docs(issues): correct the process-doc statements and drop text about removed experiments`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021658069

### F7 - The checkpoints no longer match `create-issue`

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115404
- Concern: The commit that narrowed the specification removed the evidence file, the condition for a retrospective and the issue before implementation, and the log entry did not say so.
- Solution: The three parts are restored, and a new progress-log entry names what the earlier commit removed.
- Current-tree verification: `manual-verification-evidence.md` is in the checkpoint, M1 and the acceptance table; the completion review names `implementation-retrospective.md`; the checkpoint puts the GitHub issue before implementation.
- Resolution reference: `docs(issues): restore the evidence, retrospective and issue steps of the spec`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021658470

### F8 - The pull request description is out of date with the decision

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115418
- Concern: The description says a custom check comes second and that decisions are open, and it lacks the files touched and the validation performed.
- Solution: The description is rewritten: it states the decisions, the files touched and the validation. The change is outside the repository tree.
- Current-tree verification: `gh-bot api repos/torrust/torrust-tracker/pulls/3305 --jq '.body|contains("open decisions")'` prints `false`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021658944
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021658944

### F9 - The path renders without `<N>`

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115428
- Concern: Escaped backticks show as literal characters, and GitHub drops `<N>` as an HTML tag.
- Solution: The backslashes are removed on both lines.
- Current-tree verification: `grep -cF '\' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `0`.
- Resolution reference: `docs(issues): render the audit record path of the requirement for the future agent`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021659383

### F10 - Some text still describes the removed experiments

- PR number: 3305
- Source review ID: 6388660976
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r4960115440
- Concern: Four places date from before the decision; the last one leaves open which process docs the chosen option makes stale.
- Solution: The texts are updated, and the section says that Option E makes only `process-pr-review` stale.
- Current-tree verification: `grep -c 'must be tested' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `0`; `grep -c 'while experiments run' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `0`.
- Resolution reference: `docs(issues): correct the process-doc statements and drop text about removed experiments`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5021659773

### F11 - The records differ on what the decision of 2026-12-22 covers

- PR number: 3305
- Source review ID: 6466300708
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022143767
- Concern: Item 4 of the decisions says that the maintainer decided the wording and the success rule, but the progress log lists the rule among the author's changes. No comment by the maintainer states the decision.
- Solution: The rule is part of the decision: the question the maintainer answered in the session chat proposed the new wording, three completed runs with no failure as success, and Option A at the first failure. An appended log entry corrects the entry of 17:51 UTC, and item 4 states the rule and says that the way runs are counted is the author's proposal. No comment by the maintainer is claimed.
- Current-tree verification: Read item 4 of the Decisions section and the progress-log entry that starts with "Correction of the entry of 17:51 UTC".
- Resolution reference: `docs(issues): say that the success rule is part of the decision of 2026-12-22`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022250421

### F12 - Three passes are likely even if the sentence does nothing

- PR number: 3305
- Source review ID: 6466300708
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022143776
- Concern: With five flags in 90 records, three runs would often pass without the sentence, so a success is weak evidence.
- Solution: The rule stays, but a success is recorded as "not flagged in three runs", not as proof, and a later flag that names the audit record reopens the question.
- Current-tree verification: Read the last item of "How the trial is counted" and AC2.
- Resolution reference: `docs(issues): define how the trial is counted and remove the sentence when it fails`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022250835

### F13 - Nothing removes the sentence if the trial fails

- PR number: 3305
- Source review ID: 6466300708
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022143785
- Concern: Option A is the process without the sentence, but no task takes it out of `process-pr-review` after a failure or when CodeRabbit is replaced.
- Solution: The scope, T2 and AC2 remove the sentence at the first failure; the options table and the last risk say that it goes when CodeRabbit does.
- Current-tree verification: `grep -c 'nothing to remove' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `0`; T2, AC2 and the last risk name the removal.
- Resolution reference: `docs(issues): define how the trial is counted and remove the sentence when it fails`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022251319

### F14 - The commit point of T2 leaves out the evidence file and where it is committed

- PR number: 3305
- Source review ID: 6466300708
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022143794
- Concern: The row names only the progress log. Evidence committed on the pull request under test would be one more file outside its linked issue and could fail the check.
- Solution: The row names `manual-verification-evidence.md` and says that it is committed on a branch of this issue, never on the pull request under test.
- Current-tree verification: Read the T2 row of the Commit Points table.
- Resolution reference: `docs(issues): name the evidence file and its branch in the commit point of the trial`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022251779

### F15 - A run and a failed run are not defined the same way everywhere

- PR number: 3305
- Source review ID: 6466300708
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022143806
- Concern: The text does not settle whether one pull request can give several runs, whether a linked issue is needed, whether PR 3305 counts, which failure ends the trial, or what to quote for a pass.
- Solution: "How the trial is counted", below M1, defines a run (at most one for each pull request, with a linked issue, on a pull request opened after T1 merges, so PR 3305 does not count), a failure (the check fails and names the audit record) and the evidence of a pass. The scope, T2, AC2 and M1 point to it.
- Current-tree verification: `grep -c 'How the trial is counted' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `5`.
- Resolution reference: `docs(issues): define how the trial is counted and remove the sentence when it fails`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022252240

### F16 - The counted review may not contain the audit record

- PR number: 3305
- Source review ID: 6466581877
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022379317
- Concern: A review of the earlier head can finish after the push of the audit record. The rule would count its passing check and skip the later review that did see the record.
- Solution: A run is now the first completed review whose reviewed commit contains the audit record, and the text says that a review of an earlier commit does not count.
- Current-tree verification: Read the conditions of a run in "How the trial is counted": the reviewed commit contains the audit record.
- Resolution reference: `docs(issues): count only reviews of a commit that contains the audit record`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022490707

### F17 - The F15 summary gives the merge of T1 as the cutoff, not the opening of the pull request

- PR number: 3305
- Source review ID: 6466581877
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022379329
- Concern: The Solution of F15 said that a run counts after T1 merges, while the specification excludes every pull request opened before that merge.
- Solution: The Solution of F15 now says that the pull request is opened after T1 merges, as the specification does.
- Current-tree verification: Read the Solution line of F15 in this record.
- Resolution reference: `docs(pr-reviews): correct the F6 command and the F15 summary in the audit of PR 3305`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022491126

### F18 - The bug-fix sections do not say why the workflow does not apply

- PR number: 3305
- Source review ID: 6466581877
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#pullrequestreview-6466581877
- Concern: The draft calls the flag a false positive but marks the bug-fix and regression-test sections as not applicable, without the mapping to the `fix-bug` workflow.
- Solution: Both sections give the reason (the behavior belongs to an external service) and name what does apply: the recorded reproduction, M1 as the recheck and substitute evidence, and a new count if the sentence changes.
- Current-tree verification: Read the Bug-Fix Process and Regression Test Strategy sections: both give the reason. F20 later replaced the list of parts that apply with a plain "Not applicable".
- Resolution reference: `docs(issues): say which parts of the bug-fix workflow apply to the false positive`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#issuecomment-7964016982

### F19 - The recorded output of the F6 command lacks the line number

- PR number: 3305
- Source review ID: 6466581877
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#pullrequestreview-6466581877
- Concern: The verification of F6 used `grep -n`, which prints `7:epic: 2003`, not the recorded `epic: 2003`.
- Solution: The command no longer uses `-n`, so it prints what the record says.
- Current-tree verification: `grep '^epic:' docs/issues/open/3263-2003-reviewer-allowlist-for-pr-review/ISSUE.md` prints `epic: 2003`.
- Resolution reference: `docs(pr-reviews): correct the F6 command and the F15 summary in the audit of PR 3305`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#issuecomment-7964016982

### F20 - The bug-fix section says "Not applicable" and then applies the workflow

- PR number: 3305
- Source review ID: 6467132555
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022831926
- Concern: "Not applicable in full" can be read two ways, and the list below it says "covered" for a reproduction that is not in an evidence file.
- Solution: The first reading is chosen: plain "Not applicable", because this repository has no defect to fix. The list is removed, and the regression-test section gives the same reason.
- Current-tree verification: `grep -c 'Not applicable in full' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `0`.
- Resolution reference: `docs(issues): say plainly that the bug-fix workflow does not apply`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022939557

### F21 - AC1 cannot hold after a failed trial

- PR number: 3305
- Source review ID: 6467132555
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022831948
- Concern: AC1 requires the sentence in the skill, and AC2 requires its removal at the first failure.
- Solution: AC1 is limited to the change that T1 makes.
- Current-tree verification: `grep -c 'AC1: T1 added the sentence' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): limit AC1 to the change that T1 makes`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022940102

### F22 - Three cases can still be counted differently

- PR number: 3305
- Source review ID: 6467132555
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022831957
- Concern: The text does not say that only a linked issue the service finds makes the check run, whether an inconclusive review uses up a pull request, or, in the counting section, that a changed sentence restarts the count.
- Solution: The three cases are in "How the trial is counted": a skipped check is not a run and runs are expected only with a closing keyword; a review that does not meet the conditions uses nothing up; a changed sentence restarts the count, but not after a failure.
- Current-tree verification: Read items 2, 3 and 6 of that section. The descriptions of PRs 3041, 3061, 3078, 3245 and 3275 each contain a `Closes #N` line.
- Resolution reference: `docs(issues): close the cases in which the trial could be counted differently`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022940632

### F23 - A flag outside the counted review has no effect on the trial

- PR number: 3305
- Source review ID: 6467132555
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022831970
- Concern: A failure had to be a run, so a later review of the same pull request could flag the audit record without ending the trial.
- Solution: Any completed review whose check names the audit record while the description carries the sentence is a failure and ends the trial, whether or not it counts as a run.
- Current-tree verification: `grep -c 'whether or not that review counts as a run' docs/issues/drafts/coderabbit-audit-record-out-of-scope-check/ISSUE.md` prints `1`.
- Resolution reference: `docs(issues): close the cases in which the trial could be counted differently`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022941101

### F24 - The evidence of a pass does not show which commit was reviewed

- PR number: 3305
- Source review ID: 6467132555
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022831980
- Concern: The result stands only in a summary comment that the service edits in place, and after a rate-limited push it still shows the result of an earlier commit.
- Solution: The evidence is the URL, the reviewed commit and the quoted explanation, saved before the next push.
- Current-tree verification: Read the item "Evidence of a run" of that section.
- Resolution reference: `docs(issues): close the cases in which the trial could be counted differently`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3305#discussion_r5022941584

## Processing Log

- 2026-12-22 17:56 UTC - Started audit. Claude Code (Opus 5.6). Round 1: review 6388660976, findings F1 to F10, all valid; the fixes are committed and not yet pushed.
- 2026-12-22 18:01 UTC - Claude Code (Opus 5.6). The round 1 fixes are pushed and the pull request description is edited (F8). Replied on the ten threads, resolved them and recorded the reply URLs. Corrected the verification command of F9, which the installed `grep` rejected.
- 2026-12-22 18:45 UTC - Claude Code (Opus 5.6). Round 2: review 6466300708, findings F11 to F15, all valid; the fixes are committed and not yet pushed.
- 2026-12-22 18:49 UTC - Claude Code (Opus 5.6). The round 2 fixes are pushed and the success rule in the pull request description is updated. Replied on the five threads, resolved them and recorded the reply URLs. Corrected the count in the verification of F15.
- 2026-12-22 19:04 UTC - Claude Code (Opus 5.6). Round 3: review 6466581877 by `coderabbitai[bot]`, findings F16 to F19, all valid; the fixes are committed and not yet pushed. The verification command of F6 and the Solution of F15 were corrected in their detail entries (F19, F17).
- 2026-12-22 19:08 UTC - Claude Code (Opus 5.6). The round 3 fixes are pushed. Replied on the threads of F16 and F17 and resolved them, answered F18 and F19 in one conversation comment and recorded the reply URLs. Replaced the verification of F17, a `grep` that matched its own text.
- 2026-12-22 19:39 UTC - Claude Code (Opus 5.6). Round 4: review 6467132555, findings F20 to F24, all valid; the fixes are committed and not yet pushed. The verifications of F16 and F18 were updated, because the fixes of this round changed the text they quoted.
- 2026-12-22 19:42 UTC - Claude Code (Opus 5.6). The round 4 fixes are pushed. Replied on the five threads, resolved them and recorded the reply URLs.

## Completion Rules

- Re-derive the reply claim against the current tree before replying or resolving a thread.
- Reply on every resolvable thread before resolving it.
- For an outdated thread whose concern was fixed, record `Disposition=FIXED` and
  `Thread state=RESOLVED`, even if GitHub marks the thread outdated after the push. For a
  duplicate, superseded, or no-change in-PR thread, reply exactly
  `Superseded by <FindingId>: <reason>.`, record `Disposition=NO_ACTION` and
  `Thread state=SUPERSEDED`, then resolve it. A post-merge `NO_ACTION` requires maintainer
  approval to decline the follow-up work. When the current identity cannot resolve a thread
  (`viewerCanResolve` is `false`), still reply, keep the disposition established from the current
  tree, and record `Thread state=OPEN`; the reviewer or PR author resolves it.
- A consolidated PR conversation response may cover multiple review rounds only when it names
  every review ID and every finding ID with its disposition and resolution reference. Record its
  durable URL in each related row.
- Cite a fix by its unique Conventional Commit subject or durable reply URL, never by a branch SHA
  that can change after a rebase.
- Refresh review threads using GraphQL and confirm that no unresolved actionable thread remains.

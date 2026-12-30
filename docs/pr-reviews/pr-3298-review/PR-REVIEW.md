---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3298 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3298.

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

Review 6388659170 of da2ce7 (`CHANGES_REQUESTED`, on the head whose commit subject is `docs(issues): [#3137] record the run of the wait loop on the implementation pull request`) holds seven findings, each in its own inline thread; its body is a summary with no actionable assertion, so no finding row comes from it. Review 6356105278 of `claude[bot]` has no row either, for its content: its body only says that the automated review is disabled for a pull request from a fork and that a maintainer can comment to run a one-time review, and it has no inline comment (read on 2026-12-17).

Review 6389093902 of `coderabbitai[bot]` (`COMMENTED`, round 2) holds two findings in one inline comment, recorded as F8 and F9 with one reply each.

Review 6389323500 of `coderabbitai[bot]` (`COMMENTED`, round 3) holds one finding, recorded as F10.

Review 6389802706 of `da2ce7` (`APPROVED`, round 4) holds seven inline findings (F11 to F17) and two nits in its body about the pull request description (F18 and F19, no thread: `NON_RESOLVABLE`). CodeRabbit's analysis comments on the threads of F8 and F10 (reviews 6389383098 and 6389435929) hold no finding and have no row.

Review 6390155356 of `coderabbitai[bot]` (`COMMENTED`, round 5) holds one finding, recorded as F20.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3298-f1 | da2ce7 | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3298-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3298-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3298-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3298-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3298-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3298-f7 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3298-f8 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3298-f9 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3298-f10 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3298-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3298-f12 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3298-f13 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3298-f14 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3298-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3298-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3298-f17 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3298-f18 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F19 | review-finding:pr-3298-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F20 | review-finding:pr-3298-f20 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The loop never ends when the pull request is closed or merged after its head is in `noted`

- PR number: 3298
- Source review ID: 6388659170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960113842
- Concern: With `noted` set, the loop ended only when the checks finished, a different head waited past the grace time, or a `gh` call failed. The loop never read the state of the pull request, so a pull request closed or merged while its runs still waited for approval left the loop running without end, three `gh` calls a minute, and an agent that only waits for the checks was never woken. The loop of `develop` ended on its first pass in that case.
- Solution: The `gh pr view` call now reads `headRefOid,state` and the loop ends with "the pull request is <state>" on a state other than `OPEN`, after the test for finished checks, as the review proposed. The skill names the new end in the sentence that lists when the loop ends and in the line that tells what to do with the last line of the file. Decision 4, the introducing sentence and the proposed loop of the specification, AC3 and the M2 row name it too, and the verification script prints a state and has two new cases (closed while its runs wait, merged while its checks are pending).
- Current-tree verification: Ran `sh docs/issues/open/3137-do-not-block-on-workflow-run-approval/verify-approval-wait.sh`: eight `PASS` lines, exit 0. On a copy of the skill without the line `[ "$state" = OPEN ] || ...` the two new cases fail (21 passes, the stop of the script). `grep -n state .claude/skills/watch-pull-request-checks/SKILL.md` shows the `--json headRefOid,state` call (line 89), `state=${view#* }` (line 92) and the test (line 101).
- Resolution reference: docs(watch-pull-request-checks): [#3137] end the wait loop when the pull request is closed or merged
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960334238

### F2 - Item 2 does not say "after a few minutes" or that the author cannot approve

- PR number: 3298
- Source review ID: 6388659170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960113872
- Concern: AC2 asks for both skills to say that the author cannot approve the runs and that the contributor is told after a few minutes. Item 2 of "Watching the Checks" said neither, so an agent that reads it alone could tell the contributor at once. The proposed text of the specification had the same gap.
- Solution: Item 2 now says "a maintainer has to approve them; the author cannot" and "tell the contributor once per head commit, after a few minutes, which commit waits". The proposed text of item 2 in the specification carries the same words.
- Current-tree verification: Read item 2 in `.claude/skills/wait-for-pr-review/SKILL.md` (lines 235 to 239): it contains "the author cannot" and "after a few minutes"; `grep -n -E "cannot|after a few minutes" .claude/skills/wait-for-pr-review/SKILL.md` matches lines 236 and 238 among others.
- Resolution reference: docs(wait-for-pr-review): [#3137] say in item 2 that the author cannot approve and when to tell
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960334734

### F3 - No case drives the loop while nothing waits for approval

- PR number: 3298
- Source review ID: 6388659170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960113886
- Concern: In every case each pass before the last answered `true` for the waiting test, so `[ "$waiting" = true ]` was never seen false in a pass that goes on. The reviewer removed that test from a copy and all five cases still passed, although that loop reports an ordinary run with pending checks as waiting for approval once the grace time is over. M2 says every branch is run.
- Solution: Added the sixth case of the review ("the checks are pending and no run waits") to the verification script, as the review wrote it.
- Current-tree verification: Ran the script: the sixth case prints `PASS  the checks are pending and no run waits: 5 passes, "workflow checks finished"`. On a copy of the skill whose test reads `if [ "$head" != "$noted" ]; then` (without `waiting`) the sixth case fails with 3 passes and "workflow runs of aaa wait for a maintainer's approval"; no other case fails.
- Resolution reference: test(issues): [#3137] drive the wait loop while no run waits for approval
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960335164

### F4 - T4 is DONE, but part of its output is still open in the same file

- PR number: 3298
- Source review ID: 6388659170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960113896
- Concern: The expected output of T4 included "acceptance criteria reviewed", but the checkpoint "Acceptance criteria reviewed after implementation and updated with evidence" is not ticked and AC1 to AC5 are `TODO`, because the reviewer verifies them.
- Solution: Took the second of the two options of the review, to reword the output (the first was to leave T4 `IN_PROGRESS`): T4 stays `DONE` and its output now says "evidence recorded for each acceptance criterion", which is what was done. The criteria stay `TODO` and the checkpoint stays unticked.
- Current-tree verification: `grep -n "T4  |"` on the specification shows the new wording in the row at line 165; `grep -n -E "^- \[ \] Acceptance criteria reviewed after"` still matches the unticked checkpoint (line 190); `grep -n -E "^\| AC[1-5] +\| TODO"` matches the five rows of the acceptance table, so all five statuses are still `TODO`. The text of AC3 was reworded in a later commit of the round (F1), which is not part of this finding.
- Resolution reference: docs(issues): [#3137] say what T4 produced about the acceptance criteria
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960335540

### F5 - Three counts in the specification do not match the files they describe

- PR number: 3298
- Source review ID: 6388659170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960113908
- Concern: The specification said the skill has three added sentences (the review counts four; the pull request description also says three), that M2 runs four cases (the script ran five) and that the loop grew by five lines (the block went from 19 to 27 lines).
- Solution: Corrected the specification text outside the progress log: the script runs eight cases now ("through the eight cases of M2") and the block grows "from 19 to 30 lines". The progress-log entry that says "three sentences" stays and the log of this round gets a dated correction that says four, as the log is append-only. The pull request description is corrected in the PR conversation response named below.
- Current-tree verification: Counted from the files: the loop block of `watch-pull-request-checks` has 30 lines (`awk` over its `sh` blocks), the script prints eight `PASS` lines, and `grep -n -E "eight cases|19 to 30" docs/issues/open/3137-do-not-block-on-workflow-run-approval/ISSUE.md` matches lines 250 and 269. I did not recount the four added sentences myself beyond finding the two in the paragraph after the loop, the one ending "at most once per head commit" and the pointer in "When Checks Never Start" in the skill.
- Resolution reference: docs(issues): [#3137] correct the counts the specification gives for the loop and the script
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960335974

### F6 - "At most once per head commit" holds only while the branch does not go back to an earlier commit

- PR number: 3298
- Source review ID: 6388659170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960113918
- Concern: `noted` holds one commit. After a note for commit A and one for commit B, a force-push back to A makes the loop end for A a second time.
- Solution: The sentence now says the loop ends for approval at most once per head commit, "unless the branch goes back to a commit that is no longer in `noted`". No code change, as the review said.
- Current-tree verification: Read line 129 of `.claude/skills/watch-pull-request-checks/SKILL.md` and the next line: the sentence carries the condition.
- Resolution reference: docs(watch-pull-request-checks): [#3137] say the once per head limit holds while the branch moves forward
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960336334

### F7 - Say that a loop that is already running follows a new push

- PR number: 3298
- Source review ID: 6388659170
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960113931
- Concern: Item 1 starts the loop after every push and item 2 keeps it running while reviews are processed. A running loop reads the head on every pass and follows the new commit by itself; a second one writes the same two files under `.tmp/` and ends for the same waiting head.
- Solution: Added to item 1 of "Watching the Checks": a loop that is still running follows a new push, because it reads the head on every pass; do not start a second one, which writes the same files.
- Current-tree verification: Read lines 233 and 234 of `.claude/skills/wait-for-pr-review/SKILL.md`: the sentence is in item 1.
- Resolution reference: docs(wait-for-pr-review): [#3137] say a running check wait follows a new push
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960336766

### F8 - Replace the PR-branch commit ID with its subject

- PR number: 3298
- Source review ID: 6389093902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960462455
- Concern: The opening paragraph of Findings (line 45) and the start entry of the Processing Log (line 152) named the head commit of review 6388659170 by its id; a rebase can invalidate an id and the repository rule is that no durable reference cites a PR-branch commit by id.
- Solution: The opening paragraph now cites the head by its Conventional Commit subject. The same id was in earlier log entries of this audit and of the progress log of the specification, and in my reply to this finding; round 3 (review 6389323500, F10) found that the id check of the `open-pull-request` skill, which I had not run before the earlier pushes, reports them. All of them now cite the subject; each log entry keeps its words except that, and the two logs have a dated correction that names no id.
- Current-tree verification: Ran the id check of the `open-pull-request` skill (the loop over the files the branch changes, against `torrust/develop`) after the round-3 fix: empty output. The opening paragraph (line 45) holds no id.
- Resolution reference: docs(pr-reviews): [#3137] cite the head commit of the first review by its subject
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960555992

### F9 - Use the review content to decide whether to record a finding

- PR number: 3298
- Source review ID: 6389093902
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960462455
- Concern: The audit gave the account of review 6356105278 (not a listed reviewer) as the reason it has no finding row, although the workflow processes every author; the reason must be the content, or a later audit could skip actionable feedback. The body of review 6388659170 should state that it has no actionable assertion.
- Solution: Read review 6356105278 (a notice that the automated review is disabled for pull requests from a fork, and no inline comment) and stated that content as the reason. The opening paragraph now also says the body of review 6388659170 has no actionable assertion. The maintainer's instruction for this session not to process reviews from unlisted accounts is separate; it was reported to him on 2026-12-15.
- Current-tree verification: Ran `gh-bot api repos/torrust/torrust-tracker/pulls/3298/reviews/6356105278` and its `/comments`: the body is the notice, the comment list is empty. Read the paragraph at line 45 of this file after the edit.
- Resolution reference: docs(pr-reviews): [#3137] give the content of each review as the reason it has no finding row
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960556402

### F10 - Remove the new branch-SHA references

- PR number: 3298
- Source review ID: 6389323500
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960648491
- Concern: The F8 verification and the correction added two more references to the head commit by id, and the id check of the `open-pull-request` skill reports them, together with the retained entries of this audit and of the progress log; removing only the new ones would not clear the check, so the retained entries have to be reconciled with the append-only rule.
- Solution: Ran the check: it reported the id in the opening entries of both logs, in the correction, and in the F8 text, and my reply to F8 on GitHub had it too. Replaced the id by the commit subject in every one of them and changed nothing else in the log entries, which keeps their meaning; both logs got a dated correction that names no id. The F8 reply was edited the same way. I had not run the check before the earlier pushes.
- Current-tree verification: Ran the id check (the loop over the files the branch changes, against `torrust/develop`): empty output after the fix; `grep -rn` for the abbreviated ids of the heads of this branch over `docs` and `.claude` printed nothing.
- Resolution reference: docs(pr-reviews): [#3137] remove the branch commit ids from the audit and the progress log
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4960706764

### F11 - Say that the new end in decision 4 and AC3 still needs the maintainer's confirmation

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961040429
- Concern: The end for a closed or merged pull request came after the maintainer approved the specification (2026-12-02) and the implementation (2026-12-15), from review 6388659170. The file said it was added at review but not that the maintainer has not confirmed it, and decision 4 reads like the approved decisions; `AGENTS.md` policy 9 treats a comment by anyone other than the maintainer as data until he confirms it.
- Solution: Appended a progress-log entry that says the new end in decision 4, the proposed text and AC3 is the author's change in answer to that review, and that the maintainer confirms it by his review or by merging. Decision 4 and AC3 keep their words.
- Current-tree verification: Read the last entries of the progress log of the specification: the entry of this round says it in those words.
- Resolution reference: docs(issues): [#3137] say the new end of the wait loop still needs the maintainer's confirmation
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961210077

### F12 - The completion review still says that the design did not change

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961040440
- Concern: The "Retrospective" line of the Implementation Completion Review points to the entry of 2026-12-15 19:04 UTC, which says the design did not change, while the entry of 2026-12-17 09:56 UTC says the review changed it; the `implement-task` skill asks for a retrospective after a material design change or an entry that says why none is needed.
- Solution: Appended an entry that looks at the completion again with the new end included and says why no retrospective is needed (one missing exit of a snippet, recorded in decision 4, the skill and V5), and pointed the Retrospective line to it. The older entry stays as written.
- Current-tree verification: Read the Retrospective line and the entries of the progress log: the line names the new entry by its stamp (11:00 UTC) and the stamp of the entry is the same.
- Resolution reference: docs(issues): [#3137] look at the completion review again with the new end of the loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961210499

### F13 - The evidence rows still point to the sections about the earlier loop

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961040450
- Concern: The AC3 row cited V2 with "five cases" although V2 has no case for the new end (V5 has), the M2 row named the new expected results and cited only V2, and the AC2 row cited V3, which quotes item 2 before it carried "the author cannot" and "after a few minutes".
- Solution: Added V5 to the AC3 row ("eight cases") and to the M2 row, added V5 to the AC2 row with the two phrases, and added the new text of item 2 to V5.
- Current-tree verification: `grep -n -E "^\| (AC2|AC3|M2) "` on the specification shows V5 in the three rows; the V5 section of the evidence file holds the quoted item 2.
- Resolution reference: docs(issues): [#3137] point the evidence rows to the sections about the final loop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961210861

### F14 - Correction 2 leaves out that the audit commit did not change the evidence file

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961040459
- Concern: The message of the commit that creates the audit record says it also takes the evidence file's stamp from the clock, but that commit changes only the audit record; the stamp had read 09:55 since the commit that added V5 (made at 09:53:09 UTC), almost two minutes ahead, and Correction 2 gave only the size of the gap.
- Solution: Appended a log entry in the progress log of the specification that says the commit changed no stamp and gives the two times (1 minute 51 seconds ahead). The commit messages stay.
- Current-tree verification: Ran `git show --stat` on the audit commit: one file (the audit record); `git log --format=%cI` gives 09:53:09 UTC for the commit that added V5. Read the entry.
- Resolution reference: docs(issues): [#3137] correct Correction 2 about the evidence stamp and the audit commit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961211332

### F15 - The log entries rewritten in place do not follow this record's own footer

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961040468
- Concern: Entries of this log and of the progress log had the id of the first reviewed head replaced by its subject and were not restored, against the footer ("restore the prior entries, then append a correction"); my replies and the audit text said the append-only rule was kept, which the footer's words contradict. The id rule of `open-pull-request` and the footer cannot both hold; which gives way is the maintainer's call.
- Solution: Appended an entry to this log that says the entries were rewritten in place because of the id rule, against the footer, and that the decision belongs to the maintainer; removed the wrong claim from the F10 text and edited my two replies on the threads of F8 to F10.
- Current-tree verification: Read the entry "Correction 4" of this log; `grep -n "append-only"` on this file no longer matches the F10 text; read the two edited replies on GitHub.
- Resolution reference: docs(pr-reviews): [#3137] say that the log entries were rewritten in place against the footer
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961211739

### F16 - Two statements in the entry about T4 do not match the tree

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961040484
- Concern: The F4 verification said the five AC lines are unchanged and proved it with a diff against the merge base that shows changes in all five rows, and both it and reply 4960335540 said the first of the two options was taken, when the rewording was the second.
- Solution: Named the second option in the F4 text and in the reply (edited), and verified the unticked checkpoint and the five `TODO` statuses with direct greps; said that the text of AC3 was reworded later in the round.
- Current-tree verification: Ran the three greps named in the F4 entry: T4 row at line 165, the unticked checkpoint at line 190, five `TODO` rows at lines 265 to 269.
- Resolution reference: docs(pr-reviews): [#3137] correct the audit entry about the T4 finding
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961212100

### F17 - The state test is not the only part of the loop that changed since the live run

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961040496
- Concern: The reason for not repeating V1 was that the state test "only adds one end", but the call that reads the head also changed: it asks for two fields, joins them in its `--jq` filter and splits the result on every pass, and the script's `gh` function replaces that call with its filter, so V5 does not show this part.
- Solution: Rewrote the sentence in the V5 conclusion to name the changed call, say that the script's stand-in does not exercise its filter, and give the reason the live run is not repeated (the reviewer ran the loop's own filters through `jq`).
- Current-tree verification: Read the conclusion of V5 in the evidence file after the edit.
- Resolution reference: docs(issues): [#3137] name the changed head call in the reason V1 is not repeated
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961212504

### F18 - The description names the first reviewed head by its id

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#pullrequestreview-6389802706
- Concern: Line 25 of the pull request description named the head of the first review by its id; the commit-id check reads only files and the `open-pull-request` skill counts the description as a durable reference.
- Solution: Edited the description: it names the head by its commit subject. The scan of the description for hexadecimal tokens of seven to forty characters prints nothing now.
- Current-tree verification: Ran `gh-bot pr view 3298 --json body --jq .body | grep -n -E '[0-9a-f]{7,40}'`: no output (exit 1). The first verification of this entry used a pattern that matched exactly nine characters, not the range it claimed; review finding F20 caught it and the scan was repeated with the full range.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3298#issuecomment-7804035658
- Follow-up PR URL: N/A
- Reply URL: N/A

### F19 - The M2 line under "Validation" still says five cases

- PR number: 3298
- Source review ID: 6389802706
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#pullrequestreview-6389802706
- Concern: The description said the script drives five cases while a later section says eight.
- Solution: Edited the line: eight cases; the first five failed on the loop of `develop` and passed on the changed loop when written (V2), all eight pass on the final loop (V5).
- Current-tree verification: Read the Validation section of the description after the edit (`gh-bot pr view 3298 --json body`).
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3298#issuecomment-7804035658
- Follow-up PR URL: N/A
- Reply URL: N/A

### F20 - Scan the full range claimed by F18

- PR number: 3298
- Source review ID: 6390155356
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961323816
- Concern: The verification of F18 claimed a scan of the description for hexadecimal tokens of seven or more characters, but its expression matched exactly nine, so a token of seven, eight or ten characters would have passed.
- Solution: Repeated the scan with the range seven to forty (the range of the id check of the `open-pull-request` skill) and corrected the F18 entry to say so, including that the first pattern was wrong. Swept the audit and the specification files for the same pattern: no other match.
- Current-tree verification: Ran `gh-bot pr view 3298 --json body --jq .body | grep -n -E '\b[0-9a-f]{7,40}\b'`: no output (exit 1). `grep -n -F` for the nine-character pattern over the audit record and the specification folder matches nothing after the fix.
- Resolution reference: docs(pr-reviews): [#3137] scan the description for the full range of commit ids
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3298#discussion_r4961377537

## Processing Log

- 2026-12-17 09:55 UTC - Started audit for review 6388659170 of da2ce7 (on the head whose commit subject is `docs(issues): [#3137] record the run of the wait loop on the implementation pull request`, reported by the poller at 2026-12-17 09:42 UTC). The seven fixes are committed locally, one signed commit per finding, and nothing is pushed or replied to yet. Thread state stays `OPEN` until each thread has its reply and is resolved.
- 2026-12-17 10:00 UTC - Pushed the fixes and the audit (head subject `docs(issues): [#3137] log the first review round and correct the sentence count`), corrected the pull request description (four sentences; a section on this round), replied on the seven threads (F1 to F7), resolved them as the PR author (`viewerCanResolve` was true) and recorded the reply URLs; the GraphQL fetch after that shows 7 of 7 threads resolved.
- 2026-12-17 10:12 UTC - Correction 1: the start entry of this log and the opening paragraph of Findings named the head commit of review 6388659170 by its id, and the progress log of the specification did the same in its entry of the first review round. Commit ids of this branch can change after a rebase; the head is `docs(issues): [#3137] record the run of the wait loop on the implementation pull request`. The opening paragraph is fixed in place; the log entries stay as written and this entry and a correction in the specification log name the change (review finding F8).
- 2026-12-17 10:13 UTC - Correction 2: the opening paragraph of Findings gave the account of review 6356105278 as the reason it has no row; the workflow processes every author, so the reason is its content (a notice with no actionable assertion), which the paragraph now states. The maintainer's instruction for the session not to process reviews from accounts outside his list is a separate matter and was reported to him on 2026-12-15 (review finding F9).
- 2026-12-17 10:14 UTC - Round 2: review 6389093902 of `coderabbitai[bot]` (reported by the poller at 2026-12-17 10:10 UTC) holds F8 and F9 in one comment; both are fixed in signed commits, not yet pushed or replied to. Thread state stays `OPEN` until each has its reply.
- 2026-12-17 10:17 UTC - Round 2 pushed (head subject `docs(pr-reviews): [#3137] record the second review round of the run approval pull request`), replied on the thread of F8 and F9 (one reply each), resolved it as the PR author and recorded the reply URLs; the GraphQL fetch after that shows 8 of 8 threads resolved.
- 2026-12-17 10:26 UTC - Correction 3: the start entry above and the earlier correction named the head commit of the first review by its id, which the id check of the `open-pull-request` skill reports. I replaced the id by the commit subject in those two entries, and in the matching entries of the progress log of the specification, and changed nothing else in them; the check prints nothing now (review finding F10).
- 2026-12-17 10:27 UTC - Round 3: review 6389323500 of `coderabbitai[bot]` (reported by the poller at 2026-12-17 10:25 UTC) holds F10; it is fixed in a signed commit, not yet pushed or replied to. Thread state stays `OPEN` until it has its reply.
- 2026-12-17 10:30 UTC - Round 3 pushed (head subject `docs(pr-reviews): [#3137] record the third review round of the run approval pull request`), edited my reply to F8 to drop the id it quoted, replied on the thread of F10, resolved it as the PR author and recorded the reply URL; the GraphQL fetch after that shows 9 of 9 threads resolved.
- 2026-12-17 11:03 UTC - Correction 4 (review finding F15): the entries of 09:55 and 10:12 of this log, and of 09:56 and 10:12 of the progress log of the specification, were rewritten in place (the id of the first reviewed head became its subject) and not restored, against the footer of this record. The id rule of the `open-pull-request` skill and the footer cannot both hold here, because restoring the entries would bring the id back. Which rule gives way is the maintainer's call. My statements that the change keeps the append-only rule, in the text of F10 and in my two replies on the threads of F8 to F10, were wrong; the replies are edited and this entry replaces the claim.
- 2026-12-17 11:07 UTC - Round 4: review 6389802706 of da2ce7 (`APPROVED`, reported by the poller at 2026-12-17 10:57 UTC) holds F11 to F19; all are fixed in signed commits (F18 and F19 in the pull request description), not yet pushed or replied to. The comments of CodeRabbit of 10:29 and 10:33 UTC (reviews 6389383098 and 6389435929) are analysis logs on the threads of F8 and F10 with no finding; I replied once, on the thread of F8 and F9, and they have no row. Thread state stays `OPEN` until each thread has its reply.
- 2026-12-17 11:11 UTC - Round 4 pushed (head subject `docs(pr-reviews): [#3137] record the fourth review round of the run approval pull request`), corrected the description (F18 and F19) and answered both in one pull-request conversation response, replied on the seven threads (F11 to F17), resolved them as the PR author and recorded the URLs; the GraphQL fetch after that shows all threads resolved. da2ce7 wrote an `ACK` on the previous head at 2026-12-17 10:57 UTC, and this push made it stale.
- 2026-12-17 11:22 UTC - Round 5: review 6390155356 of `coderabbitai[bot]` (reported by the poller at 2026-12-17 11:20 UTC) holds F20; it is fixed in a signed commit, not yet pushed or replied to. This is the fifth round of fixes; a sixth needs the maintainer's word. Thread state stays `OPEN` until it has its reply.
- 2026-12-17 11:25 UTC - Round 5 pushed (head subject `docs(pr-reviews): [#3137] record the fifth review round of the run approval pull request`), replied on the thread of F20, resolved it as the PR author and recorded the reply URL.

Append entries only. If an entry was rewritten in place, restore the prior entries, then append a correction that names the rewritten content; do not rewrite the record again.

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

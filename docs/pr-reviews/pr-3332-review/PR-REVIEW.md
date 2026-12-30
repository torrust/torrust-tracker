---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3332 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3332>.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: recorded 2026-12-25 12:51 UTC, for findings F36 and F37 only (review 6484220904). Given in the session chat on 2026-12-23 at 18:04 UTC, before the merge at 18:09 UTC, in answer to the question whether to leave the two findings for the implementation pull request. The maintainer's words: "Leave for later". Disposition: they are fixed at the start of the first implementation pull request of #2972. The two replies that say so were posted on 2026-12-23 at 18:04 UTC, before the merge; no code was pushed.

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
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3332-f1 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3332-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3332-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3332-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3332-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3332-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3332-f7 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3332-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3332-f9 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3332-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3332-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3332-f12 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3332-f13 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3332-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3332-f15 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3332-f16 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3332-f17 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3332-f18 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3332-f19 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3332-f20 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3332-f21 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3332-f22 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3332-f23 | coderabbitai[bot] | Minor | testing | RE_RAISE_OF:F21 | NO_ACTION | SUPERSEDED |
| F24 | review-finding:pr-3332-f24 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3332-f25 | coderabbitai[bot] | Minor | testing | RE_RAISE_OF:F22 | NO_ACTION | SUPERSEDED |
| F26 | review-finding:pr-3332-f26 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F27 | review-finding:pr-3332-f27 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F28 | review-finding:pr-3332-f28 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F29 | review-finding:pr-3332-f29 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F30 | review-finding:pr-3332-f30 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F31 | review-finding:pr-3332-f31 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F32 | review-finding:pr-3332-f32 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F33 | review-finding:pr-3332-f33 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F34 | review-finding:pr-3332-f34 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F35 | review-finding:pr-3332-f35 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F36 | review-finding:pr-3332-f36 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F37 | review-finding:pr-3332-f37 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Say which failures the fixture change does not cover

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278058>
- Concern: The goal promises determinism, but five poller tests have budgets of 2, 3 or 8 seconds and can fail on a loaded machine whatever the fixture does.
- Solution: "Out of Scope" now names the five tests with short budgets as a separate remaining cause, and the goal says that it removes H1 and H3 only. For F4, T14 still compares a unique root from `tempfile` with the current name.
- Current-tree verification: Read the `--timeout-seconds` values in `wait-for-pr-review/tool/tests/cli.rs`: 2, 2, 2, 3 and 8 for the five tests named.
- Resolution reference: `docs(issues): [#2972] align the plan and the scope with the decisions`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022462323>

### F2 - The table has a failure from the day of the F3 report that the text does not mention

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278072>
- Concern: The row of 2026-12-02 17:56 is a test that also checks the identity record, and the F3 paragraph does not say whether it was considered.
- Solution: The paragraph now says that the report was written by 12:38 UTC that day, before that row, and that the report may still have meant another test that checks the record.
- Current-tree verification: Compared the time of the row with the time of the report; the report itself is not in the tree.
- Resolution reference: `docs(issues): [#2972] correct what the recorded failures prove about the causes`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022462749>

### F3 - The recorded outputs support H1 but do not single it out

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278082>
- Concern: `gh_unavailable` also covers a failed wait on a started child, and the exit-code, F2 and F3 rows fit other failures.
- Solution: "Only" is removed, `wait_for` is named, and "Not yet shown" lists what the other rows also fit.
- Current-tree verification: Read `run`, `wait_for` and `unavailable` in `wait-for-pr-review/tool/src/gh.rs`: both paths return `GhUnavailable`.
- Resolution reference: `docs(issues): [#2972] correct what the recorded failures prove about the causes`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022463248>

### F4 - The measurements behind D4 cannot be repeated from the repository

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278096>
- Concern: The probe source, the environment and a classified reproduction outcome are missing, and the probe is not quite what the fixtures do.
- Solution: Added `manual-verification-evidence.md` with the environment, the outcome of each of F1 to F4 and the output, and the probe sources in `evidence/`. The probes were rewritten and run again for this, so the numbers in the specification are the new ones. The probe is described as a simplified version whose rate says nothing about the real tests.
- Current-tree verification: The recorded output comes from running the three files in `evidence/` on 2026-12-22; `rustfmt` then formatted them. The binary of F4 failed in 3 of 2,149 rounds; F4 itself failed in two of them, and the other test that failed in two rounds showed the same kind of `git` error.
- Resolution reference: `docs(issues): [#2972] add the reproduction evidence and the probe sources`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022463733>

### F5 - Seven tests share the folder name, not ten, and the measured rate does not fit the failures

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278106>
- Concern: Only seven tests create a folder with that name pattern, and the probe rate is far below the rate of the real failures.
- Solution: The count is corrected, H3 rests on the `git` error and on the reproduced failure, and the rate is excluded for choosing the rounds of T12.
- Current-tree verification: Listed the callers of `FixtureRepository::new` (7) and `FixtureDirectory::new` (1) in `clippy-allow-reasons/tests/cli.rs`. Pairs of `git init` in one new folder printed the recorded message for `description` 86 times in 400 pairs; on a leftover repository `git init` exited `0`.
- Resolution reference: `docs(issues): [#2972] correct what the recorded failures prove about the causes`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022464219>

### F6 - The design review is T4, not T5

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278114>
- Concern: D4 names T5 for a design review.
- Solution: The sentence now names T19, the new task for the hook fixture, whose choice it is.
- Current-tree verification: Read the D4 text and the task table.
- Resolution reference: `docs(issues): [#2972] correct the reason and the deadline of decision D5`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022464591>

### F7 - D5 does not follow from the analysis, and its deadline needs a limit

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278127>
- Concern: An early signal is harmless; the risk is a late one after the 10 second lookup bound.
- Solution: D5 gives the reasons the reviewer names and limits the wait to at most 5 seconds. AC9 asks for a wait that ends well below the bound.
- Current-tree verification: Read `lookup_bound` and `report_identity` in `wait-for-pr-review/tool/src/main.rs`: an interrupted lookup returns, any other failure gives a null login and the run continues.
- Resolution reference: `docs(issues): [#2972] correct the reason and the deadline of decision D5`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022465003>

### F8 - The expected output still says three decisions

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278137>
- Concern: The T1 row covers D1 to D5 but says three.
- Solution: The row says five.
- Current-tree verification: Read the T1 row.
- Resolution reference: `docs(issues): [#2972] align the plan and the scope with the decisions`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022465440>

### F9 - The new order and the text kept around it give two plans

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278147>
- Concern: The "not reproduced" paragraph, the commit points and the new order contradict each other, and the diagnostics commit has no task.
- Solution: Once `Text file busy` is seen in any real test, D4 and D5 apply to F1, F2 and F3 whether or not each failed. T18 (diagnostics) and T19 (hook fixture) are added, with commit rows.
- Current-tree verification: Read the plan and the commit points together after the edit.
- Resolution reference: `docs(issues): [#2972] align the plan and the scope with the decisions`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022465808>

### F10 - AC4 now goes further than the decision it cites

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278159>
- Concern: AC4 also covers reproduced failures, which D2 does not, and the text under "Decisions" does not say so.
- Solution: The paragraph under "Decisions" names both additions, and AC4 says that it widens D2.
- Current-tree verification: Read the paragraph and AC4.
- Resolution reference: `docs(issues): [#2972] correct the reason and the deadline of decision D5`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022466247>

### F11 - The new limit and reasons of D5 are not named as additions to the decision

- PR number: 3332
- Source review ID: 6467112055
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022814819>
- Concern: The text of D5 changed after the maintainer answered, but the specification and the pull request description name only two additions.
- Solution: "Decisions" now lists every point added after the maintainer answered: the hook fixture, AC4, the limit and the reasons of D5 and its use in every case, and the load and size of the recheck loops. The pull request description names the same points.
- Current-tree verification: Compared the list with the text of D1 to D5, AC3, AC4 and AC9.
- Resolution reference: `docs(issues): [#2972] name the additions to the decisions and the recheck size`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023459593>

### F12 - Apply D5 also when `Text file busy` is never seen

- PR number: 3332
- Source review ID: 6467112055
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022814829>
- Concern: Without that error in a real test, F1 kept its fixed wait although AC9 has no exception, and T5, T8 and T11 had nothing left to do.
- Solution: D5 applies to F1 in every case. If the cause is not shown, T18 has already delivered the report of AC4, T8 and T11 change nothing, T5 changes only the wait of F1, and T19 is not done. AC8 had the same gap and now names that case.
- Current-tree verification: Read the plan, that outcome, AC8 and AC9 together after the edit.
- Resolution reference: `docs(issues): [#2972] name the additions to the decisions and the recheck size`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023459926>

### F13 - The loop that reproduced F4 is not kept, and T12 and M4 describe a different one

- PR number: 3332
- Source review ID: 6467112055
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022814841>
- Concern: The loop script is not in the folder, M4 names another load, T12 does not point to the result, and a loop of the same length after the fix could pass by chance.
- Solution: The loop is kept as `evidence/loop.sh`. The first runs were typed as shell loops, so the script was run again and its result is recorded: the binary of F4 failed again (1 of 2,037 rounds, in another test than F4, with the same kind of `git` error), and F3 failed for the first time in a loop (1 of 28). T12 is done and points to it, M4 and T15 use this loop and load, and AC3 asks for at least three times the rounds (6,500 for F4). The script and its run are in the commit `docs(issues): [#2972] keep the reproduction loop and record its new run`.
- Current-tree verification: Ran `evidence/loop.sh` for 90 seconds on 2026-12-22 20:18 UTC. At 3 failures in 2,149 rounds, a loop of the same length passes with a chance of about 5%, and one three times as long with about 0.01%.
- Resolution reference: `docs(issues): [#2972] name the additions to the decisions and the recheck size`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023460285>

### F14 - Give the source of 12:38 UTC

- PR number: 3332
- Source review ID: 6467112055
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022814853>
- Concern: The time decides that the 17:56 row is a different failure, but no source is named.
- Solution: The paragraph says that it is the last activity of the reporting session, read in the session list on the machine of the maintainer, and that it cannot be checked from the repository.
- Current-tree verification: Compared the time with the entry read on 2026-12-15.
- Resolution reference: `docs(issues): [#2972] name the additions to the decisions and the recheck size`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023460669>

### F15 - Three times the repetitions is enough only after three failures

- PR number: 3332
- Source review ID: 6468280873
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023780505>
- Concern: The rule held for every loop, but F3 failed once in 28 rounds, so a loop three times as long passes about 1 time in 20.
- Solution: "Regression Test Strategy" sets the length by the failures to expect: seven at the rate before the fix, which leaves about 1 chance in 1,100. A table has the numbers for each binary with the rates of all recorded rounds: 740 for F1 and F3, 3,300 for F2 and 10,600 for F4. They are calculated again when T3, T6 and T9 give new rates. AC3, T15 and the scenarios point to it.
- Current-tree verification: Calculated 7 x 105 / 1, 7 x 471 / 1 and 7 x 6,031 / 4, and e^-7.
- Resolution reference: `docs(issues): [#2972] set the loop lengths and keep reproduced failures open`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023900286>

### F16 - Say how long to look before "The cause is not shown"

- PR number: 3332
- Source review ID: 6468280873
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023780514>
- Concern: Nothing said when T3, T6 and T9 end, and option B of D1 was not asked for first.
- Solution: The outcome begins only after the loops had the rounds of the same table and 20 repetitions of the test step of the pre-push hook followed (option B of D1).
- Current-tree verification: Read the outcome together with D1 and the table.
- Resolution reference: `docs(issues): [#2972] set the loop lengths and keep reproduced failures open`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023900590>

### F17 - F3 is reproduced, but the outcome closes it as if it were not

- PR number: 3332
- Source review ID: 6468280873
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023780525>
- Concern: D2 is about failures that cannot be reproduced, and AC3 has no exception for this case.
- Solution: F3 stays open in that outcome, and so does F2, which failed in the new run of the loop: their tasks are blocked, the issue stays open and the maintainer decides. "Decisions" lists this. The exception in AC8 is removed, because it is not needed any more.
- Current-tree verification: Read the outcome, D2, AC3 and AC8 together after the edit.
- Resolution reference: `docs(issues): [#2972] set the loop lengths and keep reproduced failures open`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023900946>

### F18 - Count only a failed test run as a failure

- PR number: 3332
- Source review ID: 6468280873
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023780533>
- Concern: Every exit status other than 0 counted as a failed round, an interrupt left the loops running, and a killed loop gave exit status 0.
- Solution: `evidence/loop.sh` counts only exit status 101. A loop stops on any other status and when no test ran, the script then exits 1, and an interrupt ends the loops. The run that checked the changed script reproduced F2 (1 of 147 rounds); it is recorded.
- Current-tree verification: Ran the script with stand-in binaries that pass, fail, are missing, run no test, exit 3 and kill their loop, sent it `TERM`, and ran it for 60 seconds with the real binaries. `shellcheck` passes.
- Resolution reference: `docs(issues): [#2972] count only failed tests in the loop and record F2 failing`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5023901255>

### F19 - Run the loops before the fix to the same length, also when the error appears early

- PR number: 3332
- Source review ID: 6468746862
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5024142512>
- Concern: The rates of F2 and F3 rest on one failure each. If the true rate is a third of that, the loop after the fix passes about 1 time in 10 without any fix.
- Solution: "Regression Test Strategy" now asks T3, T6 and T9 to run to the numbers of the table in every case, also when `Text file busy` appears early. One run covers the three tasks, and the numbers for the loop after the fix are calculated from all recorded rounds.
- Current-tree verification: Read the paragraph together with the plan and "The cause is not shown". At a third of the rate the loop expects 7/3 failures, and e^(-7/3) is about 0.1.
- Resolution reference: `docs(issues): [#2972] run the loops before the fix to the full length`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5024214091>

### F20 - Exit status 101 alone does not show that a test failed

- PR number: 3332
- Source review ID: 6468746862
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5024142526>
- Concern: The test harness may also exit with 101 for an error of its own, and the script then counted a failed round without any panic text.
- Solution: A failed round now also needs a line that starts with `test result: FAILED`; without it the loop stops and the script exits 1.
- Current-tree verification: Ran the script with a stand-in binary that exits 101 and prints nothing: the loop stopped and the script exited 1. The earlier stand-in cases were run again. `shellcheck` passes.
- Resolution reference: `docs(issues): [#2972] require the result line for a failed round in the loop`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5024214468>

### F21 - Failed rounds lose their output

- PR number: 3332
- Source review ID: 6476370525
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030265833>
- Concern: The script printed only the lines after a panic and lines with two known errors, and the next round overwrote the rest.
- Solution: `evidence/loop.sh` copies the full output of each failed round to `<package>.round-<number>.log`.
- Current-tree verification: Ran the script with a stand-in binary that prints a line before its panic in every third round: that line is in the file of each failed round. `shellcheck` passes.
- Resolution reference: `docs(issues): [#2972] keep the full output of each failed round in the loop`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030410272>

### F22 - T18 cannot show why F3 failed

- PR number: 3332
- Source review ID: 6476370525
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030265847>
- Concern: `report_identity` drops every lookup error except an interruption, so the output of the tool does not contain the cause. F1 has the same gap.
- Solution: The loops run with `evidence/lookup-error.patch`, a temporary edit that appends the dropped error to a file and changes no record of the tool. The plan, T18, AC4 and the scenarios say so, and AC4 asks F1 and F3 to show the calls that the fake received instead.
- Current-tree verification: With the patch the 40 tests of the binary pass, and a fake command that is held open for writing gives a null login and `Text file busy (os error 26)` in the file (section R5 of the evidence). The tool itself is unchanged.
- Resolution reference: `docs(issues): [#2972] record the lookup error that the poller drops in the loops`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030410617>

### F23 - Preserve the complete output of each failed round

- PR number: 3332
- Source review ID: 6476433849
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030318811>
- Concern: Diagnostics before the panic are lost when the next round overwrites the output.
- Solution: Superseded by F21: the same change keeps the full output of each failed round.
- Current-tree verification: Read `evidence/loop.sh` after the fix of F21.
- Resolution reference: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030410915>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030410915>

### F24 - The probe does not work with a relative directory

- PR number: 3332
- Source review ID: 6476433849
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030318821>
- Concern: The target of a link is resolved from the folder of the link, so with a relative directory the mode `link` starts no script.
- Solution: The probe makes the directory absolute first. The recorded runs are not affected: all 6,400 scripts started in each.
- Current-tree verification: Before the change `link` with a relative directory gave `started=0 other=6400`; after it `started=6400`, with a relative and with an absolute directory.
- Resolution reference: `docs(issues): [#2972] accept a relative directory in the start probe`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030411264>

### F25 - Capture the identity lookup error before reproducing F3

- PR number: 3332
- Source review ID: 6476433849
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030318833>
- Concern: The poller prints a null login and drops the lookup error.
- Solution: Superseded by F22: the loops record the dropped lookup error through a temporary edit.
- Current-tree verification: Read the plan after the fix of F22.
- Resolution reference: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030411637>
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030411637>

### F26 - One `Text file busy` in any test does not show the cause of F2 and F3

- PR number: 3332
- Source review ID: 6476433849
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030318838>
- Concern: That error in one test took F2 and F3 out of the outcome "The cause is not shown", although they are in two test binaries.
- Solution: F2 and F3 each need a failure of their own that shows `Text file busy`; without it the item stays blocked and the issue open. The fixture change is still applied to all fixtures once the error is seen in a real test, because the pattern then is a known cause. For F1, which is not reproduced, a failure of any test with its fixture is enough.
- Current-tree verification: Read the plan, the outcome, "Decisions" and AC3 together after the edit.
- Resolution reference: `docs(issues): [#2972] ask for a failure of its own to show the cause of F2 and F3`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030411964>

### F27 - Name the failing test for each count

- PR number: 3332
- Source review ID: 6476433849
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#pullrequestreview-6476433849>
- Concern: F4 and F13 of this record said that F4 failed in 3 of 2,149 rounds and again in 1 of 2,037. Those are the failed rounds of the test binary.
- Solution: Both texts name the binary and the test. F4 itself failed in two rounds, both in the second run. The progress log of the specification has a correction for the same statement.
- Current-tree verification: Compared the texts with the output in section R1 of the evidence and with the table of totals, which was right.
- Resolution reference: `docs(pr-reviews): correct which test failed in the loops of PR 3332`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#issuecomment-7987198721>

### F28 - The 20 hook runs must come before the fixture change

- PR number: 3332
- Source review ID: 6476986431
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030764759>
- Concern: The work order went from the loops to the fix and did not name the pre-push repetitions, so F2 or F3 could stay blocked with no way left to show its cause.
- Solution: The work order has the repetitions as a point of its own before the design review and the fix, for each of F1, F2 and F3 that still lacks its evidence, with the patch applied and `LOOKUP_ERROR_LOG` set. The outcome "The cause is not shown" points to it.
- Current-tree verification: Read the work order, the paragraph after it and the outcome together after the edit.
- Resolution reference: `docs(issues): [#2972] order the hook repetitions and the patch steps before the fix`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5031195655>

### F29 - Take the patch out before the fix is committed

- PR number: 3332
- Source review ID: 6476986431
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030764769>
- Concern: The patch stayed in the working tree while the evidence and the fixtures were committed, and nothing checked that it was not committed.
- Solution: The patch is removed before the evidence is committed, applied again only for the loops after the fix, and removed before the fix is committed. T17 checks that the first pull request changes nothing under `tool/src`.
- Current-tree verification: Read the work order and T17. The patch applies to the tool at this head and is not in the branch diff.
- Resolution reference: `docs(issues): [#2972] order the hook repetitions and the patch steps before the fix`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5031196028>

### F30 - Keep the lookup errors of a failed repetition with its output

- PR number: 3332
- Source review ID: 6476986431
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5030764777>
- Concern: One file for all repetitions mixes the errors of thousands of rounds, and most lines name only `gh`.
- Solution: `evidence/loop.sh` sets `LOOKUP_ERROR_LOG` itself, empties the file before each round and keeps it as `<package>.round-<number>.lookup-errors` when the round fails.
- Current-tree verification: Ran it with stand-in binaries, and for 40 seconds with the real binaries and the patch. Two rounds of the poller failed, in other tests than F1 and F3, and both kept files have `Text file busy (os error 26)` (section R6 of the evidence). `shellcheck` passes.
- Resolution reference: `docs(issues): [#2972] keep the lookup errors of each failed round in the loop`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5031196536>

### F31 - Keep F1 open if the planned loops reproduce it

- PR number: 3332
- Source review ID: 6477654576
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5031302323>
- Concern: If F1 fails in the loops and its cause stays unknown, the plan closes it under D2, which is only for failures that cannot be reproduced. The paragraph before that outcome has the same gap.
- Solution: D2 applies to F1 only while F1 itself never failed. If it fails before the fix, it needs a failure of its own that shows the cause, and without that T5 is `BLOCKED` and the issue stays open, as for F2 and F3. "Decisions" and the expected results of the manual scenarios say the same.
- Current-tree verification: Read the plan, the outcome, "Decisions" and the scenarios together after the edit.
- Resolution reference: `docs(issues): [#2972] keep F1 open when it fails and check both pull requests for the patch`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5035502338>

### F32 - Keep the failure cause at round level

- PR number: 3332
- Source review ID: 6477654576
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5031302334>
- Concern: Section R6 said that the kept lookup errors have the reason of the two failed tests, but all tests of a round share one file.
- Solution: R6 says only that each of the two rounds had one failed test and a recorded `Text file busy` lookup error, and that the run does not show why the two tests failed.
- Current-tree verification: Read the two tests and `main.rs`: the recorded error comes from the login lookup, and each test reports the error of a later call.
- Resolution reference: `docs(issues): [#2972] keep the failure cause of the short run at round level`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5035502750>

### F33 - Date the statement about the patched loops

- PR number: 3332
- Source review ID: 6477654576
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#pullrequestreview-6477654576>
- Concern: Section R5 says that the loops with the patch have not run yet, but R6 records such a run.
- Solution: R5 says that they had not run at the time of its check, and points to R6 as the first run.
- Current-tree verification: Compared the times of the two sections: 09:17 UTC and 10:27 UTC.
- Resolution reference: `docs(issues): [#2972] keep the failure cause of the short run at round level`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#issuecomment-8000426001>

### F34 - Check both pull requests for the patch, and say when

- PR number: 3332
- Source review ID: 6478151013
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5031654541>
- Concern: T17 checked only the first pull request, although the loops of the second one run with the patch too, and it did not say when the check is made.
- Solution: T17 is done for each of the two pull requests, after its last loop and before it is opened. The plan says that the loops of the second one follow the same rules for the patch.
- Current-tree verification: Read T17 together with the work order and the scenario M4.
- Resolution reference: `docs(issues): [#2972] keep F1 open when it fails and check both pull requests for the patch`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5035503187>

### F35 - Notice when the patch is missing

- PR number: 3332
- Source review ID: 6478151013
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5031654557>
- Concern: A loop without the patch gives no sign of it, so a long run could record a failure of F3 without its reason.
- Solution: `evidence/loop.sh` stops the loop of `wait-for-pr-review` and exits 1 when its first round records no lookup error.
- Current-tree verification: Ran it with the real binaries. Without the patch that loop stopped after round 1 and the script exited 1; with the patch it ran to the end with 27 recorded errors in a round and the script exited 0. `shellcheck` passes.
- Resolution reference: `docs(issues): [#2972] stop the poller loop when the temporary patch is missing`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5035503554>

### F36 - Check for the patch after every repetition, not only the first

- PR number: 3332
- Source review ID: 6484220904
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5036435928>
- Concern: A later build can replace the binary during a long loop. The rest of the loop then runs without the patch and nothing says so.
- Solution: `evidence/loop.sh` checks after every round of `wait-for-pr-review` that lookup errors were recorded, and stops that loop and exits 1 if not.
- Current-tree verification: Ran it with a stand-in binary that records an error only in its first three rounds: the loop stopped after round 4 and the script exited 1. With an error in every round it ran to the end, also with a failed round. `shellcheck` passes.
- Resolution reference: `docs(issues): [#2972] check for the temporary patch after every round of the loop`
- Follow-up PR URL: <https://github.com/torrust/torrust-tracker/pull/3372>
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5077338288>

### F37 - Use one condition for F1 in every place

- PR number: 3332
- Source review ID: 6484220904
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5036435944>
- Concern: The specification says "fails before the fix", "never failed" and "failed in the loops or the repetitions" for the same condition, and they differ at two edges.
- Solution: Every place says "F1 fails again before the fix" or "F1 did not fail again before the fix".
- Current-tree verification: Read "Decisions", the paragraph after the work order, the outcome "The cause is not shown" and the expected results of the scenarios together after the edit.
- Resolution reference: `docs(issues): [#2972] use one condition for F1 and mark the implementation as started`
- Follow-up PR URL: <https://github.com/torrust/torrust-tracker/pull/3372>
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5077338776>

## Processing Log

- 2026-12-22 19:03 UTC - Triaged review 6466458775 of `da2ce7` (approved, ten inline findings) and committed the fixes locally; drafted this record.
- 2026-12-22 19:05 UTC - Confirmed the four fix commits as the head of the pull request.
- 2026-12-22 19:06 UTC - Replied on the ten threads.
- 2026-12-22 19:06 UTC - Resolved the ten threads.
- 2026-12-22 20:17 UTC - Triaged review 6467112055 of `da2ce7` (approved, four inline findings, F11 to F14).
- 2026-12-22 20:23 UTC - Committed the fixes in two commits.
- 2026-12-22 20:27 UTC - Confirmed the two fix commits as the head of the pull request and replied on the four threads.
- 2026-12-22 20:27 UTC - Resolved the four threads.
- 2026-12-22 20:56 UTC - Triaged review 6468280873 of `da2ce7` (approved, four inline findings, F15 to F18).
- 2026-12-22 20:57 UTC - Rebased the branch on `develop` because of a conflict in the EPIC specification; both sides are kept and the other files are unchanged.
- 2026-12-22 21:01 UTC - Committed the fixes in two commits.
- 2026-12-22 21:05 UTC - Confirmed the two fix commits as the head of the pull request and replied on the four threads.
- 2026-12-22 21:05 UTC - Resolved the four threads.
- 2026-12-22 21:27 UTC - Triaged review 6468746862 of `da2ce7` (approved, two inline findings, F19 and F20).
- 2026-12-22 21:29 UTC - Committed the fixes in two commits.
- 2026-12-22 21:33 UTC - Confirmed the two fix commits as the head of the pull request and replied on the two threads.
- 2026-12-22 21:33 UTC - Resolved the two threads.
- 2026-12-23 09:08 UTC - Rebased the branch on `develop` because of a conflict in the EPIC specification; both sides are kept and the other files are unchanged.
- 2026-12-23 09:17 UTC - Triaged review 6476370525 of `greptile-apps[bot]` (two inline findings, F21 and F22).
- 2026-12-23 09:20 UTC - Triaged review 6476433849 of `coderabbitai[bot]` (four inline findings, F23 to F26, and F27 in the review body).
- 2026-12-23 09:23 UTC - Committed the fixes in five commits. One of them corrects the text of F4 and F13 in this record (F27); no log entry is changed.
- 2026-12-23 09:26 UTC - Confirmed the fix commits as the head of the pull request, replied on the six threads and answered F27 in the conversation.
- 2026-12-23 09:26 UTC - Resolved the six threads.
- 2026-12-23 10:27 UTC - Triaged review 6476986431 of `da2ce7` (approved, three inline findings, F28 to F30). The maintainer asked for this sixth round of fixes in the session.
- 2026-12-23 10:30 UTC - Committed the fixes in two commits.
- 2026-12-23 10:33 UTC - Confirmed the two fix commits as the head of the pull request and replied on the three threads.
- 2026-12-23 10:33 UTC - Resolved the three threads.
- 2026-12-23 16:28 UTC - Triaged review 6477654576 of `coderabbitai[bot]` (two inline findings, F31 and F32, and F33 in the review body) and review 6478151013 of `da2ce7` (approved, two inline findings, F34 and F35). The maintainer asked for this seventh round of fixes in the session.
- 2026-12-23 16:30 UTC - Committed the fixes in three commits.
- 2026-12-23 16:33 UTC - Confirmed the three fix commits as the head of the pull request, replied on the four threads and answered F33 in the conversation.
- 2026-12-23 16:33 UTC - Resolved the four threads.
- 2026-12-23 18:04 UTC - Triaged review 6484220904 of `da2ce7` (approved, two inline findings, F36 and F37). The maintainer decided to leave both for the first implementation pull request of #2972. Replied on the two threads; they stay open. The pull request was merged at 18:09 UTC.
- 2026-12-25 12:51 UTC - Fixed F36 and F37 on the branch of the first implementation pull request of #2972.
- 2026-12-25 20:07 UTC - Recorded the follow-up pull request, #3372, for F36 and F37. While they are `FOLLOW_UP`, their resolution references are the reply URLs. The fixes are the commits `docs(issues): [#2972] check for the temporary patch after every round of the loop` and `docs(issues): [#2972] use one condition for F1 and mark the implementation as started` of that pull request.
- 2026-12-28 18:24 UTC - #3372 was merged on 2026-12-28 at 18:23 UTC (merge commit `9a465b3b3817a09bf731181d866811eada41b95c`), so F36 and F37 are `FIXED`. Replied on their two threads and resolved them. No review thread of the pull request is open.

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

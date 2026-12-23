---
doc-type: manual-verification-evidence
issue-spec: docs/issues/closed/3137-do-not-block-on-workflow-run-approval/ISSUE.md
last-updated-utc: "2026-12-22 20:36"
---

# Manual Verification Evidence

## Purpose

Record real, human-oriented verification of the completed behavior. This is evidence from commands actually performed against the changed skills; no command, output or result is invented.

## Preserving Verification Artifacts

Every output this record relies on is inline below. The script of V2 is `verify-approval-wait.sh` in this folder. It writes its working files to a temporary directory that it removes when it ends.

## Environment and Prerequisites

- Date and time (UTC): 2026-12-02, 22:04 (V2 to V4)
- Artifact under test: the working tree of the implementation branch, cut from `develop` at the merge of pull request #3141 (`0ebb2da87`), with the changes of tasks T1 to T3 in `.claude/skills/watch-pull-request-checks/SKILL.md` and `.claude/skills/wait-for-pr-review/SKILL.md`.
- Operating system / environment: Linux 7.0.0-44-generic; `sh` is `dash` (`/usr/bin/dash`); `gh version 2.76.2 (2025-07-30)`. V2 calls no `gh` binary.
- Prerequisites and setup performed: for the first step of V2, the skill as it is on `develop` was written to a file outside the repository with `git show torrust/develop:.claude/skills/watch-pull-request-checks/SKILL.md`.

## Verification Processes

### V1 - The loop on a real fork pull request (M1)

- Goal: show that the loop copied from the changed skill does not end for approval before the grace time on a real pull request from a fork, and ends with `workflow checks finished`.
- Initial state: the implementation pull request #3298 was opened from a fork at 17:02 UTC on 2026-12-15. Its head was the commit "docs(issues): [#3137] record the verification of the run approval wait", and its workflow runs had just been created.
- Status: `DONE`

The loop was taken out of the changed skill file with the `awk` command of `verify-approval-wait.sh`, so it is the text an agent copies. Three replacements were made with `sed`: `<PR>` became `3298`, `grace=<N>` became `grace=15`, and the three `gh` calls became calls of the wrapper that runs `gh` as the contributor account. `noted` stayed empty and `sleep 60` was not changed. Shell: `dash`; `gh version 2.76.2 (2025-07-30)`.

#### Steps Performed

1. 17:02:56.846 UTC: started the loop with `sh` on the file made as described above.
2. 17:37:05.305 UTC: the loop exited with code 0. Read the last line of `.tmp/pr-checks-wait.txt`.
3. After the exit: `gh pr checks 3298 --repo torrust/torrust-tracker --json name,bucket,workflow --jq '[.[] | select(.workflow != "")] | group_by(.bucket) | map({(.[0].bucket): length}) | add'`
4. After step 3: `gh run list --repo torrust/torrust-tracker --commit <head> --json conclusion,name,createdAt`

#### Observed Result

Step 2, the whole content of `.tmp/pr-checks-wait.txt`:

```text
workflow checks finished
```

Step 3:

```text
{"pass":19,"skipping":4}
```

Step 4 (name, conclusion, creation time):

```text
Docs Lint success 2026-12-15T17:02:44Z
Generate Coverage Reports (PR) success 2026-12-15T17:02:43Z
OS Compatibility success 2026-12-15T17:02:43Z
Testing success 2026-12-15T17:02:43Z
Container success 2026-12-15T17:02:43Z
```

#### Conclusion

The result meets M1 for the normal path only. The loop ran for 34 minutes, did not end for approval, and ended with `workflow checks finished` when no workflow check was pending. A single look at 17:07 UTC already showed workflow checks that had passed, so the runs did not wait past the grace time of 15 passes. Whether they waited for approval at all in the first minutes was not recorded. The approval path of the loop is shown by V2 alone, as the note of the specification foresees.

### V2 - Every branch of the approval test (M2)

- Goal: drive the loop text of the skill through every branch of its approval test.
- Initial state: the changes of T1 to T3 are in the working tree and not committed.
- Status: `DONE`

The script takes the loop out of the skill file, so it runs the text an agent copies. It replaces `<PR>` with `1`, `grace=<N>` with `grace=2`, `noted=""` with the value of the case, and `sleep 60` with `:`. A shell function named `gh` gives the fixed answers of each pass; nothing is put on `PATH`.

#### Steps Performed

1. 22:04:18.718 to 22:04:18.842 UTC: `sh docs/issues/open/3137-do-not-block-on-workflow-run-approval/verify-approval-wait.sh <copy of the skill on develop>`, to show that the script fails on the loop as it was.
2. 22:04:18.842 to 22:04:19.261 UTC: `sh docs/issues/open/3137-do-not-block-on-workflow-run-approval/verify-approval-wait.sh`, on the changed skill in the working tree.
3. `shellcheck verify-approval-wait.sh` in this folder.

#### Observed Result

Step 1, the loop on `develop` (exit code 1):

```text
FAIL  the runs are approved before the grace time ends: 1 passes, "workflow runs of aaa wait for a maintainer's approval"
      expected: 3 passes, "workflow checks finished"
FAIL  the runs still wait after the grace time: 1 passes, "workflow runs of aaa wait for a maintainer's approval"
      expected: 3 passes, "workflow runs of aaa wait for a maintainer's approval"
FAIL  the waiting head commit is already noted: 1 passes, "workflow runs of aaa wait for a maintainer's approval"
      expected: 6 passes, "workflow checks finished"
FAIL  a new head commit restarts the count: 1 passes, "workflow runs of aaa wait for a maintainer's approval"
      expected: 5 passes, "workflow checks finished"
FAIL  a new head commit after a noted one waits past the grace time: 1 passes, "workflow runs of aaa wait for a maintainer's approval"
      expected: 7 passes, "workflow runs of bbb wait for a maintainer's approval"
```

Step 2, the changed loop (exit code 0):

```text
PASS  the runs are approved before the grace time ends: 3 passes, "workflow checks finished"
PASS  the runs still wait after the grace time: 3 passes, "workflow runs of aaa wait for a maintainer's approval"
PASS  the waiting head commit is already noted: 6 passes, "workflow checks finished"
PASS  a new head commit restarts the count: 5 passes, "workflow checks finished"
PASS  a new head commit after a noted one waits past the grace time: 7 passes, "workflow runs of bbb wait for a maintainer's approval"
```

Step 3: `shellcheck` printed nothing and exited 0.

#### Run Again on a Newer Base

The branch was moved to `develop` at the merge of pull request #3291 (`22a5a7b4c`) on 2026-12-15, before the first commit. Neither skill file had changed on `develop` in between. On Linux 7.0.0-48-generic, from 16:53:55.883 to 16:53:56.275 UTC, `sh docs/issues/open/3137-do-not-block-on-workflow-run-approval/verify-approval-wait.sh` printed the same five `PASS` lines as step 2 and exited 0.

#### Conclusion

The result meets M2. With a grace time of two passes, the changed loop does not end for approval in the first two passes of a head commit, ends in the third pass with a line that names the head commit, does not end for a head commit named in `noted`, and starts the count again for a new head commit. The loop on `develop` ends in the first pass in every case, which is the behavior the issue changes.

### V3 - No "ask and wait" is left (M3)

- Goal: show that neither skill tells an agent to ask for the approval or to wait for an answer.
- Initial state: as V2.
- Status: `DONE`

#### Steps Performed

1. `grep -n -i -E 'ask (for it|a maintainer)|once they (start|approve)' .claude/skills/watch-pull-request-checks/SKILL.md .claude/skills/wait-for-pr-review/SKILL.md`
2. `grep -n -i -w -E 'ask|asks|asking' .claude/skills/watch-pull-request-checks/SKILL.md`, a wider search than the scenario asks for.
3. Read "Review-Service Check Runs" and "When Checks Never Start" of `watch-pull-request-checks`, and item 2 of "Watching the Checks" of `wait-for-pr-review`.

#### Observed Result

Step 1 printed nothing and exited 1 (no match).

Step 2:

```text
155:"Approve and run workflows" on the pull request; you cannot. Do not stop for it, and do not ask a
159:plain statement that asks for no answer, which commit waits, and go on waiting. The loop in
174:   [Round Limit](../wait-for-pr-review/SKILL.md#round-limit) stops and asks the
```

Item 2 of "Watching the Checks" after the change:

```text
2. If no check starts and the runs say `action_required`, a maintainer has to approve them (see
   "When Checks Never Start" in that skill). Do not stop the loop for it and do not ask: keep the
   check wait and the poller running, and tell the contributor once per head commit which commit
   waits. This is not a failure and does not count toward the check limit.
```

#### Conclusion

The result meets M3. Lines 155 and 159 are the new text, which says not to ask. Line 174 is the round limit of failed checks, which is not about run approval and is not changed.

### V4 - The wording is generic (M4)

- Goal: show that the changed lines name no tool, account or length of time of one maintainer's setup.
- Initial state: as V2.
- Status: `DONE`

#### Steps Performed

1. `git diff -U0 -- .claude/skills | grep '^+' | grep -n -i -E 'gatekeeper|bot|[0-9]+ ?(min|minutes|seconds|hours)|josecelano|claude|copilot'`
2. Read every added line of `git diff -- .claude/skills`.

#### Observed Result

```text
1:+++ b/.claude/skills/wait-for-pr-review/SKILL.md
6:+++ b/.claude/skills/watch-pull-request-checks/SKILL.md
```

#### Conclusion

The result meets M4. The two matches are the file names of the diff (`.claude/`), not text of the skills. The added lines name "the contributor", "a maintainer" and "a few minutes". One added sentence says that the loop makes one pass a minute: that is the `sleep 60` of the loop itself, which is not changed, and not a length of a maintainer's setup.

### V5 - The checks again after the review of da2ce7 (M2, M3, M4)

- Goal: repeat V2 to V4 on the loop and the script as they are after the fixes of the first review round of the pull request, which added the state of the pull request to the loop and three cases to the script.
- Initial state: the branch with the fix commits of that round, nothing uncommitted. V2 to V4 above stay as recorded; they describe the loop before the round.
- Status: `DONE`

#### Steps Performed

1. 09:52:53.040 to 09:52:53.775 UTC on 2026-12-17, Linux 7.0.0-48-generic: `sh docs/issues/open/3137-do-not-block-on-workflow-run-approval/verify-approval-wait.sh`, then `shellcheck` on it.
2. The same script on two copies of the skill with one change each: the `[ "$waiting" = true ]` test removed from the approval test, and the line that ends the loop on a state other than `OPEN` removed.
3. The searches of V3 and of V4 again. V4 compares with the merge base `22a5a7b4c`: `git diff -U0 22a5a7b4c -- .claude/skills | grep '^+' | grep -n -i -E 'gatekeeper|bot|[0-9]+ ?(min|minutes|seconds|hours)|josecelano|claude|copilot'`.

#### Observed Result

Step 1 printed eight `PASS` lines, exited 0, and `shellcheck` printed nothing:

```text
PASS  the runs are approved before the grace time ends: 3 passes, "workflow checks finished"
PASS  the runs still wait after the grace time: 3 passes, "workflow runs of aaa wait for a maintainer's approval"
PASS  the waiting head commit is already noted: 6 passes, "workflow checks finished"
PASS  a new head commit restarts the count: 5 passes, "workflow checks finished"
PASS  a new head commit after a noted one waits past the grace time: 7 passes, "workflow runs of bbb wait for a maintainer's approval"
PASS  the checks are pending and no run waits: 5 passes, "workflow checks finished"
PASS  the pull request is closed while its runs wait: 3 passes, "the pull request is CLOSED"
PASS  the pull request is merged while its checks are pending: 2 passes, "the pull request is MERGED"
```

Step 2: the copy without the `waiting` test failed only "the checks are pending and no run waits" (3 passes, "workflow runs of aaa wait for a maintainer's approval"). The copy without the state test failed "the pull request is closed while its runs wait" and "the pull request is merged while its checks are pending" (21 passes, the stop of the script).

Item 2 of "Watching the Checks" of `wait-for-pr-review` after the round, the words AC2 asks for in bold: "a maintainer has to approve them; **the author cannot** (see \"When Checks Never Start\" in that skill). Do not stop the loop for it and do not ask: keep the check wait and the poller running, and tell the contributor once per head commit, **after a few minutes**, which commit waits."

Step 3: the first search of V3 printed nothing and exited 1. The wider search printed lines 159 and 163, which say not to ask and that the note asks for no answer, and line 178, the round limit, which is not about run approval. The V4 search printed the file headers of the diff and one added line of `wait-for-pr-review`: the word "Both" contains "bot" (`Both spend no tokens while they wait.`); no tool or account is named.

#### Conclusion

The script covers every branch of the approval test and the new end for a closed or merged pull request, and each of the two tests fails its case when removed. M3 and M4 hold on the changed text. V1 is not repeated: its run was on the loop before the state test. The state test adds one end that a pull request that stays open never reaches, and the call that reads the head changed as well: it now asks `gh pr view` for `headRefOid,state`, joins them in its `--jq` filter and splits the result on every pass. The script replaces that call together with its filter by a function that answers `<head> <state>`, so V5 does not exercise the filter; the reviewer ran the loop's own filters through `jq` and the split works, so the live run is not repeated.

## Failures and Follow-up

None. V1 was recorded after the pull request was opened and its checks finished; it shows the normal path only (see its conclusion).

---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3289 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3289.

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

F1-F3 come from CodeRabbit review 6340168295 and F4-F6 from CodeRabbit review 6340428656, F7 from CodeRabbit review 6340541075 and F8-F9 from CodeRabbit review 6340720032 (all Minor). CodeRabbit review 6340487046 holds only a reply on the F3 thread that says V4 addresses F3; it has no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3289-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3289-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3289-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3289-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3289-f5 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3289-f6 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3289-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3289-f8 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3289-f9 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Update the completed verification status

- PR number: 3289
- Source review ID: 6340168295
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920706126
- Concern: The introduction of the manual verification evidence and its follow-up section still said V3 had not run, although V3 reports a completed recheck of 2026-12-14 (including the two failures of the unrelated logging test).
- Solution: Rewrote the introduction to list V1 to V5 with V3 done on 2026-12-14, and the follow-up section to say that no run of the new tests failed and that the two all-features failures belong to the unrelated logging test.
- Current-tree verification: `git grep -n "not run yet\|pending the fix" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds nothing; the introduction and the "Failures and Follow-up" section of `manual-verification-evidence.md` name V3 as done.
- Resolution reference: docs(issues): [#3171] mark the V3 recheck done in the manual verification evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920793351

### F2 - Separate release-test failures from total suite failures

- PR number: 3289
- Source review ID: 6340168295
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920706137
- Concern: The V4 summary reported 6 and 5 as failures of runs A and B, but each count included one failure of the unrelated logging test, which the text below counted again, so the numbers read like release-test counts.
- Solution: The counts are now failing runs split into release-test failures and the logging-test failure: run A 6 failing runs (5 release test, 1 logging), run B 5 failing runs (4 release test, 1 logging).
- Current-tree verification: `grep -n "failing runs" docs/issues/open/3171-2392-flaky-udp-listener-release-test/manual-verification-evidence.md` shows both lines; `awk '/^# T1 run/{r=$4} /DIAG3171/{n[r]++} END{for(k in n)print k,n[k]}' docs/issues/open/3171-2392-flaky-udp-listener-release-test/evidence/t1-holder-output.txt | sort` prints `A 5` and `B 4`, the release-test failures of each run (run C has none). An earlier version of this line counted panic headers with `grep -c`, which covers run A only (review round 2, F6).
- Resolution reference: docs(issues): [#3171] separate the release-test failures from the failing runs in V4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920793759

### F3 - Keep the holder attribution conditional

- PR number: 3289
- Source review ID: 6340168295
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920706150
- Concern: The V4 conclusion and the spec said the holder was identified and the late release ruled out, but no run matched the socket inode to a process at the failing bind (run B found the address free at its first poll, two reports have an empty inode), and skipping the tracker_checker tests also lowers the concurrent load.
- Solution: Accepted. V4 now calls a child process of a tracker_checker test the likely holder, a strongly supported hypothesis and not a direct observation, lists what supports it and what it cannot exclude (a late release under heavy load), and says the decision of the spec does not depend on the difference. The spec Findings, the Amendment, the note on the candidate causes and AC1 were reworded the same way. The progress-log entry of 2026-12-14 16:41 UTC that said "the holder is" was not rewritten (the log is append-only); a later entry records the correction.
- Current-tree verification: `git grep -n "ruled out" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds two lines, both about hypothesis (a) ("is not ruled out, only made less likely"); no line claims that the late release is ruled out. V4 of `manual-verification-evidence.md` has the lists "What supports it" and "What it does not exclude".
- Resolution reference: docs(issues): [#3171] state the holder of the UDP address as a supported hypothesis
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920794252

### F4 - Report the observed child state without inferring a pre-exec window

- PR number: 3289
- Source review ID: 6340428656
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920924794
- Concern: The diagnostic recorded process names and command lines, not states; an empty command line also fits an exited child that was not yet reaped, so the claim that children were caught between fork and exec is not shown. The same claim stood in the spec Findings and in V4 (two places).
- Solution: Rewrote the three places to report only what was recorded: children of the test process were alive at the post-failure scan of every failure of run B, and the empty command lines are explicitly not evidence of a state. The first version of this fix still cited the one child named after the forking test thread as a pre-exec observation; review round 3 (F7) showed that it also had an empty command line and an unrecorded state, so that observation was removed too.
- Current-tree verification: `git grep -n -E "between (.fork. and .exec.|fork and exec)" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` returns two matches, neither of which asserts a pre-exec observation: the progress-log entry of review round 3 that records the correction, and the sentence of V4 that says the children are not evidence of a child between fork and exec. The earlier version of this line said the command finds nothing, which was wrong (review round 4, F9). The children are described as seen at a post-failure scan, not at the failed bind (F8).
- Resolution reference: docs(issues): [#3171] report only the child states the diagnostic recorded
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921030080

### F5 - Distinguish permission from the thread's resolved state

- PR number: 3289
- Source review ID: 6340428656
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920924807
- Concern: The review rules copied from the template say `Thread state=OPEN` whenever `viewerCanResolve` is false; F1-F3 were resolved by another account while the flag was false for this account, so applying the rule later would misrecord them. The reviewer asks to change the rule in the shared skill and template.
- Solution: No change in this pull request. The status rules in this record are the shared template text, and the skill (`.claude/skills/process-pr-review/SKILL.md`) and the template (`docs/templates/PR-REVIEW-TEMPLATE.md`) are agent files and shared documents that a review finding does not change from a feature pull request. F1-F3 are recorded as RESOLVED, which is the observed state. The rule wording is reported to the maintainer as a possible follow-up. Update of 2026-12-15: the maintainer decided in the implementing session that the rule is wrong and is fixed in a separate pull request (the follow-up below); the cause is that GitHub also returns `viewerCanResolve=false` for a thread that is already resolved. Update of 2026-12-28: that pull request (3301) is merged, so the template and the skill read `isResolved` first.
- Current-tree verification: `git grep -n "a resolved thread is never" -- docs/templates .claude/skills/process-pr-review` finds the corrected rule in the template and in the skill. Before the follow-up: `grep -n "viewerCanResolve" docs/pr-reviews/pr-3289-review/PR-REVIEW.md` shows the template rule and the log entry that says this account did not resolve F1-F3; the Findings table records them as RESOLVED.
- Resolution reference: docs(templates): read isResolved before viewerCanResolve in the PR review template; docs(process-pr-review): read isResolved before viewerCanResolve
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3301
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921030455

### F6 - Record a verification that checks both runs

- PR number: 3289
- Source review ID: 6340428656
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4920924816
- Concern: The verification of F2 used `grep -c` on the combined output, which counted run A's panic headers only and not run B's four failures.
- Solution: Replaced the check by one that counts the DIAG3171 lines separately for runs A and B.
- Current-tree verification: `awk '/^# T1 run/{r=$4} /DIAG3171/{n[r]++} END{for(k in n)print k,n[k]}' docs/issues/open/3171-2392-flaky-udp-listener-release-test/evidence/t1-holder-output.txt | sort` prints `A 5` and `B 4`.
- Resolution reference: docs(pr-reviews): [#3171] record review round 2 of PR 3289
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921030893

### F7 - Do not treat the inherited name as evidence of a live pre-exec child

- PR number: 3289
- Source review ID: 6340541075
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921019594
- Concern: The `console::ci::e2` child recorded in run B also had an empty command line and its state was not recorded; an exited, unreaped child keeps its inherited name and has an empty command line, so the observation does not show a live child between fork and exec. V4 had qualified only the `sh` observations.
- Solution: V4 and the spec Findings no longer present any recorded child as a child between fork and exec; they say the children seen show only that the tests were spawning processes, and that nothing recorded shows a child holding the socket. The support for the hypothesis is the mechanism and the control run that skips the tracker_checker tests.
- Current-tree verification: `git grep -n "keeps only until its" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds nothing; V4 lists the children seen and says they are not evidence of a child between fork and exec.
- Resolution reference: docs(issues): [#3171] do not present the inherited thread name as a live pre-exec child
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921091133

### F8 - Distinguish the later scan from the failed bind

- PR number: 3289
- Source review ID: 6340720032
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921170928
- Concern: The diagnostic scans the children only after the bind has failed (one run's first poll was about 30 ms later), so the scan does not establish that those children existed at the failed bind.
- Solution: The spec Findings, V4 and the F4 entry of this audit now describe the children as seen at a post-failure scan, and V4 says the scan does not establish that those children existed when the bind failed.
- Current-tree verification: `git grep -n "post-failure scan" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` lists the spec and V4 lines; this audit's F4 entry says the same.
- Resolution reference: docs(issues): [#3171] describe the child observation as a post-failure scan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921217184

### F9 - Record the grep result accurately

- PR number: 3289
- Source review ID: 6340720032
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921170931
- Concern: The verification of F4 said the grep finds nothing, but it returns two matches: the progress-log correction and the negated sentence of V4.
- Solution: The F4 verification now reports the two matches and that neither asserts a pre-exec observation.
- Current-tree verification: the command quoted in the F4 entry returns the two lines named there.
- Resolution reference: docs(issues): [#3171] describe the child observation as a post-failure scan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4921217517

## Processing Log

- 2026-12-14 21:49 UTC - Started audit. CodeRabbit submitted review 6340168295 on the head `docs(issues): [#3171] record the mutation and 1000-run rechecks of the cleanup tests` (earlier, its "review in progress" comment needed no action).
- 2026-12-14 21:49 UTC - Committed the fixes for F1-F3, one commit each, locally; not yet pushed or replied.
- 2026-12-14 21:52 UTC - Pushed the F1-F3 fixes and the audit, replied on the three threads (reply URLs in the detail entries). When checked after the replies, GitHub showed the three threads as resolved; this account was not the one that resolved them (`viewerCanResolve` is false for it).
- 2026-12-14 22:05 UTC - CodeRabbit submitted review 6340428656 on the pushed head (F4-F6). Committed the F4 fix; the F6 fix is in this audit commit; F5 is NO_ACTION (see its detail entry).
- 2026-12-14 22:14 UTC - Pushed the F4-F6 fixes and the audit and replied on the three threads (reply URLs in the detail entries). An earlier attempt to commit the audit failed on a markdownlint error and nothing of it was pushed; the replies were posted after the corrected push. The F5 reply first said this account could not resolve the thread; GitHub then showed `viewerCanResolve` true for it, so the reply was edited to say the thread is left open on purpose. The `viewerCanResolve` remark of the round 1 entry above is likewise not a reliable reason: only the first half (this account did not resolve F1-F3) is an observation.
- 2026-12-14 22:14 UTC - CodeRabbit submitted review 6340487046 (a reply on the F3 thread, no finding) and review 6340541075 (F7). Committed the F7 fix. F7's reply and the resolution of F4 follow the push.
- 2026-12-14 22:18 UTC - Pushed the F7 fix and the audit, replied on the F7 thread, and resolved the F4 and F7 threads (both fixed on the pushed head; the validator reported ok). F5 stays open on purpose (NO_ACTION, a decision on the shared skill and template for the maintainer); its resolution reference is its reply URL.
- 2026-12-14 22:25 UTC - The maintainer ACKed `6a07d78c3`, which the audit pushes of round 3 made stale (told to the maintainer). CodeRabbit submitted review 6340720032 on the pushed head (F8-F9). Committed the F8 fix; the F9 fix (the corrected F4 verification) went into the same commit by mistake, together with this audit, so F9 cites that commit.
- 2026-12-14 22:28 UTC - Pushed the F8-F9 fixes and the audit, replied on the two threads (reply URLs in the detail entries) and resolved the F8 thread; the F9 thread already showed as resolved. The validator reported ok. F5 stays open on purpose.
- 2026-12-15 17:33 UTC - After the merge of PR 3289 (2026-12-15, on the maintainer's ACK of the head). F5 changes from `NO_ACTION` to `FOLLOW_UP`: the maintainer decided on 2026-12-15, in the implementing session, that the rule wording is fixed in a separate pull request, opened by another session as PR 3301 (not merged at this time); the F5 thread was told so (https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4933715433 and https://github.com/torrust/torrust-tracker/pull/3289#discussion_r4933835419) and stays open. Correction of the entry of 2026-12-14 22:28 UTC: GitHub shows `coderabbitai[bot]` as the account that resolved the F8 thread, so this account's resolve call changed nothing. This entry rides in the close-out pull request of #3171.
- 2026-12-28 11:11 UTC - F5: the follow-up, PR 3301, was merged on 2026-12-15. At the maintainer's request this account replied on the thread (https://github.com/torrust/torrust-tracker/pull/3289#discussion_r5073117296) and resolved it on 2026-12-28. No thread of PR 3289 is open.
- 2026-12-28 11:23 UTC - F5 changes from `FOLLOW_UP` to `FIXED`, as the skill asks once a follow-up is merged; the previous entry left it at `FOLLOW_UP`. Raised by Greptile on PR 3382 (https://github.com/torrust/torrust-tracker/pull/3382#discussion_r5073302454).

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

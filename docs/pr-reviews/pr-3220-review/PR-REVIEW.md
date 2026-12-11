---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
    - docs/issues/closed/2986-2392-replace-testenv-listener-start-sleep/ISSUE.md
---

<!-- skill-link: process-pr-review -->

# PR #3220 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3220.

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

F1 comes from the CodeRabbit review 6298877393 on the first head of the PR, and F2 from its follow-up
comment 4887966159 in the same thread (review 6298983639), which says the fix does not reach the
deadline. F3 to F10 come from da2ce7's review 6299401781 on the second head. `claude[bot]` posted review 6298805363, an automated-review-disabled
notice for fork PRs with no finding; it is not a listed reviewer and was not processed.
F3 repeats the point of F1 and F2, and F4 is da2ce7's finding that F2 had no reply and no row: I first
read the follow-up comment from its start and end only and took it for an acknowledgement.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3220-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3220-f2 | coderabbitai[bot] | Minor | correctness | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F3 | review-finding:pr-3220-f3 | da2ce7 | Minor | correctness | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F4 | review-finding:pr-3220-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3220-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3220-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3220-f7 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3220-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3220-f9 | da2ce7 | Nit | maintainability | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3220-f10 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3220-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3220-f12 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3220-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3220-f14 | coderabbitai[bot] | Nit | documentation | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F15 | review-finding:pr-3220-f15 | coderabbitai[bot] | Nit | documentation | RE_RAISE_OF:F14 | NO_ACTION | RESOLVED |

F11 to F13 come from da2ce7's review 6299982294 on the third head, which approves the PR; F14 is
CodeRabbit's acceptance comment 4888527929 (review 6299687803) in the F1 thread, which asks only for
the validator run. I missed review 6299982294 at first because my poller was stopped after the ACK.
F15 is CodeRabbit's reply 4890386196 (review 6302097772), written against the head before the reply URLs were pushed.

## Finding Details

### F1 - The polling helper can accept success after its deadline

- PR number: 3220
- Source review ID: 6298877393
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4887885488
- Concern: `condition_holds_within_deadline` checks the deadline only after a failed condition, so a condition that turns true during the last 10 ms sleep returns `true` after the five seconds, and the awaited reads of the condition are not bounded by the deadline.
- Solution: The polling loop ran under one `tokio::time::timeout`, which bounds the awaited reads and the sleeps. It does not reject a success seen after the deadline, which F2 and F3 show; the final fix is in F2.
- Current-tree verification: Read the helper after the change; it bounded the reads. The late success remained (see F2).
- Resolution reference: test(tracker-core): [#2986] bound the whole listener wait of the new test by one deadline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4887948657

### F2 - The deadline fix still accepts a success seen after the deadline

- PR number: 3220
- Source review ID: 6298983639
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#pullrequestreview-6298983639
- Concern: CodeRabbit's follow-up comment 4887966159 in the deadline thread (a review of its own, whose URL is the source) says `tokio::time::timeout` polls the wrapped future before its deadline, so a task woken late can see the condition hold after the five seconds; it asks to compare `Instant::now()` with the deadline once the condition holds, and for a test of a success after the deadline.
- Solution: Moved the loop into `tests/common/test_env.rs` as `wait_until`: it runs under `timeout_at` of one absolute deadline and returns `finished_in_time && Instant::now() <= deadline`. A test whose condition blocks the thread past the deadline and then holds covers the case; with the final comparison removed it fails.
- Current-tree verification: Read `wait_until` and its three tests; ran the post-deadline test with the comparison removed (it failed) and restored (it passed). `cargo clippy -p torrust-tracker-core --tests` is clean and `cargo test -p torrust-tracker-core --test integration` passes (19 tests).
- Resolution reference: test(tracker-core): [#2986] share one deadline-checked poller between the TestEnv waits
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888427730

### F3 - The comment promises more than `tokio::time::timeout` gives

- PR number: 3220
- Source review ID: 6299401781
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888297852
- Concern: The comment, the audit and the reply say a success after the deadline counts as not held, but `Timeout::poll` polls the inner future first, so the helper can still return `true` late; the reviewer proposes `timeout_at(deadline, ...)` with a final `Instant::now() <= deadline`, or rewording.
- Solution: Same fix as F2: `wait_until` uses `timeout_at` on one deadline and the final comparison, so the doc comment is true. The F1 audit entry now states what the first fix did and did not do.
- Current-tree verification: Read the doc comment of `wait_until` against its body and the post-deadline test. `cargo clippy -p torrust-tracker-core --tests` is clean and `cargo test -p torrust-tracker-core --test integration` passes (19 tests).
- Resolution reference: test(tracker-core): [#2986] share one deadline-checked poller between the TestEnv waits
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888428077

### F4 - The re-raise in the deadline thread has no reply and no row

- PR number: 3220
- Source review ID: 6299401781
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888297864
- Concern: Comment 4887966159 re-raises the deadline point and has no reply, and the record lists the finding as FIXED with no `RE_RAISE_OF` row.
- Solution: Added F2 as a `RE_RAISE_OF:F1` row with its detail entry and replied in the thread after the fix.
- Current-tree verification: Read the thread in GraphQL: comment 4887966159 has a reply and the table has the row.
- Resolution reference: docs(pr-reviews): [#3220] record the second review round and add the Processing Log
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888428372

### F5 - The record omits the template's Processing Log and Completion Rules

- PR number: 3220
- Source review ID: 6299401781
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888297883
- Concern: The record stops after the detail entry; `docs/templates/PR-REVIEW-TEMPLATE.md` ends with a Processing Log and the Completion Rules copied verbatim.
- Solution: Added the Processing Log, with dated entries for each round, and the Completion Rules copied from the template.
- Current-tree verification: Compared the end of this record with the end of the template.
- Resolution reference: docs(pr-reviews): [#3220] record the second review round and add the Processing Log
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888428763

### F6 - The EPIC link is recorded in two of the places its siblings use

- PR number: 3220
- Source review ID: 6299401781
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888297902
- Concern: Only `epic: 2392` and the EPIC row were set; siblings also have a `Parent EPIC` line under the title, a `related-artifacts` entry, an AC1 evidence mention, a progress-log entry and the `{sub-issue}-{epic}` folder name.
- Solution: Added the `Parent EPIC` line, the EPIC's `related-artifacts` entry, the AC1 evidence sentence and a progress-log entry, and renamed the folder to `2986-2392-replace-testenv-listener-start-sleep` with `spec-path`, the EPIC row, the evidence `issue-spec` and the references in the audits updated.
- Current-tree verification: `grep -rn 2986-replace-testenv docs` finds no old path; the frontmatter validator passed on the staged change.
- Resolution reference: docs(issues): [#2986] follow the subissue naming and record the parent EPIC link
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888429092

### F7 - `status` and `related-pr` predate the implementation, and M4 counts 13 environments

- PR number: 3220
- Source review ID: 6299401781
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888297921
- Concern: `status: planned` and `related-pr: null` while T1 and T2 are done; M4 says 13 environments but the new test makes 14 `TestEnv::started` calls. The description's Changes list also stopped at the third commit.
- Solution: Set `status: in-progress` and `related-pr: 3220`, changed M4 to 14 environments (about 1.4 s, measured on the tree with the new test), and rewrote the PR description's Changes list to cover every commit.
- Current-tree verification: Read the spec frontmatter and the M4 row; `grep -c 'TestEnv::started' packages/tracker-core/tests/integration.rs` gives 14; read the PR body after the update.
- Resolution reference: docs(issues): [#2986] follow the subissue naming and record the parent EPIC link
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888429454

### F8 - The elided subject fits three commits

- PR number: 3220
- Source review ID: 6299401781
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888297930
- Concern: The evidence names the test commit as `test(tracker-core): [#2986] ...`, which matches every test commit of the branch.
- Solution: Named the full subject `test(tracker-core): [#2986] guard that listeners handle an event published right after the start`.
- Current-tree verification: Read the Environment section of `manual-verification-evidence.md`.
- Resolution reference: docs(issues): [#2986] follow the subissue naming and record the parent EPIC link
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888429833

### F9 - The cited subject overstates the change, and the record rode in the same commit

- PR number: 3220
- Source review ID: 6299401781
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888297940
- Concern: The subject of the first deadline commit says it bounds the whole wait by one deadline, but the test has three waits with a deadline each; the same commit also created the audit record, which `process-pr-review` asks to commit apart from product fixes.
- Solution: No history rewrite, as the reviewer says. The new fix commit has a subject that says what it does (a shared poller with one deadline-checked wait per call), and the audit changes of this round go in their own commit.
- Current-tree verification: `git log --stat` of the round: the code commit holds only `packages/` files and the audit commit only the record.
- Resolution reference: test(tracker-core): [#2986] share one deadline-checked poller between the TestEnv waits
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888430212

### F10 - One poller instead of three copies of the loop

- PR number: 3220
- Source review ID: 6299401781
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888297956
- Concern: The binary had three poll-until-timeout loops: `wait_for_global_downloads_persisted`, `wait_for_in_session_downloads` and the test file's helper.
- Solution: Moved the loop into `tests/common` as `wait_until` and built both `TestEnv` waits and the three waits of the new test on it, so the deadline rule lives in one place.
- Current-tree verification: `grep -n 'timeout(' packages/tracker-core/tests/common/test_env.rs packages/tracker-core/tests/integration.rs` shows `wait_until` as the only poller; `cargo clippy -p torrust-tracker-core --tests` is clean and `cargo test -p torrust-tracker-core --test integration` passes (19 tests).
- Resolution reference: test(tracker-core): [#2986] share one deadline-checked poller between the TestEnv waits
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888430554

### F11 - A Processing Log entry records a push it was written before

- PR number: 3220
- Source review ID: 6299982294
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888759978
- Concern: The 13:40 UTC entry is part of the commit made at 13:37:29Z and says the fixes were pushed, which happened before the replies but not at 13:40; a blank line before it also splits the list.
- Solution: Removed the blank line and appended a correction entry (see the Processing Log) that gives the times I can show: the fix commits are dated 13:30:40Z and 13:32:22Z, the replies were posted at 13:36 UTC, and the commit that records the reply URLs is dated 13:37:29Z. I have no recorded push time for it.
- Current-tree verification: Read the Processing Log; the record is append-only apart from the blank line, and the correction entry names the 13:40 entry.
- Resolution reference: docs(pr-reviews): [#3220] record the third review round
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4890349313

### F12 - The never-holds test has no outer bound

- PR number: 3220
- Source review ID: 6299982294
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888759985
- Concern: If a later edit drops `timeout_at` the other two tests still pass and this one never returns, so CI hits its time limit instead of failing a named test.
- Solution: Wrapped the call in `timeout(FINISHES_WITHIN, ...)` like the module's other wait tests and made the test expect the wait to finish.
- Current-tree verification: Read the test; `cargo test -p torrust-tracker-core --test integration` passes (19 tests).
- Resolution reference: test(tracker-core): [#2986] bound the never-holds poller test from outside and fix a doc phrase
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4890349732

### F13 - The doc phrase can be read as polling only until the deadline

- PR number: 3220
- Source review ID: 6299982294
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4888759997
- Concern: "polls the wrapped future before its deadline" reads as "only until its deadline", the reading the final comparison corrects.
- Solution: Changed it to "polls the wrapped future before it checks its deadline".
- Current-tree verification: Read the doc comment of `wait_until`.
- Resolution reference: test(tracker-core): [#2986] bound the never-holds poller test from outside and fix a doc phrase
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4890350158

### F14 - CodeRabbit accepts the fix and asks for the validator run

- PR number: 3220
- Source review ID: 6299687803
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#pullrequestreview-6299687803
- Concern: The comment accepts the deadline fix and asks the author to run `validate-audit-record.py --pr-number 3220`, which its sandbox cannot do.
- Solution: Ran the validator with the bot token inline against this record and reported the result in the reply.
- Current-tree verification: Validator result recorded in the Processing Log.
- Resolution reference: test(tracker-core): [#2986] bound the never-holds poller test from outside and fix a doc phrase
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4890350532

### F15 - CodeRabbit could not find the validator result or F14's reply URL

- PR number: 3220
- Source review ID: 6302097772
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3220#pullrequestreview-6302097772
- Concern: Comment 4890386196 says that in its checkout the Processing Log has no validator result and F14's reply URL is `N/A`, and asks for the updated audit to be pushed.
- Solution: No change. The comment was written against the head before the reply-URL commit; that commit, already on the branch, records the validator result in the Processing Log and F14's reply URL. Replied with where to read both.
- Current-tree verification: Read the record at the pushed head: the 16:08 UTC log entry gives the result and F14 cites its reply URL; the validator passes (14 rows, 0 failures) on it.
- Resolution reference: docs(pr-reviews): [#3220] record the reply URLs of the third review round
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3220#discussion_r4890410351

## Processing Log

- 2026-12-11 12:50 UTC - Started audit. F1 recorded from CodeRabbit review 6298877393; `claude[bot]` review 6298805363 not processed.
- 2026-12-11 12:54 UTC - F1 fixed with a `timeout` around the polling loop, replied and resolved; reply URL recorded.
- 2026-12-11 13:31 UTC - Recorded F2 (CodeRabbit follow-up 4887966159, which I first took for an acknowledgement) and F3 to F10 (da2ce7 review 6299401781). The F1 entry above overstated what the first fix did: it bounded the awaited reads but still accepted a success seen after the deadline. Added the Processing Log and Completion Rules (F5).
- 2026-12-11 13:40 UTC - Pushed the fixes of this round, replied on the nine comments, resolved the threads and recorded the reply URLs.
- 2026-12-11 16:05 UTC - Correction to the 13:40 UTC entry: it was written before the push it describes. The facts I can show: the fix commits are dated 13:30:40Z and 13:32:22Z, the nine replies were posted at 13:36 UTC, and the commit that records the reply URLs is dated 13:37:29Z; I have no recorded push time for it. Recorded F11 to F14 (da2ce7 review 6299982294 and CodeRabbit comment 4888527929), fixed in the test and doc commit of this round.
- 2026-12-11 16:08 UTC - The fix commits of this round were pushed before the replies. Replied on the four comments, resolved the three open threads and recorded the reply URLs; the validator passes (14 rows, 0 failures).
- 2026-12-11 16:12 UTC - Recorded F15 (CodeRabbit comment 4890386196, written against the head before the reply-URL commit), replied with where the validator result and F14's reply URL are, and ran the validator again.

- 2026-12-11 17:12 UTC - Correction (da2ce7 review 6302435853): the 2026-12-11 16:05 UTC entry above was stamped one minute ahead of its own commit, dated 16:04:03Z; I wrote the time from an estimate instead of the clock. The entries of 16:08 and 16:12 UTC agree with their commits. Noted after the merge, in the follow-up PR for #2986.

Append entries only. If an entry was rewritten in place, restore the prior entries, then append a correction that names the rewritten content; do not rewrite the record again.

<!-- Copied verbatim into each audit record. -->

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

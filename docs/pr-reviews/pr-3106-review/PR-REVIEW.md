# PR #3106 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3106.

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

Reviews processed: da2ce7 6130430465 (APPROVED; F1 to F6 are its inline threads, F7 is an assertion of its body) and coderabbitai[bot] 6130714112 (F8 and F9, its two inline threads; the body of the review only repeats them as a prompt), then da2ce7 6131128416 (APPROVED; F10 to F14 are its inline comments, F15 is an assertion of its body). Review 6130847251 of coderabbitai[bot] holds only its reply in the thread of F9, withdrawing that finding: no finding and no row. Then da2ce7 6135571191 (APPROVED on the head after the merge of `develop`; F16 is its inline comment). Review 6129277213 (claude[bot], fork notice) and CodeRabbit's rate-limit comment contain no finding and have no row; the account `claude[bot]` is not on the list of reviewers whose findings are processed.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3106-f1 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3106-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3106-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3106-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3106-f5 | da2ce7 | Nit | maintainability | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3106-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3106-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3106-f8 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3106-f9 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3106-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3106-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3106-f12 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3106-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3106-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3106-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F16 | review-finding:pr-3106-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The upgrade test no longer checks torrent_aggregate_metrics.value

- PR number: 3106
- Source review ID: 6130430465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753479454
- Concern: The test commit replaced the assertion that `torrent_aggregate_metrics.value` is a `bigint` after the legacy upgrade with the new `keys.valid_until` one, dropping a check without a record, which `write-unit-test` ("Remove or Merge a Test Only With a Record") asks for.
- Solution: Mistake of the author: the edit that added the new call cut the line. Restored the assertion beside the one for `torrents.completed`, so the test checks both columns of the download-counter migration and the column of this fix. No other line changed. MySQL 8.0 `run_mysql_driver_tests` passes after it.
- Current-tree verification: Read the legacy-upgrade part of `run_mysql_driver_tests` in `packages/tracker-core/src/databases/driver/mysql/mod.rs`: the lines for `torrents.completed`, `torrent_aggregate_metrics.value` and (in `assert_keys_survived_the_upgrade`) `keys.valid_until` all call `assert_mysql_column_type`; `git diff 162e74007 HEAD` shows the removed line is back. `TORRUST_TRACKER_CORE_RUN_MYSQL_DRIVER_TEST=true cargo test -p torrust-tracker-core --features db-compatibility-tests run_mysql_driver_tests` on `mysql:8.0`: 1 passed.
- Resolution reference: test(tracker-core): [#3093] keep checking the widened download counter column after the upgrade
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753614317

### F2 - The red output came from a draft of the tests, not from the commit the evidence names

- PR number: 3106
- Source review ID: 6130430465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753479471
- Concern: V3 named the test commit but its red output came from an earlier draft: the panic lines (308 and 407) did not match the commit (312 and 417), and step 2 said the keys are loaded before the type check, which the committed helper does not do.
- Solution: Re-ran both red runs on the test code of the test commit: checked its two test files out, removed the MySQL migration from the tree and the index, ran the MySQL driver test (shared scenario red at `driver/mod.rs:312:45`), then for run 2 skipped the shared call and silenced the dead-code lint (red at `mysql/mod.rs:417:9`), then restored the head (`git status --short` empty). Replaced both outputs in V3, rewrote the steps, and corrected the step 2 sentence.
- Current-tree verification: Read V3 of `manual-verification-evidence.md`: both outputs show the panic lines 312:45 and 417:9 and the `right: "bigint"` line; the steps name the checkout, the removed migration and the restore. The logs of the two runs are the ones pasted.
- Resolution reference: docs(issues): [#3093] correct the red runs, the commit references and the request order in the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753614786

### F3 - Branch commit ids in the evidence, and a stale "head of the branch"

- PR number: 3106
- Source review ID: 6130430465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753479491
- Concern: The evidence named the test and fix commits by branch commit id, which `fix-bug` says never to do, and called the fix commit "the head of the branch" although later commits follow it.
- Solution: Named the commits by their Conventional Commit subject in V3 and V4, and replaced "the head of the branch" and "the head commit" with the fix commit or the last test commit, as each statement is true.
- Current-tree verification: `grep` in the specification folder for the short ids of the test commit and of the fix commit prints nothing; read V3 initial state, step 3 and V4 step 1.
- Resolution reference: docs(issues): [#3093] correct the red runs, the commit references and the request order in the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753615229

### F4 - The shared scenario does run in the default cargo test, on SQLite

- PR number: 3106
- Source review ID: 6130430465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753479502
- Concern: The test design review (and the PR description's Validation section) said the new tests need Docker and do not run in the default `cargo test`; the shared scenario does run there, on SQLite.
- Solution: Rewrote the sentence of `test-design-review.md`: the MySQL defect is seen only against a MySQL server, and the shared scenario also runs in the default `cargo test` on SQLite. Edited the PR description's Validation section the same way.
- Current-tree verification: Read the opening of `test-design-review.md`; read the PR description after the edit. `cargo test -p torrust-tracker-core` (SQLite scenarios) passed 353 tests at the fix commit.
- Resolution reference: docs(issues): [#3093] say that the shared scenario runs on SQLite and that the limit is a constant
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753615628

### F5 - 2147483647 is a literal written twice

- PR number: 3106
- Source review ID: 6130430465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753479513
- Concern: The upgrade test wrote 2147483647 in the `INSERT` and again in the assertion, while the two key texts are constants.
- Solution: Named it `LARGEST_EXPIRY_OF_THE_LEGACY_COLUMN`, bound it in the `INSERT` and used it in the assertion; the test design review names the constant.
- Current-tree verification: `grep -n "2_147_483_647\|2147483647" packages/tracker-core/src/databases/driver/mysql/mod.rs` shows the definition and doc comment only, no other literal; MySQL 8.0 `run_mysql_driver_tests`: 1 passed.
- Resolution reference: test(tracker-core): [#3093] name the largest expiry of the legacy MySQL key column
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753616004

### F6 - Request 3 of V4 is stamped before request 2

- PR number: 3106
- Source review ID: 6130430465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753479521
- Concern: The V4 output stamped request 3 at `10:12:27.100`, 0.816 s before request 2 (`.916`), while the step says the requests ran in the V2 order.
- Solution: The shell stamps cannot be reconciled with each other or with the tracker log, so I removed them and said so in the record. The order is the one of the steps, and the four tracker log lines (`10:12:27.089` to `.114`, in the request order) are quoted. The requests cannot be repeated on the same database, so the output is not regenerated.
- Current-tree verification: Read V4 "Observed Result": no stamp after the request titles, the explanation, and the quoted log lines.
- Resolution reference: docs(issues): [#3093] correct the red runs, the commit references and the request order in the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753616395

### F7 - The PR description's commit list omits the last commit

- PR number: 3106
- Source review ID: 6130430465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#pullrequestreview-6130430465
- Concern: The review body says the description's commit list omits the last commit (the one that links the PR in the spec).
- Solution: Edited the PR description: the list names the commits of the branch, including the ones of this review round.
- Current-tree verification: Read the PR description after the edit (`gh-bot pr view 3106 --json body`): the Commits section lists every commit of `torrust/develop..HEAD` by subject.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3106#issuecomment-7310185323
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#issuecomment-7310185323

### F8 - The spec says MySQL 8.4 is green, but the local run did not start

- PR number: 3106
- Source review ID: 6130714112
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753666997
- Concern: The T3 row of the specification says `run_mysql_driver_tests` is green on MySQL 8.0 and 8.4, while V3 says the local 8.4 run did not start and leaves it to CI. Record the CI result, or mark it pending.
- Solution: The T3 row and the matching acceptance line now say that 8.0 ran locally, that the 8.4 job of the Database Compatibility workflow passed at the first head (job 142567836321, 2026-12-01 10:38 UTC) and that the run at the current head is pending; V3 and its failures list say the same.
- Current-tree verification: Read the T3 row, the acceptance line and V3 (the paragraph after the results table, the conclusion and the failures list). The job result was read with `gh-bot api repos/torrust/torrust-tracker/commits/<head>/check-runs`: 8.4 `completed/success` at the first head, `queued` at the then-current head.
- Resolution reference: docs(issues): [#3093] state which MySQL 8.4 result exists in the spec and the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753735075

### F9 - Reply URL placeholders in the audit record fail the validator

- PR number: 3106
- Source review ID: 6130714112
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753667010
- Concern: The audit record had `REPLY_F1` style placeholders in the `Reply URL` fields, so `validate-audit-record.py` would count no reply URL.
- Solution: Already fixed before the review landed: the review read the head before the commit `docs(pr-reviews): [#3093] record the first review round of PR 3106 in the audit record`, and that commit replaced every placeholder with the discussion URL of the reply on the row's thread. Replied with that and resolved the thread.
- Current-tree verification: `grep -n "REPLY_" docs/pr-reviews/pr-3106-review/PR-REVIEW.md` prints nothing; `validate-audit-record.py --pr-number 3106` reported 7 rows and 0 failures on that commit (it is run again for this audit commit).
- Resolution reference: docs(pr-reviews): [#3093] record the first review round of PR 3106 in the audit record
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753735590

### F10 - The audit record cites branch commit ids

- PR number: 3106
- Source review ID: 6131128416
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753976017
- Concern: The audit record named commits by short branch commit id (in the finding details and in the Processing Log), while the Completion Rules say to cite a fix by its Conventional Commit subject, never by a branch SHA.
- Solution: Replaced the ids in the finding details and in the log by commit subjects or descriptions. The log is append-only, so the entries that carried ids got a correction entry that names what was rewritten.
- Current-tree verification: `grep -nE '[0-9a-f]{9}' docs/pr-reviews/pr-3106-review/PR-REVIEW.md` lists no branch commit id (the merge base of `develop` and discussion, comment and review numbers aside).
- Resolution reference: docs(pr-reviews): [#3093] cite commits by subject in the audit record and add the completion rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4754053991

### F11 - "The run at the current head is pending" describes a moment, not the tree

- PR number: 3106
- Source review ID: 6131128416
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753976024
- Concern: The spec (T3 row, acceptance line) and the evidence (V3, failures list) said the 8.4 run at the current head was pending, which goes stale at the next push and after merge.
- Solution: Recorded the MySQL 8.4 job result with the subject of the commit it ran on, as the 8.0 runs are: it passed at the first head and on the commit that records the second review round (job 142624742084, completed 12:07 UTC). No statement says "current head" any more.
- Current-tree verification: Read the T3 row, the acceptance line, V3 and the failures list; the job result was read with `gh-bot api repos/torrust/torrust-tracker/commits/<head>/check-runs`: `completed/success` for 8.4 and 8.0.
- Resolution reference: docs(issues): [#3093] record the MySQL 8.4 result by commit, quote the log lines whole and fix a doubled word
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4754055475

### F12 - Doubled "the" in V3

- PR number: 3106
- Source review ID: 6131128416
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753976033
- Concern: "Red runs on the" continued as "the test code" on the next line.
- Solution: Removed the duplicate word.
- Current-tree verification: Read V3 initial state: it now reads "Red runs on the test code of the commit".
- Resolution reference: docs(issues): [#3093] record the MySQL 8.4 result by commit, quote the log lines whole and fix a doubled word
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4754055911

### F13 - More than the colour codes was cut from the V4 log lines

- PR number: 3106
- Source review ID: 6131128416
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753976040
- Concern: The four quoted tracker log lines lacked the fields that the REST API logs on every response event (`server_socket_addr`, `service_binding`, `request_id`) and the span's `version`.
- Solution: Quoted the four lines whole from the log file of that run, with only the colour codes removed, and said so.
- Current-tree verification: Read V4 "Observed Result": each line has the span fields, `latency_ms`, `status_code`, `server_socket_addr`, `service_binding` and `request_id`; compared with the log file of the run.
- Resolution reference: docs(issues): [#3093] record the MySQL 8.4 result by commit, quote the log lines whole and fix a doubled word
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4754056322

### F14 - The audit record lacks the template's Completion Rules

- PR number: 3106
- Source review ID: 6131128416
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4753976057
- Concern: `docs/templates/PR-REVIEW-TEMPLATE.md` marks the `## Completion Rules` section as copied verbatim into each audit record; this record ended at the Processing Log.
- Solution: Copied the section verbatim from the template to the end of the record.
- Current-tree verification: Compared the section with the template (`diff` of the two sections is empty).
- Resolution reference: docs(pr-reviews): [#3093] cite commits by subject in the audit record and add the completion rules
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4754056778

### F15 - The description's commit list stops before the three latest commits

- PR number: 3106
- Source review ID: 6131128416
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#pullrequestreview-6131128416
- Concern: The review body says the description's commit list stops before the three latest commits.
- Solution: Edited the PR description: the Commits section lists every commit of the branch up to the last round and says that later commits only record review rounds.
- Current-tree verification: Read the PR description after the edit and compared it with `git log --reverse --format=%s torrust/develop..HEAD`: every subject is listed.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3106#issuecomment-7311149690
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#issuecomment-7311149690

### F16 - The MySQL 8.4 run cited in the evidence no longer covers all the test code

- PR number: 3106
- Source review ID: 6135571191
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4757461381
- Concern: The evidence said the commit whose MySQL 8.4 run it cites carries all the test code of the branch, with only documents after it; the merge of `develop` and the call of the maximum key expiry test on MySQL made that untrue. Lines that said "the last test commit of the branch" also named a later commit than the one the 10.71 s run used.
- Solution: Named the three commits the 8.4 and 8.0 jobs ran on (the first head, the last one before the merge, and the one after the merge: 8.4 job 142791421357, `success`), said that the first two predate the maximum key expiry call, named the commit of the 10.71 s run by subject, and made the T3 row and the acceptance line of the specification say the same.
- Current-tree verification: Read V3 (initial state, the step 3 heading, the paragraph on MySQL 8.4) and the failures list of the evidence, and the T3 row and acceptance line of the specification; the job results were read with `gh-bot api repos/torrust/torrust-tracker/commits/<head>/check-runs`: 8.4 and 8.0 `success` on the merged head.
- Resolution reference: docs(issues): [#3093] say which commits the MySQL 8.4 results ran on after the merge of develop
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3106#discussion_r4757526985

## Processing Log

- 2026-12-01 11:44 UTC - Started audit: review 6130430465 of da2ce7 (submitted 2026-12-01 11:36 UTC, APPROVED) has six inline findings (F1 to F6) and one finding in its body (F7), all recorded and decided against the current tree.
- 2026-12-01 11:46 UTC - Edited the PR description (F4 Validation wording, F7 commit list); GitHub `updated_at` 11:46:27 UTC.
- 2026-12-01 11:48 UTC - Pushed the fixes of F1 to F6 (the head after the commit `docs(issues): [#3093] say that the shared scenario runs on SQLite and that the limit is a constant`), then replied on the six threads (11:48:41 to 11:48:52 UTC).
- 2026-12-01 11:49 UTC - Posted the consolidated PR response that covers review 6130430465 and F1 to F7 (11:49:00 UTC).
- 2026-12-01 11:49 UTC - Resolved the six threads; GraphQL shows 0 unresolved threads. The audit record is committed after the replies; its commit follows in a separate push.
- 2026-12-01 11:58 UTC - Review 6130714112 of coderabbitai[bot] (submitted 11:53 UTC, on the head that precedes the commit `docs(pr-reviews): [#3093] record the first review round of PR 3106 in the audit record`): F8 and F9 recorded. Pushed the fix of F8 (`docs(issues): [#3093] state which MySQL 8.4 result exists in the spec and the evidence`), then replied on both threads and resolved them; GraphQL shows 0 unresolved. F9 was already fixed by the commit that follows the head the review read.
- 2026-12-01 12:22 UTC - Correction: in review round 3 the short commit ids in the entries of 11:48 UTC and 11:58 UTC of this log, and in the Solution of F9 and the verification of F3, were replaced by commit subjects or descriptions, because a branch commit id is not a stable reference (review 6131128416, F10). No other content of those entries changed.
- 2026-12-01 12:28 UTC - Review 6131128416 of da2ce7 (approved, submitted 12:19 UTC): F10 to F15 recorded. Pushed the fixes (the two commits `docs(issues): [#3093] record the MySQL 8.4 result by commit, quote the log lines whole and fix a doubled word` and `docs(pr-reviews): [#3093] cite commits by subject in the audit record and add the completion rules`), replied on the five threads, edited the PR description and posted the consolidated response (12:27 UTC); resolved the threads, GraphQL shows 0 unresolved.
- 2026-12-01 16:11 UTC - The branch conflicted with `develop`; merged (the last commit of that group was made at 16:11 UTC) `develop` into it and enabled the maximum key expiry test on MySQL (the commits `Merge torrust/develop into 3093-mysql-key-expiry-after-2038` and `test(tracker-core): [#3093] run the maximum key expiry test on MySQL`), with the commit `docs(issues): [#3093] record the merge of develop and the maximum key expiry run on MySQL`, then pushed. No review finding was involved.
- 2026-12-01 16:40 UTC - Review 6135571191 of da2ce7 (approved, submitted 16:35 UTC): F16 recorded. Pushed the fix (the commit `docs(issues): [#3093] say which commits the MySQL 8.4 results ran on after the merge of develop`), replied on the thread (16:40 UTC) and resolved it; GraphQL shows 0 unresolved.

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

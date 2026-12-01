---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3123 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3123.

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

Review 6138890333 (`claude[bot]`) has no finding: it only says that automated review is disabled for a pull request from a fork.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3123-f1 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3123-f2 | coderabbitai[bot] | Major | correctness | ORIGINAL | FOLLOW_UP | RESOLVED |
| F3 | review-finding:pr-3123-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3123-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3123-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3123-f6 | coderabbitai[bot] | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3123-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3123-f8 | coderabbitai[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3123-f9 | coderabbitai[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3123-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3123-f11 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3123-f12 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3123-f13 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3123-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3123-f15 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3123-f16 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3123-f17 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3123-f18 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3123-f19 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The completed-count write keeps no wait of its own

- PR number: 3123
- Source review ID: 6138975272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760110591
- Concern: The new 3 second pool timeout would shorten the wait of the background completed-count writer, which does not retry, so a short outage would lose a count that `develop` persists (R8: count 1 to 2).
- Solution: Section 2 of the Design keeps the 30 second wait for these writes and for startup through attempts repeated until a 30 second deadline (the first version said one bounded retry, corrected by F6), limited to failures before a statement has run; AC9, scenario M9, T4, the risks, the scope and the goal were updated.
- Current-tree verification: `grep -n "AC9\|M9\|completed-count writes" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the criterion, the scenario and the design text.
- Resolution reference: docs(issues): [#3121] keep the 30 second wait for the completed-count writes
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760246755

### F2 - A query that is already running has no bound

- PR number: 3123
- Source review ID: 6138975272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760110608
- Concern: After a connection is acquired a frozen database can hold a UDP request without limit, because the acquire timeout does not cover the query and UDP has no request timeout.
- Solution: Not changed here: the situation is the same on `develop`, and bounding it is a separate design (a UDP request timeout or a statement timeout). The specification names it under Out of Scope and the Deadlines paragraph says no bound covers a running query. Whether to open an issue is left to the maintainer.
- Current-tree verification: `grep -n "already running" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the Out of Scope entry and the Deadlines sentence.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760247668
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760247668

### F3 - The test-review checkpoints are not in the plan

- PR number: 3123
- Source review ID: 6138975272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760110617
- Concern: The plan requires a prose-first review but not its completion per test-producing subtask or the stop for maintainer review after the final increment.
- Solution: The Commit Points section now requires both.
- Current-tree verification: `grep -n "stop for maintainer review" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the sentence.
- Resolution reference: docs(issues): [#3121] require the test-review checkpoints in the commit plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760248350

### F4 - AC2 and AC3 conflict with a configured value of 5 seconds or more

- PR number: 3123
- Source review ID: 6138975272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760110634
- Concern: A valid configured value of 8 seconds (AC4) makes HTTP return the empty 408 after 5 seconds (M7), while AC2 and AC3 required the ADR reply.
- Solution: AC2 and AC3 cover the default and values below 5 seconds, and state the empty 408 after 5 seconds for 5 seconds or more, on HTTP and on REST.
- Current-tree verification: `grep -n "5 seconds or more" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds both criteria.
- Resolution reference: docs(issues): [#3121] qualify the HTTP and REST acceptance criteria by timeout value
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760248841

### F5 - The reproduction commands contain placeholders

- PR number: 3123
- Source review ID: 6138975272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760110643
- Concern: R2 used `<20 bytes>` and `...` in its URLs and R3 listed endpoints without the commands, so the recheck could not be repeated like for like.
- Solution: R2 and R3 now list the commands that ran, from the terminal commands of the reproduction session.
- Current-tree verification: `grep -n "<20 bytes>" docs/issues/open/3121-db-unreachable-request-wait/manual-verification-evidence.md` prints nothing; R2 and R3 show the commands.
- Resolution reference: docs(issues): [#3121] record the actual HTTP and REST reproduction commands
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760249376

### F6 - The kept wait is specified as one retry

- PR number: 3123
- Source review ID: 6139248935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760311952
- Concern: The spec said startup and the completed-count writer use "one bounded retry", which would end after about 6 seconds with the 3 second pool timeout, so a database that returns after 10 seconds is missed.
- Solution: Section 2 of the Design says the connection attempt is repeated until a fixed 30 second deadline counted from the first attempt, each attempt bounded by the pool timeout; the deadline stays a constant and a repeat stays limited to failures before a statement has run. The Risks entry uses the same wording.
- Current-tree verification: `grep -n "until a fixed 30 second deadline" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the sentence, and `grep -n "one bounded retry" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` prints nothing.
- Resolution reference: docs(issues): [#3121] repeat the connection attempt until the 30 second deadline
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760393221

### F7 - AC2 and AC3 ignore the whole-request timeout

- PR number: 3123
- Source review ID: 6139248935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760311961
- Concern: The 5 second request timeout covers the whole request, so a configured value of 4 seconds can still end in the empty 408, contrary to AC2 and AC3.
- Solution: AC2 and AC3 name the values they guarantee (the default and 1 second), say that 4 seconds is not guaranteed and that 5 seconds or more gives the empty 408; AC4, the design text and the Risks entry say 4 or more.
- Current-tree verification: `grep -n "4 seconds" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds AC2 and AC3, and `grep -n "value of 4 or more" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds AC4 and the Risks entry.
- Resolution reference: docs(issues): [#3121] account for the whole-request timeout in the HTTP and REST criteria
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760393857

### F8 - The reason for the 3 second default ignores the rest of the request

- PR number: 3123
- Source review ID: 6139248935
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760311961
- Concern: In its reply 4760423013 (review 6139399580) on the thread of F7, listed under Source URL because the validator matches a reply to the root comment of its thread, CodeRabbit said that after F7 the design text still said a 3 second acquire timeout means clients receive the ADR sentence, but if the rest of the request takes more than 2 seconds the server can still return the empty 408; AC4 should make the same risk clear.
- Solution: The "Why 3 seconds" text is conditioned on the rest of the request taking under about 2 seconds, and AC4 requires the documentation to say that any value leaves only the rest of the 5 second request timeout for the other work of the request.
- Current-tree verification: `grep -n "under about 2 seconds" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the design sentence, and `grep -n "other work of the request" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds AC4.
- Resolution reference: docs(issues): [#3121] qualify the reason for the 3 second default by the rest of the request
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760508172

### F9 - The scope risk says every wait shortens to 3 seconds

- PR number: 3123
- Source review ID: 6138975272
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760110591
- Concern: In its reply 4760424001 (review 6139400973) on the thread of F1, listed under Source URL because the validator matches a reply to the root comment of its thread, CodeRabbit said that the Risks entry said the fix shortens each wait from 30 to about 3 seconds and listed the dropped completed-count writes as unfixed, which conflicts with the kept 30 second wait of the background writes (F1).
- Solution: The entry separates the request wait (30 to about 3 seconds) from the background completed-count writes (30 seconds kept), and lists only a write still failing after 30 seconds as not fixed.
- Current-tree verification: `grep -n "so the 3 seconds does not apply to them" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the sentence, and `grep -n "shortens each wait" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` prints nothing.
- Resolution reference: docs(issues): [#3121] separate the request wait from the background-write wait in the scope risk
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760508821

### F10 - The startup loads are not in initialize_database_from_configuration

- PR number: 3123
- Source review ID: 6139923653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760795184
- Concern: The spec said the loads of keys, whitelist and global counts follow in `initialize_database_from_configuration`, but they run later in `src/app.rs`, and the Responsibilities entry named an owner for the startup wait only, not for the completed-count write wait.
- Solution: Section 2 says `create_database_tables()` is the startup wait and that the loads run later in `src/app.rs`, after it succeeded, so the deadline loop covers them; the Responsibilities entry names the completed-count writer as owner of the write wait.
- Current-tree verification: `grep -n "map_initial_persistence_load" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the sentence; `sed -n 108,132p packages/tracker-core/src/databases/setup.rs` and `grep -n map_initial_persistence_load src/app.rs` confirm where the code runs.
- Resolution reference: docs(issues): [#3121] say where the startup loads run and who owns the write wait
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760924112

### F11 - T1 cannot be red against develop as designed

- PR number: 3123
- Source review ID: 6139923653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760795190
- Concern: The design builds the closed-port driver "with a short timeout", but `Mysql::new` and `Postgres::new` take only the URL, so the test does not compile against `develop` and the recorded red would be a build error.
- Solution: T1 goes through today's constructor and asserts the default bound (3 seconds plus 2 seconds), failing after about 30 seconds on `develop`; a short-timeout test is added in T3. The Bug-Fix Process, the Regression Test Strategy and the T1 row say the same.
- Current-tree verification: `grep -n "today's constructor" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the design, the Bug-Fix Process and the T1 row; `grep -n "pub fn new" packages/tracker-core/src/databases/driver/mysql/mod.rs` shows the URL-only constructor.
- Resolution reference: docs(issues): [#3121] make the T1 test red on develop through today's constructor
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760924660

### F12 - The UDP client of the evidence is not in the issue folder

- PR number: 3123
- Source review ID: 6139923653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760795197
- Concern: `udp.py`, which produced R1, R5, R7 and R8, was outside the repository, so the UDP rows and the like-for-like recheck could not be rerun, and the spec named no owner for its removal.
- Solution: The script is in the issue folder as `evidence/udp.py` (as it ran, plus one `cspell:ignore` comment line), the evidence file links it, and the Disposable Verification Scripts section names the implementer as owner of its removal at archive.
- Current-tree verification: `ls docs/issues/open/3121-db-unreachable-request-wait/evidence/` lists `udp.py`; `grep -n "owns its removal" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the sentence.
- Resolution reference: docs(issues): [#3121] keep the UDP client in the issue folder and name its owner
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760925140

### F13 - The ADR's second option is quoted with words it does not use

- PR number: 3123
- Source review ID: 6139923653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760795204
- Concern: The spec quoted the ADR's second option as "database not available"; the ADR says "could not read the database".
- Solution: The quotation is the ADR's own words.
- Current-tree verification: `grep -n "could not read the database" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md` finds both.
- Resolution reference: docs(issues): [#3121] quote the second ADR option as the ADR words it
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760925864

### F14 - 116 error lines against 114 error replies are not reconciled

- PR number: 3123
- Source review ID: 6139923653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760795211
- Concern: The evidence counted 116 `response error` lines against 114 error replies for the flood without saying where the two extra lines came from.
- Solution: The evidence says the 116 are the 114 of the flood plus the two of R1 on the same tracker run; the per-minute counts of the tracker log (18:01 one, 18:02 one, 18:03 114) were checked.
- Current-tree verification: `grep -n "the 114 of the flood" docs/issues/open/3121-db-unreachable-request-wait/manual-verification-evidence.md` finds the sentence.
- Resolution reference: docs(issues): [#3121] explain the 116 error lines of the flood evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760926359

### F15 - The newtype rule for the new key is not named

- PR number: 3123
- Source review ID: 6139923653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760795219
- Concern: The key rejects `0`, so the configuration package's rule to use typed newtypes for constrained fields applies, and the spec did not say so.
- Solution: Design point 1 and the T2 row name the newtype, the AGENTS.md rule and ADR 20260721100000.
- Current-tree verification: `grep -n "newtype" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the design sentence and the T2 row.
- Resolution reference: docs(issues): [#3121] require a typed newtype for the new configuration key
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760926950

### F16 - The Solution of F1 describes the replaced one bounded retry

- PR number: 3123
- Source review ID: 6139923653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760795222
- Concern: The F1 Solution said the wait is kept through one bounded retry, which F6 replaced with repeated attempts until a 30 second deadline.
- Solution: The F1 Solution describes the repeated attempts and says the first version was corrected by F6.
- Current-tree verification: `grep -n "corrected by F6" docs/pr-reviews/pr-3123-review/PR-REVIEW.md` finds the sentence.
- Resolution reference: docs(pr-reviews): [#3121] correct the retry wording in the F1 solution
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760927453

### F17 - The severities of F8 and F9 come from prose

- PR number: 3123
- Source review ID: 6139923653
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760795226
- Concern: The rows of F8 and F9 come from answers that carry no severity marker, so `process-pr-review` asks for `(inferred)`.
- Solution: Both severities are `Minor (inferred)`.
- Current-tree verification: `grep -n "Minor (inferred)" docs/pr-reviews/pr-3123-review/PR-REVIEW.md` finds the two rows.
- Resolution reference: docs(pr-reviews): [#3121] mark the severities of F8 and F9 as inferred
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4760927912

### F18 - The Processing Log cites a branch commit by id

- PR number: 3123
- Source review ID: 6140332313
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4761134654
- Concern: The log entry named the head of the earlier round by its commit id, which a rebase orphans and which the record's own Completion Rules and the commit-id check of `open-pull-request` keep out of durable records.
- Solution: The entry names the head by the `ACK` comment 7325344447 for it; the commit-id check over the files of the branch prints no id.
- Current-tree verification: `git diff -z --name-only --diff-filter=d <develop>...HEAD | xargs -0 -r grep -IohE '\b[0-9a-f]{7,40}\b'` followed by the check of `open-pull-request` prints nothing at this head.
- Resolution reference: docs(pr-reviews): [#3121] name the earlier head by its ACK comment, not by commit id
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4761209502

### F19 - M9 does not say which client sends the completed event

- PR number: 3123
- Source review ID: 6140332313
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4761134679
- Concern: `evidence/udp.py` draws a new peer id on every run, and the registry counts a completion only for a peer it already knows, so M9 run with it would show no count change and read as the lost write AC9 guards against.
- Solution: The M9 row says the started and the completed announce share one peer id, and the notes under the scenario table say to send them through the HTTP helper of R2 and explain why.
- Current-tree verification: `grep -n "one peer id" docs/issues/open/3121-db-unreachable-request-wait/ISSUE.md` finds the M9 row and the note.
- Resolution reference: docs(issues): [#3121] say that M9 sends its two announces with one peer id
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3123#discussion_r4761210000

## Processing Log

- 2026-12-01 19:52 UTC - Review 6138890333 (`claude[bot]`) arrived; it has no finding (automated review is disabled for a pull request from a fork).
- 2026-12-01 19:57 UTC - CodeRabbit's review 6138975272 arrived with F1 to F5, each on an inline thread.
- 2026-12-01 20:07 UTC - Pushed the five fix commits, then replied on the five threads before this record existed; this record is a late start, created after the replies.
- 2026-12-01 20:08 UTC - CodeRabbit had resolved the threads of F3, F4 and F5; resolved the threads of F1 and F2.
- 2026-12-01 20:08 UTC - Created this record with F1 to F5.
- 2026-12-01 20:11 UTC - josecelano commented `ACK` on the head of the first round; the audit commit pushed after it makes that `ACK` stale (see the Merge Readiness section of `merge-pull-request`).
- 2026-12-01 20:12 UTC - CodeRabbit's review 6139248935 arrived with F6 and F7, each on an inline thread.
- 2026-12-01 20:19 UTC - Pushed the two fix commits, replied on both threads and resolved them (the thread of F7 was already resolved by CodeRabbit); added F6 and F7 to this record.
- 2026-12-01 20:20 UTC - CodeRabbit answered the replies on the threads of F5, F2, F4, F7 and F1 in its reviews 6139337522, 6139358190, 6139383250, 6139399580 and 6139400973. Its answers on the threads of F5, F2 and F4 (comments 4760377208, 4760392564 and 4760411548) contain no new request: they say it does not mark the finding addressed (F5: it could not run the audit validator, which exited 0 here; F2: the query stays unbounded, as the reply says) and repeat what AC2 and AC3 guarantee. No row and no reply, to avoid a reply loop with the bot. Its answers on the threads of F7 and F1 (comments 4760423013 and 4760424001) each ask for one more change and became F8 and F9.
- 2026-12-01 20:27 UTC - Pushed the two fix commits for F8 and F9 and replied on their threads; the threads were already resolved.
- 2026-12-01 20:30 UTC - CodeRabbit's review 6139566813 (comment 4760540104) on the thread of F1 contains no new request: it says it could not run the audit validator and takes no resolution action; the validator exits 0 here and the thread is already resolved. No row and no reply.
- 2026-12-01 20:50 UTC - da2ce7's review 6139923653 arrived with F10 to F17, each on an inline thread, and the `ACK` comment 7325344447 for the head of that time; the pushes that follow make that `ACK` stale. The review is `APPROVED` and says none of the findings blocks; all are addressed as for any listed reviewer.
- 2026-12-01 21:01 UTC - Pushed the eight fix commits for F10 to F17, replied on the eight threads and resolved them; added F10 to F17 to this record.
- 2026-12-01 21:18 UTC - da2ce7's review 6140332313 (`APPROVED`) arrived with F18 and F19, each on an inline thread, and an `ACK` comment for the head of the fourth round; it says none of the findings blocks.
- 2026-12-01 21:25 UTC - Pushed the two fix commits for F18 and F19, replied on both threads and resolved them; added F18 and F19 to this record.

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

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

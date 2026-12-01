# PR #3104 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3104.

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

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3104-f1 | da2ce7 | Minor | documentation | ORIGINAL | FOLLOW_UP | OPEN |
| F2 | review-finding:pr-3104-f2 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3104-f3 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The MySQL follow-up's spec does not plan the call that the MySQL comment promises

- PR number: 3104
- Source review ID: 6130374522
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3104#discussion_r4753441796
- Concern: The comment in `run_mysql_driver_tests` and the doc comment of `run_maximum_key_expiry_test` say that issue #3093 widens the column and adds the call, but the spec of #3093 on `develop` plans only the migration and its own tests. If #3093 is implemented as specified, MySQL never runs the maximum-expiry test and no record owns the promise.
- Solution: No change on this branch. The spec of #3093 is not this issue's file and the fix PR of #3093 (3106) is open on it, so editing it here would give the file two writers. The requirement is now recorded where #3093 is worked on: a comment on issue #3093 (https://github.com/torrust/torrust-tracker/issues/3093#issuecomment-7309898125) states the call to add, the comment to remove, the task and acceptance criterion the spec needs, and what happens in each merge order. The maintainer was told in the session report.
- Current-tree verification: `gh pr diff 3106 | grep run_maximum_key_expiry_test` printed nothing (the open fix of #3093 does not add the call yet); `grep -n run_maximum_key_expiry_test packages/tracker-core/src/databases/driver/*/mod.rs` shows the call in the SQLite and PostgreSQL driver tests and only the comment in the MySQL one.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3104#discussion_r4753537541
- Follow-up PR URL: https://github.com/torrust/torrust-tracker/pull/3106
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3104#discussion_r4753537541

### F2 - The doc comment of run_maximum_key_expiry_test ends in a fragment

- PR number: 3104
- Source review ID: 6130374522
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3104#discussion_r4753441813
- Concern: The last clause, "the drivers that can call it after [`run_tests`]", has no main verb.
- Solution: Took the suggested wording: "... (issue #3093), so each driver that can hold the maximum calls it after [`run_tests`]."
- Current-tree verification: Read the doc comment in `packages/tracker-core/src/databases/driver/mod.rs`; the pre-commit checks passed on the commit.
- Resolution reference: docs(tracker-core): [#3055] finish the sentence that says which drivers run the maximum-expiry test
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3104#discussion_r4753537999

### F3 - One new unit test name lacks the it_should_ prefix

- PR number: 3104
- Source review ID: 6130374522
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3104#discussion_r4753441816
- Concern: `the_maximum_key_expiry_should_be_the_last_second_that_has_a_calendar_date` is the only new unit test without the prefix that the `write-unit-test` skill asks for; the AC1 row of `ISSUE.md` and `test-design-review.md` name it.
- Solution: Renamed it to `it_should_pin_the_maximum_key_expiry_to_the_last_second_that_has_a_calendar_date`, the suggested name, in the test, the AC1 row, the test-design review and the mutation table of the evidence file. The evidence file says which name the recorded mutation runs used.
- Current-tree verification: `grep -rn the_maximum_key_expiry_should_be packages docs/issues/open/3055-key-expiry-beyond-domain-maximum` finds only the sentence of the evidence file that states the old name; `cargo test -p torrust-tracker-core --lib it_should_pin_the_maximum` ran 1 test, passed.
- Resolution reference: test(tracker-core): [#3055] give the test of the maximum key expiry constant the it_should_ prefix
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3104#discussion_r4753538501

## Processing Log

- 2026-12-01 11:37 UTC - Started audit for da2ce7 review 6130374522 (APPROVED, submitted 2026-12-01T11:32:47Z at the head commit `docs(issues): [#3055] record the recheck on a real tracker and the test-design review`). Its body lists three findings, each with an inline thread (F1 to F3); the body has no other actionable assertion. Other entries on the pull request need no reply or fix: the `claude[bot]` review 6128890442 (automated review is disabled for fork pull requests) and the `coderabbitai[bot]` comment 7307458098 (review limit reached, no review made).
- 2026-12-01 11:37 UTC - F2 and F3 fixed in one commit each; F1 recorded as a comment on issue #3093 (created 2026-12-01, URL in the F1 entry). No reply is posted and no thread is resolved yet: the replies follow the push of these commits, and a later commit records their URLs and the thread states.
- 2026-12-01 11:41 UTC - The three fix and audit commits were pushed (`git ls-remote` equal to the local head; the audit commit's committer time is 2026-12-01T11:38:03Z). Replies posted after the push (GitHub `created_at`): F1 at 11:41:46Z, F2 at 11:41:48Z, F3 at 11:41:51Z. The threads of F2 and F3 were then resolved (`isResolved: true` from the mutation). The thread of F1 stays open: its follow-up belongs to issue #3093 and is not done.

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

---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3368 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3368.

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
- Read `isResolved` first: a resolved thread is never `OPEN`. GitHub also returns
  `viewerCanResolve=false` for a thread that is already resolved, so consult `viewerCanResolve` only
  while `isResolved` is `false`.
- When the current identity cannot resolve an unresolved thread (`isResolved` and `viewerCanResolve`
  are both `false`), keep the disposition established from the current tree and record
  `Thread state=OPEN`. The reviewer or PR author resolves it; permission says nothing about whether
  the concern was fixed.

## Findings

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3368-f1 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3368-f2 | greptile-apps[bot] | Minor (inferred) | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3368-f3 | da2ce7 | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3368-f4 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3368-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3368-f6 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3368-f7 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3368-f8 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F9 | review-finding:pr-3368-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - An interrupted V1 run leaves the lock helper and its marker behind

- PR number: 3368
- Source review ID: 6508074414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5055288486
- Concern: The exit trap of `v1-sqlite.sh` stops the tracker but not the process that locks SQLite. After an interrupted run a stale `unlock.held` makes the next run skip the wait for the lock.
- Solution: Valid. The trap also stops the helper and removes both marker files, the script removes old markers when it starts, and it stops with an error when the lock is not taken within about 5 seconds.
- Current-tree verification: Ran `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/evidence/v1-sqlite.sh` with an `unlock.held` file already in the run directory: it printed "lock held" and the removal of case B ended with `408`, as before. A run stopped after 4 seconds, during case B, left no marker file, and `pgrep` found no process of that run. The path that stops the script when the lock is not taken was not run.
- Resolution reference: docs(issues): [#3364] clean up the SQLite lock helper of the reproduction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5055323489

### F2 - V2 does not check that the row lock is held

- PR number: 3368
- Source review ID: 6508074414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5055288490
- Concern: `v2-database-servers.sh` waits 1.5 seconds and then sends the removal. On a busy machine the removal can arrive before the lock, succeed, and make an unchanged tracker look fixed.
- Solution: Valid. The script asks for the same row with `FOR UPDATE NOWAIT` from another session and goes on only after a lock error. It stops when it gets none, or when the lock session fails. The evidence holds the output of the new runs.
- Current-tree verification: Ran `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/evidence/v2-database-servers.sh` for both databases: each printed "lock held" before the removal, which ended with `408`; the row was gone afterwards and the key still worked. The path that stops the script was not run.
- Resolution reference: docs(issues): [#3364] confirm the row lock before the removal in the reproduction
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5055323608

### F3 - After the decided fix, repeating the removal of case C never succeeds

- PR number: 3368
- Source review ID: 6514337892
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5060444804
- Concern: With Q1 (a) and Q2 (a), the first removal of case C ends with `408`, the key leaves memory and the database deletes the row. A repeated removal finds the key in neither place and answers `500` every time. The Goal and AC3 say the removal can be repeated until it succeeds, which cannot hold together with AC4 and the Out of Scope line. Nothing in the specification names this.
- Solution: Valid. The maintainer chose the first of the two offered answers on 2026-12-28, in the session that processed this review, with the words "Keep 500"; the specification records it as Q4, with `404` as the candidate for version 2 of the REST API (issue #144). The Goal and AC3 no longer promise that a repeat succeeds, the cost of Q1 names the case, a fourth planned test and M2 expect the `500` of the repeat, T4 and the risks tell operators what it means, and the fix adds a log line for a key found in neither place.
- Current-tree verification: Read `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md`: the Goal, the Out of Scope line, the section "Q4", the Q1 row, case 4 of "Regression Test Strategy", T2, T4, AC3, AC4, M2 and the second risk agree on `500` for a repeated removal. `grep -n "until it succeeds" docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md` prints nothing.
- Resolution reference: docs(issues): [#3364] keep the 500 of a repeated removal and record 404 for API v2
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5072677234

### F4 - The reload gap is wider than "between the two removals"

- PR number: 3368
- Source review ID: 6514337892
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5060444809
- Concern: Two more orders end with the key accepted and no row: a reload that read the rows before the removal and replaces the keys after it, and a reload after a `408` while the delete still waits. An overlapping upload of the same key can end the same way. T3 decides on the gap, so the orders should be named.
- Solution: Valid. "Design and Ownership Review" names four orders (the original one, the two of the review and the upload), and T3 closes each with a test or records it as accepted.
- Current-tree verification: Read the "Concurrent reload or upload" item and the T3 row of `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md`. Read `load_peer_keys_from_database` and `add_expiring_peer_key` in `packages/tracker-core/src/authentication/handler.rs`: the reload awaits the rows and then calls `reset_with`, and the upload calls `db_key_repository.add` before `in_memory_key_repository.insert`.
- Resolution reference: docs(issues): [#3364] address the minor findings of the review of PR 3368
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5072677505

### F5 - AC1 leaves out the later reload that Q1 accepts

- PR number: 3368
- Source review ID: 6514337892
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5060444811
- Concern: Q1 (a) accepts that a key whose delete failed returns at the next reload or restart, but AC1 makes an exception only for a reload at the same time, so a correct implementation fails it. The Goal is as absolute.
- Solution: Valid. AC1 holds "until the keys are loaded again from a database that still has its row". The Goal now says that the key is refused after the first request and points to Q4; the return of a key after a failed delete stays in the cost of Q1 and in the risks.
- Current-tree verification: Read AC1, the Goal and the first risk of `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md`.
- Resolution reference: docs(issues): [#3364] address the minor findings of the review of PR 3368
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5072677666

### F6 - The first planned test does not check the answer that Q2 decides

- PR number: 3368
- Source review ID: 6514337892
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5060444813
- Concern: Case 1 expects only that the key leaves memory, so an implementation that still returns `DeleteFailed` passes the planned tests and fails AC2. A case for a key in neither place, which expects the error, would hold the other side. Two facts about the mock and `InMemoryKeyRepository::remove` help whoever writes the tests.
- Solution: Valid. Case 1 also expects `Ok`, and the two facts are in the section. The case for a key in neither place is case 4; it was added with the decision of F3, because it expects the answer that decision keeps.
- Current-tree verification: Read "Regression Test Strategy" of `docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md`. Read the mock of `it_should_keep_the_key_in_memory_when_removing_it_from_the_database_fails` (it uses `error_code: 1`) and `InMemoryKeyRepository::remove` in `packages/tracker-core/src/authentication/key/repository/in_memory.rs` (it returns nothing).
- Resolution reference: docs(issues): [#3364] address the minor findings of the review of PR 3368
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#discussion_r5072677875

### F7 - `related-pr` is `null`

- PR number: 3368
- Source review ID: 6514337892
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#pullrequestreview-6514337892
- Concern: The frontmatter of the specification has `related-pr: null`, although the progress log names this pull request.
- Solution: Valid. The field is `related-pr: 3368`.
- Current-tree verification: `grep -n "^related-pr" docs/issues/open/3364-key-removal-leaves-the-key-in-memory/ISSUE.md` prints `11:related-pr: 3368`.
- Resolution reference: docs(issues): [#3364] address the minor findings of the review of PR 3368
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#issuecomment-8146798745

### F8 - An expiring key is also refused once it expires

- PR number: 3368
- Source review ID: 6514337892
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#pullrequestreview-6514337892
- Concern: The specification says that only a reload or a restart makes the tracker refuse the key. A key with an expiry is also refused once it expires, when expiry is checked.
- Solution: Valid. The sentence is added, and it names the condition: the key is refused once it expires unless the configuration sets `check_keys_expiration` to `false`.
- Current-tree verification: Read `verify_auth_key` in `packages/tracker-core/src/authentication/service.rs`: it calls `verify_key_expiration` when `check_keys_expiration` is `true` and when there is no private-mode section, and skips it only when the option is `false`.
- Resolution reference: docs(issues): [#3364] name the option that turns off the expiry check
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#issuecomment-8146798745

### F9 - The description counts one dictionary word, the change adds two

- PR number: 3368
- Source review ID: 6514337892
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3368#pullrequestreview-6514337892
- Concern: The pull request description says "one word" for `project-words.txt`; the change adds two.
- Solution: Valid. The description says "two words (`NOWAIT`, `psql`)". The fix is an edit of the description, so no commit carries it.
- Current-tree verification: `git diff bd8aebd13 -- project-words.txt` adds `NOWAIT` and `psql`.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3368#issuecomment-8146798745
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3368#issuecomment-8146798745

## Processing Log

- 2026-12-25 13:32 UTC - Started audit. Review 6508074414 by `greptile-apps[bot]` holds two inline findings, F1 and F2; its summary (comment 8067519444) repeats them. The CodeRabbit comment 8067475832 says that its review limit is reached, and review 6508054045 of `claude[bot]` is an automatic notice, so neither has a row.
- 2026-12-25 13:38 UTC - The fixes are pushed. Replied on the threads of F1 and F2 and resolved both.
- 2026-12-28 10:02 UTC - Review 6514337892 by `da2ce7` (`CHANGES_REQUESTED`) holds four inline findings, F3 to F6, and three nits in its body, F7 to F9. Every claim was checked against the code and is correct. F3 needed a decision; the maintainer gave it on 2026-12-28 and the specification records it as Q4. Nothing is replied to yet.
- 2026-12-28 10:10 UTC - The fixes are pushed. Replied on the threads of F3 to F6 and resolved the four. F7 to F9 come from the review body and are answered together in comment 8146798745; the description of the pull request now counts two dictionary words (F9). The review of `da2ce7` stays `CHANGES_REQUESTED` until a new review.
- 2026-12-28 17:27 UTC - The maintainer (josecelano) dismissed review 6514337892 at 17:26 UTC, with a message saying that all seven findings are fixed and that he decided the blocking one (Q4 of the specification). `da2ce7` did not review again. The review no longer blocks the pull request; the rows F3 to F9 do not change.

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

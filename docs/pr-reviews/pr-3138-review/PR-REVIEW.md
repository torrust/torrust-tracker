---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3138 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3138>.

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

Round 1 covers review 6155076551 (coderabbitai[bot], COMMENTED) of the head `docs(issues): [#2392] sync the EPIC with the completion of order 10 (#2925)`, with two inline Minor findings, F1 and F2. CodeRabbit's summary comment and the Claude bot review (a fork notice) are not findings.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | ------------ | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3138-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3138-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - AC2 counted the guarded factory among the database-free configurations

- PR number: 3138
- Source review ID: 6155076551
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3138#discussion_r4772914786
- Concern: AC2 said the `ephemeral*()` configurations set no database, but `ephemeral_with_sqlite_database()` is one of them and gives a persistence test its database, so the ticked criterion included a configuration that must not satisfy it.
- Solution: AC2 now says the configurations set no database except the guard-owned `ephemeral_with_sqlite_database()`, which exists to give a persistence test its database.
- Current-tree verification: `grep -c 'except the guard-owned' docs/issues/closed/2925-2392-migrate-tests-to-guarded-sqlite-database/ISSUE.md` prints 1.
- Resolution reference: `docs(issues): [#2392] name the guarded factory in AC2 and record the accepted T2 pattern`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3138#discussion_r4773508130

### F2 - Order 10 was DONE while the T2 pattern review was unrecorded

- PR number: 3138
- Source review ID: 6155076551
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3138#discussion_r4772914799
- Concern: PR 3082 was merged with the design review of its pattern pending and T3 to T5 reused the pattern, but no entry recorded the review as complete, so order 10 should not be DONE.
- Solution: The maintainer answered "Record as accepted" for the T2 pattern in the coordinator session. The EPIC (row 10 and a new Progress Log entry) and the #2925 spec (a new Progress Log entry) record the acceptance; order 10 stays DONE.
- Current-tree verification: `grep -c 'accepted the T2 migration pattern' docs/issues/open/2392-test-isolation/EPIC.md` prints 2.
- Resolution reference: `docs(issues): [#2392] name the guarded factory in AC2 and record the accepted T2 pattern`
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3138#discussion_r4773508406

## Processing Log

- 2026-12-02 17:39 UTC - Started audit. Round 1: coderabbitai[bot] review 6155076551 (COMMENTED) with two Minor findings, F1 and F2, both valid. Pushed the fix (`docs(issues): [#2392] name the guarded factory in AC2 and record the accepted T2 pattern`) and replied to both threads. Entries are appended, never rewritten.
- 2026-12-02 17:39 UTC - The validator on the worktree record printed `{"status": "ok", "rows": 2, "log_entries": 1, "failures": 0}`. Resolved both round 1 threads, selecting only unresolved threads whose last comment is a `josecelano-bot` reply; a GraphQL refresh found no unresolved thread, and the newest review by a reviewer in the review list was 6155076551. Committed these entries.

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

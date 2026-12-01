# PR #3117 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3117.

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

Reviews processed: da2ce7 6137579414 (CHANGES_REQUESTED; F1 to F5, all inline). CodeRabbit's summary comment contains no finding and has no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3117-f1 | da2ce7 | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3117-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3117-f3 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3117-f4 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3117-f5 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Two doc comments in configuration.rs contradict the new default

- PR number: 3117
- Source review ID: 6137579414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759029036
- Concern: The `# Panics` section of `ephemeral()` and the doc of `ephemeral_with_sqlite_database()` still described a database file in the system temp directory.
- Solution: Removed the `# Panics` section and changed the doc to "[`ephemeral`] sets no database.".
- Current-tree verification: Read `ephemeral()` and the doc of `ephemeral_with_sqlite_database()` in `packages/test-helpers/src/configuration.rs`; neither mentions a temp file.
- Resolution reference: docs(test-helpers): [#2925] state that ephemeral sets no database and align the spec and evidence with the review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759286681

### F2 - T3 status row contradicts the log and the T4 row

- PR number: 3117
- Source review ID: 6137579414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759029047
- Concern: The T3 row read `IN_PROGRESS` while the log said every package of T3 is migrated and T4 was `DONE`.
- Solution: Set the T3 row to `DONE`.
- Current-tree verification: Read the task table of the spec: T3, T4 `DONE`, T5 `TODO`.
- Resolution reference: docs(test-helpers): [#2925] state that ephemeral sets no database and align the spec and evidence with the review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759287267

### F3 - #3055 is the issue, the tests came with #3104

- PR number: 3117
- Source review ID: 6137579414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759029065
- Concern: The spec entry, the evidence and the description named #3055 as a pull request.
- Solution: Corrected the evidence and the description; appended a correction entry to the spec progress log and kept the earlier one.
- Current-tree verification: Read the evidence step 1 and the last progress log entry; read the description.
- Resolution reference: docs(test-helpers): [#2925] state that ephemeral sets no database and align the spec and evidence with the review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759287898

### F4 - Evidence names a branch other than the head branch

- PR number: 3117
- Source review ID: 6137579414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759029079
- Concern: The evidence named `ephemeral-defaults-to-no-database`.
- Solution: Named `2925-ephemeral-defaults-to-no-database`.
- Current-tree verification: Read the first paragraph of the "T4 and V2" section.
- Resolution reference: docs(test-helpers): [#2925] state that ephemeral sets no database and align the spec and evidence with the review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759288559

### F5 - Per-package summary reads against the sections above

- PR number: 3117
- Source review ID: 6137579414
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759029091
- Concern: The sentence listed 0 for every package after its pull request and the counts did not add to V1.
- Solution: Rewrote it to give the files left after each package pull request, say they were measured at different `develop` commits and say only this change takes every package to 0.
- Current-tree verification: Read the last paragraph of the "T4 and V2" section.
- Resolution reference: docs(test-helpers): [#2925] state that ephemeral sets no database and align the spec and evidence with the review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3117#discussion_r4759289132

## Processing Log

- 2026-12-01 18:56 UTC - Round 1: da2ce7 review 6137579414 has five inline findings (F1 to F5). The commit `docs(test-helpers): [#2925] state that ephemeral sets no database and align the spec and evidence with the review` was pushed (remote head equal to local HEAD) before the replies (created from 2026-12-01T18:55Z). The description was corrected through the REST API. Thread resolution follows the audit push.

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

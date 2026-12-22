---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3332 Review Audit

Source: pull-request reviews and inline review threads for <https://github.com/torrust/torrust-tracker/pull/3332>.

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
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3332-f1 | da2ce7 | Suggestion | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3332-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3332-f3 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3332-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3332-f5 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3332-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3332-f7 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3332-f8 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3332-f9 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3332-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Say which failures the fixture change does not cover

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278058>
- Concern: The goal promises determinism, but five poller tests have budgets of 2, 3 or 8 seconds and can fail on a loaded machine whatever the fixture does.
- Solution: "Out of Scope" now names the five tests with short budgets as a separate remaining cause, and the goal says that it removes H1 and H3 only. For F4, T14 still compares a unique root from `tempfile` with the current name.
- Current-tree verification: Read the `--timeout-seconds` values in `wait-for-pr-review/tool/tests/cli.rs`: 2, 2, 2, 3 and 8 for the five tests named.
- Resolution reference: `docs(issues): [#2972] align the plan and the scope with the decisions`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022462323>

### F2 - The table has a failure from the day of the F3 report that the text does not mention

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278072>
- Concern: The row of 2026-12-02 17:56 is a test that also checks the identity record, and the F3 paragraph does not say whether it was considered.
- Solution: The paragraph now says that the report was written by 12:38 UTC that day, before that row, and that the report may still have meant another test that checks the record.
- Current-tree verification: Compared the time of the row with the time of the report; the report itself is not in the tree.
- Resolution reference: `docs(issues): [#2972] correct what the recorded failures prove about the causes`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022462749>

### F3 - The recorded outputs support H1 but do not single it out

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278082>
- Concern: `gh_unavailable` also covers a failed wait on a started child, and the exit-code, F2 and F3 rows fit other failures.
- Solution: "Only" is removed, `wait_for` is named, and "Not yet shown" lists what the other rows also fit.
- Current-tree verification: Read `run`, `wait_for` and `unavailable` in `wait-for-pr-review/tool/src/gh.rs`: both paths return `GhUnavailable`.
- Resolution reference: `docs(issues): [#2972] correct what the recorded failures prove about the causes`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022463248>

### F4 - The measurements behind D4 cannot be repeated from the repository

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278096>
- Concern: The probe source, the environment and a classified reproduction outcome are missing, and the probe is not quite what the fixtures do.
- Solution: Added `manual-verification-evidence.md` with the environment, the outcome of each of F1 to F4 and the output, and the probe sources in `evidence/`. The probes were rewritten and run again for this, so the numbers in the specification are the new ones. The probe is described as a simplified version whose rate says nothing about the real tests.
- Current-tree verification: The recorded output comes from running the three files in `evidence/` on 2026-12-22; `rustfmt` then formatted them. F4 is reproduced in the unchanged test binary: 3 of 2,149 rounds failed.
- Resolution reference: `docs(issues): [#2972] add the reproduction evidence and the probe sources`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022463733>

### F5 - Seven tests share the folder name, not ten, and the measured rate does not fit the failures

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278106>
- Concern: Only seven tests create a folder with that name pattern, and the probe rate is far below the rate of the real failures.
- Solution: The count is corrected, H3 rests on the `git` error and on the reproduced failure, and the rate is excluded for choosing the rounds of T12.
- Current-tree verification: Listed the callers of `FixtureRepository::new` (7) and `FixtureDirectory::new` (1) in `clippy-allow-reasons/tests/cli.rs`. Pairs of `git init` in one new folder printed the recorded message for `description` 86 times in 400 pairs; on a leftover repository `git init` exited `0`.
- Resolution reference: `docs(issues): [#2972] correct what the recorded failures prove about the causes`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022464219>

### F6 - The design review is T4, not T5

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278114>
- Concern: D4 names T5 for a design review.
- Solution: The sentence now names T19, the new task for the hook fixture, whose choice it is.
- Current-tree verification: Read the D4 text and the task table.
- Resolution reference: `docs(issues): [#2972] correct the reason and the deadline of decision D5`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022464591>

### F7 - D5 does not follow from the analysis, and its deadline needs a limit

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278127>
- Concern: An early signal is harmless; the risk is a late one after the 10 second lookup bound.
- Solution: D5 gives the reasons the reviewer names and limits the wait to at most 5 seconds. AC9 asks for a wait that ends well below the bound.
- Current-tree verification: Read `lookup_bound` and `report_identity` in `wait-for-pr-review/tool/src/main.rs`: an interrupted lookup returns, any other failure gives a null login and the run continues.
- Resolution reference: `docs(issues): [#2972] correct the reason and the deadline of decision D5`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022465003>

### F8 - The expected output still says three decisions

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278137>
- Concern: The T1 row covers D1 to D5 but says three.
- Solution: The row says five.
- Current-tree verification: Read the T1 row.
- Resolution reference: `docs(issues): [#2972] align the plan and the scope with the decisions`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022465440>

### F9 - The new order and the text kept around it give two plans

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278147>
- Concern: The "not reproduced" paragraph, the commit points and the new order contradict each other, and the diagnostics commit has no task.
- Solution: Once `Text file busy` is seen in any real test, D4 and D5 apply to F1, F2 and F3 whether or not each failed. T18 (diagnostics) and T19 (hook fixture) are added, with commit rows.
- Current-tree verification: Read the plan and the commit points together after the edit.
- Resolution reference: `docs(issues): [#2972] align the plan and the scope with the decisions`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022465808>

### F10 - AC4 now goes further than the decision it cites

- PR number: 3332
- Source review ID: 6466458775
- Reviewer finding ID: N/A
- Source URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022278159>
- Concern: AC4 also covers reproduced failures, which D2 does not, and the text under "Decisions" does not say so.
- Solution: The paragraph under "Decisions" names both additions, and AC4 says that it widens D2.
- Current-tree verification: Read the paragraph and AC4.
- Resolution reference: `docs(issues): [#2972] correct the reason and the deadline of decision D5`
- Follow-up PR URL: N/A
- Reply URL: <https://github.com/torrust/torrust-tracker/pull/3332#discussion_r5022466247>

## Processing Log

- 2026-12-22 19:03 UTC - Triaged review 6466458775 of `da2ce7` (approved, ten inline findings) and committed the fixes locally; drafted this record.
- 2026-12-22 19:05 UTC - Confirmed the four fix commits as the head of the pull request.
- 2026-12-22 19:06 UTC - Replied on the ten threads.
- 2026-12-22 19:06 UTC - Resolved the ten threads.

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

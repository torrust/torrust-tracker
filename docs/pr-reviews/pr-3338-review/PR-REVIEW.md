---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3338 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3338.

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
| F1 | review-finding:pr-3338-f1 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3338-f2 | da2ce7 | Minor | security | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3338-f3 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3338-f4 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3338-f5 | da2ce7 | Suggestion | security | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3338-f6 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3338-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3338-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3338-f9 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3338-f10 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3338-f11 | da2ce7 | Suggestion | testing | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3338-f12 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The job that sends the request does not check the attempt

- PR number: 3338
- Source review ID: 6468100795
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023628327
- Concern: The decision and the request are in two jobs. A person can re-run the run between them, or re-run only the `rerun` job later, and a real failure would then be re-run, against AC2.
- Solution: `decide` passes on the attempt number it judged and `rerun` stops when the current `run_attempt` is different. AC4 and the risk about late changes cover it too.
- Current-tree verification: Read Decision Rules, the job table in Security, AC4 and Risks in the specification: each names the attempt check.
- Resolution reference: docs(issues): [#3337] stop the re-run when the run has a newer attempt
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023755185

### F2 - The text does not say that the token could start a package release

- PR number: 3338
- Source review ID: 6468100795
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023628345
- Concern: `deployment-packages.yaml` has a `workflow_dispatch` trigger and publishes to crates.io, and `actions: write` can start workflows. The approver should see it, with the approval setting of the `deployment` environment.
- Solution: Security names the package release as the largest thing the token could start, with the settings of the environment, and the planned ADR has to record it.
- Current-tree verification: Read the trigger and the `environment: deployment` line of `deployment-packages.yaml`. The environments API returned one protection rule for `deployment`, a branch policy with the pattern `releases/**/*`, and no required reviewer. Starting the workflow was not tested.
- Resolution reference: docs(issues): [#3337] say that the write token could start a package release
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023755728

### F3 - Four weaker versions of the rules would pass every test case

- PR number: 3338
- Source review ID: 6468100795
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023628351
- Concern: No case catches a tool that ignores the runner name, never re-runs `push` runs, looks only at the previous attempt for the limit, or accepts a failed run in which every listed job succeeded.
- Solution: Added one case for each. Rule 2 now also says that at least one job did not succeed.
- Current-tree verification: Read the table in Regression Test Strategy: it has the four new rows. AC6 requires a test for every row.
- Resolution reference: docs(issues): [#3337] add four decision test cases that weaker rules would pass
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023756203

### F4 - The re-run can be enabled before a real failure was refused

- PR number: 3338
- Source review ID: 6468100795
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023628367
- Concern: A superseded run satisfies the one correct "no re-run" decision that T6 asks for, and a real failure is unlikely to appear by itself in the report-only period.
- Solution: M3 has to be done before the pull request that enables the re-run.
- Current-tree verification: Read T6, the T6 commit point and the M3 row: each states the order.
- Resolution reference: docs(issues): [#3337] keep the report-only version read-only and require M3 before enabling
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023756705

### F5 - The report-only version has a write permission that it does not use

- PR number: 3338
- Source review ID: 6468100795
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023628384
- Concern: T4 gave the workflow the permissions of Security, `actions: write` included, although it sends no request yet.
- Solution: T4 adds only the `decide` job. The `rerun` job and `actions: write` arrive together in T6.
- Current-tree verification: Read T4, T6 and the T6 commit point.
- Resolution reference: docs(issues): [#3337] keep the report-only version read-only and require M3 before enabling
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023757177

### F6 - "No jobs" does not say which attempt it means

- PR number: 3338
- Source review ID: 6468100795
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023628397
- Concern: The first attempt of a fork is the approval gate and has no jobs, so the rule could be read as refusing every fork pull request.
- Solution: The rule and the test case say "in the last attempt", and the rule explains the attempt without jobs.
- Current-tree verification: Read the end of Decision Rules and the test table.
- Resolution reference: docs(issues): [#3337] say that no jobs refers to the last attempt
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023757632

### F7 - The `push` figures cannot be traced

- PR number: 3338
- Source review ID: 6468100795
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023628407
- Concern: The evidence of #3202 had no query for `push` runs and no list of the 15 failed ones, and the 16 % covered pull requests only while the 17 % covered both events.
- Solution: Added the query and a table of the 15 runs, and split the rate by event: 16 % in pull requests, 22.5 % in `push` runs, 19 % together, against 17 % in the baseline.
- Current-tree verification: Repeated the query and read the jobs and annotations again: 40 runs, 15 failed, 80 macOS jobs, 18 not successful, each with the "not acquired" annotation, and no other job failed.
- Resolution reference: docs(issues): [#3202] list the failed push runs and split the failure rate by event
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023758080

### F8 - T0 is still open when the issue ends

- PR number: 3338
- Source review ID: 6468100795
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023628417
- Concern: T0 of #3202 was `TODO` and not mentioned, the new specification did not take it over, and the completion review was not assessed.
- Solution: T0 moved to T9 of #3337, and the risk about re-runs names it. The progress log of #3202 says that the completion review is settled in the pull request that archives the folder.
- Current-tree verification: Read T0 and the progress log of #3202, and T9 and Risks of #3337.
- Resolution reference: docs(issues): [#3202] move the organization limit check to issue #3337
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5023758484

### F9 - A tool that overlooks a job stopped on its runner passes every case

- PR number: 3338
- Source review ID: 6468587229
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5024030307
- Concern: Only one case mixes a job that was not acquired with a real failure, and there the other job failed in a step. A job that hangs until the time limit ends `cancelled`, and no case covers it. A pull request that is not found has no case either.
- Solution: Added both cases. Each expects no re-run.
- Current-tree verification: Read the table in Regression Test Strategy: it has both rows.
- Resolution reference: docs(issues): [#3337] add cases for a job stopped on its runner and a missing pull request
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5024106740

### F10 - "Such a job" in rule 3 has two readings

- PR number: 3338
- Source review ID: 6468587229
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5024030313
- Concern: Since rule 2 changed, rule 3 could refuse the re-run when an earlier attempt failed for any reason, and no case separates the two readings.
- Solution: Rule 3 says "a job that was not acquired". Added the two suggested cases.
- Current-tree verification: Read rule 3 and the two new rows: a real failure first allows the re-run, and a real failure together with a job not acquired does not.
- Resolution reference: docs(issues): [#3337] say that rule 3 counts only jobs that were not acquired
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5024107101

### F11 - The attempt check has no test

- PR number: 3338
- Source review ID: 6468587229
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5024030328
- Concern: The check is in the `rerun` job, which does not use the tool, so no unit test reaches it, and M1 to M4 do not mention it.
- Solution: Added the scenario M5: re-run only the `rerun` job by hand after an automatic re-run. It is now evidence for AC4.
- Current-tree verification: Read the M5 row and the AC4 row in Acceptance Verification.
- Resolution reference: docs(issues): [#3337] add a manual scenario for the attempt check
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5024107388

### F12 - No acceptance criterion records that the refused failure comes first

- PR number: 3338
- Source review ID: 6468587229
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5024030342
- Concern: The order is in T6, the commit points and M3, but the criteria are read at the end, and AC2 passes in either order.
- Solution: AC2 also requires that M3 was recorded before the `rerun` job was added.
- Current-tree verification: Read AC2.
- Resolution reference: docs(issues): [#3337] record in AC2 that the refused failure comes first
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3338#discussion_r5024107747

## Processing Log

- 2026-12-22 20:52 UTC - Pushed the fixes of F1 to F8.
- 2026-12-22 20:52 UTC - Started audit, after the push of the fixes and before the first reply. Review
  6468100795 by `da2ce7` (approved) holds eight findings, F1 to F8.
- 2026-12-22 20:52 UTC - Replied on the eight threads.
- 2026-12-22 20:53 UTC - Resolved the eight threads. Comment 7966942616 by `da2ce7` concerns an existing
  workflow and says that it is not about this pull request, so it has no row. It is left to the
  maintainer.
- 2026-12-22 21:23 UTC - Second round: review 6468587229 by `da2ce7` (approved) holds four findings, F9 to F12.
  Pushed the fixes.
- 2026-12-22 21:23 UTC - Replied on the four threads.
- 2026-12-22 21:23 UTC - Resolved the four threads.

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

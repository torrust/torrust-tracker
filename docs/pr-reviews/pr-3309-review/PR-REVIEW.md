---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3309 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3309.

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

All rows come from CodeRabbit (`coderabbitai[bot]`) inline threads of review 6361044882 (round 1) review 6361139913 (round 2) and review 6361373677 (round 3) and review 6361424971 (round 4) and review 6361632042 (round 5).

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3309-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3309-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3309-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3309-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3309-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3309-f6 | coderabbitai[bot] | Minor | correctness | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F7 | review-finding:pr-3309-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Reconcile the acceptance and manual-verification statuses

- PR number: 3309
- Source review ID: 6361044882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937532374
- Concern: ISSUE.md ticked the acceptance re-review in the criteria list while the workflow checkpoint stayed unchecked, the acceptance table still said TODO for AC1 to AC3, and M3 cited V3 (the red proof) instead of V4 (the after-fix results).
- Solution: Unticked the acceptance re-review criterion (no reviewer has re-reviewed yet), set AC1 to AC3 to DONE in the acceptance table with their evidence, set M2 to DONE (V2) and M3 to DONE citing V4.
- Current-tree verification: Read the Acceptance Criteria list, the Manual Verification Scenarios table and the Acceptance Verification table of ISSUE.md; the two representations agree and M3 cites V4.
- Resolution reference: docs(issues): [#3303] reconcile the acceptance and manual-verification statuses
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937579535

### F2 - Do not cite a branch commit id

- PR number: 3309
- Source review ID: 6361139913
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937613237
- Concern: The audit record cited a PR branch commit id as the reviewed head; a rebase can invalidate that id.
- Solution: Removed the commit id; the record names the review round only.
- Current-tree verification: the commit-id check of the `open-pull-request` skill (every hex token of the PR's changed files tested against `torrust/develop`) reports no PR-branch commit id.
- Resolution reference: docs(pr-reviews): [#3303] align the audit record of PR 3309 with the current template
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937653924

### F3 - Read isResolved before viewerCanResolve

- PR number: 3309
- Source review ID: 6361139913
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937613246
- Concern: The Status Values and Completion Rules text copied from an older audit recorded `OPEN` whenever `viewerCanResolve` is false, although GitHub also returns false for resolved threads.
- Solution: Replaced both static sections with the current text of `docs/templates/PR-REVIEW-TEMPLATE.md`, which reads `isResolved` first and records `OPEN` only for an unresolved thread the identity cannot resolve.
- Current-tree verification: Compared the Status Values and Completion Rules sections with the template; they match.
- Resolution reference: docs(pr-reviews): [#3303] align the audit record of PR 3309 with the current template
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937654301

### F4 - M2 claims both feature sets, only default features were measured

- PR number: 3309
- Source review ID: 6361373677
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937816513
- Concern: M2 is DONE and names both feature sets, but V2 records only the default-feature run on unfixed code; the all-features run was not repeated.
- Solution: Revised the M2 scope to default features and said that the all-features rate before the fix is the one reported from PR 3289 and was not remeasured. The recorded and the cited results stay distinct.
- Current-tree verification: Read the M2 row of ISSUE.md and the V2 observed text of manual-verification-evidence.md; both say default features only.
- Resolution reference: docs(issues): [#3303] state the real scope of M2 and AC3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937861095

### F5 - AC3 asks for consecutive runs, V4 used parallel loops

- PR number: 3309
- Source review ID: 6361373677
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937816523
- Concern: AC3 required N consecutive runs per feature set; V4 records four parallel loops of 250 runs, not one sequence of 1000.
- Solution: Revised AC3 and M3 to the procedure that was run (at least 1000 runs per feature set as four parallel loops of 250 consecutive runs, with the reason) and made V4 say so. One sequence of 1000 runs takes about an hour per feature set.
- Current-tree verification: Read AC3 and M3 in ISSUE.md and V4 in manual-verification-evidence.md; the criterion matches what was run.
- Resolution reference: docs(issues): [#3303] state the real scope of M2 and AC3
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937861458

### F6 - The implementer must not tick the acceptance criteria

- PR number: 3309
- Source review ID: 6361044882
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937532374
- Concern: In its reply r4937860562 (review 6361424971) on the F1 thread, CodeRabbit notes that AC1 to AC3 stayed checked and DONE although no reviewer verified them; the `implement-task` skill says the implementer does not tick acceptance criteria, the task reviewer does.
- Solution: Unchecked AC1 to AC3 and set them back to TODO in the acceptance table; the Evidence column keeps the evidence for the reviewer. M2 and M3 stay DONE (they are the implementer's manual scenarios).
- Current-tree verification: Read the Acceptance Criteria list and the Acceptance Verification table of ISSUE.md; both show AC1 to AC3 open. Read `.claude/skills/implement-task/SKILL.md` Boundaries.
- Resolution reference: docs(issues): [#3303] leave the acceptance criteria to the reviewer
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937934797

### F7 - Give each parallel loop its own output files

- PR number: 3309
- Source review ID: 6361632042
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4938039471
- Concern: M3 refers to the loop of V2, which writes every run to `run.txt` and copies failures to `fail_$i.txt`; parallel loops in one directory overwrite and mix those files, so a recorded failure may not hold its own output.
- Solution: Rewrote the V2 procedure as a function that takes a loop name and writes only `run_<name>.txt` and `fail_<name>_<i>.txt`, and said how to start parallel loops. The loops actually run already used one output file per loop and run, so the evidence is unaffected.
- Current-tree verification: Read the V2 procedure in manual-verification-evidence.md; every file name carries the loop name.
- Resolution reference: docs(issues): [#3303] give each parallel loop its own output files
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4938085084

## Processing Log

- 2026-12-15 22:06 UTC - Started audit of review 6361044882 (one finding, valid); fix committed locally before the reply.
- 2026-12-15 22:07 UTC - Pushed the fix, replied on the thread and resolved it.
- 2026-12-15 22:11 UTC - Round 2 (review 6361139913): F2 and F3 are valid; fixed in the audit record before replying.
- 2026-12-15 22:14 UTC - Pushed the round-2 fix, replied on both threads and resolved them.
- 2026-12-15 22:17 UTC - Round 3 (review 6361203146): CodeRabbit's reply on the F2 thread is valid, the concern text of F2 still cited the id and its verification line was wrong; corrected F2 in place (no earlier log entry rewritten), then verified with the skill's commit-id check. Replied on the F2 thread: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4937729554
- 2026-12-15 22:29 UTC - Review 6361373677: F4 and F5 are valid (the evidence is accurate, the claims were broader); revised the claims in the spec, not the evidence.
- 2026-12-15 22:32 UTC - Pushed the fix, replied on both threads and resolved them.
- 2026-12-15 22:35 UTC - Review 6361424971: the reply on the F1 thread raises a valid point (F6, re-raise of F1); fixed before replying.
- 2026-12-15 22:38 UTC - Pushed the fix and replied on the F1 thread; the thread was already resolved and stays resolved.
- 2026-12-15 22:49 UTC - Review 6361632042: F7 is valid; fixed before replying.
- 2026-12-15 22:52 UTC - Pushed the fix, replied on the thread and resolved it.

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

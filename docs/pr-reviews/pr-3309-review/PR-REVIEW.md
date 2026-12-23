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

F1 to F7 come from CodeRabbit (`coderabbitai[bot]`) inline threads of reviews 6361044882, 6361139913,
6361373677, 6361424971 and 6361632042. F8 to F16 come from the inline threads of `da2ce7`'s review
6389155226, which requested changes. F17 to F20 come from the inline threads of
`da2ce7`'s approving review 6467341080. F21 to F24 come from the inline threads of
`da2ce7`'s approving review 6475440888, and F25 to F27 from the body of CodeRabbit review
6467650217. F28 comes from the inline thread of Greptile review 6476281430.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3309-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3309-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3309-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3309-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3309-f5 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3309-f6 | coderabbitai[bot] | Minor | correctness | RE_RAISE_OF:F1 | FIXED | RESOLVED |
| F7 | review-finding:pr-3309-f7 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3309-f8 | da2ce7 | Major | testing | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3309-f9 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3309-f10 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3309-f11 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F12 | review-finding:pr-3309-f12 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F13 | review-finding:pr-3309-f13 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3309-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3309-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3309-f16 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3309-f17 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F18 | review-finding:pr-3309-f18 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3309-f19 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3309-f20 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F21 | review-finding:pr-3309-f21 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3309-f22 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3309-f23 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3309-f24 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F25 | review-finding:pr-3309-f25 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | NON_RESOLVABLE |
| F26 | review-finding:pr-3309-f26 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F27 | review-finding:pr-3309-f27 | coderabbitai[bot] | Minor | documentation | ORIGINAL | NO_ACTION | NON_RESOLVABLE |
| F28 | review-finding:pr-3309-f28 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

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

### F8 - Take the lock in every test of the binary that installs a subscriber

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511072
- Concern: The lock covered only the tests of logging.rs. Eleven tests of record.rs and app.rs installed a subscriber without it, and a level reload of a locked test can store its stale maximum after one of them installed its own.
- Solution: Moved the lock to the test-support module `src/bootstrap/logging/test_support.rs` and used it in logging.rs, record.rs and app.rs; reproduced the direction the reviewer described (V5); corrected the out-of-scope and risk text of the spec.
- Current-tree verification: Searched `src/` for `with_default`: the only call is inside the helper. Read V5: misses only without the lock.
- Resolution reference: test(logging): [#3303] take the subscriber lock in every test that installs one
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022640126

### F9 - The recorded maximum of missing records is wrong

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511082
- Concern: The evidence said 54 to 82; the recorded runs reach 86.
- Solution: V3 was rerun on the current code and states its own range, and says the first version's run was 54 to 86. The pull request description is corrected too.
- Current-tree verification: Compared the range in V3 with `evidence/red-proof-without-lock.txt`.
- Resolution reference: docs(issues): [#3303] record the rerun proof and narrow the claims
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022640801

### F10 - The repeated runs do not prove the fix

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511088
- Concern: At the rate measured before the fix, 1000 clean runs happen often without the fix, so the loops cannot show it works.
- Solution: AC3 and V4 now call the loops a weak recheck, with the figures, and name the stress test as the proof.
- Current-tree verification: Read AC3 in ISSUE.md and V4 in the evidence.
- Resolution reference: docs(issues): [#3303] record the rerun proof and narrow the claims
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022641477

### F11 - V3 and V4 do not name the code they ran on

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511096
- Concern: The evidence named only the unmodified develop build; V3 gave no replaced line or commands, and did not say which tests failed.
- Solution: V3 and V4 name the commit by subject, V3 gives the replaced line, the commands and the failed test, and both were rerun on that code.
- Current-tree verification: Read the V3 and V4 sections of the evidence file.
- Resolution reference: docs(issues): [#3303] record the rerun proof and narrow the claims
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022642202

### F12 - The parent EPIC has no row for this issue

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511102
- Concern: The spec says the maintainer made this bug order 14 of EPIC #2392, but the EPIC table ended at order 13 and the GitHub issue has no parent.
- Solution: Added the order-14 row and a progress-log entry to the EPIC. Linking #3303 as a GitHub sub-issue needs the maintainer's account.
- Current-tree verification: Read the Subissues table of `docs/issues/open/2392-test-isolation/EPIC.md`.
- Resolution reference: docs(issues): [#3303] record the rerun proof and narrow the claims
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022642876

### F13 - Two reviews are both called round 3

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511115
- Concern: The findings introduction numbered review 6361373677 as round 3, while the processing log gave that number to review 6361203146.
- Solution: The introduction names the reviews by id only.
- Current-tree verification: Read the introduction of the Findings section.
- Resolution reference: docs(pr-reviews): [#3303] record review 6389155226 of PR 3309
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022643569

### F14 - Two log entries do not follow the append-after-the-event rule

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511128
- Concern: The 22:06 entry is stamped after the commit that adds it, and the 22:17 entry was edited in place after it was pushed.
- Solution: Added a correction entry to the processing log; earlier entries are not rewritten.
- Current-tree verification: Read the last entries of the processing log.
- Resolution reference: docs(pr-reviews): [#3303] record review 6389155226 of PR 3309
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022644246

### F15 - The specification still describes the plan before the change

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511135
- Concern: T4 said N consecutive runs, the design section said written_by owns the lock, and the update times were old.
- Solution: Updated T4, the design section and both `last-updated-utc` fields.
- Current-tree verification: Read those parts of ISSUE.md and the evidence frontmatter.
- Resolution reference: docs(issues): [#3303] record the rerun proof and narrow the claims
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022644958

### F16 - The new test has no Arrange, Act and Assert comments

- PR number: 3309
- Source review ID: 6389155226
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r4960511142
- Concern: The stress test lacked the comments the unit-test checklist asks for.
- Solution: Added the three comments.
- Current-tree verification: Read the stress test in `src/bootstrap/logging.rs`.
- Resolution reference: test(logging): [#3303] take the subscriber lock in every test that installs one
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022645562

### F17 - V1 still explains the race in a way V5 contradicts

- PR number: 3309
- Source review ID: 6467341080
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022994696
- Concern: V1 said no lock covers both steps, and that the maximum cannot be lowered while a subscriber without a level hint exists.
- Solution: V1 now says no exclusive lock, and that the 0 misses in 20000 do not show safety. The pull request description already uses the accurate wording.
- Current-tree verification: Read V1 of the evidence file and the description.
- Resolution reference: docs(issues): [#3303] say which case each proof covers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5023132240

### F18 - The stress test proves one of the two directions

- PR number: 3309
- Source review ID: 6467341080
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022994701
- Concern: The documents named the stress test as the proof of the fix, but it stays green if record.rs or app.rs stops using the helper.
- Solution: The spec (regression test strategy, AC3), V3, V4 and the description say the stress test proves the reload-against-reload case and V5 shows the other one.
- Current-tree verification: Read those sections.
- Resolution reference: docs(issues): [#3303] say which case each proof covers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5023132755

### F19 - One date for runs made on different days

- PR number: 3309
- Source review ID: 6467341080
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022994710
- Concern: The environment section gave 2026-12-15 for every run.
- Solution: Gave the date of each run and said the toolchain and machine were the same and the load was not measured.
- Current-tree verification: Read the environment section of the evidence.
- Resolution reference: docs(issues): [#3303] say which case each proof covers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5023133348

### F20 - The bug-fix process names the old place of the lock

- PR number: 3309
- Source review ID: 6467341080
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5022994723
- Concern: The red-evidence step said the lock is removed from written_by.
- Solution: It names `with_exclusive_subscriber`.
- Current-tree verification: Read the Bug-Fix Process section of ISSUE.md.
- Resolution reference: docs(issues): [#3303] say which case each proof covers
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5023133969

### F21 - The listed dependency versions are no longer those of the lock file

- PR number: 3309
- Source review ID: 6475440888
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5029509504
- Concern: The evidence and the specification call the versions of the runs the versions of `Cargo.lock`, which the rebase moved.
- Solution: Both say the versions are those of the runs, and V3 was repeated with the locked versions.
- Current-tree verification: V3 rerun on 2026-12-23: red in 30 of 30 runs, alone and as the module; record in `evidence/red-proof-without-lock.txt`.
- Resolution reference: docs(issues): [#3303] date the dependency versions and repeat the red proof
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5030121461

### F22 - The record leaves out review 6467650217

- PR number: 3309
- Source review ID: 6475440888
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5029509508
- Concern: The two review-body points of CodeRabbit review 6467650217 had no row.
- Solution: Added F25 to F27 for that review body and answered them in one pull request comment.
- Current-tree verification: Read the rows F25 to F27 and the Processing Log.
- Resolution reference: docs(pr-reviews): [#3303] record review 6475440888 of PR 3309
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5030121978

### F23 - The EPIC row still calls the cause likely

- PR number: 3309
- Source review ID: 6475440888
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5029509514
- Concern: Order 14 calls the cause likely and names only tests that reload.
- Solution: The row states the cause as known and covers a test that does not reload.
- Current-tree verification: Read the order 14 row of the EPIC.
- Resolution reference: docs(issues): [#3303] date the dependency versions and repeat the red proof
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5030122548

### F24 - V5 does not say which lock each caller holds

- PR number: 3309
- Source review ID: 6475440888
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5029509521
- Concern: V5 names a lock of the dispatcher list without its kind.
- Solution: V5 names the write lock, the shared read lock and the case without a lock.
- Current-tree verification: Read V5 of the evidence file.
- Resolution reference: docs(issues): [#3303] date the dependency versions and repeat the red proof
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5030123096

### F25 - The sub-issue link check is missing from AC1 of the EPIC

- PR number: 3309
- Source review ID: 6467650217
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#pullrequestreview-6467650217
- Concern: AC1 of the EPIC was marked done without a link check for order 14.
- Solution: No change in this pull request: `develop` set AC1 to TODO until #3303 is linked.
- Current-tree verification: Read the AC1 row of the EPIC after the rebase.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3309#issuecomment-7986447189
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#issuecomment-7986447189

### F26 - The specification status is still planned

- PR number: 3309
- Source review ID: 6467650217
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#pullrequestreview-6467650217
- Concern: The specification of an issue with a fix in review says `planned`.
- Solution: Set to `in-progress`.
- Current-tree verification: Read the frontmatter of `ISSUE.md`.
- Resolution reference: docs(issues): [#3303] date the dependency versions and repeat the red proof
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#issuecomment-7986447189

### F27 - The out-of-scope check flags the audit record

- PR number: 3309
- Source review ID: 6467650217
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#pullrequestreview-6467650217
- Concern: A pre-merge check asks to remove this audit record from the pull request.
- Solution: No change: the review process of the repository keeps the record in the pull request it audits.
- Current-tree verification: Read the `process-pr-review` skill.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3309#issuecomment-7986447189
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#issuecomment-7986447189

### F28 - Unchanged rows cite a commit instead of the reply

- PR number: 3309
- Source review ID: 6476281430
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5030195187
- Concern: The `NO_ACTION` rows F25 and F27 give a commit subject as their resolution reference.
- Solution: Both give the URL of the reply that says why nothing changed.
- Current-tree verification: Read the Resolution reference of F25 and F27.
- Resolution reference: docs(pr-reviews): [#3303] point the unchanged rows at their reply
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3309#discussion_r5031158965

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
- 2026-12-22 19:12 UTC - Review 6389155226 (`da2ce7`, changes requested): nine findings, F8 to F16, all valid and fixed before replying.
- 2026-12-22 19:12 UTC - Correction (F14): the entry stamped 22:06 was committed at 22:04:58, before its own stamp, and the 22:17 entry was edited after it was pushed to add the reply posted at 22:20:34. From here on a later event gets a new entry.
- 2026-12-22 19:20 UTC - Pushed the fixes for review 6389155226, replied on the nine threads and resolved them.
- 2026-12-22 19:54 UTC - Review 6467341080 (`da2ce7`, approved): four documentation findings, F17 to F20, all valid. The maintainer decided in this session to fix them before the merge.
- 2026-12-22 19:58 UTC - Pushed the fixes for review 6467341080, replied on the four threads and resolved them.
- 2026-12-23 08:58 UTC - Review 6475440888 (`da2ce7`, approved) and the body of CodeRabbit review 6467650217: F21 to F27. The maintainer decided in this session to fix the findings before the merge.
- 2026-12-23 09:01 UTC - Pushed the fixes, replied on the four threads of review 6475440888, resolved them, and answered the body of review 6467650217 in one comment.
- 2026-12-23 10:27 UTC - Greptile review 6476281430: F28, valid. The maintainer decided in this session to fix it before the merge.
- 2026-12-23 10:30 UTC - Pushed the fix for F28, replied on its thread and resolved it.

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

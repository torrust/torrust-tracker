---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3153 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3153.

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
| F1 | review-finding:pr-3153-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3153-f2 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3153-f3 | da2ce7 | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3153-f4 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3153-f5 | da2ce7 | Suggestion | documentation | ORIGINAL | FOLLOW_UP | RESOLVED |
| F6 | review-finding:pr-3153-f6 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3153-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3153-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3153-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3153-f10 | da2ce7 | Nit | other | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3153-f11 | coderabbitai[bot] | Minor | other | ORIGINAL | NO_ACTION | SUPERSEDED |
| F12 | review-finding:pr-3153-f12 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The pull request has no description

- PR number: 3153
- Source review ID: 6166096676
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4781859904
- Concern: The description is empty, so the merge commit would carry nothing and the issue would stay open.
- Solution: The first `gh pr create` ran during a disk-quota error and lost the body file; the retry only reported that the PR existed. The body was set through the REST API with a summary, the files, the validation and `Closes #3145`.
- Current-tree verification: Read the body of the pull request back with `gh-bot pr view 3153 --json body`: 1466 characters, with the summary, files, validation and the closing keyword.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782498530
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782498530

### F2 - The clean-run evidence is one log record, not a run

- PR number: 3153
- Source review ID: 6166096676
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4781859919
- Concern: M2 was marked DONE on one `log` record, the commands and test code were not recorded, and the times disagreed.
- Solution: M2 was repeated with a real 10-second run of the tracker; the evidence records the commands, the code of the temporary tests, the toolchain and the day of each stamp.
- Current-tree verification: Read `manual-verification-evidence.md` section V2: the run, 133 lines, the check result with and without an injected panic record.
- Resolution reference: fix(e2e): [#3145] address the review of the panic detection
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782499126

### F3 - Acceptance criteria ticked in the implementing commit

- PR number: 3153
- Source review ID: 6166096676
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4781859931
- Concern: AC1 to AC3 were ticked by the author, and the checkboxes disagreed with each other.
- Solution: AC1 to AC3 are unticked and their verification rows are TODO for a reviewer; the checkpoint boxes were aligned.
- Current-tree verification: Read the Acceptance Criteria and Workflow Checkpoints of `ISSUE.md`: no AC is ticked, and the ticked checkpoints are the ones that happened.
- Resolution reference: fix(e2e): [#3145] address the review of the panic detection
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782499642

### F4 - The new tests omit the Arrange-Act-Assert comments

- PR number: 3153
- Source review ID: 6166096676
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4781859941
- Concern: The tests lack the `// Arrange`, `// Act`, `// Assert` comments, and two fixtures use a column that the hook does not write.
- Solution: Every test has the three comments, and the fixtures use `src/main.rs:1`.
- Current-tree verification: Read the tests module of `src/console/ci/e2e/tracker_container.rs`; `cargo test --lib -p torrust-tracker tracker_container` passes 6 tests.
- Resolution reference: fix(e2e): [#3145] address the review of the panic detection
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782500300

### F5 - Refresh the EPIC decisions row after the merge

- PR number: 3153
- Source review ID: 6166096676
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4781859954
- Concern: A row of the EPIC #2387 decisions document says this check is broken and cites its old line.
- Solution: Not changed here: that file belongs to the EPIC session and is out of scope. The row is refreshed at the next sync of that document after the merge.
- Current-tree verification: Read the scope of `ISSUE.md`, which leaves the EPIC specs out of scope.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782500744
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782500744

### F6 - The clean-run log is not retained in the issue folder

- PR number: 3153
- Source review ID: 6166982881
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782558080
- Concern: The clean-run claim depended on `.tmp/clean.log`, which is git-ignored, so a reviewer could not check it from the repository.
- Solution: The log is kept as `evidence/clean-run.log` and linked from V2; it was checked first for secrets (the token is printed as `***`) and for home paths.
- Current-tree verification: Read V2 of the evidence file and the file `evidence/clean-run.log`: 133 lines, all `log` records.
- Resolution reference: docs(issues): [#3145] keep the clean-run log in the issue evidence folder
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782617106

### F7 - No review audit record at this head

- PR number: 3153
- Source review ID: 6167319237
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782797918
- Concern: The head has no `docs/pr-reviews/pr-3153-review/PR-REVIEW.md`, though threads were already answered.
- Solution: The record is created in its own commit, and the late start is logged.
- Current-tree verification: This file exists in the tree and `validate-audit-record.py --pr-number 3153` was run on it.
- Resolution reference: docs(pr-reviews): [#3145] add the review audit of PR 3153
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782862049

### F8 - The CI sentence names the skipped job as the one covering the runner

- PR number: 3153
- Source review ID: 6167319237
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782797932
- Concern: The evidence said the Docker E2E job covers the runner, but that job skips itself on a pull request into `develop`.
- Solution: The evidence names `Test (Docker) (release)` as the job that ran `e2e_tests_runner`, and says that neither job makes the tracker panic.
- Current-tree verification: Read the end of V2 in the evidence file, and `.github/workflows/container.yaml` line 141.
- Resolution reference: docs(issues): [#3145] name the CI job that runs the E2E runner and the full setup of the manual verification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782862578

### F9 - The Setup line describes V1 only

- PR number: 3153
- Source review ID: 6167319237
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782797947
- Concern: The Setup line said two temporary tests and left out the third test and the tracker run of V2.
- Solution: The Setup line says three temporary tests, splits them between V1 and V2, and points to V2.
- Current-tree verification: Read the Setup line of the evidence file.
- Resolution reference: docs(issues): [#3145] name the CI job that runs the E2E runner and the full setup of the manual verification
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782864315

### F10 - Four replies cite a branch commit id

- PR number: 3153
- Source review ID: 6167319237
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#pullrequestreview-6167319237
- Concern: Four replies cite the branch commit id of two fix commits, ids that a rebase changes; the skill asks for the commit subject.
- Solution: The four replies were edited to cite the commit subjects; this is an edit outside the tree.
- Current-tree verification: Read the four replies with `gh-bot api repos/torrust/torrust-tracker/pulls/comments/<id>`: none holds a branch commit id.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3153#issuecomment-7374449520
- Follow-up PR URL: N/A
- Reply URL: N/A

### F11 - Keep the F5 thread open while its follow-up is pending

- PR number: 3153
- Source review ID: 6167514635
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782957437
- Concern: F5 is a `FOLLOW_UP`, and the audit records its thread as `RESOLVED`; the reviewer asks for `OPEN` until the follow-up merges.
- Solution: Declined. The audit records the state of the GitHub thread, which is resolved, and the template keeps `OPEN` for a thread the identity cannot resolve (`viewerCanResolve` is `false`). The pending EPIC row is tracked by the `FOLLOW_UP` disposition of F5.
- Current-tree verification: `viewerCanResolve` was `true` for the thread of F5 and the thread was resolved; the Status Values of this record and the template say when `OPEN` applies.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782974321
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4782974321

### F12 - The audit record cites two branch commit ids

- PR number: 3153
- Source review ID: 6167882237
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4783242448
- Concern: The concern text of F10 quoted two branch commit ids, which a rebase rewrites, and the skill expects a record without them.
- Solution: The concern text of F10 says "the branch commit id of two fix commits" and the record holds no branch commit id.
- Current-tree verification: `grep -nE '\b[0-9a-f]{9}\b'` over `PR-REVIEW.md` and the issue folder finds no branch commit id of this pull request (the matches are the numeric review ids).
- Resolution reference: docs(pr-reviews): [#3145] name the commits of F10 by subject in the audit of PR 3153
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3153#discussion_r4783259522

## Processing Log

- 2026-12-03 09:25 UTC - Started the audit late: the replies to the review `6166096676` were posted before the record existed (F1 to F5).
- 2026-12-03 09:54 UTC - The eight open threads were resolved before `validate-audit-record.py` ran, which the skill orders the other way round.
- 2026-12-03 09:55 UTC - Created the record. The comment of `claude[bot]` (it says automated review is disabled for a fork), the rate-limit notice of `coderabbitai[bot]` and the two `ACK` comments hold no request and have no row.
- 2026-12-03 10:03 UTC - Round 4 of the audit: F11 added for the review `6167514635`, declined with the reply of its thread.
- 2026-12-03 10:26 UTC - F12 added for the review `6167882237`: the concern text of F10 no longer quotes branch commit ids.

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

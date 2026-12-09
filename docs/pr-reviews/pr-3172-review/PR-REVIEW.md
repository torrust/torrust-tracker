---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3172 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3172.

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

F1-F5 come from CodeRabbit review 6179138267. F6-F11 come from da2ce7's review 6179341221, F12-F17 from da2ce7's review 6179820464, F18-F19 from CodeRabbit's review 6180186701, F20 from CodeRabbit's review 6180470991, and F21-F24 from da2ce7's review 6246958822 (an earlier version of this record credited review 6179341221 to CodeRabbit; see the correction in the Processing Log). The `claude[bot]` review 6179091893 is from an account outside the processed reviewers and was not processed; the maintainer was told.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3172-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3172-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3172-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3172-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3172-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3172-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3172-f7 | da2ce7 | Minor | metadata | ORIGINAL | NO_ACTION | SUPERSEDED |
| F8 | review-finding:pr-3172-f8 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3172-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F10 | review-finding:pr-3172-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |
| F11 | review-finding:pr-3172-f11 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3172-f12 | da2ce7 | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3172-f13 | da2ce7 | Minor | documentation | RE_RAISE_OF:F11 | FIXED | NON_RESOLVABLE |
| F14 | review-finding:pr-3172-f14 | da2ce7 | Major | correctness | ORIGINAL | FIXED | RESOLVED |
| F15 | review-finding:pr-3172-f15 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F16 | review-finding:pr-3172-f16 | da2ce7 | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F17 | review-finding:pr-3172-f17 | da2ce7 | Nit | documentation | RE_RAISE_OF:F6 | FIXED | RESOLVED |
| F18 | review-finding:pr-3172-f18 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F19 | review-finding:pr-3172-f19 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F20 | review-finding:pr-3172-f20 | coderabbitai[bot] | Minor (inferred) | correctness | RE_RAISE_OF:F19 | FIXED | RESOLVED |
| F21 | review-finding:pr-3172-f21 | da2ce7 | Nit | formatting | ORIGINAL | FIXED | RESOLVED |
| F22 | review-finding:pr-3172-f22 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F23 | review-finding:pr-3172-f23 | da2ce7 | Nit | testing | ORIGINAL | FIXED | RESOLVED |
| F24 | review-finding:pr-3172-f24 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Keep the socket holder as an open question

- PR number: 3172
- Source review ID: 6179138267
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4791960505
- Concern: Describe late release as a hypothesis until T1 identifies the holder, in the spec findings, the V2 conclusion and the EPIC row.
- Solution: Reworded the spec Findings, the V2 conclusion and the EPIC order 12 row to call a late release the working hypothesis and the socket owner open until T1. The GitHub issue body, which is outside the tree, was edited the same way.
- Current-tree verification: `git grep -n "working hypothesis" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test docs/issues/open/2392-test-isolation/EPIC.md` lists the spec, the evidence and the EPIC row; `git grep -n "tracker.s own listener" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds no remaining claim.
- Resolution reference: docs(issues): [#3171] present the late release as a hypothesis until the holder is named
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792142810

### F2 - Define deadlines for readiness waits

- PR number: 3172
- Source review ID: 6179138267
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4791960513
- Concern: The plan does not require absolute deadlines for every awaited readiness operation.
- Solution: Added a paragraph to Design and Ownership Review: every awaited operation in the regression test and the cleanup it covers runs under an absolute deadline and fails naming the address.
- Current-tree verification: `git grep -n "absolute deadline" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md` finds the new paragraph.
- Resolution reference: docs(issues): [#3171] require absolute deadlines for every awaited operation in the plan
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792143295

### F3 - Specify the required test-design review

- PR number: 3172
- Source review ID: 6179138267
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4791960518
- Concern: T2 and T4 change tests but do not require the progressive loop, the prose-first Arrange-Act-Assert review or the maintainer-review stop.
- Solution: T2 and T4 now require the `write-unit-test` progressive loop and prose-first review, completed before the next task, with a maintainer-review stop before final verification and commit.
- Current-tree verification: `git grep -n "prose-first" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md` lists the T2 and T4 rows.
- Resolution reference: docs(issues): [#3171] require the test-design review loop in the test-producing tasks
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792143769

### F4 - Make the alternative contract acceptance criteria explicit

- PR number: 3172
- Source review ID: 6179138267
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4791960531
- Concern: AC3 requires a red regression test of immediate release without polling even if a bounded wait is approved.
- Solution: AC3 now says that, if T1 shows immediate release cannot be guaranteed and the maintainer approves a bounded wait, the spec is amended and re-approved before T3 and AC3 is replaced by a bounded-wait test under an absolute deadline.
- Current-tree verification: `git grep -n "re-approved before T3" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md` finds the AC3 text.
- Resolution reference: docs(issues): [#3171] define the acceptance criteria of the bounded-wait alternative
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792144241

### F5 - Record the commands needed for the recheck

- PR number: 3172
- Source review ID: 6179138267
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4791960537
- Concern: The evidence uses an undefined `$BIN` and a placeholder and does not record the loop commands, so AC2 cannot be repeated like for like.
- Solution: V1 now records the build, the binary and test selection and both loop commands as run, and says V3 runs step 2 with `seq 1000`.
- Current-tree verification: `git grep -n "seq 300\|seq 200\|seq 1000" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test/manual-verification-evidence.md` finds the commands.
- Resolution reference: docs(issues): [#3171] record the exact reproduction commands in the evidence
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792144756

### F6 - Order 12 appears only in the table and the log

- PR number: 3172
- Source review ID: 6179341221
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792127640
- Concern: Delivery Strategy does not say why order 12 is in scope, or whether it gates AC2.
- Solution: Added a paragraph to the EPIC Delivery Strategy: order 12 is in scope as an intermittent suite failure, is independent of the other orders and does not gate AC2 beyond the existing repeated-run rule; the #1488 out-of-scope entry applies if T1 needs shutdown-ordering changes.
- Current-tree verification: `git grep -n "Order 12 (#3171)" docs/issues/open/2392-test-isolation/EPIC.md` finds the paragraph.
- Resolution reference: docs(issues): [#3171] say in the EPIC why order 12 is in scope
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792296691

### F7 - The branch name does not follow the create-issue skill

- PR number: 3172
- Source review ID: 6179341221
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792127651
- Concern: The spec-only branch should be named `{issue-number}-{short-description}-spec` and `branch:` set to it; the current name starts with the EPIC number.
- Solution: No change: the finding itself says the `branch:` value matches the PR branch, so the record is accurate, and renaming the head branch of an open pull request closes the pull request and drops its review threads. The coordinator started this work on that branch name. The maintainer is told so he can ask for a rename if he wants one.
- Current-tree verification: `git rev-parse --abbrev-ref HEAD` gives `2392-flaky-udp-release-test-spec`, equal to the `branch:` value in the spec frontmatter.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792297091
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792297091

### F8 - The registration holds no clone of the socket

- PR number: 3172
- Source review ID: 6179341221
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792127662
- Concern: The spec lists the registration and `Launcher::check` as socket-clone candidates, but neither holds the socket `Arc`.
- Solution: Removed them from the candidate list and named the request processor clone as the only socket clone in the receive loop.
- Current-tree verification: `sed -n 217,227p packages/udp-server/src/server/launcher.rs` shows `check` cloning only the service binding; `git grep -n "hold no socket clone" docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md` finds the new text.
- Resolution reference: docs(issues): [#3171] drop the registration from the socket-clone candidates
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792297602

### F9 - The checkpoints and criteria leave out template lines

- PR number: 3172
- Source review ID: 6179341221
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792127666
- Concern: The spec omits two checkpoint lines and the documentation criterion of the issue template, and the evidence file omits "Failures and Follow-up".
- Solution: Added the two checkpoints, the documentation criterion and a "Failures and Follow-up" section to the evidence file.
- Current-tree verification: `git grep -n "Independent reviewer replies\|Documentation is updated\|Failures and Follow-up" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds all three.
- Resolution reference: docs(issues): [#3171] add the template checkpoints, criterion and evidence section
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792298194

### F10 - The progress log and last-updated-utc still stop at the draft

- PR number: 3172
- Source review ID: 6179341221
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792127676
- Concern: The log and `last-updated-utc` were not updated when the spec moved to `open/` and was approved.
- Solution: Added log lines for the approval, the issue, the move and the first review round, and updated `last-updated-utc`.
- Current-tree verification: `git grep -n "Maintainer approved the spec" docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md` finds the entry.
- Resolution reference: docs(issues): [#3171] log the approval, the move to open and the first review round
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792298608

### F11 - The description does not list the validation performed

- PR number: 3172
- Source review ID: 6179341221
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#pullrequestreview-6179341221
- Concern: The pull request description lists no validation, which the open-pull-request skill requires.
- Solution: Added a "Validation performed" section to the description that lists only what ran (pre-commit gate, pre-push step, the audit validator run, the evidence provenance).
- Current-tree verification: The description read back with `gh api repos/torrust/torrust-tracker/pulls/3172 --jq .body` shows the section.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3172#issuecomment-7394514183
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#issuecomment-7394514183

### F12 - The description still says the tracker's own listener holds the address

- PR number: 3172
- Source review ID: 6179820464
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#pullrequestreview-6179820464
- Concern: The description states as fact what the spec and the EPIC now present as a working hypothesis, and the merge copies the description into the merge commit.
- Solution: Rewrote the Findings paragraph of the description to state the working hypothesis and that the socket owner is not identified (T1).
- Current-tree verification: The description read back with `gh api repos/torrust/torrust-tracker/pulls/3172 --jq .body` has no "own listener" claim.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3172#issuecomment-7394514183
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#issuecomment-7394514183

### F13 - The description still lists no validation performed

- PR number: 3172
- Source review ID: 6179820464
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#pullrequestreview-6179820464
- Concern: Same request as F11, raised again on the later head.
- Solution: Same fix as F11: the "Validation performed" section of the description.
- Current-tree verification: As F11.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3172#issuecomment-7394514183
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#issuecomment-7394514183

### F14 - The record credits review 6179341221 to the automated reviewer

- PR number: 3172
- Source review ID: 6179820464
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792514157
- Concern: Rows F6-F10 and two log entries name coderabbitai[bot], but da2ce7 submitted review 6179341221; the Reviewer column is not checked by the validator.
- Solution: Changed the Reviewer of F6-F10 to da2ce7, corrected the Findings introduction and the log entries, and appended a correction entry. Added F11 for the description point of that review body.
- Current-tree verification: `gh api repos/torrust/torrust-tracker/pulls/3172/reviews/6179341221 --jq .user.login` prints da2ce7; `git grep -n "coderabbitai" docs/pr-reviews/pr-3172-review/PR-REVIEW.md` finds it only on F1-F5 and in the correction.
- Resolution reference: docs(pr-reviews): [#3171] correct the reviewer of F6-F10 and drop branch commit ids from the audit of PR 3172
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792691724

### F15 - The processing log cites PR-branch commit ids

- PR number: 3172
- Source review ID: 6179820464
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792514166
- Concern: Two log entries name PR-branch head ids that a rebase rewrites; the skill asks for Conventional Commit subjects.
- Solution: Rewrote the two entries without commit ids and recorded the rewrite in the appended correction entry.
- Current-tree verification: `git grep -nE "[0-9a-f]{9}" docs/pr-reviews/pr-3172-review/PR-REVIEW.md` shows no PR-branch commit id in the Processing Log.
- Resolution reference: docs(pr-reviews): [#3171] correct the reviewer of F6-F10 and drop branch commit ids from the audit of PR 3172
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792692074

### F16 - The binary selection fits one Cargo layout and no toolchain is named

- PR number: 3172
- Source review ID: 6179820464
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792514178
- Concern: The glob finds the test binary under one Cargo layout only, an empty binary would make the whole-binary loop pass without running a test, and the toolchain and feature set are not recorded.
- Solution: The evidence now records the Cargo and rustc versions and the feature difference from the pre-push step, and V3 selects the binary from Cargo's JSON output and stops when it is not executable; AC2 asks for a default-features and an all-features run. The V1 glob is kept as what ran.
- Current-tree verification: `git grep -n "message-format=json\|cargo 1.100.0" docs/issues/open/3171-2392-flaky-udp-listener-release-test/manual-verification-evidence.md` finds both; the V3 command was not run, because V3 runs after the fix.
- Resolution reference: docs(issues): [#3171] record the toolchain and a layout-independent binary selection for the recheck
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792692430

### F17 - AC1 does not yet account for #3171

- PR number: 3172
- Source review ID: 6179820464
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792514182
- Concern: AC1's evidence row does not say it waits on the sub-issue link of #3171; the AC1 part of F6 was not done.
- Solution: The AC1 evidence row now says order 12 is not linked yet and AC1 waits on that link. The link itself needs the maintainer; the bot account got a 404.
- Current-tree verification: `git grep -n "AC1 waits on that link" docs/issues/open/2392-test-isolation/EPIC.md` finds the row.
- Resolution reference: docs(issues): [#3171] say in the EPIC that AC1 waits on the link of order 12
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792692862

### F18 - Mark AC1 as incomplete until order 12 is linked

- PR number: 3172
- Source review ID: 6180186701
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792800280
- Concern: The AC1 evidence says order 12 is unlinked and AC1 waits, but the row still says DONE and the checkbox is checked.
- Solution: AC1 is now TODO with its checkbox cleared in the EPIC, and the evidence says it returns to DONE once the link exists.
- Current-tree verification: `git grep -n "AC1: All required\|^| AC1 " docs/issues/open/2392-test-isolation/EPIC.md` shows the cleared checkbox and the TODO row.
- Resolution reference: docs(issues): [#3171] mark AC1 of EPIC #2392 TODO until order 12 is linked
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792950082

### F19 - Keep socket ownership open throughout the record

- PR number: 3172
- Source review ID: 6180186701
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792800297
- Concern: The progress log says the address is still held by the process itself and a bullet says hypothesis (a) is not supported, both stronger than the findings, which say the table does not name the owner.
- Solution: Restated the log entry as an observation with the holder unidentified until T1, changed the bullet to not ruled out, only made less likely, and aligned the M2 row and the V2 conclusion.
- Current-tree verification: `git grep -n "held by the process itself\|is not supported" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds nothing.
- Resolution reference: docs(issues): [#3171] keep the holder of the socket unresolved throughout the spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4792950463

### F20 - Keep the cause and the location of the holder open in the related issues and scope

- PR number: 3172
- Source review ID: 6180470991
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#pullrequestreview-6180470991
- Concern: The review body, a reply in the F19 thread (comment 4793033193, which the validator cannot anchor because the reply is not a thread root): the Related Issues row still says the remaining failure is a different cause from a port-steal race, and the first In Scope bullet assumes the holder is in-process.
- Solution: Reworded the #2393 row to say that whether the remaining failure has a different cause is open until T1, and the bullet to say the holder may be in this process or not.
- Current-tree verification: `git grep -n "different cause\|in-process owner" -- docs/issues/open/3171-2392-flaky-udp-listener-release-test` finds nothing. The commit-id check of the open-pull-request skill printed nothing.
- Resolution reference: docs(issues): [#3171] leave the cause and the location of the holder open in the related issues and scope
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4793069176

### F21 - The introduction lost its separators

- PR number: 3172
- Source review ID: 6246958822
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4845725295
- Concern: After the second source review the groups of rows in the Findings introduction run together with no comma or "and".
- Solution: Restored the commas between the groups.
- Current-tree verification: `grep -n "^F1-F5 come from" docs/pr-reviews/pr-3172-review/PR-REVIEW.md` shows the comma-separated list.
- Resolution reference: docs(pr-reviews): [#3171] restore the separators in the findings introduction of the PR 3172 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4859937785

### F22 - This row records a resolved thread as non-resolvable

- PR number: 3172
- Source review ID: 6246958822
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4845725307
- Concern: F20 keeps the review URL as anchor but records `NON_RESOLVABLE`, although its source and the reply sit in a resolved inline thread.
- Solution: Set the F20 Thread state to `RESOLVED` and kept the review-URL anchor that the validator accepts.
- Current-tree verification: `grep -n "^| F20 " docs/pr-reviews/pr-3172-review/PR-REVIEW.md` ends with `FIXED | RESOLVED |`.
- Resolution reference: docs(pr-reviews): [#3171] record the F20 thread as resolved in the PR 3172 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4859938323

### F23 - The run with all features has no binary selection of its own

- PR number: 3172
- Source review ID: 6246958822
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4845725323
- Concern: V3 selects the default-features binary once, and reusing it would count the default-features binary as the all-features run.
- Solution: V3 now selects the binary a second time with `--all-features`, with the same executable check, before the all-features loop.
- Current-tree verification: `grep -n "all-features --no-run" docs/issues/open/3171-2392-flaky-udp-listener-release-test/manual-verification-evidence.md` finds the second selection; the commands were not run, because V3 follows the fix.
- Resolution reference: docs(issues): [#3171] select the all-features binary separately for the recheck
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4859938946

### F24 - last-updated-utc and the progress log stop at 2026-12-03 22:03 again

- PR number: 3172
- Source review ID: 6246958822
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4845725330
- Concern: The spec and the EPIC changed several times after their last log line and `last-updated-utc`.
- Solution: Added a spec log line for the later review rounds and one for this round, refreshed `last-updated-utc` in the spec and the EPIC, and added EPIC log lines for the order 12 changes and for AC1, which is DONE again after the maintainer linked #3171.
- Current-tree verification: `grep -n "last-updated-utc" docs/issues/open/3171-2392-flaky-udp-listener-release-test/ISSUE.md docs/issues/open/2392-test-isolation/EPIC.md` shows 2026-12-09 stamps.
- Resolution reference: docs(issues): [#3171] log the later review rounds and refresh last-updated-utc in the spec and the EPIC
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3172#discussion_r4859939659

## Processing Log

- 2026-12-03 21:58 UTC - Started audit.
- 2026-12-03 21:59 UTC - da2ce7 submitted review 6179341221, after the F1-F5 fixes and this audit were pushed.
- 2026-12-03 22:00 UTC - Replied on the five threads of F1-F5 (times in GitHub: 22:00:41 to 22:00:51 UTC); the reply URLs are in the detail entries.
- 2026-12-03 22:01 UTC - Resolving the threads of F1, F3 and F5 also resolved the five new F6-F10 threads by mistake, because the thread list held them; the five were reopened at once. F2 and F4 were already resolved by CodeRabbit.
- 2026-12-03 22:15 UTC - Added F6-F10 and committed the fixes for F6, F8, F9 and F10 (F7 is NO_ACTION, see its detail entry).
- 2026-12-03 22:16 UTC - Replied on the F6-F10 threads after pushing the F6, F8, F9 and F10 fixes (reply URLs in the detail entries) and resolved those five threads; the validator then reported F7's resolution reference, now its reply URL.
- 2026-12-03 22:35 UTC - da2ce7 submitted review 6179820464 (changes requested): F12-F17 plus the description points.
- 2026-12-03 22:50 UTC - Correction, at the request of review 6179820464 (F14, F15): the entries of 21:59 and 22:16 UTC were rewritten in place. The 21:59 entry had credited review 6179341221 to CodeRabbit and named a PR-branch head id; the 22:16 entry had named a PR-branch head id. The Reviewer column of F6-F10 and the Findings introduction had the same wrong credit and were corrected too. No other entry was changed. Added F11-F17 and committed the fixes for F14-F17; F11-F13 were fixed by editing the pull request description.
- 2026-12-03 22:53 UTC - Pushed the round 3 fixes and the audit, replied on the F14-F17 threads and resolved them; F11-F13 are answered by the pull request conversation comment.
- 2026-12-03 23:03 UTC - CodeRabbit submitted review 6180186701 with F18 and F19.
- 2026-12-03 23:15 UTC - Added F18-F19 and committed their fixes.
- 2026-12-03 23:18 UTC - Pushed the F18-F19 fixes and the audit rows, replied on both threads and resolved them.
- 2026-12-03 23:27 UTC - CodeRabbit submitted review 6180470991 (a reply on the F19 thread, which it did not mark as addressed).
- 2026-12-03 23:28 UTC - Added F20 and committed its fix.
- 2026-12-03 23:31 UTC - Pushed the F20 fix and audit row and replied on the thread (already resolved).
- 2026-12-03 23:31 UTC - Anchored F20 to review 6180470991 with Thread state NON_RESOLVABLE: the validator rejected the reply, because the source comment is itself a reply and the F19 thread was already resolved.
- 2026-12-08 18:33 UTC - da2ce7 submitted review 6246958822 (approved, four nits F21-F24) and an ACK of the head; the maintainer ACKed the same head on 2026-12-09 16:14 UTC.
- 2026-12-09 16:27 UTC - Added F21-F24 and committed their fixes on the maintainer's instruction in this session; the new head makes both ACKs stale.
- 2026-12-09 16:30 UTC - Pushed the F21-F24 fixes and audit rows, replied on the four threads and resolved them.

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

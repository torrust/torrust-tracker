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

All rows come from CodeRabbit review 6179138267. The `claude[bot]` review 6179091893 is from an
account outside the processed reviewers and was not processed; the maintainer was told.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3172-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | OPEN |
| F2 | review-finding:pr-3172-f2 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | OPEN |
| F3 | review-finding:pr-3172-f3 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | OPEN |
| F4 | review-finding:pr-3172-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | OPEN |
| F5 | review-finding:pr-3172-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | OPEN |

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
- Reply URL: N/A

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
- Reply URL: N/A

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
- Reply URL: N/A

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
- Reply URL: N/A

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
- Reply URL: N/A

## Processing Log

- 2026-12-03 21:58 UTC - Started audit.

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

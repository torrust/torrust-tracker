---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
    - docs/issues/open/2986-2392-replace-testenv-listener-start-sleep/ISSUE.md
---

<!-- skill-link: process-pr-review -->

# PR #3229 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3229.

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

F1 to F4 come from the CodeRabbit review 6303199643 on the first head of the PR. `claude[bot]` posted an automated-review-disabled notice for fork PRs with no finding; it is not a listed reviewer and was not processed.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3229-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3229-f2 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3229-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3229-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - AC4 and the other acceptance criteria are ticked by their author

- PR number: 3229
- Source review ID: 6303199643
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3229#discussion_r4891281382
- Concern: The comment says AC4 must stay unchecked until a reviewer verifies it. `implement-task` (Boundaries) says the author does not verify or tick acceptance criteria.
- Solution: Unticked AC1 to AC5 and the four verification lines under them; the status table keeps the evidence for the reviewer.
- Current-tree verification: Read the Acceptance Criteria section: AC1 to AC5 and the verification lines are `- [ ]`; the process checkpoints I performed stay ticked.
- Resolution reference: docs(issues): [#2986] answer the CodeRabbit review of the evidence PR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3229#discussion_r4891346447

### F2 - M4 is marked done without the default-run comparison

- PR number: 3229
- Source review ID: 6303199643
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3229#discussion_r4891281390
- Concern: M4 expects a default (parallel) run to show little or no difference, and V4 said the default run was not timed.
- Solution: Timed twenty default runs with and without the sleep (temporary local patch, not committed) and recorded them in V4 with the conclusion that there is no saving, as the spec expects.
- Current-tree verification: Read V4: both series and the conclusion are in the evidence file.
- Resolution reference: docs(issues): [#2986] answer the CodeRabbit review of the evidence PR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3229#discussion_r4891346843

### F3 - The recorded verification time range ends after the progress log

- PR number: 3229
- Source review ID: 6303199643
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3229#discussion_r4891281398
- Concern: The evidence said 17:08 to 17:20 while the progress log has V4 done by 17:12 and the completion review at 17:13.
- Solution: The range now reads 17:08 to 17:12 for V2 to V4, plus a separate 17:23 for the default-run timing added in this round.
- Current-tree verification: Read the Environment section of the evidence file and the progress log.
- Resolution reference: docs(issues): [#2986] answer the CodeRabbit review of the evidence PR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3229#discussion_r4891347191

### F4 - The repeated-run commands exist only in the scratchpad

- PR number: 3229
- Source review ID: 6303199643
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3229#discussion_r4891281411
- Concern: AC4 requires the commands to be recorded, and the loop script lived only in the session scratchpad.
- Solution: V2 now contains the full loop script, the cargo command that finds the binary, the exact invocations and how a pass is counted (exit status 0 of the test binary); V3 lists its two invocations.
- Current-tree verification: Read V2 and V3 of the evidence file.
- Resolution reference: docs(issues): [#2986] answer the CodeRabbit review of the evidence PR
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3229#discussion_r4891347580

## Processing Log

- 2026-12-11 17:24 UTC - Started audit. F1 to F4 recorded from CodeRabbit review 6303199643; `claude[bot]` notice not processed.

- 2026-12-11 17:39 UTC - Fixes committed and pushed. Note: I posted the four replies before this commit existed, because the first two commit attempts failed the pre-commit gate (spell check, then markdown lint) and I did not check `git log` before replying; the replies became true when the commit was pushed. Resolved the four threads and recorded the reply URLs.

Append entries only. If an entry was rewritten in place, restore the prior entries, then append a correction that names the rewritten content; do not rewrite the record again.

<!-- Copied verbatim into each audit record. -->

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

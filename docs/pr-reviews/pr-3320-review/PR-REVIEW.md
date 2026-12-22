---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3320 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3320.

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

Rows F1 to F4 come from review 6461032941 by CodeRabbit (`coderabbitai[bot]`), round 1, and F5 from the body of its review 6461254255, round 2. F1 and F2 are inline threads; F3 and F4 are the two "Additional comments" of the review body, which have no thread.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3320-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3320-f2 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3320-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3320-f4 | coderabbitai[bot] | Minor | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3320-f5 | coderabbitai[bot] | Minor | maintainability | RE_RAISE_OF:F4 | NO_ACTION | NON_RESOLVABLE |

## Finding Details

### F1 - Keep the initial reproduction outcome separate from the recheck status

- PR number: 3320
- Source review ID: 6461032941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018022618
- Concern: Point 1 of the proposed rule says the reproduction outcome stays Infeasible, also when the reproduction succeeded and only the final recheck cannot run; point 8 applies the same rule to a Trigger only outcome.
- Solution: Point 1 now says the status and the reproduction outcome are separate records and that a recheck that cannot run does not change the outcome. Point 8 now says the outcome stays Trigger only, the reproduction row is `BLOCKED`, and points 2 to 6 apply.
- Current-tree verification: Read points 1 and 8 of "Proposed Rule" in `docs/issues/open/3318-accept-infeasible-bug-evidence/ISSUE.md`; `grep -c "stays \*\*Infeasible\*\*"` on that file prints 0.
- Resolution reference: docs(issues): [#3318] keep the reproduction outcome apart from the row status
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018129123

### F2 - Define the completion gate by row status so a failed scenario blocks completion

- PR number: 3320
- Source review ID: 6461032941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018022637
- Concern: Point 5, the workflow checkpoint and the acceptance criterion require each scenario to be "executed", which a scenario that ran and ended `FAILED` satisfies; the note under the scenarios table lets a failure pass once it is recorded.
- Solution: Point 5 now states the gate by row status (`DONE`, or `BLOCKED` with a recorded acceptance; `TODO`, `IN_PROGRESS` and `FAILED` block completion; a `FAILED` row cannot be accepted). The checkpoint and the criterion say "Every manual verification scenario is `DONE`", the note says a `FAILED` row blocks completion until it is `DONE`, and the scope bullet for the issue template asks for the same gate.
- Current-tree verification: Read point 5, the checkpoint, the criterion, the note and the scope bullet in the specification; `grep -n "scenarios executed\|scenarios are executed\|either executed"` on that file prints nothing.
- Resolution reference: docs(issues): [#3318] state the completion gate by scenario row status
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#discussion_r5018129539

### F3 - Clarify the verification of T2 so it does not depend on T3 artifacts

- PR number: 3320
- Source review ID: 6461032941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6461032941
- Concern: Task T2 names scenarios M1 to M3 as its verification, but those scenarios use the finished `create-issue` skill and templates, which T3 writes after T2.
- Solution: T2 is now verified by `linter all` and a read-back of the changed sections, and says M1 to M3 run in T5. T3 and T4 named M1 and M4 in the same way and got the same change.
- Current-tree verification: Read rows T2, T3 and T4 of the Implementation Plan table in the specification: each names `linter all` and a read-back, and says its scenarios run in T5.
- Resolution reference: docs(issues): [#3318] name only checks each task can run at its own stage
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7953418732

### F4 - Replace the commit id of the pull request 3316 branch in both references

- PR number: 3320
- Source review ID: 6461032941
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6461032941
- Concern: The specification names the head of pull request 3316 by a commit id of that branch in two places (the relation section and the first progress-log entry); a rebase of that branch can make the id unavailable.
- Solution: The relation section now names the state by the time it was read and the subject of that pull request's one commit. The progress log is append-only, so its first entry is kept as written and a dated correction after it gives the same replacement.
- Current-tree verification: Read the section "Relation to Issue #3216 and Pull Request #3316" (no commit id of that branch) and the progress log (the 13:20 entry unchanged, followed by the correction entry).
- Resolution reference: docs(issues): [#3318] cite the state of pull request 3316 without a branch commit id
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7953418732

### F5 - Remove the branch commit id from the first progress-log entry or record an exemption

- PR number: 3320
- Source review ID: 6461254255
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3320#pullrequestreview-6461254255
- Concern: After F4, the first progress-log entry of the specification still shows the commit id of the pull request 3316 branch; the correction entry adds the commit subject but does not remove the id. The reviewer proposes to edit the entry as a stated exception, or to state in the log policy that such an id may remain when a correction names the subject.
- Solution: No change. The progress log is append-only, so the entry is kept and the correction entry that F4 added stays the fix. The first proposal rewrites a log entry and the second changes the log policy of the issue template, which is outside this specification-only pull request. The reply says that which rule yields is the maintainer's decision.
- Current-tree verification: Read the progress log of `docs/issues/open/3318-accept-infeasible-bug-evidence/ISSUE.md`: the 13:20 entry is unchanged and the 13:45 entry is the correction that names the commit subject.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7953600496
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3320#issuecomment-7953600496

## Processing Log

- 2026-12-22 13:51 UTC - Started audit, late: the four fixes were committed (13:43 to 13:47 UTC, commit times) and pushed, and the three replies were posted (13:50 UTC, GitHub `created_at` of the two thread replies), before this record was created. The two threads are not resolved yet.
- 2026-12-22 13:52 UTC - Resolved the two inline threads (F1, F2) after their replies; a GraphQL fetch of the review threads then showed 0 unresolved. `validate-audit-record.py --pr-number 3320` reported 4 rows and 0 failures before this entry was added.
- 2026-12-22 13:56 UTC - Round 2: review 6461254255 re-raised F4 as one body finding, recorded as F5 with `NO_ACTION`. Replied in a pull-request comment (13:56 UTC, GitHub `created_at`), then edited that comment once to correct the time it gives for the correction entry (13:45, not 13:47). The review has no inline thread.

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

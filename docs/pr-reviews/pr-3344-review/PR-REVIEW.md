---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3344 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3344.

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

F1 and F2 come from the inline threads of review 6483119723 by `greptile-apps[bot]`, and F3 and F4 from the body of review 6483201416 by `coderabbitai[bot]`.
F5 to F8 come from the inline threads of review 6484232661 by `da2ce7`, which requested changes, and F9 to F11 from its body.
F12 comes from the body of review 6484813933 by `coderabbitai[bot]`.
F13 comes from the inline thread of review 6485405520 by `da2ce7`, which approved, and F14 and F15 from its body.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | review-finding:pr-3344-f1 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3344-f2 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3344-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3344-f4 | coderabbitai[bot] | Minor | documentation | RE_RAISE_OF:F2 | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3344-f5 | da2ce7 | Major | documentation | ORIGINAL | FIXED | RESOLVED |
| F6 | review-finding:pr-3344-f6 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F7 | review-finding:pr-3344-f7 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F8 | review-finding:pr-3344-f8 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F9 | review-finding:pr-3344-f9 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F10 | review-finding:pr-3344-f10 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F11 | review-finding:pr-3344-f11 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F12 | review-finding:pr-3344-f12 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F13 | review-finding:pr-3344-f13 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F14 | review-finding:pr-3344-f14 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F15 | review-finding:pr-3344-f15 | da2ce7 | Nit | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - Acceptance checks bypass the reviewer

- PR number: 3344
- Source review ID: 6483119723
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5035517709
- Concern: The close-out ticked the acceptance criteria, which the author of the work leaves unticked (`docs/templates/ISSUE.md`).
- Solution: The criteria are unticked again, with a dated correction in the progress log.
- Current-tree verification: Read the Acceptance Criteria section of the spec: every box is empty.
- Resolution reference: docs(issues): [#3326] leave the acceptance criteria for a reviewer to tick
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5035632957

### F2 - The script history contradicts itself

- PR number: 3344
- Source review ID: 6483119723
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5035517743
- Concern: The evidence said the script changed once more after V4, but its entries record two changes.
- Solution: The sentence no longer counts the changes.
- Current-tree verification: Searched the evidence file for "once more": no match.
- Resolution reference: docs(issues): [#3326] stop counting the changes of the TLS probe script after V4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5035633424

### F3 - A follow-up finding needs a reply URL as its resolution reference

- PR number: 3344
- Source review ID: 6483201416
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#pullrequestreview-6483201416
- Concern: F22 of the audit of #3327 has disposition FOLLOW_UP and gave a commit subject as its resolution reference.
- Solution: The reference is the reply URL of the thread.
- Current-tree verification: Read F22 in the audit of #3327: the resolution reference is the reply URL.
- Resolution reference: docs(pr-reviews): [#3326] use the reply URL as the resolution reference of F22 of PR #3327
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8000764847

### F4 - The count of the changes after V4 is out of date

- PR number: 3344
- Source review ID: 6483201416
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#pullrequestreview-6483201416
- Concern: The same point as F2.
- Solution: Fixed with F2.
- Current-tree verification: Searched the evidence file for "once more": no match.
- Resolution reference: docs(issues): [#3326] stop counting the changes of the TLS probe script after V4
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8000764847

### F5 - The description says the acceptance criteria are ticked

- PR number: 3344
- Source review ID: 6484232661
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036446081
- Concern: The description said the criteria were ticked, and at that head they were not.
- Solution: The description says they are left unticked for a reviewer.
- Current-tree verification: Read the description on GitHub and the criteria in the spec: they agree.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036830259
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036830259

### F6 - The description puts a closing keyword before the issue reference

- PR number: 3344
- Source review ID: 6484232661
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036446098
- Concern: The first line matched the closing-keyword pattern, in a pull request that must not close the issue.
- Solution: The line is reworded.
- Current-tree verification: Read the first line of the description on GitHub.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036830657
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036830657

### F7 - The quoted words confirm the merge, not the follow-up

- PR number: 3344
- Source review ID: 6484232661
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036446109
- Concern: The approval field of the audit of #3327 quoted words that report the merge.
- Solution: The field quotes the question and the answer of the maintainer that approves the follow-up.
- Current-tree verification: Read the Ownership section of the audit of #3327.
- Resolution reference: docs(pr-reviews): [#3326] record the maintainer's approval of the F22 follow-up in his words
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036831075

### F8 - The evidence entry does not lead to the review it describes

- PR number: 3344
- Source review ID: 6484232661
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036446122
- Concern: The entry did not name the review of its finding, and the progress log did not mention the change.
- Solution: The entry names the review and the finding, and the progress log records the change.
- Current-tree verification: Read the last entries of the evidence file and of the progress log.
- Resolution reference: docs(issues): [#3326] name the review behind the last change of the TLS probe script
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5036831414

### F9 - The spec still says that the Dependabot pull request is to be closed

- PR number: 3344
- Source review ID: 6484232661
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#pullrequestreview-6484232661
- Concern: The reference said that #3280 was to be closed once this landed.
- Solution: It says that it has been closed.
- Current-tree verification: Read the References section; #3280 is closed on GitHub.
- Resolution reference: docs(issues): [#3326] state the outcome in the archived spec and that the Dependabot PR is closed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8003898843

### F10 - The description leaves out the audit record and part of the validation

- PR number: 3344
- Source review ID: 6484232661
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#pullrequestreview-6484232661
- Concern: The description did not name the audit record of this pull request, the issue state or the search for the old path.
- Solution: The description names them.
- Current-tree verification: Read the description on GitHub.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8003898843
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8003898843

### F11 - State the outcome under Goal

- PR number: 3344
- Source review ID: 6484232661
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#pullrequestreview-6484232661
- Concern: The Background describes the earlier state in the present tense.
- Solution: A sentence under Goal states the outcome.
- Current-tree verification: Read the Goal section of the spec.
- Resolution reference: docs(issues): [#3326] state the outcome in the archived spec and that the Dependabot PR is closed
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8003898843

### F12 - The audit stops before the second review

- PR number: 3344
- Source review ID: 6484813933
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#pullrequestreview-6484813933
- Concern: At the reviewed head the audit did not have review 6484232661.
- Solution: The rows, details and log entry of that review are in the audit.
- Current-tree verification: Read the table: F5 to F11 are there.
- Resolution reference: docs(pr-reviews): record the second review round of PR #3344
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8004001594

### F13 - The archived folder does not give the true order of the script fix

- PR number: 3344
- Source review ID: 6485405520
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5037367643
- Concern: The evidence and the progress log placed the script change after the merge, but it was made and run before it.
- Solution: The evidence gives the order, and the progress log has a dated correction.
- Current-tree verification: Read the entry in the evidence file and the last entries of the progress log.
- Resolution reference: docs(issues): [#3326] give the true order of the last change of the TLS probe script
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#discussion_r5038602339

### F14 - The approval field does not say that it is retrospective

- PR number: 3344
- Source review ID: 6485405520
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#pullrequestreview-6485405520
- Concern: The approval in the audit of #3327 was recorded after this pull request and the reply to F22 were published, and the field did not say so.
- Solution: The field says that it is a retrospective record and gives both times.
- Current-tree verification: Read the Ownership section of the audit of #3327; the times match `created_at` on GitHub.
- Resolution reference: docs(pr-reviews): [#3326] mark the approval of the F22 follow-up as a retrospective record
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8008814385

### F15 - The Acceptance Verification table covers only three of the criteria

- PR number: 3344
- Source review ID: 6485405520
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3344#pullrequestreview-6485405520
- Concern: The description and the progress log placed the evidence of all the criteria in the table, which covers AC1 to AC3.
- Solution: The description and a dated correction in the progress log say where the evidence of the others is.
- Current-tree verification: Read the description on GitHub, the table and the progress log.
- Resolution reference: docs(issues): [#3326] say where the evidence of each acceptance criterion is
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3344#issuecomment-8008814385

## Processing Log

- 2026-12-23 16:44 UTC - Recorded reviews 6483119723 and 6483201416: F1 to F4 fixed, pushed and answered. The threads of
  F1 and F2 were resolved after the replies.
- 2026-12-23 18:24 UTC - Recorded review 6484232661: F5 to F11 fixed, pushed and answered, and the threads of F5 to F8
  resolved. The maintainer approved the push although their `ACK` named the earlier head.
- 2026-12-23 18:27 UTC - Recorded review 6484813933: F12 was already fixed by the next commit, and was answered.
- 2026-12-23 21:05 UTC - Recorded review 6485405520, an approval: F13 to F15 fixed, pushed and answered, and the thread of F13
  resolved. The maintainer chose to push the fixes here, not in a follow-up, although two `ACK` comments
  named the earlier head.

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

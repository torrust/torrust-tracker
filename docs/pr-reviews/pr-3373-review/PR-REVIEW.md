---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3373 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3373.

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
| F1 | review-finding:pr-3373-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3373-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3373-f3 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3373-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3373-f5 | da2ce7 | Nit | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3373-f6 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F7 | review-finding:pr-3373-f7 | da2ce7 | Suggestion | maintainability | ORIGINAL | FIXED | NON_RESOLVABLE |
| F8 | review-finding:pr-3373-f8 | greptile-apps[bot] | Minor (inferred) | documentation | ORIGINAL | FIXED | RESOLVED |

F1 to F7 come from da2ce7's review 6514332254, which approved the head `docs(issues): [#3312] record pull request 3373 for group C`. F1 to F4 are inline comments; F5 to F7 are in the review body and have no thread. Greptile's summary comment on the same head reports no actionable issues.

F8 comes from Greptile's review 6529259695 of the head `docs(issues): [#3312] record the fixes for the late review of PR 3349`.

## Finding Details

### F1 - Say how to answer a thread that holds several findings

- PR number: 3373
- Source review ID: 6514332254
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5060441211
- Concern: Step 2 gives each finding of an inline comment its own row, but step 7, the validator and the checklist still treated a thread as one finding.
- Solution: Step 7 asks for one reply that answers each finding by its ID with its own disposition, and for the severity of the comment's bracket on each row. The checklist item names inline comments too.
- Current-tree verification: Read step 7 and the Completion Checklist in `.claude/skills/process-pr-review/SKILL.md`.
- Resolution reference: docs(skills): [#3312] say how to answer a thread that holds several findings
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5072852254

### F2 - Say whether the threads are resolved before the audit commit

- PR number: 3373
- Source review ID: 6514332254
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5060441215
- Concern: "Right after the replies of a round" left open whether the threads are resolved before or after the audit commit.
- Solution: Step 9 gives the order: push the fixes, reply, resolve the threads, commit the audit record, push it. The record then holds the thread states that GitHub shows. The specification of #3312 says under Coordination that #2503 plans another order and changes the sentence if it keeps it.
- Current-tree verification: Read step 9 in `.claude/skills/process-pr-review/SKILL.md` and the item about #2503 under Coordination in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`.
- Resolution reference: docs(skills): [#3312] put the audit commit after the resolution of the threads
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5072852475

### F3 - Apply decision D6 to every passage of #2982

- PR number: 3373
- Source review ID: 6514332254
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5060441224
- Concern: The Goal, the Scope, the ADR note, T8, AC4, AC5 and M1 still read as if D6 were open, and the introduction of Open Decisions did not fit D1.
- Solution: All of them follow Option B, and the introduction says that the EPIC settles D1. The text of the three options stays in D6 as the record of the choice.
- Current-tree verification: Read each mention of D6 in `docs/issues/open/2982-2278-review-round-tool/ISSUE.md`.
- Resolution reference: docs(issues): [#3312] apply decision D6 to every passage of the specification of #2982
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5072852782

### F4 - Leave the acceptance criteria for a reviewer to tick

- PR number: 3373
- Source review ID: 6514332254
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5060441231
- Concern: The author ticked all seven acceptance criteria, which only a reviewer does.
- Solution: All seven are unticked. The evidence table stays, and the progress log says why.
- Current-tree verification: Read "Acceptance Criteria" in `docs/issues/open/3312-2003-record-working-rules-in-guidance/ISSUE.md`: seven items, none ticked.
- Resolution reference: docs(issues): [#3312] leave the acceptance criteria for a reviewer to tick
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5072853020

### F5 - Accept an empty body in the ACK command

- PR number: 3373
- Source review ID: 6514332254
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3373#pullrequestreview-6514332254
- Concern: A `null` body stops `jq` with an error, while the merge tool reads it as empty.
- Solution: The command reads `(.body // "")`.
- Current-tree verification: Read the command of step 6 in `.claude/skills/process-pr-review/SKILL.md`, and ran it on #2731, #3343 and #3221; `manual-verification-evidence.md`, section V2, has the result.
- Resolution reference: docs(skills): [#3312] tie the ACK check to the merge tool and to delegated rounds
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3373#issuecomment-8147315459

### F6 - Report a stale ACK from a delegated round

- PR number: 3373
- Source review ID: 6514332254
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3373#pullrequestreview-6514332254
- Concern: `pr-review-handler` only returns a report, and the list of that report has no item for an `ACK` made stale.
- Solution: Step 6 says that an agent that runs the round for another session names the stale `ACK` in its report. The agent file is not changed: it leaves the workflow to the skill.
- Current-tree verification: Read step 6 in `.claude/skills/process-pr-review/SKILL.md`.
- Resolution reference: docs(skills): [#3312] tie the ACK check to the merge tool and to delegated rounds
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3373#issuecomment-8147315459

### F7 - Tie the ACK command to the merge tool

- PR number: 3373
- Source review ID: 6514332254
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3373#pullrequestreview-6514332254
- Concern: The command repeats the filter of `github-merge.py`, and nothing linked the two.
- Solution: The skill names `contrib/dev-tools/git/github-merge.py` in `related-artifacts`.
- Current-tree verification: Read the frontmatter of `.claude/skills/process-pr-review/SKILL.md`.
- Resolution reference: docs(skills): [#3312] tie the ACK check to the merge tool and to delegated rounds
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3373#issuecomment-8147315459

### F8 - Give the four late findings of #3349 their audit entries

- PR number: 3373
- Source review ID: 6529259695
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5072999624
- Concern: The record of #3349 named the approval for four late findings, but had no row or detail entry for them.
- Solution: The review read the commit before the one that adds them. The record of #3349 has the tracking rows and detail entries of F16 to F19, with their source, checks and follow-up references.
- Current-tree verification: Read the Findings table and the Finding Details of `docs/pr-reviews/pr-3349-review/PR-REVIEW.md`: four rows and four entries, F16 to F19.
- Resolution reference: docs(pr-reviews): [#3312] record da2ce7's post-merge review of PR 3349
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3373#discussion_r5073016552

## Processing Log

- 2026-12-28 10:30 UTC - Pushed the fixes of F1 to F7 from review 6514332254 and started this audit.
- 2026-12-28 10:30 UTC - Replied to F1 to F4 on their threads, and to F5 to F7 in a comment.
- 2026-12-28 10:30 UTC - `validate-audit-record.py` exited 0; resolved the four threads.
- 2026-12-28 10:49 UTC - Recorded F8 from review 6529259695 and replied on its thread. Its fix was committed at 10:44 UTC. The review was submitted at 10:47 UTC, on the commit before that one.
- 2026-12-28 10:49 UTC - `validate-audit-record.py` exited 0; resolved the thread of F8.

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

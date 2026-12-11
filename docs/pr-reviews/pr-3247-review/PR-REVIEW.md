---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3247 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3247.

## Ownership

The PR author owns this tracked audit record. Reviewers, including repository review agents,
deliver findings through GitHub and have no repository-artifact obligation.

- Post-merge workflow approval: NA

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

One row for each independent concern, from da2ce7 review 6306550480 (round 1): F1 to F4 are its inline comments, F5 is a nit in the review body.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3247-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3247-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3247-f3 | da2ce7 | Minor | link-integrity | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3247-f4 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3247-f5 | da2ce7 | Nit | other | ORIGINAL | NO_ACTION | SUPERSEDED |

## Finding Details

### F1 - The completion-review checkpoint is ticked without support

- PR number: 3247
- Source review ID: 6306550480
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3247#discussion_r4893882859
- Concern: The checkpoint 'Evidence-based implementation completion review recorded' was ticked, but the spec's Implementation Completion Review still read `Not yet assessed`.
- Solution: Unticked the checkpoint, and filled the Implementation Completion Review: no retrospective is needed, with the reason.
- Current-tree verification: Read the Workflow Checkpoints and Implementation Completion Review of `docs/issues/closed/3207-compact-peer-decoding/ISSUE.md` on the current tree: the checkpoint is `- [ ]` and the review says a retrospective is not needed, with the reason.
- Resolution reference: docs(issues): [#3207] fix the review findings of the archived compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3247#discussion_r4893927511

### F2 - The AC rows read DONE while the criteria are unticked

- PR number: 3247
- Source review ID: 6306550480
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3247#discussion_r4893882874
- Concern: The six Acceptance Verification rows were moved to DONE while the criteria stay unticked; the log line cited review 6305104200 by id only, and the audit of PR 3238 did not record it.
- Solution: The rows read TODO with 'Merged in PR #3238, awaiting task review'; the log line links review 6305104200; the PR 3238 audit record has a Processing Log entry for that review.
- Current-tree verification: Read the Acceptance Verification table on the current tree: AC1 to AC6 read TODO. The Progress Log line links the review, and `docs/pr-reviews/pr-3238-review/PR-REVIEW.md` has the 19:27 UTC entry.
- Resolution reference: docs(issues): [#3207] fix the review findings of the archived compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3247#discussion_r4893927864

### F3 - A relative link breaks with the move

- PR number: 3247
- Source review ID: 6306550480
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3247#discussion_r4893882890
- Concern: The link to the tests spec on line 40 resolved under `closed/`, where that spec does not exist.
- Solution: The link is now `../../open/3192-1347-add-tests-http-protocol/ISSUE.md`.
- Current-tree verification: `grep -n '3192-1347' docs/issues/closed/3207-compact-peer-decoding/ISSUE.md` shows the link with `../../open/`, and the target exists on the current tree.
- Resolution reference: docs(issues): [#3207] fix the review findings of the archived compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3247#discussion_r4893928201

### F4 - status done while T7 is in progress

- PR number: 3247
- Source review ID: 6306550480
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3247#discussion_r4893882894
- Concern: T7, which includes telling the tests issue that F2 and F3 are decided, was still IN_PROGRESS in an archived spec, and the F2 and F3 rows of the tests spec said the draft PR was not opened.
- Solution: The F2 and F3 rows of `docs/issues/open/3192-1347-add-tests-http-protocol/ISSUE.md` now point at #3207 and PR #3238; T7 is DONE. The comment on issue #3192 was posted earlier.
- Current-tree verification: Read rows F2 and F3 of the Findings Register in the tests spec and row T7 of the closed spec on the current tree.
- Resolution reference: docs(issues): [#3207] fix the review findings of the archived compact peer decoding spec
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3247#discussion_r4893928526

### F5 - The title carries the closed issue number

- PR number: 3247
- Source review ID: 6306550480
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3247#pullrequestreview-6306550480
- Concern: The PR title and commit subject carry `#3207`, an already-closed issue; `open-pull-request` puts such a reference in the body, while `cleanup-completed-issues` prescribes this subject.
- Solution: No change: `cleanup-completed-issues` Step 6 and Step 7 prescribe exactly this subject and title (`chore(issues): archive closed issue #N spec to docs/issues/closed`), and the reviewer notes the skills disagree. A change to the skills is out of scope for this PR.
- Current-tree verification: `grep -n 'archive closed issue' .claude/skills/cleanup-completed-issues/SKILL.md` prints the prescribed subject and title.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3247#issuecomment-7635013998
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3247#issuecomment-7635013998

## Processing Log

- 2026-12-11 20:39 UTC - CodeRabbit comment 7634112859 is a rate-limit or skip notice with no finding.
- 2026-12-11 21:04 UTC - Review 6306550480 by da2ce7 (APPROVED at 393564f29) with four inline findings and one nit in the body (F1 to F5), all read in full and verified against the current tree. The maintainer has not ACKed this head yet.
- 2026-12-11 21:12 UTC - Round 1: F1 to F4 fixed in one commit; F5 needs no change.
- 2026-12-11 21:20 UTC - Round 1: the fix commit and the audit were pushed, F1 to F4 were replied to (reply URLs recorded) and their four threads resolved; F5 was answered in a PR conversation comment.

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

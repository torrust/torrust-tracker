---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3287 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3287.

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
| F1 | review-finding:pr-3287-f1 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3287-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3287-f3 | coderabbitai[bot] | Minor | metadata | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3287-f4 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F5 | review-finding:pr-3287-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The EPIC presents the finding 07 subissue as already filed

- PR number: 3287
- Source review ID: 6338789073
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919562829
- Concern: The `Subissues` section said the API change of finding 07 is a subissue of EPIC #2993, but the subissues of #2993 are #2999, #3000 and #3116, and none of them is the token removal.
- Solution: The section now says the change is planned as a subissue of #2993 and that it is not filed yet.
- Current-tree verification: The GraphQL `subIssues` query on #2993 returned #2999, #3000 and #3116, all closed, none about the token in the URL. After the fix, the `Subissues` section of the EPIC was read: it says the API change of finding 07 is planned as a subissue of EPIC #2993 and that the subissue is not filed yet.
- Resolution reference: docs(issues): [#3286] say that the finding 07 subissue of EPIC 2993 is not filed yet
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919661152

### F2 - The verification of F1 reads as an instruction

- PR number: 3287
- Source review ID: 6338944024
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919695357
- Concern: The verification field of F1 said "Read the `Subissues` section", which tells the reader what to do instead of recording what was checked and found.
- Solution: The field now records the `subIssues` result and what the section says after the fix.
- Current-tree verification: The F1 entry of this record was read after the change: its verification field states the `subIssues` result of #2993 and what the EPIC's `Subissues` section says about finding 07, and contains no instruction to the reader.
- Resolution reference: docs(pr-reviews): record the verification of F1 in the PR #3287 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919742189

### F3 - The F1 reply URL is a placeholder

- PR number: 3287
- Source review ID: 6338944024
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919695366
- Concern: The F1 row was marked resolved while its reply URL was still a placeholder.
- Solution: The review was posted on the commit that started the audit; the following commit had already replaced the placeholder with the reply URL.
- Current-tree verification: Read the `Reply URL` field of F1: it holds the discussion URL of the reply on the F1 thread. The validation script, which checks that this reply is on the row's own thread, reported one row and no failure before this round.
- Resolution reference: docs(pr-reviews): record the reply URL of the PR #3287 review
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919742665

### F4 - The verification of F2 names a check but not its result

- PR number: 3287
- Source review ID: 6339094656
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919819977
- Concern: The verification field of F2 said which entry was read but not what it showed.
- Solution: The field now states what the F1 entry contains after the change.
- Current-tree verification: The F2 verification field now states the result of reading the F1 entry: the `subIssues` result of #2993 and the EPIC wording about finding 07.
- Resolution reference: docs(pr-reviews): record the result of the F2 verification in the PR #3287 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919885581

### F5 - The F3 verification cites a search that this record matches

- PR number: 3287
- Source review ID: 6339094656
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919819994
- Concern: The F3 verification said a text search for the placeholder prints 0, but the field quoted the placeholder, so the search matched it.
- Solution: Already corrected in the commit that followed the one this review read: the field records the F1 `Reply URL` and the validation script's result instead of a text search.
- Current-tree verification: The F3 verification field holds no text search; it states that the F1 `Reply URL` field is the discussion URL of the reply on the F1 thread, and the validation result.
- Resolution reference: docs(pr-reviews): correct the verification of F3 in the PR #3287 audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3287#discussion_r4919885963

## Processing Log

- 2026-12-14 20:18 UTC - Started audit. Review 6338789073 by `coderabbitai[bot]` holds one finding, F1.
  Its earlier comment 7712432828 only announces the review in progress.
- 2026-12-14 20:22 UTC - Pushed the fix, replied on the thread, recorded the reply URL and resolved the
  thread.
- 2026-12-14 20:28 UTC - Second round: review 6338944024 by `coderabbitai[bot]` holds two findings, F2 and
  F3. Correction: the `Current-tree verification` field of F1 was rewritten in place for F2.
- 2026-12-14 20:32 UTC - Correction: the `Current-tree verification` field of F3 was rewritten in place. It
  cited a text search for the placeholder that this record itself matches, since the field
  quoted the placeholder.
- 2026-12-14 20:39 UTC - Third round: review 6339094656 by `coderabbitai[bot]` holds two findings, F4 and
  F5. Correction: the `Current-tree verification` field of F2 was rewritten in place for F4. F5
  was already fixed by the correction entry above. Review 6339079845 withdrew F3's concern.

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

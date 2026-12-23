---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3341 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3341.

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

Review 6468452278 of da2ce7 (`APPROVED`) holds two inline findings, both `Minor`, recorded as F1 and F2 with one reply each. Its body holds no request: it records the checks of the reviewer, and its statement that an approval is not the maintainer's confirmation of any decision is a note, not a finding. The `ACK` of da2ce7 on the same head is a comment without a request and has no row. The comment of `coderabbitai[bot]` on the opening of the pull request says that its review limit was reached and holds no finding.

Review 6468612278 of `coderabbitai[bot]` (`COMMENTED`, on the head of the first push after the review of da2ce7) holds one finding in its body, with no inline thread, recorded as F3 and answered by a PR conversation comment.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3341-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3341-f2 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3341-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The sentence in the specification of #2976 points into `closed/` and still says that #3137 is open and not implemented

- PR number: 3341
- Source review ID: 6468452278
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3341#discussion_r5023919063
- Concern: The line of the specification of #2976 that cites the archived spec of #3137 said "Issue #3137 is open and planned" and "It is not implemented yet", although #3298 implemented it and the link now points into `docs/issues/closed/`; a reader picking up #2976 could wait for work that is already on `develop`.
- Solution: Took the suggested sentence: it says that #3137 is done, that #3298 implemented it and was merged on 2026-12-22, and that the issue was open and planned when the specification was written; "changes" became "changed". The rest of that specification is its own analysis as of its writing and is not changed.
- Current-tree verification: Counted in the specification of #2976: the sentence "Issue #3137 is done: pull request #3298 implemented it" appears once and "is open and planned. Its specification" appears nowhere (`grep -c`: 1 and 0).
- Resolution reference: docs(issues): [#2976] say that issue 3137 is done in the specification that cites it
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3341#discussion_r5023984642

### F2 - The archive entry credits the approval of the head with more than that approval says

- PR number: 3341
- Source review ID: 6468452278
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3341#discussion_r5023919092
- Concern: The archive entry of the spec of #3137 ticked the criteria because "da2ce7's approval of the head is the reviewer's validation", but the `ACK` of that head verified only the documentation commits after his earlier review and left the end added to decision 4 and AC3 to the maintainer; the entry also lacks the evidence link that the line format ends with.
- Solution: Appended Correction 1 to the progress log of the spec (the log is append-only; the archive entry stays as written). It credits review 6389802706 for the behaviour of the final loop and script, the later approval for the documentation commits after it, and the maintainer's merge of #3298 for the end added to decision 4 and AC3, and it ends with the evidence link, as the reviewer asked.
- Current-tree verification: Counted in the specification of #3137: "Correction 1, of the archive entry above" appears once and the link `pullrequestreview-6389802706` once (`grep -c`: 1 and 1); the archive entry is unchanged.
- Resolution reference: docs(issues): [#3137] credit each approval for what it validated in the archive log
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3341#discussion_r5023985002

### F3 - Add the required verification fields

- PR number: 3341
- Source review ID: 6468612278
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3341#pullrequestreview-6468612278
- Concern: F1 and F2 put their verification results inside `Solution`, rather than in separate `Current-tree verification` fields as the template lays out.
- Solution: The reviewer was right: when I filled in the placeholders, my script replaced the line "- Current-tree verification: PENDING" with the result alone, so the label was lost and the result ran on after `Solution`. Each result now follows the label `Current-tree verification`, in its own field.
- Current-tree verification: `grep -c '^- Current-tree verification'` on the audit record prints 2 before this entry was added, one per entry, and no line starting with "Counted" remains; the validator passes.
- Resolution reference: docs(pr-reviews): [#3137] give each verification result its own field in the archive audit
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3341#issuecomment-7968202575

## Processing Log

- 2026-12-22 21:09 UTC - Started audit for review 6468452278 of da2ce7 (`APPROVED`, two `Minor` findings); fixed both in signed commits of the branch; the `ACK` of da2ce7 on the head the review names (his comment of 21:06 UTC) becomes stale with the next push, and the maintainer has not written one on that head yet.
- 2026-12-22 21:12 UTC - Pushed the two fixes (head subject `docs(issues): [#3137] credit each approval for what it validated in the archive log`), replied on both threads and recorded the reply URLs; the threads are resolved next.
- 2026-12-22 21:23 UTC - Review 6468612278 of `coderabbitai[bot]`: one finding (F3), valid. My script lost the `Current-tree verification` label of F1 and F2 when it filled in the placeholders; fixed in a signed commit, pushed, answered with a PR conversation comment and recorded as F3. The two earlier ACKs of this pull request are on older heads; the maintainer needs to say ACK on the new head.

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

---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3360 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3360.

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

| Finding ID | Review finding reference  | Reviewer           | Severity         | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------- | ------------------ | ---------------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3360-f1 | greptile-apps[bot] | Minor (inferred) | testing | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3360-f2 | greptile-apps[bot] | Minor (inferred) | other | ORIGINAL | NO_ACTION | SUPERSEDED |
| F3 | review-finding:pr-3360-f3 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3360-f4 | coderabbitai[bot] | Minor | metadata | RE_RAISE_OF:F3 | FIXED | NON_RESOLVABLE |
| F5 | review-finding:pr-3360-f5 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F6 | review-finding:pr-3360-f6 | greptile-apps[bot] | Minor (inferred) | metadata | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The verification of the specification leaves out the installer pin

- PR number: 3360
- Source review ID: 6507902664
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5055193786
- Concern: Manual scenario M3 leaves out the installer pin of finding 10, although the scope lists
  it among the changes planned before 4.0.0. Task T3 and acceptance criterion AC5 also check only
  findings 01, 03 and 07. The guide could pass review while it still calls a merged change planned.
- Solution: Added the installer pin of finding 10 to T3, AC5 and M3 (M3 now checks four places,
  the fourth being the lines of the `Containerfile` that download the `cargo-binstall`
  installer), and to the first entry of "Risks and Trade-offs", which had the same gap. The
  reviewer marked the finding `P2`; the severity `Minor` is inferred from that mark and from its
  summary, which calls the gap non-blocking.
- Current-tree verification: `grep -n "installer pin" docs/issues/open/3353-3286-security-guide-for-operators/ISSUE.md`
  prints four lines: T3, the progress log, AC5 and the first risk;
  `grep -n "four places" docs/issues/open/3353-3286-security-guide-for-operators/ISSUE.md`
  prints the M3 row.
- Resolution reference: docs(issues): [#3353] check the installer pin of finding 10 in the security guide spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5055232574

### F2 - The audit leaves out the review from `claude[bot]`

- PR number: 3360
- Source review ID: 6507975505
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5055238826
- Concern: This record does not process review 6507893068 from `claude[bot]`, although `AGENTS.md`
  says to run `process-pr-review` on every review received, whoever the reviewer is. The reviewer
  asks to read that review and to record its findings, or that it has none.
- Solution: No change. The author asked the maintainer whether to process that review. The
  maintainer decided on 2026-12-25, in the working session of this pull request, that it is left
  out of this audit. The reviewer marked the finding `P2`; the severity `Minor` is inferred from
  that mark.
- Current-tree verification: the Findings table has no row whose reviewer is `claude[bot]`, and
  the Processing Log entry of 2026-12-25 19:45 UTC records the decision. A GraphQL read of the
  review threads after the reply showed two threads, both resolved.
- Resolution reference: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5056826606
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5056826606

### F3 - The row of F2 records the wrong thread state

- PR number: 3360
- Source review ID: 6510031095
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5056854596
- Concern: The row of F2 recorded `NO_ACTION` with the thread state `RESOLVED`. The
  `process-pr-review` workflow and the Completion Rules of this record ask for `SUPERSEDED` on a
  no-change finding.
- Solution: Changed the thread state of F2 to `SUPERSEDED`. The thread of F2 stays resolved on
  GitHub. The reply on that thread was already posted and does not use the form
  `Superseded by <FindingId>: <reason>.`, because no other finding replaces F2; it is left as
  posted. The reviewer marked the finding `P2`; the severity `Minor` is inferred from that mark.
- Current-tree verification: read the Findings table: the row of F2 ends with the disposition
  `NO_ACTION` and the thread state `SUPERSEDED`; `validate-audit-record.py` passes.
- Resolution reference: docs(pr-reviews): [#3353] record findings 3 to 5 of the review of PR 3360
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5056885034

### F4 - The row of F2 records the wrong thread state (second reviewer)

- PR number: 3360
- Source review ID: 6510035683
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3360#pullrequestreview-6510035683
- Concern: The same concern as F3, raised by a second reviewer in the body of its review: the row
  of F2 uses `NO_ACTION` with `RESOLVED`, and the Completion Rules ask for `SUPERSEDED`.
- Solution: The change made for F3 answers it. The finding has no thread of its own, so its
  thread state is `NON_RESOLVABLE`.
- Current-tree verification: the same as F3.
- Resolution reference: docs(pr-reviews): [#3353] record findings 3 to 5 of the review of PR 3360
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3360#issuecomment-8075193342

### F5 - The strategy of the specification leaves out the review audit

- PR number: 3360
- Source review ID: 6510035683
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3360#pullrequestreview-6510035683
- Concern: The strategy of the specification said that the spec-only pull request contains only
  the specification, although the pull request also contains this record. A reader could take
  the record for an unexpected change.
- Solution: The strategy now says that the spec-only pull request contains the specification and
  the audit record of its own reviews, and why. The finding is in the body of the review and has
  no thread of its own, so its thread state is `NON_RESOLVABLE`.
- Current-tree verification: `grep -n "contains this file and the audit" docs/issues/open/3353-3286-security-guide-for-operators/ISSUE.md`
  prints one line, in the strategy; `git diff --name-only torrust/develop...HEAD` prints two
  files, the specification and this record.
- Resolution reference: docs(issues): [#3353] name the review audit in the strategy of the security guide spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3360#issuecomment-8075193342

### F6 - The row of F4 is marked as an original finding

- PR number: 3360
- Source review ID: 6510073815
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5056892004
- Concern: F4 asks for the same change as F3, the thread state of F2, but its row recorded the
  relationship `ORIGINAL`. The `process-pr-review` workflow records a later finding that asks for
  the same change as a re-raise of the earlier one.
- Solution: Changed the relationship of F4 to `RE_RAISE_OF:F3`. F3 came first: its comment is of
  2026-12-25T19:52:24Z and the review that holds F4 is of 2026-12-25T19:53:27Z. The reviewer
  marked the finding `P2`; the severity `Minor` is inferred from that mark.
- Current-tree verification: read the Findings table: the relationship column of the row of F4
  holds `RE_RAISE_OF:F3`; `validate-audit-record.py` reports no failure for F4.
- Resolution reference: docs(pr-reviews): [#3353] record finding 6 of the review of PR 3360
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3360#discussion_r5056920610

## Processing Log

- 2026-12-25 13:09 UTC - Started audit. Review 6507902664 (`greptile-apps[bot]`) has one inline
  finding, F1. Review 6507893068 comes from `claude[bot]`, an account that is not among the
  reviewers this pull request's author processes; it is not processed here and the maintainer
  was told.
- 2026-12-25 13:17 UTC - Pushed the fix of F1 and this record, replied on the thread of F1
  (2026-12-25T13:17:09Z) and resolved it. A GraphQL read of the review threads before the
  resolution showed one thread, unresolved; the resolution answered `isResolved: true`.
- 2026-12-25 13:22 UTC - Correction: the commit "docs(pr-reviews): [#3353] record the reply of the
  review of PR 3360" was made although `validate-audit-record.py` had failed, because the
  tracking row of F1 was padded with spaces and did not parse. Removed the padding; the
  validator then passed. That commit was not pushed alone.
- 2026-12-25 19:45 UTC - Review 6507975505 (`greptile-apps[bot]`, on the commit "docs(pr-reviews):
  [#3353] add the review record of PR 3360") has one inline finding, F2. The maintainer decided on
  2026-12-25, in the working session of this pull request, that review 6507893068 from
  `claude[bot]` is left out of this audit. F2 is `NO_ACTION`: replied on its thread
  (2026-12-25T19:45:01Z) and resolved it; the resolution answered `isResolved: true`.
  Correction of the entry of 13:09 UTC: its words "an account that is not among the reviewers
  this pull request's author processes" read like a rule of this repository, which has none that
  limits whose reviews are processed. The review was left unprocessed until the maintainer
  decided; his decision above is the reason it stays out.
- 2026-12-25 19:56 UTC - Review 6510001721 (`greptile-apps[bot]`, 2026-12-25T19:45:37Z) is one
  more comment on the thread of F2, written before the push that added F2; it has no new finding.
  Review 6510031095 (`greptile-apps[bot]`) has one inline finding, F3. Review 6510035683
  (`coderabbitai[bot]`) has two findings in its body, F4 and F5. Correction of the row of F2: its
  thread state was `RESOLVED` and is now `SUPERSEDED`, as F3 and F4 ask. All three are `FIXED`;
  the replies follow the push.
- 2026-12-25 20:01 UTC - Pushed the fixes of F3, F4 and F5. Replied on the thread of F3
  (2026-12-25T20:00:26Z) and resolved it; the resolution answered `isResolved: true`. One
  conversation comment (2026-12-25T20:00:27Z) answers review 6510035683 and names F4 and F5 with
  their dispositions. A GraphQL read of the review threads before the resolution showed three
  threads, the one of F3 unresolved.
- 2026-12-25 20:06 UTC - Review 6510073815 (`greptile-apps[bot]`) has one inline finding, F6.
  Correction of the row of F4: its relationship was `ORIGINAL` and is now `RE_RAISE_OF:F3`. F6 is
  `FIXED`; the reply follows the push.
- 2026-12-25 20:10 UTC - Pushed the fix of F6, replied on its thread (2026-12-25T20:09:43Z) and
  resolved it; the resolution answered `isResolved: true`. A GraphQL read of the review threads
  before the resolution showed four threads, the one of F6 unresolved.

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

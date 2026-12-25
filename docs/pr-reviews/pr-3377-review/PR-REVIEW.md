---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3377 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3377.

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
| F1 | review-finding:pr-3377-f1 | greptile-apps[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3377-f2 | greptile-apps[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3377-f3 | greptile-apps[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - Case A10 says every error reply is larger than its request

- PR number: 3377
- Source review ID: 6510149773
- Reviewer finding ID: P2 (Greptile's priority badge, not a finding ID)
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5056957295
- Concern: the Effect column of case A10 said that each error reply is larger than its request, but a long malformed datagram, for example 1496 bytes with an invalid action, gets a short error reply, so the claim overstates the traffic increase.
- Solution: valid. The Effect column now says that a reply can be larger than its request: the reply is short, so it is larger than a short request and smaller than a long one. The Status column already said "up to about 2.6 times" with the empty datagram as its example, and keeps it. A progress-log entry of the EPIC records the round.
- Current-tree verification: `grep -o "A sender that forges[^|]*" docs/issues/open/2411-spam-and-abuse-resistance/EPIC.md` prints the new text, and `grep -c "each larger than the request"` on the same file prints `0`.
- Resolution reference: docs(issues): [#2411] say that only a short UDP request gets a larger error reply in case A10
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5056985722

### F2 - The audit recorded F1 as resolved before the reply existed

- PR number: 3377
- Source review ID: 6510189706
- Reviewer finding ID: P2 (Greptile's priority badge, not a finding ID)
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5056992640
- Concern: at the commit "docs(pr-reviews): [#2411] add the review audit of PR 3377" the audit gave F1 the thread state `RESOLVED` while its thread was still unresolved and unanswered, and its Reply URL was the placeholder `REPLY_URL_PENDING`, which the audit validator rejects.
- Solution: valid for that commit. The next commit, "docs(pr-reviews): [#2411] record the reply to F1 of PR 3377", replaced the placeholder with the reply URL after the reply was posted and the thread was resolved, so the record and GitHub now agree. Next time the row keeps the thread state that GitHub shows until the reply and the resolution have happened.
- Current-tree verification: `grep -c '^- Reply URL: REPLY_URL_PENDING' docs/pr-reviews/pr-3377-review/PR-REVIEW.md` prints `0` (the search is limited to the Reply URL fields, because this entry names the placeholder); the GraphQL `reviewThreads` query shows the F1 thread (`PRRT_kwDOGp2yqc7I-IFP`) with `isResolved: true`; `validate-audit-record.py --pr-number 3377` reported no failures before this row was added.
- Resolution reference: docs(pr-reviews): [#2411] record the reply to F1 of PR 3377
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5057002111

### F3 - The F2 verification search matches its own entry

- PR number: 3377
- Source review ID: 6510222488
- Reviewer finding ID: P2 (Greptile's priority badge, not a finding ID)
- Source URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5057020893
- Concern: the F2 entry said that `grep -c REPLY_URL_PENDING` on this record prints `0`, but the F2 entry itself names the placeholder twice, so the command prints `2` and a reader repeating the check gets a different result.
- Solution: valid. The F2 verification now limits the search to the Reply URL fields and says why. The same wrong claim was in the reply to F2 on GitHub, which cannot be edited into a record; the reply to F3 corrects it.
- Current-tree verification: `grep -c '^- Reply URL: REPLY_URL_PENDING' docs/pr-reviews/pr-3377-review/PR-REVIEW.md` prints `0`; the F3 thread (`PRRT_kwDOGp2yqc7I-RfX`) reports `isResolved: true` after the resolution.
- Resolution reference: docs(pr-reviews): [#2411] limit the F2 placeholder search of PR 3377 to the Reply URL fields
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3377#discussion_r5057037935

## Processing Log

- 2026-12-25 20:22 UTC - Started audit. Review 6510149773 by `greptile-apps[bot]` holds one inline finding, F1; its summary comment (8075548691) repeats it and has no other request. The CodeRabbit comment 8075508381 is a review-limit notice with no finding, and review 6510139583 of `claude[bot]` is an automatic notice with no request in it, so neither has a row.
- 2026-12-25 20:26 UTC - The fix and this record are pushed. Replied to F1 on its thread and resolved the thread.
- 2026-12-25 20:31 UTC - Review 6510189706 by `greptile-apps[bot]`, on the commit that added this record, holds one inline finding, F2: the record gave F1 the state `RESOLVED` before the reply existed. The next commit had already fixed it. Replied to F2 on its thread and resolved the thread before writing this entry.
- 2026-12-25 20:39 UTC - Review 6510222488 by `greptile-apps[bot]` holds one inline finding, F3: the F2 verification search matched the F2 entry itself. Pushed the fix, replied to F3 (correcting the same claim in the reply to F2) and resolved the thread before writing this entry.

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

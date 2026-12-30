---
semantic-links:
  skill-links:
    - process-pr-review
  related-artifacts:
    - .claude/skills/process-pr-review/SKILL.md
---

<!-- skill-link: process-pr-review -->

# PR #3330 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3330.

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
| F1 | review-finding:pr-3330-f1 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3330-f2 | da2ce7 | Nit | metadata | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3330-f3 | da2ce7 | Suggestion | documentation | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3330-f4 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | NON_RESOLVABLE |

## Finding Details

### F1 - The approval checkpoint names no source and does not say that the design questions stay open

- PR number: 3330
- Source review ID: 6466347053
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3330#discussion_r5022182959
- Concern: The ticked checkpoint "Spec reviewed and approved by user/maintainer" does not say where the approval is, and a reader of the list alone can take it to cover the nine recommendations, which the specification says are not decided. The specifications of #3205 and #3290 name the source of the same checkpoint.
- Solution: The checkpoint now reads "(#3267 ACKed and merged 2026-12-22; the nine design questions stay open)", the reviewer's suggested text.
- Current-tree verification: Read the Workflow Checkpoints of `docs/issues/open/3329-bep-21-partial-seeds/ISSUE.md` against "Nothing here is decided" above the design questions and the Decision History.
- Resolution reference: docs(issues): address review round 1 of the BEP 21 spec move
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3330#discussion_r5022264530

### F2 - The update time of the evidence file did not move with the edit

- PR number: 3330
- Source review ID: 6466347053
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3330#discussion_r5022183006
- Concern: The move changed the frontmatter and a link of `external-evidence.md`, but its `last-updated-utc` stayed at 2026-12-14 14:03.
- Solution: `last-updated-utc` of `external-evidence.md` is now the time of this round. The date the evidence was gathered stays in its "Method and limits" section.
- Current-tree verification: Read the frontmatter of `docs/issues/open/3329-bep-21-partial-seeds/external-evidence.md`.
- Resolution reference: docs(issues): address review round 1 of the BEP 21 spec move
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3330#discussion_r5022264926

### F3 - The specification of #3205 can now name this issue

- PR number: 3330
- Source review ID: 6466347053
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3330#discussion_r5022183014
- Concern: The specification of #3205 calls the BEP 21 feature "its own feature issue" or "the feature issue" in four places, written before #3329 existed; it leaves the `paused` mappings for that issue to change.
- Solution: The four places in `docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md` name #3329 (the Out of Scope line links its specification), with a progress-log entry and a new update time. No open pull request changed that file when it was edited.
- Current-tree verification: Read the Out of Scope list, the design note on where `paused` becomes "no event" and the BEP 21 risk of the #3205 specification; listed the files of the open pull requests.
- Resolution reference: docs(issues): address review round 1 of the BEP 21 spec move
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3330#discussion_r5022265406

### F4 - The #3205 note says #3329 must change the `udp-protocol` conversion

- PR number: 3330
- Source review ID: 6466487734
- Reviewer finding ID: NA
- Source URL: https://github.com/torrust/torrust-tracker/pull/3330#pullrequestreview-6466487734
- Concern: The note in the #3205 specification on where `paused` becomes "no event" says the feature issue (#3329) "must change both on UDP", naming the `udp-protocol` conversion as one of the two places; but #3329 recommends option 9A, under which `udp-protocol` does not change, and the same note says that representation is left open. An implementer reading both specifications cannot tell which UDP change is required.
- Solution: The note keeps the HTTP place and the two UDP places, and now says that whether #3329 changes the `udp-protocol` conversion too, or only the domain mapping, is its design question 9 (recommendation 9A, not yet decided). A progress-log entry of the #3205 specification records the correction.
- Current-tree verification: Read the note in `docs/issues/open/3205-announce-event-paused-bep-21/ISSUE.md` against question 9 and the summary of recommendations of `docs/issues/open/3329-bep-21-partial-seeds/ISSUE.md`.
- Resolution reference: docs(issues): address review round 2 of the BEP 21 spec move
- Follow-up PR URL: NA
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3330#issuecomment-7963918876

## Processing Log

- 2026-12-22 18:45 UTC - Started audit. Recorded round 1 (F1 to F3) from da2ce7 review 6466347053, which approved the first head ("docs(issues): [#3329] move the BEP 21 partial seeds spec to open") and ACKed it. The maintainer has said in the session that minor findings and nits are fixed at once rather than in a later edit, so the three are fixed now. The threads are `OPEN` and the reply URLs are `NA` until the push and the replies. A review from `claude[bot]` (6465755421) only says that fork pull requests are not reviewed automatically; that login is not a listed reviewer, so it was not processed. CodeRabbit posted only a rate-limit notice.
- 2026-12-22 18:50 UTC - Pushed round 1 ("docs(pr-reviews): record the findings of review round 1 of PR 3330"), then replied on the three threads and resolved them; a GraphQL listing afterwards shows no unresolved thread. Recorded the reply URLs and the thread states. The ACK of da2ce7 on the first head is now stale.
- 2026-12-22 18:58 UTC - Round 2: CodeRabbit review 6466487734 on the round 1 findings head ("docs(pr-reviews): record the findings of review round 1 of PR 3330"): one finding in the review body (F4), on the text F3 changed. Fixed in the #3205 specification. The finding has no thread; the reply URL is `NA` until the push and the reply.
- 2026-12-22 19:05 UTC - Pushed round 2 ("docs(pr-reviews): record the findings of review round 2 of PR 3330"), then answered F4, which has no thread, with a pull request comment. Recorded the reply URL. A GraphQL listing shows no unresolved thread.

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

# PR #3174 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3174.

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

Reviews processed: coderabbitai[bot] 6179191768 (COMMENTED; F1 as an outside-diff comment in its body, no inline thread). The rest of its body is the fix prompt for F1 and tool settings. Round 2: coderabbitai[bot] 6179287465 (COMMENTED; F2 inline). The CodeRabbit conversation comment 7393291148 is a walkthrough summary whose only concern is F1 and has no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3174-f1 | coderabbitai[bot] | Minor | link-integrity | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3174-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - The scrape-cap draft still names the old num_want draft path

- PR number: 3174
- Source review ID: 6179191768
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3174#pullrequestreview-6179191768
- Concern: The sibling table in `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md` names `docs/issues/drafts/num-want-parity/ISSUE.md`, which this PR moves.
- Solution: The row now names `docs/issues/open/3173-num-want-parity/ISSUE.md` and issue #3173. The PR description first left it for whichever of #3164 and #3170 lands last; fixing it here is simpler, and a conflict with either is a one-line rebase.
- Current-tree verification: `grep -rn "drafts/num-want-parity" docs/issues` finds only the spec's own historical checkpoint line. The same search over all of `docs` also matches the review audits of PR 3146 and of this PR, which quote the old path as history.
- Resolution reference: docs(issues): point the scrape-cap sibling row at the open num_want spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3174#issuecomment-7393447773

### F2 - The recorded grep result omits the audit matches

- PR number: 3174
- Source review ID: 6179287465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3174#discussion_r4792082365
- Concern: F1's verification said a search over `docs` finds only the spec's checkpoint line, but it also matches the PR 3146 audit and this audit.
- Solution: F1's verification now records the scoped command over `docs/issues` and says what the wider search also matches.
- Current-tree verification: `grep -rn "drafts/num-want-parity" docs/issues` prints one line, `docs/issues/open/3173-num-want-parity/ISSUE.md:369`.
- Resolution reference: docs(pr-reviews): record review round 2 of PR 3174
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3174#discussion_r4792140561

## Processing Log

- 2026-12-03 21:49 UTC - Started audit for review 6179191768 (coderabbitai[bot], submitted 2026-12-03 21:48 UTC on the head whose last commit is `docs(issues): move the num_want parity spec to open for #3173`). Verified F1 against the tree and fixed it.
- 2026-12-03 21:53 UTC - Pushed round 1 (head commit `docs(pr-reviews): record review round 1 of PR 3174`), posted the consolidated response https://github.com/torrust/torrust-tracker/pull/3174#issuecomment-7393447773 and updated the PR description; recorded the reply URL.
- 2026-12-03 21:57 UTC - Started round 2 for review 6179287465 (coderabbitai[bot], submitted 2026-12-03 21:55 UTC). Fixed F2 in F1's verification line.
- 2026-12-03 22:00 UTC - Pushed round 2 (head commit `docs(pr-reviews): record review round 2 of PR 3174`), replied on the F2 thread and resolved it; recorded the reply URL.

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

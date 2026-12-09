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

Reviews processed: coderabbitai[bot] 6179191768 (COMMENTED; F1 as an outside-diff comment in its body, no inline thread). The rest of its body is the fix prompt for F1 and tool settings. Round 2: coderabbitai[bot] 6179287465 (COMMENTED; F2 inline, F3 as an outside-diff comment in its body).

Round 3: da2ce7 6179681026 (APPROVED; F4 and F5 inline). F4 raises the point of F3 again. The rest of its body is a summary, checks and verdict. The CodeRabbit conversation comment 7393291148 is a walkthrough summary whose only concern is F1 and has no row.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3174-f1 | coderabbitai[bot] | Minor | link-integrity | ORIGINAL | FIXED | NON_RESOLVABLE |
| F2 | review-finding:pr-3174-f2 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3174-f3 | coderabbitai[bot] | Minor | documentation | ORIGINAL | FIXED | NON_RESOLVABLE |
| F4 | review-finding:pr-3174-f4 | da2ce7 | Minor | documentation | RE_RAISE_OF:F3 | FIXED | RESOLVED |
| F5 | review-finding:pr-3174-f5 | da2ce7 | Minor | documentation | ORIGINAL | FIXED | RESOLVED |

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

### F3 - The sibling status prose contradicts the edited row

- PR number: 3174
- Source review ID: 6179287465
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3174#pullrequestreview-6179287465
- Concern: Lines 45-46 and 55-56 of `docs/issues/drafts/scrape-info-hash-cap-policy/ISSUE.md` say every sibling has no issue number and that none of their spec PRs is merged, while the row edited for F1 names issue #3173.
- Solution: The prose now says, with a UTC time, which siblings are drafts in open PRs (`ip`, rejection counter), which are merged with an issue (`port = 0` #3169, `num_want` #3173), and that only the two open ones have paths missing from `develop`.
- Current-tree verification: `gh-bot pr view` reports #3144 and #3146 merged and #3142 and #3148 open; `git ls-tree torrust/develop` has the `port = 0` and `num_want` draft folders and not the `ip` or rejection-counter ones.
- Resolution reference: docs(issues): say which scrape-cap siblings are merged
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3174#issuecomment-7394334816

### F4 - The edited row contradicts the prose around the table

- PR number: 3174
- Source review ID: 6179681026
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3174#discussion_r4792405250
- Concern: Same as F3; it adds that the `port = 0` statements were already stale at the merge base.
- Solution: Fixed with F3.
- Current-tree verification: `gh-bot pr view` reports #3144 and #3146 merged and #3142 and #3148 open; `git ls-tree torrust/develop` has the `port = 0` and `num_want` draft folders and not the `ip` or rejection-counter ones.
- Resolution reference: docs(issues): say which scrape-cap siblings are merged
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3174#discussion_r4792472776

### F5 - The record omits the second finding of review 6179287465

- PR number: 3174
- Source review ID: 6179681026
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3174#discussion_r4792405265
- Concern: The round 2 summary named one inline finding of review 6179287465 and had no row for its outside-diff finding.
- Solution: Added F3 for it, named it in the round 2 summary, and answered it in the consolidated response.
- Current-tree verification: Review 6179287465's body lists two actionable comments; this record has a row for each (F2, F3).
- Resolution reference: docs(pr-reviews): record review round 3 of PR 3174
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3174#discussion_r4792473289

## Processing Log

- 2026-12-03 21:49 UTC - Started audit for review 6179191768 (coderabbitai[bot], submitted 2026-12-03 21:48 UTC on the head whose last commit is `docs(issues): move the num_want parity spec to open for #3173`). Verified F1 against the tree and fixed it.
- 2026-12-03 21:53 UTC - Pushed round 1 (head commit `docs(pr-reviews): record review round 1 of PR 3174`), posted the consolidated response https://github.com/torrust/torrust-tracker/pull/3174#issuecomment-7393447773 and updated the PR description; recorded the reply URL.
- 2026-12-03 21:57 UTC - Started round 2 for review 6179287465 (coderabbitai[bot], submitted 2026-12-03 21:55 UTC). Fixed F2 in F1's verification line.
- 2026-12-03 22:00 UTC - Pushed round 2 (head commit `docs(pr-reviews): record review round 2 of PR 3174`), replied on the F2 thread and resolved it; recorded the reply URL.
- 2026-12-03 22:27 UTC - Started round 3 for review 6179681026 (da2ce7, submitted 2026-12-03 22:25 UTC, APPROVED). It showed that round 2 missed the outside-diff finding of review 6179287465; recorded it as F3, with F4 and F5. Correction (F5): the Findings summary was edited in place to name F3 under round 2; nothing else in it changed.
- 2026-12-03 22:32 UTC - Pushed round 3 (head commit `docs(pr-reviews): record review round 3 of PR 3174`), posted the consolidated response https://github.com/torrust/torrust-tracker/pull/3174#issuecomment-7394334816, replied on the two da2ce7 threads and resolved them; recorded the reply URLs.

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

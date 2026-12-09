# PR #3191 Review Audit

Source: pull-request reviews and inline review threads for https://github.com/torrust/torrust-tracker/pull/3191.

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

Reviews processed: coderabbitai[bot] 6264371802 (COMMENTED; F1 to F4, inline). The `claude[bot]` review 6264259623 is from an account that is not a listed reviewer and was not processed; the maintainer was told. CodeRabbit's "review in progress" comment 7557539745 has no finding.

| Finding ID | Review finding reference | Reviewer | Severity | Category | Relationship | Disposition | Thread state |
| ---------- | ------------------------ | -------- | -------- | -------- | ------------ | ----------- | ------------ |
| F1 | review-finding:pr-3191-f1 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F2 | review-finding:pr-3191-f2 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |
| F3 | review-finding:pr-3191-f3 | coderabbitai[bot] | Minor | correctness | ORIGINAL | FIXED | RESOLVED |
| F4 | review-finding:pr-3191-f4 | coderabbitai[bot] | Minor | testing | ORIGINAL | FIXED | RESOLVED |

## Finding Details

### F1 - A counter at zero is not proof that rejecting is safe

- PR number: 3191
- Source review ID: 6264371802
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3191#discussion_r4859684683
- Concern: The "reconsider when" cell of the HTTP register row said that a counter showing no truncation makes rejecting safe. A zero only says nothing was recorded where and while the counter was collected, and the statistics listener does not count events of a metrics-disabled instance.
- Solution: The cell now says a counter at zero is not by itself a reason to reject, and that rejecting needs a stated observation period, instances with the metric enabled and exposed, and the client evidence of T1. The matching consequence bullet says the same.
- Current-tree verification: Read `packages/http-core/src/statistics/event/listener.rs` (test `it_should_apply_the_metrics_policy_to_a_drained_event`: an event of a metrics-disabled instance is not counted); read the register row and the consequence bullet of `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3191 to the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3191#discussion_r4859795456

### F2 - The parity test cannot fail before T4

- PR number: 3191
- Source review ID: 6264371802
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3191#discussion_r4859684701
- Concern: T5's "Verified by" asked every new test to fail before T4's change. The parity test up to 74 hashes pins behavior that already exists and T4 does not change it, so that verification is impossible for it.
- Solution: "Verified by" now asks only the tests of the new behavior (the flag and the event at 100 and 101) to fail before T4. The parity test and the new `info_hash=a=b` extractor test pass before and after, and each is checked once against a deliberately wrong expectation.
- Current-tree verification: Read the T5 row of `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3191 to the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3191#discussion_r4859796003

### F3 - "Values past the cap are not read" is too broad

- PR number: 3191
- Source review ID: 6264371802
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3191#discussion_r4859684719
- Concern: The extractor parses the whole query into a `Query` first, and `Query` refuses any parameter that is not `name=value`. So 100 valid hashes followed by `info_hash=a=b` fail before the scrape parser runs, and the spec's statement that values past the cap are not read is wrong for query syntax.
- Solution: Added "Validation boundary on HTTP" to the consequences: the query-syntax check stays in scope for the whole query and is not changed; "not decoded or validated past the cap" means the info-hash value only. Decision 6, the note under the existing tests, T5 (a test for `info_hash=a=b` past the cap) and AC4 are aligned.
- Current-tree verification: Read `extract_scrape_from` in `packages/axum-http-server/src/v1/extractors/scrape_request.rs` (`parse::<Query>()` before `Scrape::try_from`) and `packages/http-protocol/src/v1/query.rs` (`FromStr for Query` parses every parameter; `FromStr for NameValuePair` returns `ParseQueryError::InvalidParam` unless the split on `=` gives two parts).
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3191 to the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3191#discussion_r4859796555

### F4 - M1 cannot show the event of a manual request while T7 is deferred

- PR number: 3191
- Source review ID: 6264371802
- Reviewer finding ID: N/A
- Source URL: https://github.com/torrust/torrust-tracker/pull/3191#discussion_r4859684737
- Concern: M1 pointed at T5's automated test for the event when the counter is not exposed. That test does not show that the manual `curl` request emitted an event, and AC6 lets T7 move to another issue.
- Solution: M1 now covers only the responses at 101 and 100 hashes. A new scenario M3 covers the event of the same two requests through the exposed counter and is `BLOCKED` on T7; if T7 moves to the rejection-counter issue, M3 moves with it and the evidence file records it as moved, not done. AC6 and the matching risk name M3.
- Current-tree verification: Read the manual scenarios table, AC6 and "Risks and Trade-offs" of `docs/issues/open/3163-scrape-info-hash-cap-policy/ISSUE.md`.
- Resolution reference: docs(issues): [#3163] apply the review findings of PR 3191 to the scrape cap spec
- Follow-up PR URL: N/A
- Reply URL: https://github.com/torrust/torrust-tracker/pull/3191#discussion_r4859797238

## Processing Log

- 2026-12-09 16:17 UTC - Created this record before the first reply. The four findings were checked against the tree and fixed in one signed spec commit; replies and thread resolution follow the push.
- 2026-12-09 16:21 UTC - Pushed the spec fix commit and this record; `git ls-remote` showed the pushed head, the commit `docs(pr-reviews): record the review round of PR 3191`. Replied on the four threads and resolved them; a GraphQL refresh shows 4 threads and 0 unresolved. This update stays local and goes up with the next push of the branch.
- 2026-12-09 18:33 UTC - Required rebase: the branch conflicted with `develop` after other pull requests changed the sibling text of the same spec (the commits `docs(issues): update the sibling status text in the scrape-cap spec`, `docs(issues): point the scrape-cap sibling row at the open num_want spec` and `docs(issues): say which scrape-cap siblings are merged`). Rebased the four commits onto `develop`; four hunks in the spec: kept the branch's `last-updated-utc`, kept `develop`'s two sibling paragraphs, and kept both progress-log entries. The rebase replaces the head the maintainer ACKed, so a new ACK is needed.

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
